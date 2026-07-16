# scratch/verify_python.py
# Verify imports and basic functionality of the newly created Python packages

import sys
import asyncio
from pathlib import Path

# Add project root and brain/shujaa to path
PROJECT_ROOT = Path(__file__).resolve().parent.parent
if str(PROJECT_ROOT) not in sys.path:
    sys.path.insert(0, str(PROJECT_ROOT))
SHUJAA_ROOT = PROJECT_ROOT / "brain" / "shujaa"
if str(SHUJAA_ROOT) not in sys.path:
    sys.path.insert(0, str(SHUJAA_ROOT))

print("==================================================")
print("VERIFYING PYTHON MODULES...")
print("==================================================")

async def main():
    try:
        # 1. Verify perception modules
        print("\n[Perception] Importing normalizer, text, and doc extractors...")
        from brain.shujaa.perception.normalizer import clean_text
        from brain.shujaa.perception.text import process_text
        from brain.shujaa.perception.entity_extractor import extract_entities
        
        cleaned = clean_text("Hello \t World\n\r")
        text_stats = process_text("This is Senti V2.")
        entities = extract_entities("Call 0799999999 or email test@senti.la")
        
        print(f"  Cleaned text: {repr(cleaned)}")
        print(f"  Text stats: {text_stats}")
        print(f"  Extracted entities: {entities}")
        print("  Perception imports and basic tests: PASSED")
    except Exception as e:
        print(f"  Perception verification failed: {e}")
        sys.exit(1)

    try:
        # 2. Verify reasoning solvers
        print("\n[Reasoning] Importing reasoning and dedicated mode solvers...")
        import brain.shujaa.reasoning as reasoning
        from brain.shujaa.reasoning.deductive.solver import DeductiveSolver
        from brain.shujaa.reasoning.financial.solver import FinancialSolver
        
        print(f"  Available reasoning modes: {[m.value for m in reasoning.ReasoningMode]}")
        deductive = DeductiveSolver()
        financial = FinancialSolver()
        print("  Reasoning solvers imports: PASSED")
    except Exception as e:
        print(f"  Reasoning verification failed: {e}")
        sys.exit(1)

    try:
        # 3. Verify cognitive core
        print("\n[Cognitive Core] Importing selectors and managers...")
        from brain.shujaa.cognitive_core.cognitive_modes import CognitiveModeSelector
        from brain.shujaa.cognitive_core.executive_function.goal_decomposition import GoalDecomposer
        from brain.shujaa.cognitive_core.executive_function.task_scheduler import TaskScheduler
        
        selector = CognitiveModeSelector()
        config = selector.configure("finance", "Calculate my income tax", "user_hash=123")
        print(f"  Mode config output: {config}")
        
        decomposer = GoalDecomposer()
        scheduler = TaskScheduler()
        tasks = decomposer.decompose("Calculate PAYE tax and save details")
        ordered = scheduler.get_execution_order(tasks)
        print(f"  Goal decomposed into {len(tasks)} tasks.")
        print(f"  Scheduled order: {[t.id for t in ordered]}")
        print("  Cognitive Core imports and planner: PASSED")
    except Exception as e:
        print(f"  Cognitive Core verification failed: {e}")
        sys.exit(1)

    try:
        # 4. Verify packs marketplace
        print("\n[Packs Marketplace] Importing common contracts and manager...")
        from packs.pack_common.contract import PackLifecycleHook, PackManifest
        from packs.marketplace.manager import PackMarketplaceManager
        from packs.pack_common.schema import validate_manifest_json
        from packs.pack_common.utils import compare_versions
        
        print(f"  Semver compare (1.2.3 vs 1.2.4): {compare_versions('1.2.3', '1.2.4')}")
        manager = PackMarketplaceManager()
        packs = await manager.list_packs()
        print(f"  Listed {len(packs)} available packs in filesystem scan.")
        print("  Packs Marketplace imports and scan: PASSED")
    except Exception as e:
        print(f"  Packs Marketplace verification failed: {e}")
        sys.exit(1)

    try:
        # 5. Verify markets intelligence and data engine
        print("\n[Markets] Importing simulators and pipelines...")
        import importlib
        binance_mod = importlib.import_module("markets.data_engine.providers.global.binance.connector")
        BinanceConnector = binance_mod.BinanceConnector
        from markets.data_engine.providers.africa.nse.connector import NSEConnector
        from markets.intelligence.macro.macro_pipeline import MacroPipeline
        from markets.intelligence.portfolio_builder.portfolio_pipeline import PortfolioPipeline
        
        binance = BinanceConnector()
        nse = NSEConnector()
        
        ticker_binance = binance.get_ticker("BTCUSDT")
        ticker_nse = nse.get_ticker("SCOM")
        print(f"  Simulated Binance ticker: {ticker_binance}")
        print(f"  Simulated NSE ticker: {ticker_nse}")
        
        macro = MacroPipeline()
        cycle_result = await macro.run_macro_pipeline("US")
        cycle = cycle_result["cycle_regime"]
        print(f"  Macro Cycle Classification: {cycle}")
        
        print("  Markets imports and simulators: PASSED")
    except Exception as e:
        print(f"  Markets verification failed: {e}")
        sys.exit(1)

    print("\n==================================================")
    print("ALL PYTHON VERIFICATION CHECKS PASSED SUCCESSFULLY!")
    print("==================================================")

if __name__ == "__main__":
    asyncio.run(main())
