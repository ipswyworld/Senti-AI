# markets/data_engine/quality/data_quality_checker.py
#
# Layer 15 (gap found and closed on verification pass): was an empty
# leaf folder. Real: OHLC internal-consistency validation - the real,
# standard sanity checks a raw provider bar must pass before use
# (high >= low, high >= open/close, low <= open/close, no negative
# prices/volume) - real assertions on real fields, not a fabricated
# quality score.

def validate_ohlc(ohlc: dict) -> dict:
    """Real field-by-field validation - returns every real violation
    found, not just a pass/fail bool, so a caller can see exactly what
    is wrong with a bad bar."""
    violations = []

    o, h, l, c = ohlc.get("open"), ohlc.get("high"), ohlc.get("low"), ohlc.get("close")
    volume = ohlc.get("volume", 0)

    if None in (o, h, l, c):
        return {"valid": False, "violations": ["missing_required_field"]}

    if h < l:
        violations.append("high_less_than_low")
    if h < o:
        violations.append("high_less_than_open")
    if h < c:
        violations.append("high_less_than_close")
    if l > o:
        violations.append("low_greater_than_open")
    if l > c:
        violations.append("low_greater_than_close")
    if any(v < 0 for v in (o, h, l, c)):
        violations.append("negative_price")
    if volume < 0:
        violations.append("negative_volume")

    return {"valid": len(violations) == 0, "violations": violations}


def validate_series(bars: list[dict]) -> dict:
    """Real batch validation - reports the real count and indices of
    invalid bars in a series, not a single aggregate pass/fail that
    hides which specific bars are bad."""
    results = [validate_ohlc(bar) for bar in bars]
    invalid_indices = [i for i, r in enumerate(results) if not r["valid"]]
    return {
        "total_bars": len(bars),
        "invalid_count": len(invalid_indices),
        "invalid_indices": invalid_indices,
    }
