# markets/fundamentals/valuation/valuation_extractor.py
#
# Corporate Valuation Extractor - Senti Markets Fundamentals
# Implements market multiples (P/E, P/B, P/S, EV/EBITDA) and intrinsic value models
# including Discounted Cash Flow (DCF) and the Graham Number.

import math
import logging
from typing import Dict, Any

logger = logging.getLogger("valuation_extractor")
logging.basicConfig(level=logging.INFO, format="%(asctime)s %(levelname)s %(name)s %(message)s")


class ValuationExtractor:
    """
    Computes market multiple metrics and intrinsic value models (DCF, Graham Number).
    """

    def compute_multiples(self, current_price: float, shares_outstanding: float, income_data: Dict[str, Any], balance_data: Dict[str, Any]) -> Dict[str, Any]:
        """Calculates standard trailing multiples (P/E, P/B, P/S, EV/EBITDA)."""
        market_cap = current_price * shares_outstanding
        eps = income_data.get("eps", 0.0)
        revenue = income_data.get("revenue", 0.0)
        equity = balance_data.get("shareholder_equity", 0.0)
        total_debt = balance_data.get("total_debt", 0.0)
        cash = balance_data.get("cash_and_cash_equivalents", 0.0)

        # EBITDA proxy (Operating Income + Depreciation & Amortization - default to operating income if D&A missing)
        operating_income = income_data.get("operating_income", 0.0)
        ebitda = operating_income # Simple proxy

        # Enterprise Value (EV)
        enterprise_value = market_cap + total_debt - cash

        # Multiples calculations
        pe_ratio = (current_price / eps) if eps > 0.0 else 0.0
        pb_ratio = (market_cap / equity) if equity > 0.0 else 0.0
        ps_ratio = (market_cap / revenue) if revenue > 0.0 else 0.0
        ev_ebitda = (enterprise_value / ebitda) if ebitda > 0.0 else 0.0

        # Book Value per Share
        bvps = (equity / shares_outstanding) if shares_outstanding > 0.0 else 0.0

        return {
            "market_capitalization": market_cap,
            "enterprise_value": enterprise_value,
            "pe_ratio": round(pe_ratio, 3),
            "pb_ratio": round(pb_ratio, 3),
            "ps_ratio": round(ps_ratio, 3),
            "ev_ebitda": round(ev_ebitda, 3),
            "book_value_per_share": round(bvps, 3)
        }

    def compute_dcf_intrinsic_value(
        self, free_cf: float, shares_outstanding: float, total_debt: float, cash: float,
        growth_rate: float = 0.05, discount_rate: float = 0.09, terminal_growth_rate: float = 0.02,
        projection_years: int = 5
    ) -> float:
        """
        Calculates intrinsic equity value per share using a multi-stage Discounted Cash Flow (DCF) model.
        """
        if free_cf <= 0.0 or shares_outstanding <= 0.0:
            return 0.0

        # 1. Project FCF
        projected_fcfs = []
        current_fcf = free_cf
        for _ in range(projection_years):
            current_fcf *= (1.0 + growth_rate)
            projected_fcfs.append(current_fcf)

        # 2. Discount projected FCFs
        pv_fcfs = 0.0
        for year, fcf in enumerate(projected_fcfs, start=1):
            pv_fcfs += fcf / ((1.0 + discount_rate) ** year)

        # 3. Calculate Terminal Value (using Gordon Growth Model)
        # Check discount_rate > terminal_growth_rate to avoid division by zero or negative values
        if discount_rate <= terminal_growth_rate:
            discount_rate = terminal_growth_rate + 0.02

        terminal_fcf = projected_fcfs[-1] * (1.0 + terminal_growth_rate)
        terminal_value = terminal_fcf / (discount_rate - terminal_growth_rate)
        pv_terminal_value = terminal_value / ((1.0 + discount_rate) ** projection_years)

        # 4. Calculate Enterprise Value
        enterprise_value = pv_fcfs + pv_terminal_value

        # 5. Equity Value = EV + Cash - Debt
        equity_value = enterprise_value + cash - total_debt

        # 6. Value per Share
        value_per_share = equity_value / shares_outstanding
        return round(max(value_per_share, 0.0), 2)

    def compute_graham_number(self, eps: float, bvps: float) -> float:
        """
        Calculates the Graham Number: sqrt(22.5 * EPS * BVPS).
        Represents the maximum value a defensive investor should pay for the stock.
        """
        if eps <= 0.0 or bvps <= 0.0:
            return 0.0
        try:
            return round(math.sqrt(22.5 * eps * bvps), 2)
        except Exception:
            return 0.0
