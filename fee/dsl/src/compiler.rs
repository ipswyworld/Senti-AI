use crate::parser::{DslFormula, DslValidator, ParameterizedValidator};
use heck::ToPascalCase;
use anyhow::Result;

pub struct Compiler;

impl Compiler {
    pub fn compile(formula: &DslFormula) -> Result<String> {
        let struct_prefix = formula
            .struct_prefix
            .clone()
            .unwrap_or_else(|| formula.id.to_pascal_case());

        let doc_comments = Self::generate_doc_comments(formula)?;
        let imports = Self::generate_imports()?;
        let input_struct = Self::generate_input_struct(&struct_prefix, formula)?;
        let output_struct = Self::generate_output_struct(&struct_prefix, formula)?;
        let formula_struct = Self::generate_formula_struct(&struct_prefix)?;
        let formula_impl = Self::generate_formula_impl(&struct_prefix, formula)?;

        let code = format!(
            "pub mod {} {{\n{}\n{}\n{}\n{}\n{}\n{}\n}}",
            formula.id, doc_comments, imports, input_struct, output_struct, formula_struct, formula_impl
        );

        Ok(code)
    }

    fn generate_doc_comments(formula: &DslFormula) -> Result<String> {
        let mut doc = String::new();
        doc.push_str(&format!("//! # Formula: {}\n//!\n", formula.doc.summary));
        doc.push_str("//! ## Mathematical Specification\n");
        for line in formula.doc.mathematical_specification.lines() {
            doc.push_str(&format!("//! {}\n", line));
        }
        doc.push_str("//!\n//! ## Source / Regulatory Basis\n");
        doc.push_str(&format!("//! {}\n//!\n", formula.doc.regulatory_basis));
        doc.push_str("//! ## Category\n");
        doc.push_str(&format!("//! {}\n//!\n", formula.category));
        doc.push_str("//! ## Jurisdiction\n");
        doc.push_str(&format!("//! {}\n//!\n", formula.jurisdiction));
        doc.push_str("//! ## Precision & Rounding\n");
        doc.push_str(&format!("//! {}\n//!\n", formula.doc.precision_rounding));
        doc.push_str("//! ## Currency Handling\n");
        doc.push_str(&format!("//! {}\n//!\n", formula.doc.currency_handling));
        doc.push_str("//! ## Edge Cases\n");
        for edge in &formula.doc.edge_cases {
            doc.push_str(&format!("//! - {}\n", edge));
        }
        doc.push_str("//!\n//! ## Why This Implementation Is Correct\n");
        doc.push_str(&format!("//! {}\n", formula.doc.why_correct));

        Ok(doc)
    }

    fn generate_imports() -> Result<String> {
        Ok(r#"#[allow(unused_imports)]
use std::collections::HashMap;
#[allow(unused_imports)]
use serde::{Serialize, Deserialize};
#[allow(unused_imports)]
use senti_fee_engine::{Formula, FormulaMetadata, ValidationError, ComputeError, Explanation, Jurisdiction};
#[allow(unused_imports)]
use chrono::NaiveDate;
"#
        .to_string())
    }

    fn generate_input_struct(prefix: &str, formula: &DslFormula) -> Result<String> {
        let mut fields = Vec::new();
        // Sort keys to ensure deterministic generated code
        let mut input_names: Vec<&String> = formula.inputs.keys().collect();
        input_names.sort();

        for name in input_names {
            let input = &formula.inputs[name];
            fields.push(format!("    pub {}: {},", name, input.r#type));
        }

        let code = format!(
            r#"#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct {}Input {{
{}
}}
"#,
            prefix,
            fields.join("\n")
        );
        Ok(code)
    }

    fn generate_output_struct(prefix: &str, formula: &DslFormula) -> Result<String> {
        let mut fields = Vec::new();
        for output in &formula.outputs {
            fields.push(format!("    pub {}: {},", output.name, output.r#type));
        }

        let code = format!(
            r#"#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct {}Output {{
{}
}}
"#,
            prefix,
            fields.join("\n")
        );
        Ok(code)
    }

    fn generate_formula_struct(prefix: &str) -> Result<String> {
        Ok(format!(
            r#"pub struct {}Formula;
"#,
            prefix
        ))
    }

