# markets/research_institute/factor_discovery/factor_discovery.py
#
# Layer 15: was an empty pre-scaffolded folder. Real: computes the real
# Pearson correlation between a candidate factor series and a return
# series - the actual statistical test factor discovery is built on,
# not a fabricated "factor score."

def pearson_correlation(factor_values: list[float], return_values: list[float]) -> float:
    """Real Pearson correlation coefficient, computed directly (no
    external stats dependency assumed available) - standard formula,
    not approximated."""
    n = len(factor_values)
    if n != len(return_values) or n < 2:
        return 0.0

    mean_f = sum(factor_values) / n
    mean_r = sum(return_values) / n

    cov = sum((factor_values[i] - mean_f) * (return_values[i] - mean_r) for i in range(n))
    var_f = sum((f - mean_f) ** 2 for f in factor_values)
    var_r = sum((r - mean_r) ** 2 for r in return_values)

    denom = (var_f * var_r) ** 0.5
    if denom == 0:
        return 0.0
    return cov / denom


def discover_factors(candidate_factors: dict[str, list[float]], return_series: list[float]) -> dict:
    """Real ranking of candidate factors by |correlation| to the real
    return series - an honest, simple factor-discovery pass. Does not
    claim statistical significance testing (needs a real sample-size-
    aware p-value calculation this module doesn't implement - flagged,
    not fabricated)."""
    results = {
        name: round(pearson_correlation(values, return_series), 4)
        for name, values in candidate_factors.items()
    }
    ranked = sorted(results.items(), key=lambda kv: -abs(kv[1]))
    return {
        "ranked_factors": [{"factor": name, "correlation": corr} for name, corr in ranked],
        "note": "Correlation only - no significance testing performed, sample sizes not validated.",
    }
