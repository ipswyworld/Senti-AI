# markets/fundamentals/cash_flow/cash_flow_extractor.py
#
# Cash Flow Statement Extractor - Senti Markets Fundamentals
# Extracts operational, investing, and financing cash flow lines
# and calculates corporate Free Cash Flow (FCF) metrics.

import logging
from typing import Dict, Any

logger = logging.getLogger("cash_flow_extractor")
logging.basicConfig(level=logging.INFO, format="%(asctime)s %(levelname)s %(name)s %(message)s")


class CashFlowExtractor:
    """
    Extracts and normalizes cash flow statements.
    Calculates Free Cash Flow and verifies cash changes reconcile with the balance sheet.
    """

    def __init__(self):
        # Map various provider keys to standard corporate accounting names
        self.key_mapping = {
            "operating_cf": ["Total Cash From Operating Activities", "operatingCashflow", "Operating Cash Flow", "operating_cf", "cfo"],
            "capex": ["Capital Expenditures", "capitalExpenditure", "capex", "capital_expenditures"],
            "investing_cf": ["Total Cash Flows From Investing Activities", "investingCashflow", "Investing Cash Flow", "investing_cf", "cfi"],
            "financing_cf": ["Total Cash Flows From Financing Activities", "financingCashflow", "Financing Cash Flow", "financing_cf", "cff"],
            "net_change_cash": ["Net Change In Cash", "netChangeInCash", "change_in_cash", "net_change_cash"]
        }

    def _extract_field(self, raw_data: Dict[str, Any], field_name: str) -> float:
        """Finds and extracts a field value by checking mapped synonym keys."""
        synonyms = self.key_mapping.get(field_name, [field_name])
        for key in synonyms:
            if key in raw_data and raw_data[key] is not None:
                try:
                    # In some statements CapEx is represented as a negative number; normalize it
                    val = float(raw_data[key])
                    if field_name == "capex" and val < 0:
                        val = abs(val)
                    return val
                except (ValueError, TypeError):
                    continue
        return 0.0

    def extract(self, raw_statement: Dict[str, Any]) -> Dict[str, Any]:
        """
        Parses a raw cash flow dictionary and extracts key accounting terms.
        Calculates Free Cash Flow (FCF) = Operating Cash Flow - CapEx.
        """
        operating_cf = self._extract_field(raw_statement, "operating_cf")
        capex = self._extract_field(raw_statement, "capex")
        investing_cf = self._extract_field(raw_statement, "investing_cf")
        financing_cf = self._extract_field(raw_statement, "financing_cf")
        net_change_cash = self._extract_field(raw_statement, "net_change_cash")

        # Free Cash Flow calculation (standard: CFO - CapEx)
        free_cf = operating_cf - capex

        # Cash reconciliation: Total cash flow change = CFO + CFI + CFF
        computed_change = operating_cf + investing_cf + financing_cf
        reconciliation_gap = abs(net_change_cash - computed_change)

        reconciled = True
        if net_change_cash != 0:
            # Allow minor deviation (e.g. up to 1000 currency units or exchange rate deviations)
            if reconciliation_gap > 1000.0:
                reconciled = False
                logger.warning(
                    f"Cash Flow Reconcile Gap: Reported Change ({net_change_cash}) != CFO+CFI+CFF ({computed_change}). "
                    f"Gap={reconciliation_gap}"
                )

        return {
            "operating_cash_flow": operating_cf,
            "capital_expenditures": capex,
            "investing_cash_flow": investing_cf,
            "financing_cash_flow": financing_cf,
            "free_cash_flow": free_cf,
            "net_change_in_cash": net_change_cash,
            "reconciled": reconciled,
            "reconciliation_gap": round(reconciliation_gap, 2)
        }
