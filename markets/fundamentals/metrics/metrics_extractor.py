# markets/fundamentals/metrics/metrics_extractor.py
#
# Financial Metrics Extractor - Senti Markets Fundamentals
# Computes core profitability, liquidity, efficiency, and leverage ratios
# from standardized balance sheets and income statements.

import logging
from typing import Dict, Any

logger = logging.getLogger("metrics_extractor")
logging.basicConfig(level=logging.INFO, format="%(asctime)s %(levelname)s %(name)s %(message)s")


class FinancialMetricsExtractor:
    """
    Computes key performance indicators (KPIs) and risk metrics
    derived from financial statement records.
    """

    def compute_ratios(self, income_data: Dict[str, Any], balance_data: Dict[str, Any], cash_flow_data: Dict[str, Any]) -> Dict[str, Any]:
        """
        Calculates efficiency, liquidity, leverage, and margin ratios.
        Handles zero-division errors gracefully.
        """
        # Income inputs
        revenue = income_data.get("revenue", 0.0)
        gross_profit = income_data.get("gross_profit", 0.0)
        operating_income = income_data.get("operating_income", 0.0)
        net_income = income_data.get("net_income", 0.0)

        # Balance sheet inputs
        total_assets = balance_data.get("total_assets", 0.0)
        current_assets = balance_data.get("current_assets", 0.0)
        current_liabilities = balance_data.get("current_liabilities", 0.0)
        cash_and_equiv = balance_data.get("cash_and_cash_equivalents", 0.0)
        total_debt = balance_data.get("total_debt", 0.0)
        equity = balance_data.get("shareholder_equity", 0.0)

        # Cash Flow inputs
        operating_cf = cash_flow_data.get("operating_cash_flow", 0.0)
        free_cf = cash_flow_data.get("free_cash_flow", 0.0)

        # ── Margins
        gross_margin = (gross_profit / revenue) if revenue else 0.0
        operating_margin = (operating_income / revenue) if revenue else 0.0
        net_margin = (net_income / revenue) if revenue else 0.0

        # ── Return Metrics
        roe = (net_income / equity) if equity else 0.0
        roa = (net_income / total_assets) if total_assets else 0.0

        # ── Liquidity
        current_ratio = (current_assets / current_liabilities) if current_liabilities else 0.0
        quick_ratio = (cash_and_equiv / current_liabilities) if current_liabilities else 0.0 # strict cash-based fallback

        # ── Leverage
        debt_to_equity = (total_debt / equity) if equity else 0.0
        debt_to_assets = (total_debt / total_assets) if total_assets else 0.0

        # ── Cash Flow Quality
        fcf_conversion = (free_cf / net_income) if net_income else 0.0
        operating_cf_ratio = (operating_cf / current_liabilities) if current_liabilities else 0.0

        return {
            "gross_margin": round(gross_margin, 4),
            "operating_margin": round(operating_margin, 4),
            "net_margin": round(net_margin, 4),
            "roe": round(roe, 4),
            "roa": round(roa, 4),
            "current_ratio": round(current_ratio, 3),
            "quick_ratio": round(quick_ratio, 3),
            "debt_equity": round(debt_to_equity, 4),
            "debt_assets": round(debt_to_assets, 4),
            "fcf_conversion": round(fcf_conversion, 4),
            "operating_cf_ratio": round(operating_cf_ratio, 4)
        }
