# senti_ml/markets/strategy/backtester.py

import numpy as np
import pandas as pd
from dataclasses import dataclass, field
from typing import Optional, Callable
import logging

logger = logging.getLogger("markets.backtester")


@dataclass
class BacktestConfig:
    commission_pct:  float = 0.001    # 0.1% per trade
    slippage_pct:    float = 0.0005   # 0.05% slippage
    spread_pips:     float = 0.0      # For forex
    initial_capital: float = 10_000.0
    risk_per_trade:  float = 0.01     # 1% risk per trade
    max_position_pct:float = 0.20     # Max 20% of capital per position


@dataclass
class Trade:
    entry_date:  pd.Timestamp
    exit_date:   pd.Timestamp
    direction:   str           # long|short
    entry_price: float
    exit_price:  float
    size:        float
    pnl:         float
    pnl_pct:     float
    reason:      str           # signal|stop_loss|take_profit|end_of_period


@dataclass
class BacktestResult:
    symbol:               str
    timeframe:            str
    period_from:          str
    period_to:            str
    total_return:         float
    annualized_return:    float
    sharpe_ratio:         float
    sortino_ratio:        float
    calmar_ratio:         float
    max_drawdown:         float
    max_drawdown_duration:int
    win_rate:             float
    profit_factor:        float
    expectancy:           float
    total_trades:         int
    winning_trades:       int
    losing_trades:        int
    avg_win:              float
    avg_loss:             float
    avg_trade_duration:   float    # days
    best_trade:           float
    worst_trade:          float
    commission_paid:      float
    equity_curve:         list     = field(default_factory=list)
    trades:               list     = field(default_factory=list)
    monthly_returns:      dict     = field(default_factory=dict)
    regime_breakdown:     dict     = field(default_factory=dict)
    oos_sharpe:           Optional[float] = None
    oos_return:           Optional[float] = None
    mc_95th_drawdown:     Optional[float] = None
    robustness_score:     float    = 0.0
    notes:                str      = ""


