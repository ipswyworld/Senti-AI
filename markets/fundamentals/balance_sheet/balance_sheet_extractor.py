# markets/fundamentals/balance_sheet/balance_sheet_extractor.py
#
# Balance Sheet Extractor - Senti Markets Fundamentals
# Extracts asset, liability, and equity line-items from raw financial statements
# and performs standard balance sheet reconciliation checks.

import logging
from typing import Dict, Any, Optional

logger = logging.getLogger("balance_sheet_extractor")
logging.basicConfig(level=logging.INFO, format="%(asctime)s %(levelname)s %(name)s %(message)s")


class BalanceSheetExtractor:
    """
    Extracts, normalizes, and reconciles balance sheet statements.
    Ensures the fundamental accounting equation Assets = Liabilities + Equity holds true.
    """

    def __init__(self):
        # Map various data provider keys to standard corporate accounting names
        self.key_mapping = {
            "total_assets": ["Total Assets", "totalAssets", "TotalAssets", "assets", "total_assets"],
            "current_assets": ["Total Current Assets", "totalCurrentAssets", "currentAssets", "current_assets"],
            "cash_and_equiv": ["Cash And Cash Equivalents", "cashAndCashEquivalents", "cash", "cash_equivalents", "cash_and_equiv"],
            "total_liabilities": ["Total Liabilities", "totalLiabilities", "liabilities", "total_liabilities"],
            "current_liabilities": ["Total Current Liabilities", "totalCurrentLiabilities", "currentLiabilities", "current_liabilities"],
            "total_debt": ["Total Debt", "totalDebt", "debt", "total_debt", "long_term_debt"],
            "shareholder_equity": ["Total Stockholder Equity", "totalStockholdersEquity", "stockholdersEquity", "equity", "shareholder_equity"]
        }

    def _extract_field(self, raw_data: Dict[str, Any], field_name: str) -> float:
        """Finds and extracts a field value by checking mapped synonym keys."""
        synonyms = self.key_mapping.get(field_name, [field_name])
        for key in synonyms:
            if key in raw_data and raw_data[key] is not None:
                try:
                    return float(raw_data[key])
                except (ValueError, TypeError):
                    continue
        return 0.0

    def extract(self, raw_statement: Dict[str, Any]) -> Dict[str, Any]:
        """
        Parses a raw balance sheet dictionary and extracts key accounting terms.
        Verifies alignment with the core balance sheet identity: Assets = Liabilities + Equity.
        """
        total_assets = self._extract_field(raw_statement, "total_assets")
        current_assets = self._extract_field(raw_statement, "current_assets")
        cash_and_equiv = self._extract_field(raw_statement, "cash_and_equiv")
        total_liabilities = self._extract_field(raw_statement, "total_liabilities")
        current_liabilities = self._extract_field(raw_statement, "current_liabilities")
        total_debt = self._extract_field(raw_statement, "total_debt")
        shareholder_equity = self._extract_field(raw_statement, "shareholder_equity")

        # Working Capital calculation
        working_capital = current_assets - current_liabilities

        # Accounting identity verification
        liabilities_and_equity = total_liabilities + shareholder_equity
        imbalance = abs(total_assets - liabilities_and_equity)
        
        # Determine check status
        reconciled = True
        if total_assets > 0:
            pct_error = (imbalance / total_assets) * 100.0
            if pct_error > 0.5: # Allow small rounding errors up to 0.5%
                reconciled = False
                logger.warning(
                    f"Balance Sheet Imbalance: Assets ({total_assets}) != Liabilities + Equity ({liabilities_and_equity}). "
                    f"Diff={imbalance} ({pct_error:.2f}%)"
                )

        return {
            "total_assets": total_assets,
            "current_assets": current_assets,
            "cash_and_cash_equivalents": cash_and_equiv,
            "total_liabilities": total_liabilities,
            "current_liabilities": current_liabilities,
            "total_debt": total_debt,
            "shareholder_equity": shareholder_equity,
            "working_capital": working_capital,
            "reconciled": reconciled,
            "imbalance_amount": round(imbalance, 2)
        }
