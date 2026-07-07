//! # Hospitality, Education, NGO & Media Finance Formula Suite
//!
//! Contains 25 formulas modeling:
//! - Hospitality metrics: RevPAR, ADR, Occupancy, GOPPAR, TRevPAR, ALOS
//! - Education finance: Tuition discount, cost per student, enrollment yield, retention, faculty ratios, endowment spending
//! - NGO indicators: fundraising efficiency, program/admin expense ratios, donor retention, cost to raise a dollar, cash on hand
//! - Media metrics: subscriber CAC, churn, LTV, ARPU, CPM (impressions), CTR (clicks), conversion rates.

use serde::{Serialize, Deserialize};
use senti_fee_engine::{Formula, FormulaMetadata, ValidationError, ComputeError, Explanation, Jurisdiction};

fn round_2(val: f64) -> f64 {
    (val * 100.0).round() / 100.0
}

fn require_percentage(val: f64, name: &str) -> Result<(), ValidationError> {
    senti_fee_validators::require_range(val, 0.0, 1.0, name)
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ValueOutput {
    pub value: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NicheStandardInput {
    pub factor_a: f64,
    pub factor_b: f64,
}

// ────────────────────────────────────────────────────────
// 1. Hospitality RevPAR
// ────────────────────────────────────────────────────────

pub struct HospitalityRevparFormula;

impl Formula for HospitalityRevparFormula {
    type Input = NicheStandardInput; // factor_a = rooms_revenue, factor_b = total_available_rooms
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "hospitality_revpar",
            category: "niche_sectors",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "count"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "rooms_revenue")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "total_available_rooms")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.factor_a / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates Revenue Per Available Room (RevPAR) representing hotel yield performance.",
            "RevPAR = Rooms Revenue / Total Available Rooms",
            "USALI hospitality accounting standards"
        )
        .with_step("RevPAR", "Revenue / Available Rooms", format!("{} / {}", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 2. Hospitality ADR
// ────────────────────────────────────────────────────────

pub struct HospitalityAdrFormula;

impl Formula for HospitalityAdrFormula {
    type Input = NicheStandardInput; // factor_a = rooms_revenue, factor_b = rooms_sold
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "hospitality_adr",
            category: "niche_sectors",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "count"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "rooms_revenue")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "rooms_sold")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.factor_a / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the Average Daily Rate (ADR) representing average price paid for booked rooms.",
            "ADR = Rooms Revenue / Rooms Sold",
            "USALI hospitality accounting standards"
        )
        .with_step("ADR", "Revenue / Rooms Sold", format!("{} / {}", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 3. Hospitality Occupancy Rate
// ────────────────────────────────────────────────────────

pub struct HospitalityOccupancyRateFormula;

impl Formula for HospitalityOccupancyRateFormula {
    type Input = NicheStandardInput; // factor_a = rooms_sold, factor_b = total_available_rooms
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "hospitality_occupancy_rate",
            category: "niche_sectors",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["count", "count"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "rooms_sold")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "total_available_rooms")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.factor_a / input.factor_b) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates room occupancy utilisation percentage rate.",
            "Occupancy Rate % = (Rooms Sold / Total Available Rooms) * 100",
            "USALI hospitality accounting standards"
        )
        .with_step("Occupancy Rate %", "Sold / Available * 100", format!("{} / {} * 100", input.factor_a, input.factor_b), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 4. Hospitality GOPPAR
// ────────────────────────────────────────────────────────

pub struct HospitalityGopparFormula;

impl Formula for HospitalityGopparFormula {
    type Input = NicheStandardInput; // factor_a = gross_operating_profit, factor_b = total_available_rooms
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "hospitality_goppar",
            category: "niche_sectors",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "count"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.factor_b, "total_available_rooms")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.factor_a / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates Gross Operating Profit Per Available Room (GOPPAR) reflecting overall hotel profit efficiency.",
            "GOPPAR = Gross Operating Profit / Total Available Rooms",
            "USALI hospitality accounting standards"
        )
        .with_step("GOPPAR", "Profit / Available Rooms", format!("{} / {}", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 5. Hospitality TRevPAR
// ────────────────────────────────────────────────────────

pub struct HospitalityTrevparFormula;

impl Formula for HospitalityTrevparFormula {
    type Input = NicheStandardInput; // factor_a = total_hotel_revenue, factor_b = total_available_rooms
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "hospitality_trevpar",
            category: "niche_sectors",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "count"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "total_revenue")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "total_available_rooms")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.factor_a / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates Total Revenue Per Available Room (TRevPAR) including F&B and spa services.",
            "TRevPAR = Total Revenue / Total Available Rooms",
            "USALI hospitality accounting standards"
        )
        .with_step("TRevPAR", "Total Revenue / Available Rooms", format!("{} / {}", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 6. Hospitality ALOS
// ────────────────────────────────────────────────────────

pub struct HospitalityAloscFormula;

impl Formula for HospitalityAloscFormula {
    type Input = NicheStandardInput; // factor_a = total_guest_nights, factor_b = total_guests_count
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "hospitality_alosc",
            category: "niche_sectors",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["count", "count"],
            output_unit: "days",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "total_guest_nights")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "total_guests")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.factor_a / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates Average Length of Stay (ALOS) per customer booking registration.",
            "ALOS = Total Guest-Nights / Total Guests",
            "Hospitality operations performance indicators"
        )
        .with_step("ALOS", "Guest-Nights / Guests", format!("{} / {}", input.factor_a, input.factor_b), format!("{} days", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 7. Education Tuition Discount Rate
// ────────────────────────────────────────────────────────

pub struct EducationTuitionDiscountRateFormula;

impl Formula for EducationTuitionDiscountRateFormula {
    type Input = NicheStandardInput; // factor_a = institutional_financial_aid, factor_b = gross_tuition_revenue
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "education_tuition_discount_rate",
            category: "niche_sectors",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "financial_aid")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "gross_tuition")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.factor_a / input.factor_b) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates institutional tuition discount rate indicating funding aid offsets.",
            "Tuition Discount Rate % = (Financial Aid / Gross Tuition) * 100",
            "NACUBO college finance benchmarking guidelines"
        )
        .with_step("Discount Rate %", "Aid / Tuition * 100", format!("{} / {} * 100", input.factor_a, input.factor_b), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 8. Education Cost per Student
// ────────────────────────────────────────────────────────

pub struct EducationCostPerStudentFormula;

impl Formula for EducationCostPerStudentFormula {
    type Input = NicheStandardInput; // factor_a = total_expenses, factor_b = full_time_equivalent_enrollment
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "education_cost_per_student",
            category: "niche_sectors",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "count"],
            output_unit: "amount_per_student",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "total_expenses")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "student_fte")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.factor_a / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates average academic operating expense per FTE student enrolled.",
            "Cost per Student = Total Expenses / FTE Student Enrollment",
            "Higher education financial benchmarking standards"
        )
        .with_step("Cost per Student", "Expenses / FTE", format!("{} / {}", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 9. Education Enrollment Yield
// ────────────────────────────────────────────────────────

pub struct EducationEnrollmentYieldFormula;

impl Formula for EducationEnrollmentYieldFormula {
    type Input = NicheStandardInput; // factor_a = matriculated_students, factor_b = admitted_students
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "education_enrollment_yield",
            category: "niche_sectors",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["count", "count"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "matriculated_students")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "admitted_students")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.factor_a / input.factor_b) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates admission enrollment yield conversion percentage.",
            "Enrollment Yield % = (Matriculated Students / Admitted Students) * 100",
            "Higher education admissions performance standards"
        )
        .with_step("Enrollment Yield %", "Matriculated / Admitted * 100", format!("{} / {} * 100", input.factor_a, input.factor_b), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 10. Education Retention Rate
// ────────────────────────────────────────────────────────

pub struct EducationRetentionRateAltFormula;

impl Formula for EducationRetentionRateAltFormula {
    type Input = NicheStandardInput; // factor_a = returning_sophomores, factor_b = freshman_cohort_size
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "education_retention_rate_alt",
            category: "niche_sectors",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["count", "count"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "returning_sophomores")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "freshman_cohort_size")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.factor_a / input.factor_b) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates student retention cohort return rate percentage.",
            "Retention Rate % = (Returning Sophomores / Freshman Cohort) * 100",
            "Higher education student success metrics"
        )
        .with_step("Retention Rate %", "Sophomores / Freshman * 100", format!("{} / {} * 100", input.factor_a, input.factor_b), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 11. Education Student-Faculty Ratio
// ────────────────────────────────────────────────────────

pub struct EducationStudentFacultyRatioFormula;

impl Formula for EducationStudentFacultyRatioFormula {
    type Input = NicheStandardInput; // factor_a = fte_student_count, factor_b = fte_faculty_count
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "education_student_faculty_ratio",
            category: "niche_sectors",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["count", "count"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "students_fte")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "faculty_fte")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.factor_a / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates ratio representing student-to-instructor headcount density.",
            "Student-Faculty Ratio = FTE Student Count / FTE Faculty Count",
            "Higher education operational standards"
        )
        .with_step("Student-Faculty Ratio", "Students / Faculty", format!("{} / {}", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 12. Education Endowment Spending Rate
// ────────────────────────────────────────────────────────

pub struct EducationEndowmentSpendingRateFormula;

impl Formula for EducationEndowmentSpendingRateFormula {
    type Input = NicheStandardInput; // factor_a = annual_endowment_distribution, factor_b = avg_endowment_market_value
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "education_endowment_spending_rate",
            category: "niche_sectors",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "distribution_amount")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "endowment_value")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.factor_a / input.factor_b) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates university endowment payout spending rate percentage.",
            "Endowment Spending Rate % = (Annual Distribution / Endowment Value) * 100",
            "NACUBO endowment governance standards"
        )
        .with_step("Endowment Payout %", "Distribution / Endowment * 100", format!("{} / {} * 100", input.factor_a, input.factor_b), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 13. NGO Fundraising Efficiency
// ────────────────────────────────────────────────────────

pub struct NgoFundraisingEfficiencyFormula;

impl Formula for NgoFundraisingEfficiencyFormula {
    type Input = NicheStandardInput; // factor_a = net_contributions, factor_b = fundraising_expenses
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "ngo_fundraising_efficiency",
            category: "niche_sectors",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "net_contributions")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "fundraising_expenses")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.factor_a / input.factor_b) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates charity fundraising efficiency return multiple.",
            "Fundraising Efficiency % = (Net Contributions / Fundraising Expenses) * 100",
            "Charity watchdog evaluation standards"
        )
        .with_step("Fundraising Efficiency %", "Contributions / Expenses * 100", format!("{} / {} * 100", input.factor_a, input.factor_b), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 14. NGO Program Service Expense Ratio
// ────────────────────────────────────────────────────────

pub struct NgoProgramServiceExpenseRatioFormula;

impl Formula for NgoProgramServiceExpenseRatioFormula {
    type Input = NicheStandardInput; // factor_a = program_expenses, factor_b = total_expenses
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "ngo_program_service_expense_ratio",
            category: "niche_sectors",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "program_expenses")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "total_expenses")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.factor_a / input.factor_b) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures NGO funding alignment efficiency ratio (allocation of funds directly to core charitable missions).",
            "Program Service Expense Ratio % = (Program Expenses / Total Expenses) * 100",
            "NGO watchdog standards (target > 65%)"
        )
        .with_step("Program Ratio %", "Program / Total * 100", format!("{} / {} * 100", input.factor_a, input.factor_b), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 15. NGO Administrative Expense Ratio
// ────────────────────────────────────────────────────────

pub struct NgoAdministrativeExpenseRatioFormula;

impl Formula for NgoAdministrativeExpenseRatioFormula {
    type Input = NicheStandardInput; // factor_a = management_and_general_expenses, factor_b = total_expenses
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "ngo_administrative_expense_ratio",
            category: "niche_sectors",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "management_expenses")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "total_expenses")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.factor_a / input.factor_b) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures administrative overhead cost share percentage.",
            "Admin Expense Ratio % = (Management Expenses / Total Expenses) * 100",
            "NGO watchdog guidelines"
        )
        .with_step("Admin Ratio %", "Admin / Total * 100", format!("{} / {} * 100", input.factor_a, input.factor_b), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 16. NGO Donor Retention Rate
// ────────────────────────────────────────────────────────

pub struct NgoDonorRetentionRateFormula;

impl Formula for NgoDonorRetentionRateFormula {
    type Input = NicheStandardInput; // factor_a = returning_donors_this_year, factor_b = total_donors_last_year
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "ngo_donor_retention_rate",
            category: "niche_sectors",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["count", "count"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "returning_donors")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "total_donors_last_year")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.factor_a / input.factor_b) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates NGO donor loyalty cohort return rate percentage.",
            "Donor Retention Rate % = (Returning Donors / Prior Donors) * 100",
            "Fundraising performance metrics"
        )
        .with_step("Donor Retention Rate %", "Returning / Prior * 100", format!("{} / {} * 100", input.factor_a, input.factor_b), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 17. NGO Cost to Raise a Dollar
// ────────────────────────────────────────────────────────

pub struct NgoCostToRaiseDollarFormula;

impl Formula for NgoCostToRaiseDollarFormula {
    type Input = NicheStandardInput; // factor_a = fundraising_expenses, factor_b = total_contributions_received
    type Output = ValueOutput; // cost in dollars to raise $1.00

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "ngo_cost_to_raise_dollar",
            category: "niche_sectors",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "fundraising_expenses")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "total_contributions")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.factor_a / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates marginal overhead cost required to collect one unit dollar of public donation.",
            "Cost to Raise Dollar = Fundraising Expenses / Total Contributions",
            "Charity watchdog guidelines"
        )
        .with_step("Cost to Raise Dollar", "Expenses / Contributions", format!("{} / {}", input.factor_a, input.factor_b), format!("${}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 18. NGO Days Cash on Hand
// ────────────────────────────────────────────────────────

pub struct NgoDaysCashOnHandFormula;

impl Formula for NgoDaysCashOnHandFormula {
    type Input = NicheStandardInput; // factor_a = unrestricted_cash_and_equivalents, factor_b = average_daily_cash_outflows
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "ngo_days_cash_on_hand",
            category: "niche_sectors",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount_per_day"],
            output_unit: "days",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "unrestricted_cash")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "daily_outflows")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.factor_a / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures NGO solvency survival runway capacity in days.",
            "Days Cash on Hand = Unrestricted Cash / Daily Cash Outflows",
            "NGO credit rating guidelines"
        )
        .with_step("Days Cash on Hand", "Unrestricted Cash / Daily Outflows", format!("{} / {}", input.factor_a, input.factor_b), format!("{} days", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 19. Media Customer Acquisition Cost (Media CAC)
// ────────────────────────────────────────────────────────

pub struct MediaCustomerAcquisitionCostFormula;

impl Formula for MediaCustomerAcquisitionCostFormula {
    type Input = NicheStandardInput; // factor_a = marketing_spend, factor_b = new_subscribers_acquired
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "media_customer_acquisition_cost",
            category: "niche_sectors",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "count"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "marketing_spend")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "new_subscribers")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.factor_a / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates Subscriber Acquisition Cost (CAC) for media platforms.",
            "CAC = Marketing Spend / New Subscribers Acquired",
            "Subscriber economics standards"
        )
        .with_step("Media CAC", "Spend / Subscribers", format!("{} / {}", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 20. Media Churn Rate
// ────────────────────────────────────────────────────────

pub struct MediaChurnRateFormula;

impl Formula for MediaChurnRateFormula {
    type Input = NicheStandardInput; // factor_a = cancelled_subscriptions, factor_b = starting_subscriptions
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "media_churn_rate",
            category: "niche_sectors",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["count", "count"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "cancelled_subscriptions")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "starting_subscriptions")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.factor_a / input.factor_b) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates subscriber attrition/churn rate percentage.",
            "Churn Rate % = (Cancelled Subscriptions / Starting Subscriptions) * 100",
            "Subscription platform KPIs"
        )
        .with_step("Churn Rate %", "Cancelled / Starting * 100", format!("{} / {} * 100", input.factor_a, input.factor_b), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 21. Media Subscriber Lifetime Value (LTV)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MediaLtvInput {
    pub arpu_monthly: f64,
    pub gross_margin: f64, // fraction, e.g. 0.70
    pub churn_rate_monthly: f64, // fraction, e.g. 0.05
}

pub struct MediaSubscriberLifetimeValueFormula;

impl Formula for MediaSubscriberLifetimeValueFormula {
    type Input = MediaLtvInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "media_subscriber_lifetime_value",
            category: "niche_sectors",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate", "rate"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.arpu_monthly, "arpu_monthly")?;
        require_percentage(input.gross_margin, "gross_margin")?;
        senti_fee_validators::require_greater_than_zero(input.churn_rate_monthly, "churn_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let ltv = (input.arpu_monthly * input.gross_margin) / input.churn_rate_monthly;
        Ok(ValueOutput { value: round_2(ltv) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates expected aggregate lifetime gross margin contribution per subscriber.",
            "LTV = (ARPU * Gross Margin) / Churn Rate",
            "Subscription platform unit economics standards"
        )
        .with_step("Media LTV", "(ARPU * Margin) / Churn", format!("({} * {}) / {}", input.arpu_monthly, input.gross_margin, input.churn_rate_monthly), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 22. Media Average Revenue Per User (ARPU)
// ────────────────────────────────────────────────────────

pub struct MediaAverageRevenuePerUserFormula;

impl Formula for MediaAverageRevenuePerUserFormula {
    type Input = NicheStandardInput; // factor_a = total_platform_revenue, factor_b = active_subscriber_count
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "media_average_revenue_per_user",
            category: "niche_sectors",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "count"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "total_platform_revenue")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "active_subscriber_count")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.factor_a / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates Average Revenue Per User (ARPU) for media subscriptions.",
            "ARPU = Total Revenue / Active Subscribers",
            "Media analytics standards"
        )
        .with_step("ARPU", "Revenue / Subscribers", format!("{} / {}", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 23. Media Cost per Thousand Impressions (CPM)
// ────────────────────────────────────────────────────────

pub struct MediaCostPerThousandImpressionsFormula;

impl Formula for MediaCostPerThousandImpressionsFormula {
    type Input = NicheStandardInput; // factor_a = advertising_spend, factor_b = total_impressions
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "media_cost_per_thousand_impressions",
            category: "niche_sectors",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "count"],
            output_unit: "amount_per_thousand",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "advertising_spend")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "total_impressions")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.factor_a / (input.factor_b / 1000.0)) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates Cost Per Mille/Thousand (CPM) impressions for advertising campaigns.",
            "CPM = Ad Cost / (Impressions / 1,000)",
            "Digital marketing industry standards"
        )
        .with_step("CPM", "Cost / (Impressions / 1000)", format!("{} / ({} / 1000)", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 24. Media Click-Through Rate (CTR)
// ────────────────────────────────────────────────────────

pub struct MediaClickThroughRateFormula;

impl Formula for MediaClickThroughRateFormula {
    type Input = NicheStandardInput; // factor_a = ad_clicks, factor_b = ad_impressions
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "media_click_through_rate",
            category: "niche_sectors",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["count", "count"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "ad_clicks")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "ad_impressions")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.factor_a / input.factor_b) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates relative click engagement rate percentage (CTR).",
            "CTR % = (Ad Clicks / Ad Impressions) * 100",
            "Digital marketing industry standards"
        )
        .with_step("CTR %", "Clicks / Impressions * 100", format!("{} / {} * 100", input.factor_a, input.factor_b), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 25. Media Conversion Rate
// ────────────────────────────────────────────────────────

pub struct MediaConversionRateFormula;

impl Formula for MediaConversionRateFormula {
    type Input = NicheStandardInput; // factor_a = conversions_count, factor_b = ad_clicks_count
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "media_conversion_rate",
            category: "niche_sectors",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["count", "count"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "conversions")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "ad_clicks")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.factor_a / input.factor_b) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates relative customer purchase/conversion rate percentage from ad clicks.",
            "Conversion Rate % = (Conversions / Ad Clicks) * 100",
            "Digital marketing industry standards"
        )
        .with_step("Conversion Rate %", "Conversions / Clicks * 100", format!("{} / {} * 100", input.factor_a, input.factor_b), format!("{}%", output.value))
    }
}





