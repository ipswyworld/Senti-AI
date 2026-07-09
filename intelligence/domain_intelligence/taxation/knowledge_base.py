# intelligence/domain_intelligence/taxation/knowledge_base.py
#
# Track 2 Wave 3.17: Superpacks — Kenya-critical domains first slice.
#
# This is the "why"/"what regulation says this" layer behind the numbers
# `fee::formulas::taxation` already computes (PAYE/TOT/VAT rates and
# bands) — the calculators know the current rate, this module knows the
# regulatory basis, common edge cases, and plain-language explanation a
# narration layer or an advisory response can draw on. Not exhaustive —
# a first slice covering the taxes Track 1's live tool system already
# calculates (PAYE, TOT, VAT, NSSF, SHA, Housing Levy).

KNOWLEDGE_BASE = {
    "paye": {
        "name": "Pay As You Earn (PAYE)",
        "regulatory_basis": "Income Tax Act (Cap 470), Third Schedule — graduated tax bands",
        "authority": "Kenya Revenue Authority (KRA)",
        "description": (
            "Progressive tax on employment income, deducted at source by the employer "
            "monthly. Bands and rates are reviewed periodically via Finance Act amendments — "
            "the current bands are what fee::formulas::taxation::paye actually computes; this "
            "entry is about the mechanism, not a duplicate of the numbers."
        ),
        "common_edge_cases": [
            "Non-cash benefits (company car, housing) are taxable and must be added to gross pay before computing PAYE.",
            "Personal relief (currently KES 2,400/month) is subtracted from computed tax, not from gross pay.",
            "Multiple employments in one month require aggregating income across employers for correct banding — a common compliance gap for gig/multi-employer workers.",
        ],
        "filing_cadence": "Monthly, by the 9th of the following month, via iTax.",
    },
    "tot": {
        "name": "Turnover Tax (TOT)",
        "regulatory_basis": "Finance Act 2019 (introduced), amended by Finance Act 2023 (rate change)",
        "authority": "Kenya Revenue Authority (KRA)",
        "description": (
            "Simplified tax on gross turnover for small businesses below the VAT registration "
            "threshold, replacing the presumptive tax regime. Applies to resident persons with "
            "turnover between KES 1M and KES 25M annually."
        ),
        "common_edge_cases": [
            "A business exceeding the KES 25M threshold mid-year must transition to standard corporate income tax + VAT, not continue on TOT.",
            "TOT is calculated on gross turnover — no deduction for business expenses, unlike corporate income tax.",
            "Certain sectors (management/professional/training services, rental income, capital gains) are excluded from TOT eligibility.",
        ],
        "filing_cadence": "Monthly, by the 20th of the following month.",
    },
    "vat": {
        "name": "Value Added Tax (VAT)",
        "regulatory_basis": "VAT Act 2013, as amended",
        "authority": "Kenya Revenue Authority (KRA)",
        "description": (
            "Consumption tax charged on the supply of taxable goods/services. Standard rate "
            "applies to most goods/services; a zero rate applies to exports and specified "
            "goods; some supplies are exempt entirely (distinct from zero-rated — exempt "
            "supplies can't claim input VAT credit)."
        ),
        "common_edge_cases": [
            "Zero-rated vs exempt is a common confusion point: zero-rated allows input VAT recovery, exempt does not.",
            "Registration is mandatory once taxable turnover exceeds KES 5M in any 12-month period.",
            "Electronic Tax Invoice Management System (eTIMS) compliance is now required for VAT-registered businesses.",
        ],
        "filing_cadence": "Monthly, by the 20th of the following month.",
    },
    "nssf": {
        "name": "National Social Security Fund (NSSF)",
        "regulatory_basis": "NSSF Act 2013 (Tier I/Tier II structure)",
        "authority": "National Social Security Fund",
        "description": (
            "Mandatory retirement savings contribution, split between employer and employee, "
            "structured into Tier I (up to the lower earnings limit) and Tier II (between "
            "lower and upper earnings limits) contribution bands."
        ),
        "common_edge_cases": [
            "Employers with an existing contracted-out pension scheme meeting minimum standards may be exempt from Tier II NSSF contributions.",
            "The earnings limits are reviewed periodically — using stale limits is a common payroll error.",
        ],
        "filing_cadence": "Monthly, by the 9th of the following month.",
    },
    "sha": {
        "name": "Social Health Authority (SHA) contribution",
        "regulatory_basis": "Social Health Insurance Act 2023 (replaced NHIF)",
        "authority": "Social Health Authority",
        "description": (
            "Mandatory health insurance contribution replacing the former NHIF scheme, "
            "calculated as a percentage of gross salary rather than NHIF's old fixed-band "
            "structure."
        ),
        "common_edge_cases": [
            "Payroll systems still configured for the old NHIF fixed-band structure will compute incorrect deductions — this transition is a known source of payroll errors during the changeover period.",
        ],
        "filing_cadence": "Monthly, alongside other statutory payroll deductions.",
    },
    "housing_levy": {
        "name": "Affordable Housing Levy",
        "regulatory_basis": "Affordable Housing Act 2024",
        "authority": "Kenya Revenue Authority (KRA), on behalf of the Affordable Housing Board",
        "description": (
            "Mandatory levy on gross salary, split between employer and employee, funding the "
            "national affordable housing program."
        ),
        "common_edge_cases": [
            "Applies to gross salary before other statutory deductions — a common payroll sequencing error is computing it after PAYE/NSSF deductions instead of on raw gross pay.",
        ],
        "filing_cadence": "Monthly, by the 9th of the following month.",
    },
}


def list_topics() -> list[str]:
    return list(KNOWLEDGE_BASE.keys())
