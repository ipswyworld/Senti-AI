# senti_ml/fee_engine/capital_adequacy.py
# Kenya capital adequacy calculator — CBK Basel III framework

from decimal import Decimal
from dataclasses import dataclass
from typing import Optional


@dataclass
class CapitalAdequacyResult:
    # Tier 1 Capital
    tier1_paid_up:           Decimal
    tier1_reserves:          Decimal
    tier1_retained_earnings: Decimal
    tier1_deductions:        Decimal
    tier1_total:             Decimal

    # Tier 2 Capital
    tier2_subordinated_debt: Decimal
    tier2_general_provisions: Decimal
    tier2_revaluation:       Decimal
    tier2_total:             Decimal

    # Total Capital
    total_capital:           Decimal

    # Risk-Weighted Assets
    rwa_credit:              Decimal
    rwa_market:              Decimal
    rwa_operational:         Decimal
    rwa_total:               Decimal

    # Ratios
    tier1_ratio_pct:         Decimal
    total_car_pct:           Decimal
    leverage_ratio_pct:      Decimal

    # CBK Minimum Requirements
    cbk_min_tier1_pct:       Decimal = Decimal("8.0")
    cbk_min_total_car_pct:   Decimal = Decimal("14.5")
    cbk_min_leverage_pct:    Decimal = Decimal("3.0")

    # Compliance
    tier1_compliant:         bool     = False
    total_car_compliant:     bool     = False
    leverage_compliant:      bool     = False
    fully_compliant:         bool     = False
    surplus_capital:         Decimal  = Decimal("0")


