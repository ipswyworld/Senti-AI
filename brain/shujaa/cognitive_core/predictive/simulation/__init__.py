"""
predictive/simulation/ - Runs Monte Carlo simulations on financial baselines.
"""
import random
from typing import Dict, Any, List


class FinancialSimulationEngine:
    """Executes randomized simulations to model risk under metric uncertainty."""

    def run_cashflow_simulation(
        self,
        base_income: float,
        base_expenses: float,
        variance_pct: float = 0.15,
        iterations: int = 1000
    ) -> Dict[str, Any]:
        """Runs Monte Carlo trials varying income/expenses to evaluate deficit probabilities."""
        results = []
        deficits = 0

        # Set a deterministic seed based on inputs to keep results consistent
        random.seed(int(base_income + base_expenses))

        for _ in range(iterations):
            # Uniform distribution simulation around baseline
            inc_var = random.uniform(1.0 - variance_pct, 1.0 + variance_pct)
            exp_var = random.uniform(1.0 - variance_pct, 1.0 + variance_pct)

            sim_income = base_income * inc_var
            sim_expenses = base_expenses * exp_var
            net = sim_income - sim_expenses

            results.append(net)
            if net < 0:
                deficits += 1

        results.sort()
        mean_net = sum(results) / len(results)
        p10 = results[int(iterations * 0.1)]
        p50 = results[int(iterations * 0.5)]
        p90 = results[int(iterations * 0.9)]

        return {
            "mean_net": round(mean_net, 2),
            "p10_worst_case": round(p10, 2),
            "p50_median": round(p50, 2),
            "p90_best_case": round(p90, 2),
            "probability_of_deficit": round(deficits / iterations, 4),
            "risk_profile": "high" if (deficits / iterations) > 0.2 else "manageable"
        }
