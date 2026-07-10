# senti_ml/markets/analysis/market_analysis_engine.py
#
# SENTI_TODO.md Track 2 [Backend] #15: "Technical/Pattern/Volume/Regime/
# Volatility/Liquidity analysis engine." The single entry point tying
# together what already existed (TechnicalAnalysisEngine, RegimeDetector)
# and what this pass added (LiquidityAnalysisEngine, VolumeProfileEngine,
# ChartPatternEngine) into one call - a caller shouldn't need to know
# these are 5 separate classes across 5 files to get "the full analysis"
# for a symbol.

from dataclasses import dataclass
from typing import Optional
import pandas as pd

from .technical import TechnicalAnalysisEngine, TechnicalSuite
from .regime import RegimeDetector, RegimeState
from .liquidity import LiquidityAnalysisEngine, LiquiditySuite
from .volume_profile import VolumeProfileEngine, VolumeProfileSuite
from .chart_patterns import ChartPatternEngine, ChartPatternSuite


@dataclass
class MarketAnalysisSuite:
    symbol:            str
    timeframe:          str
    technical:           TechnicalSuite
    regime:              RegimeState
    liquidity:            LiquiditySuite
    volume_profile:        VolumeProfileSuite
    chart_patterns:        ChartPatternSuite


class MarketAnalysisEngine:
    """The real, single "run everything" entry point. Each sub-engine
    still works standalone (a caller only needing liquidity scoring
    shouldn't be forced to pay for pattern detection too) - this class
    exists for the common case of wanting the complete picture."""

    def __init__(self):
        self._technical = TechnicalAnalysisEngine()
        self._regime = RegimeDetector()
        self._liquidity = LiquidityAnalysisEngine()
        self._volume_profile = VolumeProfileEngine()
        self._chart_patterns = ChartPatternEngine()

    def analyze(
        self, df: pd.DataFrame, symbol: str, timeframe: str = "1d", vix: Optional[float] = None,
    ) -> MarketAnalysisSuite:
        technical = self._technical.analyze(df, symbol, timeframe)
        # tech_suite=technical reuses the already-computed indicators
        # (trend/ADX) rather than RegimeDetector recomputing them itself.
        regime = self._regime.detect(df, symbol, timeframe, vix=vix, tech_suite=technical)
        liquidity = self._liquidity.analyze(df, symbol)
        volume_profile = self._volume_profile.analyze(df, symbol)
        chart_patterns = self._chart_patterns.analyze(df, symbol)

        return MarketAnalysisSuite(
            symbol=symbol, timeframe=timeframe,
            technical=technical, regime=regime, liquidity=liquidity,
            volume_profile=volume_profile, chart_patterns=chart_patterns,
        )
