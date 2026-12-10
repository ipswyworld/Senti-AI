// fee/wasm/src/lib.rs
// Senti Fee Calculator Client-Side WASM Library

use wasm_bindgen::prelude::*;
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize)]
pub struct LoanInput {
    pub principal:       f64,
    pub annual_rate_pct: f64,
    pub term_months:     u32,
}

#[derive(Serialize, Deserialize)]
pub struct LoanResult {
    pub monthly_payment: f64,
    pub total_interest:  f64,
    pub total_repayment: f64,
    pub explanation:     String,
}

#[wasm_bindgen]
pub fn calculate_loan_emi(input: JsValue) -> Result<JsValue, JsValue> {
    #[cfg(feature = "console_error_panic_hook")]
    console_error_panic_hook::set_once();

    let loan_in: LoanInput = serde_wasm_bindgen::from_value(input)
        .map_err(|e| JsValue::from_str(&format!("Invalid input structure: {}", e)))?;

    if loan_in.principal <= 0.0 {
        return Err(JsValue::from_str("Principal must be greater than 0"));
    }
    if loan_in.annual_rate_pct < 0.0 {
        return Err(JsValue::from_str("Annual interest rate cannot be negative"));
    }
    if loan_in.term_months == 0 {
        return Err(JsValue::from_str("Term months must be greater than 0"));
    }

    let p = loan_in.principal;
    let n = loan_in.term_months as f64;
    
    let (monthly_payment, total_repayment, total_interest) = if loan_in.annual_rate_pct == 0.0 {
        let m = p / n;
        let total_rep = p;
        let total_int = 0.0;
        (m, total_rep, total_int)
    } else {
        let r = loan_in.annual_rate_pct / 12.0 / 100.0;
        let factor = (1.0 + r).powf(n);
        let m = p * r * factor / (factor - 1.0);
        let total_rep = m * n;
        let total_int = total_rep - p;
        (m, total_rep, total_int)
    };

    let rounded_payment = (monthly_payment * 100.0).round() / 100.0;
    let rounded_repayment = (total_repayment * 100.0).round() / 100.0;
    let rounded_interest = (total_interest * 100.0).round() / 100.0;

    let explanation = format!(
        "Loan EMI calculated using reducing-balance formula. Principal: KES {:.2}, Annual Rate: {:.2}%, Term: {} months. Monthly payment is KES {:.2}. Total repayment over the loan term is KES {:.2} (consisting of KES {:.2} principal and KES {:.2} total interest).",
        p, loan_in.annual_rate_pct, loan_in.term_months, rounded_payment, rounded_repayment, p, rounded_interest
    );

    let result = LoanResult {
        monthly_payment: rounded_payment,
        total_interest:  rounded_interest,
        total_repayment: rounded_repayment,
        explanation,
    };

    serde_wasm_bindgen::to_value(&result)
        .map_err(|e| JsValue::from_str(&format!("Serialization failed: {}", e)))
}

#[wasm_bindgen]
pub fn calculate_paye_kenya(gross_salary: f64) -> Result<JsValue, JsValue> {
    fee::engine::init_formulas();
    
    let formula = fee::registry::get("paye_kenya")
        .ok_or_else(|| JsValue::from_str("paye_kenya formula not found in registry"))?;
        
    let input = serde_json::json!({
        "gross_salary": gross_salary,
        "effective_date": serde_json::Value::Null
    });
    
    formula.validate_json(&input)
        .map_err(|e| JsValue::from_str(&format!("Validation failed: {}", e)))?;
        
    let output = formula.compute_json(&input)
        .map_err(|e| JsValue::from_str(&format!("Computation failed: {:?}", e)))?;
        
    serde_wasm_bindgen::to_value(&output)
        .map_err(|e| JsValue::from_str(&format!("Serialization failed: {}", e)))
}

#[wasm_bindgen]
pub fn calculate_vat_kenya(amount: f64) -> Result<JsValue, JsValue> {
    fee::engine::init_formulas();
    
    let formula = fee::registry::get("vat_kenya")
        .ok_or_else(|| JsValue::from_str("vat_kenya formula not found in registry"))?;
        
    let input = serde_json::json!({
        "amount": amount,
        "effective_date": serde_json::Value::Null
    });
    
    formula.validate_json(&input)
        .map_err(|e| JsValue::from_str(&format!("Validation failed: {}", e)))?;
        
    let output = formula.compute_json(&input)
        .map_err(|e| JsValue::from_str(&format!("Computation failed: {:?}", e)))?;
        
    serde_wasm_bindgen::to_value(&output)
        .map_err(|e| JsValue::from_str(&format!("Serialization failed: {}", e)))
}

