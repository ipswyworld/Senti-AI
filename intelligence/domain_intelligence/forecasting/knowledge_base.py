# intelligence/domain_intelligence/forecasting/knowledge_base.py
# Superpacks — forecasting domain, backing analytics.cashflow_forecast and
# the Decision Engine's forward-looking use cases.

KNOWLEDGE_BASE = {
    "forecast_method_selection": {
        "name": "Forecasting Method Selection",
        "regulatory_basis": "General forecasting/statistics practice",
        "authority": "General practice",
        "description": (
            "Simple trend extrapolation works for stable, low-volatility series; time-series "
            "methods with seasonal decomposition are needed for seasonal businesses; "
            "driver-based forecasting (building up from unit economics rather than "
            "extrapolating a top-line trend) is generally more reliable for a business "
            "undergoing structural change (new product lines, market entry) where history "
            "alone is a poor guide."
        ),
        "common_edge_cases": [
            "Applying simple trend extrapolation to a business currently undergoing a structural shift (e.g. right after a major market entry) will systematically miss the shift — the historical trend simply isn't representative of the new dynamic.",
        ],
    },
    "forecast_uncertainty_communication": {
        "name": "Communicating Forecast Uncertainty",
        "regulatory_basis": "General forecasting practice",
        "authority": "General practice",
        "description": (
            "A forecast presented as a single point estimate understates genuine uncertainty "
            "— presenting a range (or explicit best/base/worst-case scenarios) communicates "
            "the real confidence level far better, echoing the Decision Engine/Trust & "
            "Explainability Layer's broader principle of surfacing confidence rather than "
            "false precision."
        ),
        "common_edge_cases": [
            "A range presented without any indication of HOW likely each end is (e.g. a symmetric-looking range around a base case that's actually far more likely to undershoot than overshoot) can still mislead even when a range is shown at all.",
        ],
    },
    "rolling_forecast_practice": {
        "name": "Rolling Forecast Practice",
        "regulatory_basis": "General FP&A practice",
        "authority": "General practice",
        "description": (
            "A rolling forecast (continuously updated, always covering a fixed forward window "
            "e.g. next 12 months) stays relevant as conditions change, unlike a static annual "
            "budget that becomes progressively less useful as the year progresses and actual "
            "conditions diverge from the original assumptions."
        ),
        "common_edge_cases": [
            "A rolling forecast updated too infrequently loses its main advantage over a static budget — the discipline of the regular update cadence is what makes it valuable, not the rolling-window concept alone.",
        ],
    },
}


def list_topics() -> list[str]:
    return list(KNOWLEDGE_BASE.keys())
