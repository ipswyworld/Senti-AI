# scratch/verify_capital_adequacy.py

import sys
from decimal import Decimal

sys.path.append(r"C:\Users\LENOVO\Desktop\senti_v2")

from senti_ml.fee_engine.capital_adequacy import CapitalAdequacyCalculator

def run_test():
    calc = CapitalAdequacyCalculator()
    
    credit_risk = {
        "sovereign_ke": Decimal("100000000"),       # RWA: 100M * 0.00 = 0
        "banks_rated": Decimal("50000000"),          # RWA: 50M * 0.20 = 10M
        "corporate_unrated": Decimal("200000000"),   # RWA: 200M * 1.00 = 200M
        "retail_portfolio": Decimal("80000000"),     # RWA: 80M * 0.75 = 60M
        "past_due_90": Decimal("10000000"),          # RWA: 10M * 1.50 = 15M
    }
    
    result = calc.calculate(
        paid_up_capital=Decimal("50000000"),
        retained_earnings=Decimal("15000000"),
        statutory_reserves=Decimal("8000000"),
        other_reserves=Decimal("4000000"),
        goodwill=Decimal("1000000"),
        intangible_assets=Decimal("500000"),
        dta_excess=Decimal("200000"),
        subordinated_debt=Decimal("20000000"),
        general_provisions=Decimal("3000000"),
        revaluation_reserve=Decimal("2000000"),
        credit_risk_assets=credit_risk,
        market_risk_rwa=Decimal("12000000"),
        operational_rwa=Decimal("18000000"),
        total_exposure=Decimal("600000000"),
    )
    
    print("Tier 1 Capital Total:", result.tier1_total)
    print("Tier 2 Capital Total:", result.tier2_total)
    print("Total Capital:", result.total_capital)
    print("RWA Credit:", result.rwa_credit)
    print("RWA Total:", result.rwa_total)
    print("Tier 1 Ratio %:", result.tier1_ratio_pct)
    print("Total CAR %:", result.total_car_pct)
    print("Leverage Ratio %:", result.leverage_ratio_pct)
    print("Tier 1 Compliant:", result.tier1_compliant)
    print("Total CAR Compliant:", result.total_car_compliant)
    print("Leverage Compliant:", result.leverage_compliant)
    print("Fully Compliant:", result.fully_compliant)
    print("Surplus Capital:", result.surplus_capital)
    
    # Assertions
    # Tier 1 Capital: 50M + 15M + 8M + 4M - (1M + 0.5M + 0.2M) = 77M - 1.7M = 75.3M
    assert result.tier1_total == Decimal("75300000")
    # Subordinated debt limit = 75.3M * 0.5 = 37.65M. Provided = 20M, so effective sub = 20M.
    # Tier 2 Total = 20M + 3M + 2M = 25M. Limit = 100% of Tier 1 = 75.3M. So Tier 2 = 25M.
    assert result.tier2_total == Decimal("25000000")
    # Total capital = 75.3M + 25M = 100.3M
    assert result.total_capital == Decimal("100300000")
    
    # RWA Credit: 0 + 10M + 200M + 60M + 15M = 285M
    assert result.rwa_credit == Decimal("285000000")
    # RWA Total = 285M + 12M + 18M = 315M
    assert result.rwa_total == Decimal("315000000")
    
    # Tier 1 CAR = (75.3M / 315M) * 100 = 23.9047% -> 23.90%
    assert result.tier1_ratio_pct == Decimal("23.90")
    # Total CAR = (100.3M / 315M) * 100 = 31.8412% -> 31.84%
    assert result.total_car_pct == Decimal("31.84")
    # Leverage = (75.3M / 600M) * 100 = 12.55%
    assert result.leverage_ratio_pct == Decimal("12.55")
    
    assert result.fully_compliant is True
    print("\nALL CAPITAL ADEQUACY RATIO TESTS PASSED SUCCESSFULLY!")

if __name__ == "__main__":
    run_test()