#[wasm_bindgen]
pub fn calculate_nssf_kenya(gross_salary: f64) -> Result<JsValue, JsValue> {
    fee::engine::init_formulas();
    
    let formula = fee::registry::get("nssf_kenya")
        .ok_or_else(|| JsValue::from_str("nssf_kenya formula not found in registry"))?;
        
    let input = serde_json::json!({
        "gross_salary": gross_salary,
        "effective_date": serde_json::Value::Null
    });
    
    formula.validate_json(&input)
        .map_err(|e| JsValue::from_str(&format!("Validation failed: {}", e)))?;
        
    let output = formula.compute_json(&input)
        .map_err(|e| JsValue::from_str(&format!("Computation failed: {:?}", e)))?;
        
    serde_wasm_bindgen::to_value(&output)
        .map_err(|e| JsValue::from_str(&format!("Serialization failed: {}", e)))
}

#[wasm_bindgen]
pub fn calculate_housing_levy_kenya(gross_salary: f64) -> Result<JsValue, JsValue> {
    // wasm32 has no reliable clock: use the newest rule version held (was a fixed 2025-01-01).
    let date = senti_fee_jurisdiction::latest_version_start(senti_fee_engine::Jurisdiction::Kenya)
        .ok_or_else(|| JsValue::from_str("NO_RULE: no Kenya rules held"))?;
    let rules = senti_fee_jurisdiction::get_rules(senti_fee_engine::Jurisdiction::Kenya, date)
        .map_err(|e| JsValue::from_str(&format!("Failed to retrieve rules: {:?}", e)))?;
    let levy = (gross_salary * rules.housing_levy_rate * 100.0).round() / 100.0;
    
    #[derive(Serialize)]
    struct LevyResult {
        gross_salary: f64,
        levy_rate: f64,
        employee_levy: f64,
        employer_levy: f64,
    }
    
    let res = LevyResult {
        gross_salary,
        levy_rate: rules.housing_levy_rate,
        employee_levy: levy,
        employer_levy: levy,
    };
    
    serde_wasm_bindgen::to_value(&res)
        .map_err(|e| JsValue::from_str(&format!("Serialization failed: {}", e)))
}

#[wasm_bindgen]
pub fn execute_formula_by_id(formula_id: &str, input_json: JsValue) -> Result<JsValue, JsValue> {
    fee::engine::init_formulas();
    
    let formula = fee::registry::get(formula_id)
        .ok_or_else(|| JsValue::from_str(&format!("Formula '{}' not found in registry", formula_id)))?;
        
    let input_val: serde_json::Value = serde_wasm_bindgen::from_value(input_json)
        .map_err(|e| JsValue::from_str(&format!("Invalid JSON input structure: {}", e)))?;
        
    formula.validate_json(&input_val)
        .map_err(|e| JsValue::from_str(&format!("Validation error: {}", e)))?;
        
    let output_val = formula.compute_json(&input_val)
        .map_err(|e| JsValue::from_str(&format!("Computation error: {:?}", e)))?;
        
    let explanation = formula.explain_json(&input_val, &output_val);
    
    #[derive(Serialize)]
    struct CombinedResult {
        output: serde_json::Value,
        explanation: senti_fee_engine::Explanation,
    }
    
    let res = CombinedResult {
        output: output_val,
        explanation,
    };
    
    serde_wasm_bindgen::to_value(&res)
        .map_err(|e| JsValue::from_str(&format!("Failed to serialize result structure: {}", e)))
}

#[wasm_bindgen]
pub fn list_registered_formulas() -> Result<JsValue, JsValue> {
    fee::engine::init_formulas();
    
    #[derive(Serialize)]
    struct FormulaMeta {
        id: String,
        category: String,
        version: String,
        deterministic: bool,
    }
    
    let list = fee::registry::list_all();
    let meta_list: Vec<FormulaMeta> = list.iter().map(|f| {
        let m = f.metadata();
        FormulaMeta {
            id: m.id.to_string(),
            category: m.category.to_string(),
            version: m.version.to_string(),
            deterministic: m.deterministic,
        }
    }).collect();
    
    serde_wasm_bindgen::to_value(&meta_list)
        .map_err(|e| JsValue::from_str(&format!("Serialization failed: {}", e)))
}