    fn generate_formula_impl(prefix: &str, formula: &DslFormula) -> Result<String> {
        // Metadata construction
        let jur_variant = match formula.jurisdiction.as_str() {
            "Global" => "Jurisdiction::Global",
            "Kenya" => "Jurisdiction::Kenya",
            "Uganda" => "Jurisdiction::Uganda",
            "Tanzania" => "Jurisdiction::Tanzania",
            "Rwanda" => "Jurisdiction::Rwanda",
            "Ethiopia" => "Jurisdiction::Ethiopia",
            "Nigeria" => "Jurisdiction::Nigeria",
            "SouthAfrica" | "South Africa" => "Jurisdiction::SouthAfrica",
            _ => "Jurisdiction::Global",
        };

        let effective_date_expr = match &formula.effective_date {
            Some(date) => {
                let parts: Vec<&str> = date.split('-').collect();
                if parts.len() == 3 {
                    format!(
                        "NaiveDate::from_ymd_opt({}, {}, {})",
                        parts[0], parts[1], parts[2]
                    )
                } else {
                    "None".to_string()
                }
            }
            None => "None".to_string(),
        };

        let input_units_literals: Vec<String> = formula
            .input_units
            .iter()
            .map(|u| format!("\"{}\"", u))
            .collect();
        let requires_literals: Vec<String> = formula
            .requires
            .iter()
            .map(|r| format!("\"{}\"", r))
            .collect();

        // Validation generator
        let mut val_statements = Vec::new();
        let mut input_names: Vec<&String> = formula.inputs.keys().collect();
        input_names.sort();

        for name in input_names {
            let input = &formula.inputs[name];
            for validator in &input.validators {
                match validator {
                    DslValidator::Simple(rule) => match rule.as_str() {
                        "non_negative" => {
                            val_statements.push(format!(
                                "        senti_fee_validators::require_non_negative(input.{}, \"{}\")?;",
                                name, name
                            ));
                        }
                        "greater_than_zero" => {
                            val_statements.push(format!(
                                "        senti_fee_validators::require_greater_than_zero(input.{}, \"{}\")?;",
                                name, name
                            ));
                        }
                        "non_empty" => {
                            val_statements.push(format!(
                                "        senti_fee_validators::require_non_empty(&input.{}, \"{}\")?;",
                                name, name
                            ));
                        }
                        "valid_currency" => {
                            val_statements.push(format!(
                                "        senti_fee_validators::require_valid_currency(&input.{}, \"{}\")?;",
                                name, name
                            ));
                        }
                        _ => {}
                    },
                    DslValidator::Parameterized(rule) => match rule {
                        ParameterizedValidator::Range { min, max } => {
                            val_statements.push(format!(
                                "        senti_fee_validators::require_range(input.{}, {}, {}, \"{}\")?;",
                                name, min, max, name
                            ));
                        }
                        ParameterizedValidator::Custom { code } => {
                            val_statements.push(format!("        // Custom validator for {}\n        {}", name, code));
                        }
                    },
                }
            }
        }

        // Add custom validation code
        for custom_code in &formula.custom_validation {
            val_statements.push(format!("        {}", custom_code));
        }

        let val_body = if val_statements.is_empty() {
            "        Ok(())".to_string()
        } else {
            val_statements.join("\n") + "\n        Ok(())"
        };

        // Compute generator
        let mut compute_statements = Vec::new();
        let mut output_assignments = Vec::new();

        for output in &formula.outputs {
            compute_statements.push(format!("        let {} = {};", output.name, output.expr.trim()));
            if let Some(decimals) = output.round {
                let multiplier = 10f64.powi(decimals as i32);
                compute_statements.push(format!(
                    "        let {} = (({} as f64) * {:.1}).round() / {:.1};",
                    output.name, output.name, multiplier, multiplier
                ));
            }
            output_assignments.push(format!("            {},", output.name));
        }

        // Explanation generator
        let mut step_builders = Vec::new();
        for step in &formula.explanation.steps {
            step_builders.push(format!(
                r#"            .with_step(
                "{}",
                "{}",
                {},
                {}
            )"#,
                step.name,
                step.formula,
                step.info_expr.trim(),
                step.value_expr.trim()
            ));
        }

        let explain_body = format!(
            r#"        Explanation::new(
            "{}",
            "{}",
            "{}"
        )
{}"#,
            formula.explanation.description,
            formula.explanation.formula,
            formula.explanation.basis,
            step_builders.join("\n")
        );

        let code = format!(
            r#"impl Formula for {}Formula {{
    type Input = {}Input;
    type Output = {}Output;

    fn metadata(&self) -> FormulaMetadata {{
        FormulaMetadata {{
            id: "{}",
            category: "{}",
            jurisdiction: {},
            version: "{}",
            effective_date: {},
            deterministic: {},
            input_units: &[{}],
            output_unit: "{}",
            requires: &[{}],
        }}
    }}

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {{
{}
    }}

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {{
{}
        Ok({}Output {{
{}
        }})
    }}

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {{
{}
    }}
}}
"#,
            prefix,
            prefix,
            prefix,
            formula.id,
            formula.category,
            jur_variant,
            formula.version,
            effective_date_expr,
            formula.deterministic,
            input_units_literals.join(", "),
            formula.output_unit,
            requires_literals.join(", "),
            val_body,
            compute_statements.join("\n"),
            prefix,
            output_assignments.join("\n"),
            explain_body
        );

        Ok(code)
    }
}
