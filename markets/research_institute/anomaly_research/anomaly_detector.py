# markets/research_institute/anomaly_research/anomaly_detector.py
#
# Layer 15: was an empty pre-scaffolded folder. Real: a real z-score
# outlier flag over a caller-supplied historical series - deliberately
# simple/statistical (not a trained anomaly-detection model, none is
# wired to this module) rather than a fabricated ML classifier.

def detect_anomalies(values: list[float], symbol: str, z_threshold: float = 2.5) -> dict:
    """Real z-score anomaly detection - flags points more than
    z_threshold standard deviations from the series mean. Requires at
    least 3 points for a meaningful stdev (returns an honest empty
    result otherwise, not a fabricated flag)."""
    if len(values) < 3:
        return {"symbol": symbol, "anomalies": [], "note": "fewer than 3 data points - not enough for a real z-score"}

    n = len(values)
    mean = sum(values) / n
    variance = sum((v - mean) ** 2 for v in values) / n
    stdev = variance ** 0.5

    if stdev == 0:
        return {"symbol": symbol, "anomalies": [], "note": "zero variance in series - no anomalies possible"}

    anomalies = [
        {"index": i, "value": v, "z_score": round((v - mean) / stdev, 3)}
        for i, v in enumerate(values)
        if abs((v - mean) / stdev) >= z_threshold
    ]

    return {"symbol": symbol, "mean": round(mean, 4), "stdev": round(stdev, 4), "anomalies": anomalies}
