# scratch/verify_intelligence_pipelines.py
#
# Verification script for the Senti Markets Intelligence Pipelines.
# This runs each pipeline module to verify correct execution and imports.

import sys
import asyncio
from pathlib import Path

# Setup paths
_ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(_ROOT))
sys.path.insert(0, str(_ROOT / "markets"))

from markets.intelligence.macro import MacroPipeline
from markets.intelligence.news import NewsPipeline
from markets.intelligence.events import EventsPipeline
from markets.intelligence.equities import EquitiesPipeline
from markets.intelligence.portfolio_builder import PortfolioPipeline
from markets.intelligence.conversational_research import ConversationalResearchPipeline
from markets.intelligence.cross_asset import CrossAssetPipeline


async def main():
    print("=========================================")
    print("STARTING SENTI MARKETS INTELLIGENCE TESTS")
    print("=========================================")

    # 1. Macro Pipeline
    print("\n--- Testing Macro Pipeline ---")
    macro_pipe = MacroPipeline()
    macro_us = await macro_pipe.run_macro_pipeline("US")
    print(f"US Macro Regime: {macro_us.get('cycle_regime')}")
    print(f"US Inflation: {macro_us.get('indicators', {}).get('cpi_yoy')}%")
    print(f"US Rate: {macro_us.get('indicators', {}).get('fed_funds_rate')}%")

    macro_ke = await macro_pipe.run_macro_pipeline("KE")
    print(f"KE Macro Regime: {macro_ke.get('cycle_regime')}")
    print(f"KE Inflation: {macro_ke.get('indicators', {}).get('cpi_yoy')}%")
    print(f"KE Lending Rate: {macro_ke.get('indicators', {}).get('central_bank_rate')}%")

    # 2. News Pipeline
    print("\n--- Testing News Pipeline ---")
    news_pipe = NewsPipeline()
    news_results = await news_pipe.run_news_pipeline(symbols=["AAPL", "SAFCOM"])
    print(f"Market Sentiment Index Score: {news_results.get('market_sentiment_score')}")
    print(f"Market Sentiment Label: {news_results.get('market_sentiment_label')}")
    print(f"Analyzed Article Count: {news_results.get('article_count')}")
    for sym, details in news_results.get("symbol_sentiment", {}).items():
        print(f"  Asset {sym}: Sentiment={details['sentiment_score']} ({details['sentiment_label']}), Mentions={details['mentions']}")

    # 3. Events Pipeline
    print("\n--- Testing Events Pipeline ---")
    events_pipe = EventsPipeline()
    events_results = await events_pipe.run_events_pipeline(symbols=["AAPL", "KCB"])
    print(f"Total Scheduled Events: {events_results.get('scheduled_event_count')}")
    print(f"Calendar Day Volatility Score: {events_results.get('economic_calendar_volatility_score')}")
    print(f"Generated Asset Shock Coefficients:")
    for sym, shock in events_results.get("generated_asset_shocks", {}).items():
        print(f"  {sym}: {shock}")

    # 4. Equities Pipeline
    print("\n--- Testing Equities Pipeline ---")
    equities_pipe = EquitiesPipeline()
    for sym in ["AAPL", "SAFCOM"]:
        report = await equities_pipe.run_equities_pipeline(sym)
        grade = report.get("investment_grade", {})
        solvency = report.get("solvency", {})
        print(f"Equity: {sym} | Sector: {report.get('sector')} | Rating: {grade.get('rating')} ({grade.get('score')}/100)")
        print(f"  Valuation P/E: {report.get('valuation', {}).get('pe_ratio')}")
        print(f"  Solvency Status: {solvency.get('solvency_status')} (Debt/Cash: {solvency.get('debt_to_cash_ratio')})")
        print(f"  SWOT Strength Ex: {report.get('swot', {}).get('strengths')[0]}")

    # 5. Portfolio Builder Pipeline
    print("\n--- Testing Portfolio Builder Pipeline ---")
    port_pipe = PortfolioPipeline()
    port = port_pipe.build_client_portfolio(
        client_id="client_jb_007",
        risk_profile="moderate",
        investment_goals=["growth", "income"],
        capital=100000.0,
        exclusions=["crypto"] # excludes crypto asset class
    )
    print(f"Portfolio built for: {port.get('client_id')} | Target Capital: KES {port.get('capital')}")
    print(f"Allocations: {port.get('allocations')}")
    print(f"Risk Analysis:")
    print(f"  Concentration HHI: {port.get('risk_analysis', {}).get('concentration_hhi')} ({port.get('risk_analysis', {}).get('concentration_label')})")
    print(f"  Portfolio Volatility: {port.get('risk_analysis', {}).get('expected_annual_volatility')}")
    print(f"  Diversification Benefit: {port.get('risk_analysis', {}).get('diversification_benefit')}")
    print("Stress Test Scenarios:")
    for scenario, metrics in port.get("stress_test_scenarios", {}).items():
        print(f"  {scenario}: Change = {metrics['percentage_change']}% (${metrics['dollar_change']})")

    # 6. Conversational Research Pipeline
    print("\n--- Testing Conversational Research Pipeline ---")
    conv_pipe = ConversationalResearchPipeline()
    
    client_profile = {
        "risk_profile": "conservative",
        "exclusions": ["crypto", "automotive"],
        "investment_goals": ["preservation", "income"]
    }
    
    # Check suitability and advisory on AAPL (suitable for conservative)
    aapl_fundamentals = await equities_pipe.run_equities_pipeline("AAPL")
    aapl_advisory = conv_pipe.generate_advisory_report(client_profile, aapl_fundamentals, macro_us)
    print(f"AAPL Suitability: {aapl_advisory['suitability']['suitability_status']} | Warnings: {aapl_advisory['suitability']['warnings']}")
    print(f"Advisory Score: {aapl_advisory['advisory_grade']['score']} / Rating: {aapl_advisory['advisory_grade']['rating']}")
    
    # Check suitability on TSLA (should trigger risk warning & exclusion since automotive is excluded)
    tsla_fundamentals = await equities_pipe.run_equities_pipeline("TSLA")
    tsla_advisory = conv_pipe.generate_advisory_report(client_profile, tsla_fundamentals, macro_us)
    print(f"TSLA Suitability: {tsla_advisory['suitability']['suitability_status']} | Warnings: {tsla_advisory['suitability']['warnings']}")

    # 7. Cross-Asset Pipeline
    print("\n--- Testing Cross-Asset Pipeline ---")
    cross_pipe = CrossAssetPipeline()
    
    # Propagate US rate shock
    print("Running Macro shock propagation (US rate spike of +1.0)...")
    shocks = await cross_pipe.run_shock_propagation("US_RATES", 1.0)
    for node, shock in sorted(shocks.items(), key=lambda x: x[1]):
        print(f"  Node {node}: Shock impact = {shock:.4f}")
        
    print("Evaluating unified cross-asset rating for AAPL:")
    unified_report = await cross_pipe.get_unified_cross_asset_rating("AAPL")
    print(f"AAPL Cross-Asset Rating: {unified_report.get('cross_asset_rating')} ({unified_report.get('cross_asset_score')}/100)")
    print(f"Narrative: {unified_report.get('alignment_narrative')}")
    print(f"Scores Breakdowns: {unified_report.get('contributing_scores')}")

    print("\n=========================================")
    print("ALL INTELLIGENCE PIPELINES COMPLETED SUCCESSFULLY!")
    print("=========================================")


if __name__ == "__main__":
    asyncio.run(main())
