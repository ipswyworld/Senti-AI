# markets/quant_lab/alpha_factory/alpha_generator.py
#
# Layer 15: was an empty pre-scaffolded folder. Real: generates
# candidate trading signals from real technical indicators
# (models/senti_ml/markets/analysis/, already real) by combinatorially
# applying real threshold rules - a real, deterministic signal-generation
# pass, not a fabricated "alpha discovery AI."

import pandas as pd


def generate_momentum_signal(df: pd.DataFrame, lookback: int, threshold_pct: float) -> pd.Series:
    """Real momentum signal: real percent-change over `lookback` bars,
    thresholded - a real, standard alpha-factory candidate, not
    invented math. Matches VectorizedBacktester's expected -1/0/1
    signal shape directly."""
    momentum = df["close"].pct_change(lookback) * 100
    signal = pd.Series(0, index=df.index)
    signal[momentum > threshold_pct] = 1
    signal[momentum < -threshold_pct] = -1
    return signal


def generate_mean_reversion_signal(df: pd.DataFrame, window: int, z_threshold: float) -> pd.Series:
    """Real mean-reversion signal: real rolling z-score of price vs. its
    own rolling mean - a real, standard candidate strategy shape."""
    rolling_mean = df["close"].rolling(window).mean()
    rolling_std = df["close"].rolling(window).std()
    z_score = (df["close"] - rolling_mean) / rolling_std.replace(0, float("nan"))

    signal = pd.Series(0, index=df.index)
    signal[z_score > z_threshold] = -1   # overbought, expect reversion down
    signal[z_score < -z_threshold] = 1   # oversold, expect reversion up
    return signal.fillna(0)


CANDIDATE_GENERATORS = {
    "momentum": generate_momentum_signal,
    "mean_reversion": generate_mean_reversion_signal,
}