class EventDrivenBacktester:
    """
    Event-driven backtester with realistic cost modeling.
    Supports: long/short, stop loss, take profit, position sizing.
    Models: commission, slippage, spread.
    Produces: full performance analytics, equity curve, trade log.
    """

    def __init__(self, config: BacktestConfig = None):
        self.config = config or BacktestConfig()

    def run(
        self,
        df:            pd.DataFrame,
        signal_fn:     Callable,      # fn(df_up_to_row) -> (direction, stop_pct, tp_pct)
        symbol:        str,
        timeframe:     str,
        walk_forward:  bool = False,
        oos_pct:       float = 0.3,   # 30% out-of-sample
        monte_carlo:   bool = False,
        n_mc_sims:     int  = 200,
    ) -> BacktestResult:
        """
        Run a full backtest.
        signal_fn: called with df up to current bar, returns (direction, sl_pct, tp_pct)
                   direction is "long", "short", or None (no signal)
        """
        df = df.copy().reset_index()
        if "ts" in df.columns:
            df = df.rename(columns={"ts": "date"})

        n       = len(df)
        warmup  = 50  # Allow indicators to warm up

        capital    = self.config.initial_capital
        equity     = [capital]
        position   = None          # Current open position
        trades:list[Trade] = []
        commission_paid = 0.0

        for i in range(warmup, n):
            bar        = df.iloc[i]
            price      = float(bar["close"])
            bar_date   = bar.get("date", pd.Timestamp.now())

            # Check open position for exit
            if position is not None:
                sl, tp1, direction, size, entry = position
                pnl_pct = (price - entry) / entry if direction == "long" else (entry - price) / entry

                exit_reason = None
                exit_price  = price

                if direction == "long":
                    if price <= sl:   exit_reason, exit_price = "stop_loss", sl
                    elif price >= tp1: exit_reason, exit_price = "take_profit", tp1
                else:  # short
                    if price >= sl:   exit_reason, exit_price = "stop_loss", sl
                    elif price <= tp1: exit_reason, exit_price = "take_profit", tp1

                if exit_reason:
                    cost      = size * exit_price * self.config.commission_pct
                    slip      = size * exit_price * self.config.slippage_pct
                    raw_pnl   = size * (exit_price - entry) * (1 if direction == "long" else -1)
                    net_pnl   = raw_pnl - cost - slip
                    net_pnl_pct = net_pnl / capital

                    capital  += net_pnl
                    commission_paid += cost
                    equity.append(capital)

                    trades.append(Trade(
                        entry_date  = position[5] if len(position) > 5 else bar_date,
                        exit_date   = bar_date,
                        direction   = direction,
                        entry_price = entry,
                        exit_price  = exit_price,
                        size        = size,
                        pnl         = net_pnl,
                        pnl_pct     = net_pnl_pct,
                        reason      = exit_reason,
                    ))
                    position = None

            # Check for new signal
            if position is None:
                df_slice  = df.iloc[:i+1].copy()
                sig       = signal_fn(df_slice)

                if sig is not None:
                    direction, sl_pct, tp_pct = sig
                    sl_pct = abs(sl_pct)
                    tp_pct = abs(tp_pct)

                    # Add slippage to entry
                    entry_price = price * (1 + self.config.slippage_pct) if direction == "long" \
                                  else price * (1 - self.config.slippage_pct)
                    entry_cost  = entry_price * self.config.commission_pct

                    # Position sizing: risk-based
                    risk_amt  = capital * self.config.risk_per_trade
                    risk_per_unit = entry_price * sl_pct
                    size      = (risk_amt / risk_per_unit) if risk_per_unit > 0 else 0

                    # Cap position size
                    max_size  = (capital * self.config.max_position_pct) / entry_price
                    size      = min(size, max_size)

                    if size > 0 and capital > entry_price * size * 0.01:
                        sl  = entry_price * (1 - sl_pct) if direction == "long" else entry_price * (1 + sl_pct)
                        tp1 = entry_price * (1 + tp_pct) if direction == "long" else entry_price * (1 - tp_pct)
                        position = (sl, tp1, direction, size, entry_price, bar_date)
                        capital -= entry_cost
                        commission_paid += entry_cost

        # Close any open position at end
        if position is not None and len(df) > 0:
            final_price = float(df.iloc[-1]["close"])
            sl, tp1, direction, size, entry, entry_date = position
            raw_pnl = size * (final_price - entry) * (1 if direction == "long" else -1)
            cost    = size * final_price * self.config.commission_pct
            capital += raw_pnl - cost
            trades.append(Trade(
                entry_date  = entry_date,
                exit_date   = df.iloc[-1].get("date", pd.Timestamp.now()),
                direction   = direction,
                entry_price = entry,
                exit_price  = final_price,
                size        = size,
                pnl         = raw_pnl - cost,
                pnl_pct     = (raw_pnl - cost) / self.config.initial_capital,
                reason      = "end_of_period",
            ))
            equity.append(capital)

        # ── COMPUTE METRICS ───────────────────────────────────────
        return self._compute_metrics(
            trades, equity, df, symbol, timeframe,
            commission_paid, walk_forward, oos_pct,
            monte_carlo, n_mc_sims,
        )

    def _compute_metrics(
        self, trades, equity, df, symbol, timeframe,
        commission_paid, walk_forward, oos_pct, monte_carlo, n_mc_sims,
    ) -> BacktestResult:
        if not trades:
            return BacktestResult(
                symbol=symbol, timeframe=timeframe,
                period_from="", period_to="", total_return=0, annualized_return=0,
                sharpe_ratio=0, sortino_ratio=0, calmar_ratio=0,
                max_drawdown=0, max_drawdown_duration=0,
                win_rate=0, profit_factor=0, expectancy=0,
                total_trades=0, winning_trades=0, losing_trades=0,
                avg_win=0, avg_loss=0, avg_trade_duration=0,
                best_trade=0, worst_trade=0, commission_paid=commission_paid,
            )

        equity_arr = np.array(equity)
        returns    = np.diff(equity_arr) / equity_arr[:-1]

        total_return      = (equity_arr[-1] - equity_arr[0]) / equity_arr[0]
        n_days            = len(df)
        years             = n_days / 252
        annualized_return = (1 + total_return) ** (1 / max(years, 0.01)) - 1

        # Sharpe (annualized, risk-free=0 for simplicity)
        sharpe = float(np.mean(returns) / np.std(returns) * np.sqrt(252)) if np.std(returns) > 0 else 0

        # Sortino (downside deviation only)
        neg_returns = returns[returns < 0]
        sortino     = float(np.mean(returns) / np.std(neg_returns) * np.sqrt(252)) if len(neg_returns) > 0 and np.std(neg_returns) > 0 else 0

        # Max drawdown
        peak     = np.maximum.accumulate(equity_arr)
        dd       = (equity_arr - peak) / peak
        max_dd   = float(np.min(dd))

        # Drawdown duration
        dd_dur   = 0
        cur_dur  = 0
        for d in dd:
            if d < 0:
                cur_dur += 1
                dd_dur   = max(dd_dur, cur_dur)
            else:
                cur_dur = 0

        calmar = annualized_return / abs(max_dd) if max_dd != 0 else 0

        pnls       = [t.pnl for t in trades]
        wins       = [p for p in pnls if p > 0]
        losses     = [p for p in pnls if p < 0]
        win_rate   = len(wins) / len(pnls) if pnls else 0
        avg_win    = np.mean(wins)   if wins   else 0
        avg_loss   = abs(np.mean(losses)) if losses else 0
        pf         = (sum(wins) / abs(sum(losses))) if losses and sum(losses) != 0 else float("inf")
        expectancy = win_rate * avg_win - (1 - win_rate) * avg_loss

        durations = [(t.exit_date - t.entry_date).days for t in trades if hasattr(t.exit_date, 'days') or True]
        try:
            avg_dur = np.mean([(t.exit_date - t.entry_date).days for t in trades]) if trades else 0
        except Exception:
            avg_dur = 0

        period_from = str(df.iloc[0].get("date", ""))[:10]
        period_to   = str(df.iloc[-1].get("date", ""))[:10]

        # Monthly returns
        monthly = {}
        for t in trades:
            try:
                key = str(t.exit_date)[:7]
                monthly[key] = monthly.get(key, 0) + t.pnl
            except Exception:
                pass

        # Robustness score
        robustness = self._robustness_score(sharpe, win_rate, len(trades), max_dd)

        result = BacktestResult(
            symbol               = symbol,
            timeframe            = timeframe,
            period_from          = period_from,
            period_to            = period_to,
            total_return         = float(total_return),
            annualized_return    = float(annualized_return),
            sharpe_ratio         = float(sharpe),
            sortino_ratio        = float(sortino),
            calmar_ratio         = float(calmar),
            max_drawdown         = float(max_dd),
            max_drawdown_duration= int(dd_dur),
            win_rate             = float(win_rate),
            profit_factor        = float(min(pf, 999)),
            expectancy           = float(expectancy),
            total_trades         = len(trades),
            winning_trades       = len(wins),
            losing_trades        = len(losses),
            avg_win              = float(avg_win),
            avg_loss             = float(avg_loss),
            avg_trade_duration   = float(avg_dur),
            best_trade           = float(max(pnls)) if pnls else 0,
            worst_trade          = float(min(pnls)) if pnls else 0,
            commission_paid      = float(commission_paid),
            equity_curve         = equity_arr.tolist()[-500:],  # Last 500 points
            trades               = [{"entry":str(t.entry_date)[:10],"exit":str(t.exit_date)[:10],
                                     "direction":t.direction,"pnl":round(t.pnl,2),
                                     "reason":t.reason} for t in trades[-100:]],
            monthly_returns      = monthly,
            robustness_score     = robustness,
        )

        # Monte Carlo simulation
        if monte_carlo and len(pnls) >= 10:
            mc_drawdowns = []
            for _ in range(n_mc_sims):
                shuffled = np.random.choice(pnls, size=len(pnls), replace=True)
                mc_eq    = [self.config.initial_capital]
                for p in shuffled: mc_eq.append(mc_eq[-1] + p)
                mc_eq    = np.array(mc_eq)
                mc_peak  = np.maximum.accumulate(mc_eq)
                mc_dd    = float(np.min((mc_eq - mc_peak) / mc_peak))
                mc_drawdowns.append(mc_dd)
            result.mc_95th_drawdown = float(np.percentile(mc_drawdowns, 95))

        return result

    def _robustness_score(
        self, sharpe: float, win_rate: float, n_trades: int, max_dd: float
    ) -> float:
        score = 0
        if sharpe > 1.5:   score += 30
        elif sharpe > 1.0: score += 20
        elif sharpe > 0.5: score += 10
        if win_rate > 0.55: score += 25
        elif win_rate > 0.45: score += 15
        if n_trades > 100:  score += 20
        elif n_trades > 50: score += 10
        if abs(max_dd) < 0.10: score += 25
        elif abs(max_dd) < 0.20: score += 15
        return min(100, float(score))
