# senti_ml/markets/intelligence/trade_planner.py

from dataclasses import dataclass, field
from typing import Optional
import logging

logger = logging.getLogger("markets.trade_planner")


@dataclass
class TradePlan:
    symbol:          str
    timeframe:       str
    direction:       str         # long|short
    # Entry
    entry_zone_low:  float
    entry_zone_high: float
    entry_rationale: str
    # Risk levels
    stop_loss:       float
    stop_rationale:  str
    take_profit_1:   float
    take_profit_2:   Optional[float]
    take_profit_3:   Optional[float]
    # Risk metrics
    risk_reward_1:   float
    risk_reward_2:   Optional[float]
    risk_per_trade:  float       # % of capital
    suggested_size:  str         # "Reduce size" | "Standard" | "Avoid" etc
    # Context
    regime:          str
    regime_fit:      str         # good|fair|poor
    session:         str
    catalyst:        Optional[str]
    # Events to avoid
    upcoming_events: list        = field(default_factory=list)
    event_risk:      str         = "low"   # low|medium|high
    # Invalidation
    invalidation:    str         = ""
    # Full narrative
    narrative:       str         = ""
    confidence:      float       = 50.0
    warnings:        list        = field(default_factory=list)


class TradePlanGenerator:
    """
    Generates structured, risk-aware trade plans from signals and market context.
    Every plan includes: entry zone, stops, targets, sizing guidance, invalidation,
    regime fit, event risk, and a full narrative explanation.
    """

    def generate(
        self,
        symbol:       str,
        timeframe:    str,
        direction:    str,
        tech_suite,            # TechnicalSuite
        regime_state,          # RegimeState
        signal_strength:float  = 60.0,
        news_context:  list    = None,
        upcoming_events:list   = None,
        account_balance:float  = 10_000.0,
        risk_per_trade: float  = 0.01,
    ) -> TradePlan:
        price     = tech_suite.price
        atr       = tech_suite.atr_14 or (price * 0.02)
        atr_pct   = tech_suite.atr_pct or 2.0

        # ── ENTRY ZONE ────────────────────────────────────────────
        if direction == "long":
            entry_low  = price * 0.998  # Slight pullback entry
            entry_high = price * 1.002
            entry_rat  = "Buy zone around current price — watch for pullback to support"
        else:
            entry_low  = price * 0.998
            entry_high = price * 1.002
            entry_rat  = "Sell zone around current price — watch for bounce to resistance"

        # ── STOP LOSS (ATR-based) ─────────────────────────────────
        if direction == "long":
            # Below recent support or 1.5x ATR
            sl_level = max(
                price - 1.5 * atr,
                tech_suite.support_1 * 0.998 if tech_suite.support_1 else price - 2 * atr,
            )
            sl_rationale = f"Stop below recent support / 1.5x ATR (ATR={atr:.4f})"
        else:
            sl_level = min(
                price + 1.5 * atr,
                tech_suite.resist_1 * 1.002 if tech_suite.resist_1 else price + 2 * atr,
            )
            sl_rationale = f"Stop above recent resistance / 1.5x ATR"

        sl_pct  = abs(price - sl_level) / price

        # ── TAKE PROFIT LEVELS ────────────────────────────────────
        if direction == "long":
            tp1 = price + 2.0 * atr    # 2:1 R:R
            tp2 = price + 4.0 * atr    # 4:1 R:R
            tp3 = tech_suite.resist_1 if tech_suite.resist_1 and tech_suite.resist_1 > price else price + 6 * atr
        else:
            tp1 = price - 2.0 * atr
            tp2 = price - 4.0 * atr
            tp3 = tech_suite.support_1 if tech_suite.support_1 and tech_suite.support_1 < price else price - 6 * atr

        rr1 = abs(tp1 - price) / abs(price - sl_level) if abs(price - sl_level) > 0 else 0
        rr2 = abs(tp2 - price) / abs(price - sl_level) if abs(price - sl_level) > 0 else 0

        # ── POSITION SIZING ───────────────────────────────────────
        risk_amt  = account_balance * risk_per_trade
        risk_per_unit = abs(price - sl_level)
        units     = risk_amt / risk_per_unit if risk_per_unit > 0 else 0

        # Regime-based sizing guidance
        if regime_state.vol_regime in ("extreme",):
            size_guidance = "Avoid trading — extreme volatility"
        elif regime_state.vol_regime in ("high",):
            size_guidance = "Reduce size by 50% — elevated volatility"
        elif regime_state.vol_regime in ("elevated",):
            size_guidance = "Reduce size by 25% — volatility above normal"
        else:
            size_guidance = f"Standard size — {units:.2f} units (1% risk = {risk_amt:.0f})"

        # ── REGIME FIT ────────────────────────────────────────────
        best_strats = regime_state.best_strategies or []
        regime_fit  = "good" if any(s in ["momentum","breakout","trend_following"]
                                    for s in best_strats) and direction == "long" and "uptrend" in regime_state.trend \
                      else "poor" if regime_state.vol_regime == "extreme" else "fair"

        # ── EVENT RISK ────────────────────────────────────────────
        events_nearby = upcoming_events or []
        high_risk_events = [e for e in events_nearby if e.get("impact") == "high"]
        event_risk   = "high" if high_risk_events else "medium" if events_nearby else "low"

        # ── WARNINGS ──────────────────────────────────────────────
        warnings = []
        if tech_suite.rsi_14 and tech_suite.rsi_14 > 70 and direction == "long":
            warnings.append("RSI overbought — momentum may be fading")
        if tech_suite.rsi_14 and tech_suite.rsi_14 < 30 and direction == "short":
            warnings.append("RSI oversold — bounce risk on short positions")
        if regime_state.vol_regime in ("elevated","high","extreme"):
            warnings.append(f"Volatility is {regime_state.vol_regime} — widen stops or reduce size")
        if event_risk == "high":
            warnings.append(f"High-impact event upcoming — consider waiting for outcome")
        if rr1 < 1.5:
            warnings.append(f"Risk-reward at TP1 is {rr1:.1f}:1 — below 1.5:1 minimum")
        if "ranging" in regime_state.trend and "momentum" in str(best_strats):
            warnings.append("Market is ranging — momentum signals are less reliable")

        # ── INVALIDATION ──────────────────────────────────────────
        if direction == "long":
            inv = f"Setup invalidated if price closes below {sl_level:.4f} or breaks below {tech_suite.support_2:.4f if tech_suite.support_2 else sl_level*0.97:.4f}"
        else:
            inv = f"Setup invalidated if price closes above {sl_level:.4f}"

        # ── NARRATIVE ─────────────────────────────────────────────
        narrative = self._build_narrative(
            symbol, direction, price, sl_level, tp1, tp2, rr1, rr2,
            tech_suite, regime_state, signal_strength, warnings, event_risk,
        )

        # ── CONFIDENCE ────────────────────────────────────────────
        confidence = signal_strength
        if warnings:               confidence -= len(warnings) * 8
        if event_risk == "high":   confidence -= 15
        if regime_fit == "good":   confidence += 10
        if regime_fit == "poor":   confidence -= 20
        if rr1 >= 2.0:             confidence += 5
        confidence = max(10, min(90, confidence))

        return TradePlan(
            symbol          = symbol,
            timeframe       = timeframe,
            direction       = direction,
            entry_zone_low  = round(entry_low,  6),
            entry_zone_high = round(entry_high, 6),
            entry_rationale = entry_rat,
            stop_loss       = round(sl_level, 6),
            stop_rationale  = sl_rationale,
            take_profit_1   = round(tp1, 6),
            take_profit_2   = round(tp2, 6),
            take_profit_3   = round(tp3, 6),
            risk_reward_1   = round(rr1, 2),
            risk_reward_2   = round(rr2, 2),
            risk_per_trade  = risk_per_trade * 100,
            suggested_size  = size_guidance,
            regime          = regime_state.market_regime,
            regime_fit      = regime_fit,
            session         = regime_state.session,
            catalyst        = None,
            upcoming_events = [{"title":e.get("title",""), "impact":e.get("impact","")} for e in events_nearby[:3]],
            event_risk      = event_risk,
            invalidation    = inv,
            narrative       = narrative,
            confidence      = round(confidence, 1),
            warnings        = warnings,
        )

    def _build_narrative(
        self, symbol, direction, price, sl, tp1, tp2, rr1, rr2,
        tech, regime, signal_strength, warnings, event_risk,
    ) -> str:
        dir_word = "long" if direction == "long" else "short"
        lines    = [
            f"TRADE PLAN — {symbol} {dir_word.upper()} ({tech.timeframe})",
            "",
            f"MARKET CONTEXT",
            f"  Current price:   {price:.4f}",
            f"  Trend:           {regime.trend.replace('_',' ').title()} (strength: {regime.trend_strength:.0f}/100)",
            f"  Volatility:      {regime.vol_regime.upper()} (realized: {regime.realized_vol:.1f}% annualized)",
            f"  Regime:          {regime.market_regime.replace('_',' ').title()}",
            f"  Session:         {regime.session.replace('_',' ').title()}",
            f"  Signal strength: {signal_strength:.0f}/100",
            "",
            f"TECHNICALS",
        ]

        if tech.rsi_14:     lines.append(f"  RSI(14):     {tech.rsi_14:.1f} — {tech.rsi_signal}")
        if tech.macd:       lines.append(f"  MACD:        {tech.macd:.4f} (hist: {tech.macd_hist:.4f}) — {tech.macd_cross}")
        if tech.adx_14:     lines.append(f"  ADX(14):     {tech.adx_14:.1f} — {tech.adx_signal}")
        if tech.atr_pct:    lines.append(f"  ATR:         {tech.atr_pct:.2f}% of price")
        if tech.bb_pct:     lines.append(f"  BB%:         {tech.bb_pct:.1f}% (0=lower band, 100=upper band)")
        if tech.patterns:   lines.append(f"  Patterns:    {', '.join(tech.patterns)}")

        lines += [
            "",
            f"LEVELS",
            f"  Entry zone:  {price*0.998:.4f} — {price*1.002:.4f}",
            f"  Stop loss:   {sl:.4f}  ({abs(price-sl)/price*100:.2f}% risk)",
            f"  Target 1:    {tp1:.4f}  ({rr1:.1f}:1 R:R)",
            f"  Target 2:    {tp2:.4f}  ({rr2:.1f}:1 R:R)",
            "",
            f"EVENT RISK: {event_risk.upper()}",
        ]

        if warnings:
            lines.append("")
            lines.append("WARNINGS:")
            for w in warnings:
                lines.append(f"  ! {w}")

        lines += [
            "",
            f"RECOMMENDED APPROACH:",
            f"  Regime fit is {regime.market_regime.replace('_',' ')} — {'suitable for this setup' if rr1 >= 1.5 else 'proceed with caution'}.",
            f"  {regime.description}",
        ]

        if regime.best_strategies:
            lines.append(f"  Best strategies in current regime: {', '.join(regime.best_strategies[:3])}")
        if regime.avoid_strategies:
            lines.append(f"  Avoid in current regime: {', '.join(regime.avoid_strategies[:3])}")

        return "\n".join(lines)
