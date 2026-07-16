# markets/replay/engine/replay_engine.py
#
# Replay Engine - Senti Markets
# Coordinates recording, playback, and scenarios, exposing a step-based
# simulation execution interface for the backtest and strategy suites.

import logging
from typing import Dict, Any, Optional, List, Callable
from playback.playback_manager import PlaybackManager
from scenarios.scenario_manager import ReplayScenarioManager

logger = logging.getLogger("replay_engine")
logging.basicConfig(level=logging.INFO, format="%(asctime)s %(levelname)s %(name)s %(message)s")


class ReplayEngine:
    """
    Main orchestrator for Senti Markets Scenario Replay.
    Binds the playback manager and the scenario shock manager together, allowing
    consumers to execute historical simulations with optional stress-testing modifiers.
    """

    def __init__(self):
        self.playback_manager: Optional[PlaybackManager] = None
        self.scenario_manager = ReplayScenarioManager()
        self.active_scenario: Optional[str] = None
        self.status = "idle" # idle | playing | paused | finished
        self.step_listeners: List[Callable[[Dict[str, Any]], None]] = []

    def start_replay(self, session_file_path: str, scenario_name: Optional[str] = None) -> None:
        """
        Initializes a playback stream from a recorded session file.
        Optionally overlays a specific stress-testing scenario.
        """
        try:
            self.playback_manager = PlaybackManager(session_file_path)
            self.active_scenario = scenario_name
            self.status = "playing"
            logger.info(f"Replay started: file='{session_file_path}', scenario='{scenario_name}'")
        except Exception as e:
            self.status = "idle"
            logger.error(f"Failed to start replay: {e}")
            raise

    def add_step_listener(self, listener: Callable[[Dict[str, Any]], None]) -> None:
        """Registers listener callbacks to receive step event payloads."""
        self.step_listeners.append(listener)

    def pause(self) -> None:
        """Pauses the replay simulation."""
        if self.status == "playing":
            self.status = "paused"
            logger.info("Replay simulation paused.")

    def resume(self) -> None:
        """Resumes the replay simulation."""
        if self.status == "paused":
            self.status = "playing"
            logger.info("Replay simulation resumed.")

    def stop(self) -> None:
        """Stops the replay simulation, clearing playback state."""
        self.status = "idle"
        self.playback_manager = None
        self.active_scenario = None
        logger.info("Replay simulation stopped.")

    def next_step(self) -> Dict[str, Any]:
        """
        Executes one step in the replay simulation.
        Retrieves the raw step data, applies scenario shocks if configured,
        updates internal status if finished, and broadcasts to listeners.
        """
        if not self.playback_manager:
            return {"status": "error", "message": "No active replay session loaded."}

        if self.status != "playing":
            return {"status": "paused_or_idle", "message": f"Simulation is currently: {self.status}"}

        if not self.playback_manager.has_more():
            self.status = "finished"
            logger.info("Replay simulation completed successfully.")
            return {"status": "finished", "message": "Replay finished. No more data."}

        # Step raw data
        raw_step = self.playback_manager.step()

        # Apply scenario shocks
        if self.active_scenario:
            final_step = self.scenario_manager.apply_scenario_shocks(self.active_scenario, raw_step)
        else:
            final_step = raw_step

        # Notify all step listeners (e.g. backtesting engines, brokers, charts)
        for listener in self.step_listeners:
            try:
                listener(final_step)
            except Exception as e:
                logger.error(f"Error executing step listener callback: {e}")

        return {
            "status": "ok",
            "sim_time": final_step.get("sim_time"),
            "ohlcv": final_step.get("ohlcv", []),
            "events": final_step.get("events", [])
        }

    def get_sim_time(self) -> Optional[str]:
        """Returns the current simulated clock time in ISO format."""
        if self.playback_manager and self.playback_manager.sim_time:
            return self.playback_manager.sim_time.isoformat()
        return None

    def get_historical_bars(self, symbol: str) -> List[Dict[str, Any]]:
        """
        Retrieves historical bars for a symbol up to the current sim_time.
        Avoids exposing future data points to the caller.
        """
        if self.playback_manager:
            return self.playback_manager.get_bars_up_to_current(symbol)
        return []
