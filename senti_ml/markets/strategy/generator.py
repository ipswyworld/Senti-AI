# senti_ml/markets/strategy/generator.py
# AI-assisted rule-based strategy generation with ML confidence overlay

import numpy as np
import pandas as pd
from dataclasses import dataclass
import logging
import uuid

logger = logging.getLogger("markets.strategy_generator")


@dataclass
class GeneratedStrategy:
    strategy_id:    str
    name:           str
    description:    str
    strategy_type:  str
    entry_rules:    dict
    exit_rules:     dict
    position_sizing:dict
    risk_rules:     dict
    best_regimes:   list
    signal_fn:      object      # Callable
    confidence:     float       # 0-100
    generation_notes: str


class StrategyGenerator:
    """
    Generates candidate trading strategies from data patterns.
    Combines: parameter search over rule-based templates,
    regime-aware filtering, and an ML confidence score overlay.

    Rule: every generated strategy goes through validation before
    being shown to users. This is not a hallucination factory.
    """

    def __init__(self, backtester, ml_scorer=None):
        self.backtester = backtester
        self.ml_scorer  = ml_scorer    # Optional ML confidence model

    def generate_candidates(
        self,
        df:           pd.DataFrame,
        symbol:       str,
        timeframe:    str,
        regime:       str = "ranging",
        n_candidates: int = 5,
    ) -> list[GeneratedStrategy]:
        """
        Generate strategy candidates appropriate for current regime.
        Each candidate is a parameter variation of a proven template.
        """
        candidates = []

        # Regime-based template selection
        if regime in ("trending", "strong_uptrend", "strong_downtrend", "risk_on"):
            templates = self._momentum_templates(df, symbol)
        elif regime in ("ranging",):
            templates = self._mean_reversion_templates(df, symbol)
        elif regime in ("event_driven", "elevated", "high"):
            templates = self._volatility_templates(df, symbol)
        else:
            # Mixed: try all families
            templates = (
                self._momentum_templates(df, symbol)[:2] +
                self._mean_reversion_templates(df, symbol)[:2] +
                self._volatility_templates(df, symbol)[:1]
            )

        candidates = templates[:n_candidates]

        # Apply ML confidence overlay if available
        if self.ml_scorer:
            for c in candidates:
                c.confidence = self._ml_confidence(c, df)
        else:
            # Rule-based confidence scoring
            for c in candidates:
                c.confidence = self._rule_confidence(c, df)

        # Sort by confidence
        candidates.sort(key=lambda x: x.confidence, reverse=True)
        return candidates

    def _momentum_templates(self, df: pd.DataFrame, symbol: str) -> list:
        """Generate momentum strategy variants by parameter search."""
        candidates = []
        close = df["close"].astype(float)

        # Vary MA periods
        for fast_period, slow_period in [(9,21),(12,26),(21,50),(9,50)]:
            if len(close) < slow_period + 5:
                continue

            name = f"Momentum MA({fast_period}/{slow_period}) — {symbol}"

            def make_fn(fp=fast_period, sp=slow_period):
                def signal_fn(d):
                    c    = d["close"].astype(float)
                    fast = c.ewm(span=fp, adjust=False).mean()
                    slow = c.ewm(span=sp, adjust=False).mean()
                    if len(fast) < 2: return None
                    pf, cf, ps, cs = float(fast.iloc[-2]), float(fast.iloc[-1]), float(slow.iloc[-2]), float(slow.iloc[-1])
                    if pf < ps and cf > cs: return ("long",  0.025, 0.06)
                    if pf > ps and cf < cs: return ("short", 0.025, 0.06)
                    return None
                return signal_fn

            candidates.append(GeneratedStrategy(
                strategy_id    = str(uuid.uuid4()),
                name           = name,
                description    = f"EMA({fast_period}) crosses EMA({slow_period}) momentum strategy",
                strategy_type  = "momentum",
                entry_rules    = {"fast_ema": fast_period, "slow_ema": slow_period, "crossover": True},
                exit_rules     = {"stop_loss_pct": 0.025, "take_profit_pct": 0.06},
                position_sizing= {"method": "risk_based", "risk_per_trade": 0.01},
                risk_rules     = {"max_daily_loss": 0.03, "max_drawdown": 0.15},
                best_regimes   = ["trending", "risk_on"],
                signal_fn      = make_fn(),
                confidence     = 50.0,
                generation_notes = f"Generated from EMA crossover template with periods {fast_period}/{slow_period}",
            ))

        return candidates

    def _mean_reversion_templates(self, df: pd.DataFrame, symbol: str) -> list:
        candidates = []
        close = df["close"].astype(float)

        for rsi_oversold, rsi_overbought in [(30,70),(25,75),(20,80)]:
            name = f"RSI Mean Reversion({rsi_oversold}/{rsi_overbought}) — {symbol}"

            def make_fn(lo=rsi_oversold, hi=rsi_overbought):
                def signal_fn(d):
                    c    = d["close"].astype(float)
                    if len(c) < 16: return None
                    delta= c.diff()
                    gain = delta.clip(lower=0).rolling(14).mean()
                    loss = (-delta.clip(upper=0)).rolling(14).mean()
                    rsi  = 100 - (100 / (1 + gain / loss.replace(0, float("inf"))))
                    curr = float(rsi.iloc[-1])
                    if curr < lo: return ("long",  0.015, 0.035)
                    if curr > hi: return ("short", 0.015, 0.035)
                    return None
                return signal_fn

            candidates.append(GeneratedStrategy(
                strategy_id    = str(uuid.uuid4()),
                name           = name,
                description    = f"RSI mean reversion: long below {rsi_oversold}, short above {rsi_overbought}",
                strategy_type  = "mean_reversion",
                entry_rules    = {"rsi_period":14, "oversold":rsi_oversold, "overbought":rsi_overbought},
                exit_rules     = {"stop_loss_pct": 0.015, "take_profit_pct": 0.035},
                position_sizing= {"method": "risk_based", "risk_per_trade": 0.01},
                risk_rules     = {"max_daily_loss": 0.02, "max_drawdown": 0.10},
                best_regimes   = ["ranging"],
                signal_fn      = make_fn(),
                confidence     = 50.0,
                generation_notes = f"RSI mean reversion with oversold={rsi_oversold}/overbought={rsi_overbought}",
            ))

        return candidates

    def _volatility_templates(self, df: pd.DataFrame, symbol: str) -> list:
        from .library import StrategyLibrary
        strategies = StrategyLibrary.get_all_strategies()
        bb_strat   = strategies.get("bb_squeeze_breakout")
        if not bb_strat:
            return []

        return [GeneratedStrategy(
            strategy_id    = str(uuid.uuid4()),
            name           = f"BB Squeeze Breakout — {symbol}",
            description    = "Bollinger Band squeeze breakout: trade the expansion after compression",
            strategy_type  = "volatility",
            entry_rules    = {"bb_period":20, "bb_std":2.0, "squeeze_threshold":"25th_percentile"},
            exit_rules     = {"stop_loss_pct":0.02, "take_profit_pct":0.06},
            position_sizing= {"method":"risk_based","risk_per_trade":0.01},
            risk_rules     = {"max_daily_loss":0.03, "max_drawdown":0.15},
            best_regimes   = ["ranging","mixed"],
            signal_fn      = bb_strat["fn"],
            confidence     = 50.0,
            generation_notes = "Volatility expansion strategy — trades post-squeeze breakout",
        )]

    def _rule_confidence(self, strategy: GeneratedStrategy, df: pd.DataFrame) -> float:
        """
        Rule-based confidence score before backtesting.
        Factors: trend alignment, volatility suitability, data quality.
        """
        score    = 50.0
        close    = df["close"].astype(float)
        n        = len(close)

        # More data = more confidence
        score += min(n / 500 * 20, 20)

        # Regime fit check (basic)
        returns  = close.pct_change().dropna()
        vol      = float(returns.std() * np.sqrt(252))

        if strategy.strategy_type == "momentum" and vol > 0.15:
            score += 10   # Momentum needs some volatility
        if strategy.strategy_type == "mean_reversion" and vol < 0.25:
            score += 10   # MR works better in lower-vol environments

        return min(90.0, max(20.0, score))

    def _ml_confidence(self, strategy: GeneratedStrategy, df: pd.DataFrame) -> float:
        """ML model overlay for confidence scoring — placeholder for model inference."""
        return self._rule_confidence(strategy, df)

    def validate_strategy(
        self,
        strategy: GeneratedStrategy,
        df:       pd.DataFrame,
        symbol:   str,
        timeframe:str,
    ) -> dict:
        """
        Validate a generated strategy before showing it to users.
        Returns validation report with backtest metrics.
        """
        from .backtester import BacktestConfig
        config = BacktestConfig()
        result = self.backtester.run(
            df            = df,
            signal_fn     = strategy.signal_fn,
            symbol        = symbol,
            timeframe     = timeframe,
            walk_forward  = True,
            monte_carlo   = True,
            n_mc_sims     = 100,
        )

        # Validation gate
        is_valid = (
            result.sharpe_ratio    > 0.5  and
            result.total_trades    >= 10  and
            result.max_drawdown    > -0.25 and
            result.win_rate        > 0.35
        )

        # Update confidence based on backtest
        if result.sharpe_ratio > 1.5:   strategy.confidence = min(90, strategy.confidence + 20)
        elif result.sharpe_ratio < 0:   strategy.confidence = max(10, strategy.confidence - 30)
        elif result.sharpe_ratio < 0.5: strategy.confidence = max(20, strategy.confidence - 15)

        return {
            "is_valid":     is_valid,
            "sharpe":       result.sharpe_ratio,
            "win_rate":     result.win_rate,
            "max_drawdown": result.max_drawdown,
            "total_trades": result.total_trades,
            "profit_factor":result.profit_factor,
            "robustness":   result.robustness_score,
            "oos_sharpe":   result.oos_sharpe,
            "mc_95th_dd":   result.mc_95th_drawdown,
            "confidence":   strategy.confidence,
            "failure_conditions": self._failure_conditions(result),
        }

    def _failure_conditions(self, result) -> list:
        conditions = []
        if result.max_drawdown < -0.15:
            conditions.append("Strategy showed >15% drawdown — reduce position size")
        if result.total_trades < 20:
            conditions.append("Insufficient trade history — confidence is limited")
        if result.win_rate < 0.4:
            conditions.append("Low win rate requires high reward:risk to be profitable")
        if result.oos_sharpe and result.oos_sharpe < result.sharpe_ratio * 0.5:
            conditions.append("Large in-sample vs out-of-sample gap — possible overfitting")
        return conditions
