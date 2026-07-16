# markets/fundamentals/income_statement/income_statement_extractor.py
#
# Income Statement Extractor - Senti Markets Fundamentals
# Extracts revenue, profit, margins, and earnings line-items from raw financials
# and performs standard double-check calculations (margins, operating profit).

import logging
from typing import Dict, Any

logger = logging.getLogger("income_statement_extractor")
logging.basicConfig(level=logging.INFO, format="%(asctime)s %(levelname)s %(name)s %(message)s")


class IncomeStatementExtractor:
    """
    Extracts and normalizes corporate income statements.
    Performs standard sanity checks on profit metrics.
    """

    def __init__(self):
        # Map various provider keys to standard corporate accounting names
        self.key_mapping = {
            "revenue": ["Total Revenue", "totalRevenue", "revenue", "sales", "total_sales"],
            "cost_of_revenue": ["Cost Of Revenue", "costOfRevenue", "cost_of_goods_sold", "cogs"],
            "gross_profit": ["Gross Profit", "grossProfit", "gross_profit"],
            "operating_expenses": ["Total Operating Expenses", "totalOperatingExpenses", "operating_expenses", "opex"],
            "operating_income": ["Operating Income", "operatingIncome", "operating_income", "ebit"],
            "net_income": ["Net Income", "netIncome", "net_income", "earnings"],
            "eps": ["Basic EPS", "basicEps", "eps", "eps_basic"],
            "eps_diluted": ["Diluted EPS", "dilutedEps", "eps_diluted"]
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
        Parses a raw income statement dictionary and extracts key accounting terms.
        Verifies alignment with the core income identity: Gross Profit = Revenue - Cost of Revenue.
        """
        revenue = self._extract_field(raw_statement, "revenue")
        cost_of_revenue = self._extract_field(raw_statement, "cost_of_revenue")
        gross_profit = self._extract_field(raw_statement, "gross_profit")
        operating_expenses = self._extract_field(raw_statement, "operating_expenses")
        operating_income = self._extract_field(raw_statement, "operating_income")
        net_income = self._extract_field(raw_statement, "net_income")
        eps = self._extract_field(raw_statement, "eps")
        eps_diluted = self._extract_field(raw_statement, "eps_diluted")

        # Sanity calculations
        calculated_gross_profit = revenue - cost_of_revenue
        gross_reconciled = True
        if gross_profit > 0 and abs(gross_profit - calculated_gross_profit) > 10.0:
            gross_reconciled = False
            logger.warning(
                f"Gross Profit Discrepancy: Mapped ({gross_profit}) != Calculated ({calculated_gross_profit})"
            )

        # If gross profit was not provided, fallback to calculated
        if gross_profit == 0.0:
            gross_profit = calculated_gross_profit

        # If operating income was not provided, fallback to standard operating margin calculation
        if operating_income == 0.0 and gross_profit > 0:
            operating_income = gross_profit - operating_expenses

        return {
            "revenue": revenue,
            "cost_of_revenue": cost_of_revenue,
            "gross_profit": gross_profit,
            "operating_expenses": operating_expenses,
            "operating_income": operating_income,
            "net_income": net_income,
            "eps": eps,
            "eps_diluted": eps_diluted,
            "gross_profit_reconciled": gross_reconciled
        }
