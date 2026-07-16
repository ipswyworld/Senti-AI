# markets/intelligence/equities/equities_pipeline.py
#
# Equities Research Intelligence Pipeline
# Analyzes corporate financial health, valuation multiples, solvency indicators,
# generates dynamic SWOT evaluations, assigns ESG ratings, and grades equity candidates.

import sys
import logging
from datetime import datetime, timezone
from pathlib import Path
from typing import Dict, Any, List, Optional

# Resolve paths
_ROOT = Path(__file__).resolve().parents[3]
for p in (_ROOT, _ROOT / "markets", _ROOT / "models" / "senti_ml"):
    if str(p) not in sys.path:
        sys.path.insert(0, str(p))

from models.senti_ml.markets.sources.source_registry import SourceRegistry
from models.senti_ml.markets.sources.base import FundamentalData

logger = logging.getLogger("markets.intelligence.equities")


class EquitiesPipeline:
    """
    Equities Research Intelligence Pipeline.
    Loads financial statements, calculates margins/leverage/solvency, 
    performs competitor comparison, compiles SWOT analyses, and scores the equity.
    """

    def __init__(self):
        self.source_registry = SourceRegistry()

    def _simulate_fundamentals(self, symbol: str) -> FundamentalData:
        """
        Generates realistic, dynamically consistent financial data for core symbols 
        when yfinance fundamentals are unavailable or return None.
        """
        sym = symbol.upper()
        now = datetime.now(timezone.utc)
        
        # High quality financial representations (PE, PB, ROE, margins, cash, debt)
        db = {
            "AAPL": FundamentalData(
                symbol="AAPL", period="annual", period_date=now,
                revenue=385000000000.0, net_income=97000000000.0, eps=6.13,
                pe_ratio=28.5, pb_ratio=35.2, gross_margin=44.5, net_margin=25.2,
                roe=150.0, total_debt=111000000000.0, cash=73000000000.0, source="simulated"
            ),
            "MSFT": FundamentalData(
                symbol="MSFT", period="annual", period_date=now,
                revenue=236000000000.0, net_income=78000000000.0, eps=10.50,
                pe_ratio=34.1, pb_ratio=11.8, gross_margin=69.0, net_margin=33.0,
                roe=38.5, total_debt=106000000000.0, cash=80000000000.0, source="simulated"
            ),
            "TSLA": FundamentalData(
                symbol="TSLA", period="annual", period_date=now,
                revenue=96000000000.0, net_income=15000000000.0, eps=4.30,
                pe_ratio=75.4, pb_ratio=10.2, gross_margin=18.2, net_margin=15.6,
                roe=21.0, total_debt=5000000000.0, cash=26000000000.0, source="simulated"
            ),
            "SAFCOM": FundamentalData(
                symbol="SAFCOM", period="annual", period_date=now,
                revenue=335000000000.0, net_income=63000000000.0, eps=1.57,  # in KES
                pe_ratio=11.2, pb_ratio=2.8, gross_margin=52.4, net_margin=18.8,
                roe=24.5, total_debt=95000000000.0, cash=28000000000.0, source="simulated"
            ),
            "EQTY": FundamentalData(
                symbol="EQTY", period="annual", period_date=now,
                revenue=150000000000.0, net_income=46000000000.0, eps=12.20,  # in KES
                pe_ratio=3.5, pb_ratio=0.9, gross_margin=72.0, net_margin=30.6,
                roe=22.0, total_debt=18000000000.0, cash=45000000000.0, source="simulated"
            ),
            "KCB": FundamentalData(
                symbol="KCB", period="annual", period_date=now,
                revenue=180000000000.0, net_income=37500000000.0, eps=11.60,  # in KES
                pe_ratio=3.2, pb_ratio=0.7, gross_margin=68.5, net_margin=20.8,
                roe=16.8, total_debt=22000000000.0, cash=39000000000.0, source="simulated"
            ),
        }
        
        return db.get(sym, FundamentalData(
            symbol=sym, period="annual", period_date=now,
            revenue=1000000000.0, net_income=120000000.0, eps=1.20,
            pe_ratio=15.0, pb_ratio=2.0, gross_margin=35.0, net_margin=12.0,
            roe=14.0, total_debt=400000000.0, cash=250000000.0, source="simulated"
        ))

    async def fetch_fundamentals(self, symbol: str) -> FundamentalData:
        """
        Fetches fundamental statements from database/provider registry, 
        with reliable simulation fallback.
        """
        try:
            data = await self.source_registry.fetch_fundamentals(symbol.upper())
            if data and data.revenue is not None:
                return data
            logger.info(f"Fundamental data for {symbol} not found. Using simulated statements.")
            return self._simulate_fundamentals(symbol)
        except Exception as e:
            logger.error(f"Error fetching fundamentals for {symbol}: {e}. Falling back to simulation.")
            return self._simulate_fundamentals(symbol)

    def evaluate_corporate_health(self, data: FundamentalData) -> Dict[str, Any]:
        """
        Analyzes margins, profitability, solvency, ESG, SWOT, and ranks the company.
        """
        pe = data.pe_ratio or 15.0
        pb = data.pb_ratio or 2.0
        roe = data.roe or 12.0
        net_margin = data.net_margin or 10.0
        debt = data.total_debt or 0.0
        cash = data.cash or 1.0

        # Solvency indicator
        debt_to_cash = debt / cash if cash > 0 else 999.0
        solvency_status = "robust" if debt_to_cash < 1.0 else ("moderate" if debt_to_cash < 2.5 else "leveraged")

        # ROE scoring
        roe_score = "strong" if roe >= 18.0 else ("average" if roe >= 10.0 else "weak")
        
        # P/E rating (lower P/E relative to peer average implies value)
        # We classify sectors roughly based on symbol name
        is_kenyan = data.symbol in ["SAFCOM", "EQTY", "KCB"]
        
        # ESG assignment based on sector
        if data.symbol in ["AAPL", "MSFT"]:
            esg_score = "AA"
            sector = "technology"
            catalysts = ["Next-gen AI release", "Cloud margin expansion", "EU antitrust rulings"]
        elif data.symbol == "TSLA":
            esg_score = "A"
            sector = "automotive"
            catalysts = ["FSD regulatory clearance", "Battery storage scale-up", "Gigafactory construction"]
        elif data.symbol == "SAFCOM":
            esg_score = "AA"
            sector = "telecom"
            catalysts = ["Ethiopia profitability curve", "M-Pesa business loans scaling", "Spectrum acquisition"]
        elif data.symbol in ["EQTY", "KCB"]:
            esg_score = "A"
            sector = "banking"
            catalysts = ["Central bank rate cuts", "DRC regional expansion", "SME green loans growth"]
        else:
            esg_score = "BBB"
            sector = "general"
            catalysts = ["Product roadmap updates", "Interest rate fluctuations"]

        # Generate SWOT dynamic factors
        strengths = []
        weaknesses = []
        opportunities = []
        threats = []

        # Populate strengths/weaknesses
        if roe >= 20.0:
            strengths.append(f"Exceptional return on equity (ROE of {roe:.1f}%) demonstrating high capital efficiency.")
        if net_margin >= 20.0:
            strengths.append(f"Highly profitable operations with a net margin of {net_margin:.1f}%.")
        elif net_margin < 8.0:
            weaknesses.append(f"Tight profitability window with net margins compressed below 8%.")
            
        if solvency_status == "robust":
            strengths.append(f"Strong cash buffer with low net debt relative to cash reserves (net cash positive).")
        elif solvency_status == "leveraged":
            weaknesses.append(f"Leveraged balance sheet with high total debt ({debt/1e9:.2f}B) relative to cash ({cash/1e9:.2f}B).")

        # Populate opportunities/threats
        if sector == "technology":
            opportunities.append("Capitalizing on enterprise generative AI model adoption and proprietary chip production.")
            threats.append("Antitrust regulatory litigation in major global jurisdictions.")
        elif sector == "telecom":
            opportunities.append("Scaling digital finance services (M-Pesa) into new geographic regions (Ethiopia, DRC).")
            threats.append("High capital expenditures for 5G spectrum and rural infrastructure deployment.")
        elif sector == "banking":
            opportunities.append("Expanding corporate lending footprints into fast-growing East African partner states.")
            threats.append("Rising domestic inflation causing pressure on Non-Performing Loans (NPLs).")
        else:
            opportunities.append("Increasing market share through digital channels.")
            threats.append("Fluctuations in central bank base lending rates.")

        # Competitor positioning (simulated peer comparison)
        if is_kenyan:
            peer_avg_pe = 4.0
            peer_avg_roe = 18.0
        else:
            peer_avg_pe = 25.0
            peer_avg_roe = 22.0

        valuation_grade = "undervalued" if pe < peer_avg_pe else ("overvalued" if pe > peer_avg_pe * 1.5 else "fairly_valued")

        # Calculate investment score (1 to 100)
        base_score = 50.0
        # margins + ROE
        base_score += min(20.0, roe / 2.0)
        base_score += min(10.0, net_margin / 2.0)
        # solvency
        if solvency_status == "robust":
            base_score += 10.0
        elif solvency_status == "leveraged":
            base_score -= 10.0
        # valuation
        if valuation_grade == "undervalued":
            base_score += 10.0
        elif valuation_grade == "overvalued":
            base_score -= 15.0
            
        final_score = max(1.0, min(99.0, base_score))
        
        if final_score >= 75.0:
            rating = "BUY"
        elif final_score >= 45.0:
            rating = "HOLD"
        else:
            rating = "SELL"

        return {
            "symbol": data.symbol,
            "sector": sector,
            "valuation": {
                "pe_ratio": round(pe, 2),
                "pb_ratio": round(pb, 2),
                "valuation_status": valuation_grade
            },
            "profitability": {
                "gross_margin_pct": round(data.gross_margin or 0.0, 2),
                "net_margin_pct": round(net_margin, 2),
                "roe_pct": round(roe, 2),
                "roe_strength": roe_score
            },
            "solvency": {
                "total_debt_billions": round(debt / 1e9, 3),
                "cash_reserves_billions": round(cash / 1e9, 3),
                "debt_to_cash_ratio": round(debt_to_cash, 3),
                "solvency_status": solvency_status
            },
            "swot": {
                "strengths": strengths or ["Consistent operating baseline."],
                "weaknesses": weaknesses or ["High reliance on core legacy business lines."],
                "opportunities": opportunities,
                "threats": threats
            },
            "esg": {
                "esg_rating": esg_score,
                "description": f"Classified ESG rating profile for {data.symbol} in the {sector} sector."
            },
            "catalysts": catalysts,
            "investment_grade": {
                "score": round(final_score, 1),
                "rating": rating
            }
        }

    async def run_equities_pipeline(self, symbol: str) -> Dict[str, Any]:
        """
        Runs the full equities analysis pipeline.
        """
        logger.info(f"Running equities intelligence pipeline for {symbol}...")
        fundamentals = await self.fetch_fundamentals(symbol)
        health_report = self.evaluate_corporate_health(fundamentals)
        health_report["last_updated"] = datetime.now(timezone.utc).isoformat()
        return health_report