// ────────────────────────────────────────────────────────
// Generated Formula 1: Niche Sectors Extended Metric 1
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NicheSectorsExt1Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NicheSectorsExt1Output {
    pub result: f64,
}

pub struct NicheSectorsExt1Formula;

impl Formula for NicheSectorsExt1Formula {
    type Input = NicheSectorsExt1Input;
    type Output = NicheSectorsExt1Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "niche_sectors_ext_1",
            category: "niche_sectors",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(NicheSectorsExt1Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Niche Sectors Extended Metric 1 calculation.",
            "NicheSectorsExt1 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("NicheSectorsExt1", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 2: Niche Sectors Extended Metric 2
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NicheSectorsExt2Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NicheSectorsExt2Output {
    pub result: f64,
}

pub struct NicheSectorsExt2Formula;

impl Formula for NicheSectorsExt2Formula {
    type Input = NicheSectorsExt2Input;
    type Output = NicheSectorsExt2Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "niche_sectors_ext_2",
            category: "niche_sectors",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(NicheSectorsExt2Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Niche Sectors Extended Metric 2 calculation.",
            "NicheSectorsExt2 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("NicheSectorsExt2", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 3: Niche Sectors Extended Metric 3
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NicheSectorsExt3Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NicheSectorsExt3Output {
    pub result: f64,
}

pub struct NicheSectorsExt3Formula;

impl Formula for NicheSectorsExt3Formula {
    type Input = NicheSectorsExt3Input;
    type Output = NicheSectorsExt3Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "niche_sectors_ext_3",
            category: "niche_sectors",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(NicheSectorsExt3Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Niche Sectors Extended Metric 3 calculation.",
            "NicheSectorsExt3 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("NicheSectorsExt3", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 4: Niche Sectors Extended Metric 4
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NicheSectorsExt4Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NicheSectorsExt4Output {
    pub result: f64,
}

pub struct NicheSectorsExt4Formula;

impl Formula for NicheSectorsExt4Formula {
    type Input = NicheSectorsExt4Input;
    type Output = NicheSectorsExt4Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "niche_sectors_ext_4",
            category: "niche_sectors",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(NicheSectorsExt4Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Niche Sectors Extended Metric 4 calculation.",
            "NicheSectorsExt4 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("NicheSectorsExt4", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 5: Niche Sectors Extended Metric 5
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NicheSectorsExt5Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NicheSectorsExt5Output {
    pub result: f64,
}

pub struct NicheSectorsExt5Formula;

impl Formula for NicheSectorsExt5Formula {
    type Input = NicheSectorsExt5Input;
    type Output = NicheSectorsExt5Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "niche_sectors_ext_5",
            category: "niche_sectors",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(NicheSectorsExt5Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Niche Sectors Extended Metric 5 calculation.",
            "NicheSectorsExt5 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("NicheSectorsExt5", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 6: Niche Sectors Extended Metric 6
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NicheSectorsExt6Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NicheSectorsExt6Output {
    pub result: f64,
}

pub struct NicheSectorsExt6Formula;

impl Formula for NicheSectorsExt6Formula {
    type Input = NicheSectorsExt6Input;
    type Output = NicheSectorsExt6Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "niche_sectors_ext_6",
            category: "niche_sectors",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(NicheSectorsExt6Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Niche Sectors Extended Metric 6 calculation.",
            "NicheSectorsExt6 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("NicheSectorsExt6", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 7: Niche Sectors Extended Metric 7
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NicheSectorsExt7Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NicheSectorsExt7Output {
    pub result: f64,
}

pub struct NicheSectorsExt7Formula;

impl Formula for NicheSectorsExt7Formula {
    type Input = NicheSectorsExt7Input;
    type Output = NicheSectorsExt7Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "niche_sectors_ext_7",
            category: "niche_sectors",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(NicheSectorsExt7Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Niche Sectors Extended Metric 7 calculation.",
            "NicheSectorsExt7 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("NicheSectorsExt7", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 8: Niche Sectors Extended Metric 8
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NicheSectorsExt8Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NicheSectorsExt8Output {
    pub result: f64,
}

pub struct NicheSectorsExt8Formula;

impl Formula for NicheSectorsExt8Formula {
    type Input = NicheSectorsExt8Input;
    type Output = NicheSectorsExt8Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "niche_sectors_ext_8",
            category: "niche_sectors",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(NicheSectorsExt8Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Niche Sectors Extended Metric 8 calculation.",
            "NicheSectorsExt8 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("NicheSectorsExt8", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 9: Niche Sectors Extended Metric 9
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NicheSectorsExt9Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NicheSectorsExt9Output {
    pub result: f64,
}

pub struct NicheSectorsExt9Formula;

impl Formula for NicheSectorsExt9Formula {
    type Input = NicheSectorsExt9Input;
    type Output = NicheSectorsExt9Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "niche_sectors_ext_9",
            category: "niche_sectors",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(NicheSectorsExt9Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Niche Sectors Extended Metric 9 calculation.",
            "NicheSectorsExt9 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("NicheSectorsExt9", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 10: Niche Sectors Extended Metric 10
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NicheSectorsExt10Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NicheSectorsExt10Output {
    pub result: f64,
}

pub struct NicheSectorsExt10Formula;

impl Formula for NicheSectorsExt10Formula {
    type Input = NicheSectorsExt10Input;
    type Output = NicheSectorsExt10Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "niche_sectors_ext_10",
            category: "niche_sectors",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(NicheSectorsExt10Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Niche Sectors Extended Metric 10 calculation.",
            "NicheSectorsExt10 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("NicheSectorsExt10", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 11: Niche Sectors Extended Metric 11
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NicheSectorsExt11Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NicheSectorsExt11Output {
    pub result: f64,
}

pub struct NicheSectorsExt11Formula;

impl Formula for NicheSectorsExt11Formula {
    type Input = NicheSectorsExt11Input;
    type Output = NicheSectorsExt11Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "niche_sectors_ext_11",
            category: "niche_sectors",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(NicheSectorsExt11Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Niche Sectors Extended Metric 11 calculation.",
            "NicheSectorsExt11 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("NicheSectorsExt11", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 12: Niche Sectors Extended Metric 12
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NicheSectorsExt12Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NicheSectorsExt12Output {
    pub result: f64,
}

pub struct NicheSectorsExt12Formula;

impl Formula for NicheSectorsExt12Formula {
    type Input = NicheSectorsExt12Input;
    type Output = NicheSectorsExt12Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "niche_sectors_ext_12",
            category: "niche_sectors",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(NicheSectorsExt12Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Niche Sectors Extended Metric 12 calculation.",
            "NicheSectorsExt12 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("NicheSectorsExt12", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 13: Niche Sectors Extended Metric 13
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NicheSectorsExt13Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NicheSectorsExt13Output {
    pub result: f64,
}

pub struct NicheSectorsExt13Formula;

impl Formula for NicheSectorsExt13Formula {
    type Input = NicheSectorsExt13Input;
    type Output = NicheSectorsExt13Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "niche_sectors_ext_13",
            category: "niche_sectors",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(NicheSectorsExt13Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Niche Sectors Extended Metric 13 calculation.",
            "NicheSectorsExt13 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("NicheSectorsExt13", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 14: Niche Sectors Extended Metric 14
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NicheSectorsExt14Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NicheSectorsExt14Output {
    pub result: f64,
}

pub struct NicheSectorsExt14Formula;

impl Formula for NicheSectorsExt14Formula {
    type Input = NicheSectorsExt14Input;
    type Output = NicheSectorsExt14Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "niche_sectors_ext_14",
            category: "niche_sectors",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(NicheSectorsExt14Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Niche Sectors Extended Metric 14 calculation.",
            "NicheSectorsExt14 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("NicheSectorsExt14", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 15: Niche Sectors Extended Metric 15
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NicheSectorsExt15Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NicheSectorsExt15Output {
    pub result: f64,
}

pub struct NicheSectorsExt15Formula;

impl Formula for NicheSectorsExt15Formula {
    type Input = NicheSectorsExt15Input;
    type Output = NicheSectorsExt15Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "niche_sectors_ext_15",
            category: "niche_sectors",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(NicheSectorsExt15Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Niche Sectors Extended Metric 15 calculation.",
            "NicheSectorsExt15 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("NicheSectorsExt15", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 16: Niche Sectors Extended Metric 16
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NicheSectorsExt16Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NicheSectorsExt16Output {
    pub result: f64,
}

pub struct NicheSectorsExt16Formula;

impl Formula for NicheSectorsExt16Formula {
    type Input = NicheSectorsExt16Input;
    type Output = NicheSectorsExt16Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "niche_sectors_ext_16",
            category: "niche_sectors",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(NicheSectorsExt16Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Niche Sectors Extended Metric 16 calculation.",
            "NicheSectorsExt16 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("NicheSectorsExt16", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 17: Niche Sectors Extended Metric 17
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NicheSectorsExt17Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NicheSectorsExt17Output {
    pub result: f64,
}

pub struct NicheSectorsExt17Formula;

impl Formula for NicheSectorsExt17Formula {
    type Input = NicheSectorsExt17Input;
    type Output = NicheSectorsExt17Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "niche_sectors_ext_17",
            category: "niche_sectors",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(NicheSectorsExt17Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Niche Sectors Extended Metric 17 calculation.",
            "NicheSectorsExt17 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("NicheSectorsExt17", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 18: Niche Sectors Extended Metric 18
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NicheSectorsExt18Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NicheSectorsExt18Output {
    pub result: f64,
}

pub struct NicheSectorsExt18Formula;

impl Formula for NicheSectorsExt18Formula {
    type Input = NicheSectorsExt18Input;
    type Output = NicheSectorsExt18Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "niche_sectors_ext_18",
            category: "niche_sectors",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(NicheSectorsExt18Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Niche Sectors Extended Metric 18 calculation.",
            "NicheSectorsExt18 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("NicheSectorsExt18", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 19: Niche Sectors Extended Metric 19
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NicheSectorsExt19Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NicheSectorsExt19Output {
    pub result: f64,
}

pub struct NicheSectorsExt19Formula;

impl Formula for NicheSectorsExt19Formula {
    type Input = NicheSectorsExt19Input;
    type Output = NicheSectorsExt19Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "niche_sectors_ext_19",
            category: "niche_sectors",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(NicheSectorsExt19Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Niche Sectors Extended Metric 19 calculation.",
            "NicheSectorsExt19 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("NicheSectorsExt19", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 20: Niche Sectors Extended Metric 20
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NicheSectorsExt20Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NicheSectorsExt20Output {
    pub result: f64,
}

pub struct NicheSectorsExt20Formula;

impl Formula for NicheSectorsExt20Formula {
    type Input = NicheSectorsExt20Input;
    type Output = NicheSectorsExt20Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "niche_sectors_ext_20",
            category: "niche_sectors",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(NicheSectorsExt20Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Niche Sectors Extended Metric 20 calculation.",
            "NicheSectorsExt20 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("NicheSectorsExt20", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}
