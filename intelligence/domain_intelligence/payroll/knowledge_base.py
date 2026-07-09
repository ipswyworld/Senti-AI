# intelligence/domain_intelligence/payroll/knowledge_base.py
#
# Superpacks — payroll domain. The operational/process layer behind the
# same statutory deductions taxation/knowledge_base.py already covers
# from the regulatory-basis angle (PAYE/NSSF/SHA/Housing Levy) — this
# domain is about running payroll correctly end-to-end, not the
# individual tax mechanics themselves.

KNOWLEDGE_BASE = {
    "payroll_calendar": {
        "name": "Payroll Processing Calendar",
        "regulatory_basis": "Employment Act 2007 (wage payment timing)",
        "authority": "Ministry of Labour",
        "description": (
            "Wages must be paid at intervals not exceeding one month for monthly-rated "
            "employees. Statutory filing deadlines (PAYE/NSSF/SHA/Housing Levy, all due by "
            "the 9th of the following month) effectively force payroll close before that date."
        ),
        "common_edge_cases": [
            "Mid-month starters/leavers need pro-rated gross pay before any statutory deduction is computed, not a flat monthly rate.",
            "Public holidays/weekends shifting the 9th filing deadline should move the deadline earlier, not later, per KRA practice.",
        ],
        "filing_cadence": "Monthly close, statutory filings by the 9th.",
    },
    "payslip_requirements": {
        "name": "Payslip Content Requirements",
        "regulatory_basis": "Employment Act 2007, Section 19",
        "authority": "Ministry of Labour",
        "description": (
            "Every employee is entitled to an itemized payslip showing gross pay, each "
            "deduction separately (PAYE, NSSF, SHA, Housing Levy, loan repayments, etc.), and "
            "net pay — a lump-sum 'deductions' figure does not satisfy this requirement."
        ),
        "common_edge_cases": [
            "Non-cash benefits taxed via PAYE (company car, housing) should still appear on the payslip for transparency even though they're not paid in cash.",
        ],
        "filing_cadence": "Issued each pay period.",
    },
    "leave_pay_treatment": {
        "name": "Leave Pay and Termination Payments",
        "regulatory_basis": "Employment Act 2007 (annual leave, severance)",
        "authority": "Ministry of Labour",
        "description": (
            "Annual leave (minimum 21 working days/year) accrues and must be paid out on "
            "termination for any untaken portion. Severance pay (for redundancy) is calculated "
            "separately from notice pay and leave payout — the three are often conflated in "
            "practice but have distinct statutory bases and tax treatment."
        ),
        "common_edge_cases": [
            "Leave payout on termination is still subject to PAYE — it is not a tax-free lump sum.",
            "Redundancy/severance pay has different tax treatment than ordinary salary — verify current KRA guidance before assuming standard PAYE bands apply directly.",
        ],
        "filing_cadence": "At termination, alongside final payroll run.",
    },
    "multi_employer_paye": {
        "name": "Multiple Employment / Secondary Employer PAYE",
        "regulatory_basis": "Income Tax Act (Cap 470)",
        "authority": "Kenya Revenue Authority (KRA)",
        "description": (
            "An employee with a secondary employer must have PAYE deducted at the appropriate "
            "marginal band for their combined income, not have each employer independently "
            "apply the lowest band as if it were the employee's only income."
        ),
        "common_edge_cases": [
            "Secondary employers commonly under-withhold because they treat the secondary income as if it were the employee's total income — this is a frequent compliance gap, not an edge case in the rare sense.",
        ],
        "filing_cadence": "Monthly, same as primary PAYE.",
    },
}


def list_topics() -> list[str]:
    return list(KNOWLEDGE_BASE.keys())