class CapitalAdequacyCalculator:
    """
    Kenya CBK Capital Adequacy Ratio calculator.
    Implements Basel III framework as required by:
    - CBK Prudential Guidelines for Institutions Licensed under the Banking Act
    - CBK Guidance Note on Implementation of Basel III Capital Standards

    Formulas:
    - Tier 1 CAR = (Tier 1 Capital / RWA) x 100 — minimum 8% CBK
    - Total CAR  = (Total Capital / RWA) x 100   — minimum 14.5% CBK
    - Leverage   = (Tier 1 Capital / Total Exposure) x 100 — minimum 3%
    """

    # Credit risk weights (CBK standard approach)
    CREDIT_RISK_WEIGHTS = {
        "sovereign_ke":     Decimal("0.00"),   # KE government — 0%
        "central_bank":     Decimal("0.00"),   # CBK — 0%
        "banks_rated":      Decimal("0.20"),   # Rated banks — 20%
        "banks_unrated":    Decimal("0.50"),   # Unrated banks — 50%
        "corporate_rated":  Decimal("1.00"),   # Rated corporates
        "corporate_unrated":Decimal("1.00"),   # Unrated — 100%
        "retail_portfolio": Decimal("0.75"),   # Regulatory retail — 75%
        "mortgage_resi":    Decimal("0.35"),   # Residential mortgage — 35%
        "mortgage_comm":    Decimal("1.00"),   # Commercial mortgage
        "past_due_90":      Decimal("1.50"),   # Past due > 90 days — 150%
        "equity":           Decimal("1.00"),
        "other_assets":     Decimal("1.00"),
        "cash_ke":          Decimal("0.00"),   # Cash held at CBK
        "sme_portfolio":    Decimal("0.75"),   # SME — 75%
    }

    def calculate(
        self,
        # Tier 1 Capital components
        paid_up_capital:    Decimal,
        retained_earnings:  Decimal,
        statutory_reserves: Decimal,
        other_reserves:     Decimal,
        goodwill:           Decimal = Decimal("0"),
        intangible_assets:  Decimal = Decimal("0"),
        dta_excess:         Decimal = Decimal("0"),      # Deferred tax assets excess

        # Tier 2 Capital components
        subordinated_debt:  Decimal = Decimal("0"),
        general_provisions: Decimal = Decimal("0"),      # Max 1.25% of RWA
        revaluation_reserve:Decimal = Decimal("0"),

        # Risk-Weighted Assets
        credit_risk_assets: dict    = None,
        market_risk_rwa:    Decimal = Decimal("0"),
        operational_rwa:    Decimal = Decimal("0"),      # Basic indicator approach

        # For leverage ratio
        total_exposure:     Decimal = Decimal("0"),

        # Gross income (for operational RWA if not provided)
        avg_gross_income_3yr:Decimal = Decimal("0"),
    ) -> CapitalAdequacyResult:

        # ── TIER 1 CAPITAL ────────────────────────────────────────
        tier1_deductions = goodwill + intangible_assets + dta_excess
        tier1_total      = (
            paid_up_capital + retained_earnings +
            statutory_reserves + other_reserves -
            tier1_deductions
        )

        # ── TIER 2 CAPITAL ────────────────────────────────────────
        # Sub debt limited to 50% of Tier 1
        sub_debt_limit = tier1_total * Decimal("0.50")
        effective_sub  = min(subordinated_debt, sub_debt_limit)
        tier2_total    = effective_sub + general_provisions + revaluation_reserve

        # Tier 2 limited to 100% of Tier 1
        tier2_total    = min(tier2_total, tier1_total)

        total_capital  = tier1_total + tier2_total

        # ── CREDIT RISK RWA ───────────────────────────────────────
        credit_rwa = Decimal("0")
        if credit_risk_assets:
            for asset_type, amount in credit_risk_assets.items():
                weight      = self.CREDIT_RISK_WEIGHTS.get(asset_type, Decimal("1.00"))
                credit_rwa += Decimal(str(amount)) * weight

        # ── OPERATIONAL RISK RWA (Basic Indicator Approach) ──────
        if not operational_rwa and avg_gross_income_3yr:
            operational_rwa = avg_gross_income_3yr * Decimal("0.15")

        rwa_total = credit_rwa + market_risk_rwa + operational_rwa

        # ── RATIOS ────────────────────────────────────────────────
        if rwa_total > 0:
            tier1_ratio   = (tier1_total  / rwa_total) * Decimal("100")
            total_car     = (total_capital / rwa_total) * Decimal("100")
        else:
            tier1_ratio = Decimal("0")
            total_car   = Decimal("0")

        if total_exposure > 0:
            leverage_ratio = (tier1_total / total_exposure) * Decimal("100")
        else:
            leverage_ratio = Decimal("0")

        # ── CBK COMPLIANCE ────────────────────────────────────────
        cbk_min_tier1  = Decimal("8.0")
        cbk_min_total  = Decimal("14.5")
        cbk_min_lev    = Decimal("3.0")

        t1_compliant  = tier1_ratio >= cbk_min_tier1
        car_compliant = total_car   >= cbk_min_total
        lev_compliant = leverage_ratio >= cbk_min_lev if total_exposure > 0 else True
        fully_ok      = t1_compliant and car_compliant and lev_compliant

        # Surplus above minimum
        if rwa_total > 0:
            min_capital_required = rwa_total * (cbk_min_total / 100)
            surplus = total_capital - min_capital_required
        else:
            surplus = Decimal("0")

        return CapitalAdequacyResult(
            tier1_paid_up           = paid_up_capital,
            tier1_reserves          = statutory_reserves + other_reserves,
            tier1_retained_earnings = retained_earnings,
            tier1_deductions        = tier1_deductions,
            tier1_total             = tier1_total,
            tier2_subordinated_debt = effective_sub,
            tier2_general_provisions= general_provisions,
            tier2_revaluation       = revaluation_reserve,
            tier2_total             = tier2_total,
            total_capital           = total_capital,
            rwa_credit              = credit_rwa,
            rwa_market              = market_risk_rwa,
            rwa_operational         = operational_rwa,
            rwa_total               = rwa_total,
            tier1_ratio_pct         = tier1_ratio.quantize(Decimal("0.01")),
            total_car_pct           = total_car.quantize(Decimal("0.01")),
            leverage_ratio_pct      = leverage_ratio.quantize(Decimal("0.01")),
            cbk_min_tier1_pct       = cbk_min_tier1,
            cbk_min_total_car_pct   = cbk_min_total,
            cbk_min_leverage_pct    = cbk_min_lev,
            tier1_compliant         = t1_compliant,
            total_car_compliant     = car_compliant,
            leverage_compliant      = lev_compliant,
            fully_compliant         = fully_ok,
            surplus_capital         = surplus.quantize(Decimal("0.01")),
        )
