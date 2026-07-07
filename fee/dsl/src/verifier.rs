use crate::parser::DslFormula;
use senti_fee_engine::Jurisdiction;
use chrono::NaiveDate;
use semver::Version;
use regex::Regex;
use anyhow::{anyhow, Result, Context};

pub struct StaticVerifier;

impl StaticVerifier {
    pub fn verify(formula: &DslFormula) -> Result<()> {
        Self::verify_metadata(formula)?;
        Self::verify_units(formula)?;
        Self::verify_dependencies(formula)?;
        Self::verify_outputs_and_cycles(formula)?;
        Ok(())
    }

    fn verify_metadata(formula: &DslFormula) -> Result<()> {
        // 1. ID checks
        if formula.id.trim().is_empty() {
            return Err(anyhow!("Formula ID cannot be empty"));
        }
        let id_regex = Regex::new(r"^[a-zA-Z0-9_-]+$")?;
        if !id_regex.is_match(&formula.id) {
            return Err(anyhow!(
                "Formula ID '{}' is invalid. It must contain only alphanumeric characters, underscores, or hyphens.",
                formula.id
            ));
        }

        // 2. Category checks
        if formula.category.trim().is_empty() {
            return Err(anyhow!("Formula category cannot be empty"));
        }

        // 3. Jurisdiction checks
        // Let's verify that the jurisdiction matches one of the known values
        let parsed_jurisdiction = match formula.jurisdiction.as_str() {
            "Global" => Ok(Jurisdiction::Global),
            "Kenya" => Ok(Jurisdiction::Kenya),
            "Uganda" => Ok(Jurisdiction::Uganda),
            "Tanzania" => Ok(Jurisdiction::Tanzania),
            "Rwanda" => Ok(Jurisdiction::Rwanda),
            "Ethiopia" => Ok(Jurisdiction::Ethiopia),
            "Nigeria" => Ok(Jurisdiction::Nigeria),
            "SouthAfrica" | "South Africa" => Ok(Jurisdiction::SouthAfrica),
            _ => Err(anyhow!(
                "Unknown jurisdiction '{}'. Allowed values: Global, Kenya, Uganda, Tanzania, Rwanda, Ethiopia, Nigeria, SouthAfrica",
                formula.jurisdiction
            )),
        };
        parsed_jurisdiction?;

        // 4. Version checks (SemVer validation)
        Version::parse(&formula.version)
            .map_err(|e| anyhow!("Invalid semver version '{}': {}", formula.version, e))?;

        // 5. Effective date checks
        if let Some(ref date_str) = formula.effective_date {
            NaiveDate::parse_from_str(date_str, "%Y-%m-%d")
                .map_err(|e| anyhow!("Invalid effective_date '{}': must be in YYYY-MM-DD format. Error: {}", date_str, e))?;
        }

        Ok(())
    }

    fn verify_units(formula: &DslFormula) -> Result<()> {
        // Ensure inputs use units defined in input_units
        for (name, input) in &formula.inputs {
            if !formula.input_units.contains(&input.unit) {
                return Err(anyhow!(
                    "Input field '{}' uses unit '{}', which is not declared in input_units {:?}",
                    name,
                    input.unit,
                    formula.input_units
                ));
            }
        }

        // Check output unit is present and non-empty
        if formula.output_unit.trim().is_empty() {
            return Err(anyhow!("output_unit cannot be empty"));
        }

        Ok(())
    }

    fn verify_dependencies(formula: &DslFormula) -> Result<()> {
        // A formula cannot depend on itself
        if formula.requires.contains(&formula.id) {
            return Err(anyhow!(
                "Circular dependency error: Formula '{}' cannot require itself in 'requires' list.",
                formula.id
            ));
        }
        Ok(())
    }

    fn verify_outputs_and_cycles(formula: &DslFormula) -> Result<()> {
        if formula.outputs.is_empty() {
            return Err(anyhow!("Formula must define at least one output field"));
        }

        // Check for self-referential or forward dependencies in outputs.
        // Since expressions are computed in the order declared in outputs,
        // an output cannot reference itself or any output declared after it.
        for i in 0..formula.outputs.len() {
            let current = &formula.outputs[i];
            
            if current.name.trim().is_empty() {
                return Err(anyhow!("Output name at index {} cannot be empty", i));
            }

            for j in i..formula.outputs.len() {
                let target = &formula.outputs[j];
                
                if Self::is_word_referenced_excluding_input(&current.expr, &target.name)? {
                    if i == j {
                        return Err(anyhow!(
                            "Circular reference: Output variable '{}' references itself in its expression: '{}'",
                            current.name,
                            current.expr
                        ));
                    } else {
                        return Err(anyhow!(
                            "Ordering violation: Output variable '{}' references '{}' in its expression, but '{}' is defined later at index {}.",
                            current.name,
                            target.name,
                            target.name,
                            j
                        ));
                    }
                }
            }
        }

        Ok(())
    }

    fn is_word_referenced_excluding_input(expr: &str, var_name: &str) -> Result<bool> {
        let pattern = format!(r"\b{}\b", regex::escape(var_name));
        let re = Regex::new(&pattern)
            .with_context(|| format!("Failed to build regex for output dependency check on '{}'", var_name))?;
        
        for mat in re.find_iter(expr) {
            let start = mat.start();
            if start >= 6 && &expr[start - 6..start] == "input." {
                // Preceded by "input.", so it's a field access on input struct, not output variable reference
                continue;
            }
            return Ok(true);
        }
        Ok(false)
    }
}

