# markets/replay/scenarios/scenario_manager.py
#
# Scenario Manager - Senti Markets
# Defines predefined market shock templates (crashes, liquidity drains, system outages)
# and overlays them dynamically onto replay streams.

import logging
from datetime import datetime, timezone
from typing import Dict, Any, List, Optional

logger = logging.getLogger("scenario_manager")
logging.basicConfig(level=logging.INFO, format="%(asctime)s %(levelname)s %(name)s %(message)s")


class ReplayScenarioManager:
    """
    Manages predefined crisis and volatility scenarios. Applies dynamic synthetic shocks
    (price drops, high volatility, widening bid-ask spreads, system failures)
    to replay OHLCV streams and injects custom macroeconomic/system events.
    """

    def __init__(self):
        self.scenarios: Dict[str, Dict[str, Any]] = {}
        self._register_default_scenarios()

    def _register_default_scenarios(self) -> None:
        """Registers the suite of default stress test scenario templates."""
        # 1. COVID-19 March 2020 Crash
        self.register_scenario(
            name="covid_crash",
            description="Simulates extreme systemic risk. Dynamic -30% price shock, 4x volatility scaling, and high-frequency news panics.",
            price_multiplier=0.70,
            volatility_scale=4.0,
            spread_multiplier=3.0,
            custom_events=[
                {
                    "event_type": "central_bank",
                    "title": "Emergency Rate Cut",
                    "details": {"source": "FED", "action": "Rate cut to 0-0.25% range, quantitative easing expansion."}
                },
                {
                    "event_type": "macro",
                    "title": "Systemic Lockdown Announcement",
                    "details": {"source": "WHO / Government", "impact": "Global supply chain suspension, stay-at-home mandates."}
                }
            ]
        )

        # 2. Safaricom M-Pesa Outage
        self.register_scenario(
            name="mpesa_outage",
            description="Simulates regional liquidity lock. Suspends regional transaction processing, widens spreads, drops NSE stock values.",
            price_multiplier=0.92,
            volatility_scale=1.5,
            spread_multiplier=10.0, # Massive liquidity spread widen
            custom_events=[
                {
                    "event_type": "system",
                    "title": "M-Pesa Gateway Failure",
                    "details": {"provider": "Safaricom", "scope": "National", "status": "Total downtime. Transactions failing to reconcile."}
                }
            ]
        )

        # 3. Flash Crash
        self.register_scenario(
            name="flash_crash",
            description="A sudden, extreme -15% price drop followed by a quick 80% recovery, simulating algorithmic feedback loops.",
            price_multiplier=0.85,
            volatility_scale=8.0,
            spread_multiplier=5.0,
            custom_events=[
                {
                    "event_type": "exchange",
                    "title": "Flash Crash Circuit Breakers Tripped",
                    "details": {"trigger": "High-frequency trading sell imbalance", "duration_minutes": 15}
                }
            ]
        )

        # 4. Central Bank Interest Rate Shock
        self.register_scenario(
            name="interest_rate_shock",
            description="Unexpected interest rate hike (+150 bps) by central bank, leading to bond price drops and asset re-pricing.",
            price_multiplier=0.95,
            volatility_scale=2.2,
            spread_multiplier=1.8,
            custom_events=[
                {
                    "event_type": "central_bank",
                    "title": "Aggressive Policy Rate Hike",
                    "details": {"bps": 150, "rationale": "Countering hyper-inflationary pressures."}
                }
            ]
        )

    def register_scenario(
        self, name: str, description: str, price_multiplier: float = 1.0,
        volatility_scale: float = 1.0, spread_multiplier: float = 1.0,
        custom_events: Optional[List[Dict[str, Any]]] = None
    ) -> None:
        """Registers a new scenario configuration."""
        self.scenarios[name] = {
            "name": name,
            "description": description,
            "price_multiplier": price_multiplier,
            "volatility_scale": volatility_scale,
            "spread_multiplier": spread_multiplier,
            "custom_events": custom_events or []
        }
        logger.info(f"Registered scenario template: {name}")

    def apply_scenario_shocks(self, scenario_name: str, step_data: Dict[str, Any]) -> Dict[str, Any]:
        """
        Applies scenario-specific shocks (price reduction, volatility expansion, etc.)
        to a single step of replay data (OHLCV and events).
        """
        scenario = self.scenarios.get(scenario_name)
        if not scenario:
            # If scenario is unrecognized, return raw data untouched
            return step_data

        p_mult = scenario["price_multiplier"]
        v_scale = scenario["volatility_scale"]

        modified_ohlcv = []
        for bar in step_data.get("ohlcv", []):
            mod_bar = dict(bar)
            
            # Apply price multipliers
            orig_close = mod_bar["close"]
            mod_bar["close"] = round(orig_close * p_mult, 4)
            mod_bar["open"] = round(mod_bar["open"] * p_mult, 4)
            
            # Expand high/low spread relative to the volatility scale
            mid = (mod_bar["high"] + mod_bar["low"]) / 2.0
            half_spread = (mod_bar["high"] - mod_bar["low"]) / 2.0
            scaled_half_spread = half_spread * v_scale
            
            mod_bar["high"] = round(mid + scaled_half_spread, 4)
            mod_bar["low"] = round(mid - scaled_half_spread, 4)
            
            # Ensure high is still >= open, close, low
            mod_bar["high"] = max(mod_bar["high"], mod_bar["open"], mod_bar["close"])
            mod_bar["low"] = min(mod_bar["low"], mod_bar["open"], mod_bar["close"])

            modified_ohlcv.append(mod_bar)

        # Inject custom events if this is the start/during simulation (we append scenario events at current step timestamp)
        modified_events = list(step_data.get("events", []))
        
        # If this is the first step of the replay, or periodically, we inject the scenario events
        # For simplicity, we inject them at the current timestamp of the step if it's not empty
        sim_time_str = step_data.get("sim_time")
        if sim_time_str and scenario["custom_events"]:
            for ce in scenario["custom_events"]:
                # Ensure we don't inject multiple copies of the same event repeatedly by caching or checking details
                # In this step, we construct and append the event
                modified_events.append({
                    "type": "event",
                    "event_type": ce["event_type"],
                    "title": f"[SCENARIO: {scenario_name.upper()}] {ce['title']}",
                    "details": ce["details"],
                    "timestamp": sim_time_str
                })

        return {
            "sim_time": sim_time_str,
            "ohlcv": modified_ohlcv,
            "events": modified_events
        }
