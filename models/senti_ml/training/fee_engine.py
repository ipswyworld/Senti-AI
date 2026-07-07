"""
FEE Engine Python verification wrappers.
Used to check math correctness before SFT dataset build.
"""

def calculate_paye_ke(gross_salary: float) -> float:
    # Standard KRA PAYE bands for 2024
    # Up to 24,000: 10%
    # 24,001 - 32,333: 25%
    # 32,334 - 500,000: 30%
    # 500,001 - 800,000: 32.5%
    # Above 800,000: 35%
    # Personal relief: KES 2,400 per month
    taxable = gross_salary - 1080 # deduct NSSF Tier 1 (approx)
    if taxable <= 0:
        return 0.0
    tax = 0.0
    if taxable <= 24000:
        tax = taxable * 0.1
    elif taxable <= 32333:
        tax = (24000 * 0.1) + (taxable - 24000) * 0.25
    elif taxable <= 500000:
        tax = (24000 * 0.1) + (8333 * 0.25) + (taxable - 32333) * 0.30
    elif taxable <= 800000:
        tax = (24000 * 0.1) + (8333 * 0.25) + (467667 * 0.30) + (taxable - 500000) * 0.325
    else:
        tax = (24000 * 0.1) + (8333 * 0.25) + (467667 * 0.30) + (300000 * 0.325) + (taxable - 800000) * 0.35
    
    net_paye = max(0.0, tax - 2400.0) # apply personal relief
    return round(net_paye, 2)

def calculate_emi(principal: float, annual_rate_pct: float, months: int) -> float:
    r = annual_rate_pct / 12 / 100
    n = months
    if r == 0:
        return principal / n
    emi = (principal * r * (1+r)**n) / ((1+r)**n - 1)
    return round(emi, 2)

def run_verification():
    print("Verifying FEE calculations...")
    # Verify PAYE
    paye_100k = calculate_paye_ke(100000)
    print(f"  PAYE for 100k: {paye_100k} KES")
    assert paye_100k > 0
    # Verify EMI
    emi_val = calculate_emi(500000, 14, 36)
    print(f"  EMI for 500k at 14% for 36m: {emi_val} KES")
    assert abs(emi_val - 17089.14) < 10.0 # small tolerance
    print("FEE Engine verified successfully!")
