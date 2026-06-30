use crate::error::CoreError;
use super::schema::{ToolSchema, FieldDef, FieldType, FieldValidation};
use serde_json::Value;

pub struct ToolValidator;

impl ToolValidator {
    pub fn validate_input(schema: &ToolSchema, params: &std::collections::HashMap<String, Value>) -> Result<(), CoreError> {
        for field in &schema.inputs {
            let val = params.get(&field.name);
            if field.required && (val.is_none() || val.unwrap().is_null()) {
                return Err(CoreError::ValidationError {
                    field: field.name.clone(),
                    reason: "Required field is missing or null".to_string(),
                });
            }

            if let Some(v) = val {
                if !v.is_null() {
                    Self::validate_type(&field.name, v, &field.field_type)?;
                    if let Some(validation) = &field.validation {
                        Self::validate_constraints(&field.name, v, &field.field_type, validation)?;
                    }
                }
            }
        }
        Ok(())
    }

    pub fn validate_output(schema: &ToolSchema, data: &Value) -> Result<(), CoreError> {
        // Output can be a single object or list of objects
        match data {
            Value::Object(map) => {
                for field in &schema.outputs {
                    let val = map.get(&field.name);
                    if field.required && (val.is_none() || val.unwrap().is_null()) {
                        return Err(CoreError::ValidationError {
                            field: field.name.clone(),
                            reason: "Required output field is missing or null".to_string(),
                        });
                    }
                    if let Some(v) = val {
                        if !v.is_null() {
                            Self::validate_type(&field.name, v, &field.field_type)?;
                        }
                    }
                }
            }
            Value::Array(list) => {
                for item in list {
                    Self::validate_output(schema, item)?;
                }
            }
            Value::Null => {
                if schema.outputs.iter().any(|f| f.required) {
                    return Err(CoreError::ValidationError {
                        field: "output".to_string(),
                        reason: "Output is null but contains required fields".to_string(),
                    });
                }
            }
            _ => {
                // If it is a primitive, check if we only expect one output
                if schema.outputs.len() == 1 {
                    let field = &schema.outputs[0];
                    Self::validate_type(&field.name, data, &field.field_type)?;
                } else if !schema.outputs.is_empty() {
                    return Err(CoreError::ValidationError {
                        field: "output".to_string(),
                        reason: "Expected object or list of objects for multi-output tool".to_string(),
                    });
                }
            }
        }
        Ok(())
    }

    fn validate_type(name: &str, v: &Value, t: &FieldType) -> Result<(), CoreError> {
        match t {
            FieldType::Number => {
                if !v.is_number() {
                    return Err(CoreError::ValidationError {
                        field: name.to_string(),
                        reason: format!("Expected Number, found {:?}", v),
                    });
                }
            }
            FieldType::String => {
                if !v.is_string() {
                    return Err(CoreError::ValidationError {
                        field: name.to_string(),
                        reason: format!("Expected String, found {:?}", v),
                    });
                }
            }
            FieldType::Boolean => {
                if !v.is_boolean() {
                    return Err(CoreError::ValidationError {
                        field: name.to_string(),
                        reason: format!("Expected Boolean, found {:?}", v),
                    });
                }
            }
            FieldType::List => {
                if !v.is_array() {
                    return Err(CoreError::ValidationError {
                        field: name.to_string(),
                        reason: format!("Expected List, found {:?}", v),
                    });
                }
            }
            FieldType::Object => {
                if !v.is_object() {
                    return Err(CoreError::ValidationError {
                        field: name.to_string(),
                        reason: format!("Expected Object, found {:?}", v),
                    });
                }
            }
            FieldType::Date => {
                if let Some(s) = v.as_str() {
                    // Simple check if it can be parsed as ISO date or general date
                    if chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d").is_err() && 
                       chrono::DateTime::parse_from_rfc3339(s).is_err() {
                        return Err(CoreError::ValidationError {
                            field: name.to_string(),
                            reason: format!("Expected valid Date string (YYYY-MM-DD or RFC3339), found '{}'", s),
                        });
                    }
                } else {
                    return Err(CoreError::ValidationError {
                        field: name.to_string(),
                        reason: format!("Expected Date string, found {:?}", v),
                    });
                }
            }
        }
        Ok(())
    }

    fn validate_constraints(name: &str, v: &Value, t: &FieldType, validation: &FieldValidation) -> Result<(), CoreError> {
        if let FieldType::Number = t {
            if let Some(num) = v.as_f64() {
                if let Some(min) = validation.min {
                    if num < min {
                        return Err(CoreError::ValidationError {
                            field: name.to_string(),
                            reason: format!("Value {} is less than min {}", num, min),
                        });
                    }
                }
                if let Some(max) = validation.max {
                    if num > max {
                        return Err(CoreError::ValidationError {
                            field: name.to_string(),
                            reason: format!("Value {} is greater than max {}", num, max),
                        });
                    }
                }
            }
        }

        if let FieldType::String = t {
            if let Some(s) = v.as_str() {
                if let Some(options) = &validation.options {
                    if !options.contains(&s.to_string()) {
                        return Err(CoreError::ValidationError {
                            field: name.to_string(),
                            reason: format!("Value '{}' is not one of options {:?}", s, options),
                        });
                    }
                }
                if let Some(pat) = &validation.pattern {
                    // Quick regex pattern matching
                    if let Ok(re) = regex::Regex::new(pat) {
                        if !re.is_match(s) {
                            return Err(CoreError::ValidationError {
                                field: name.to_string(),
                                reason: format!("Value '{}' does not match pattern '{}'", s, pat),
                            });
                        }
                    }
                }
            }
        }
        Ok(())
    }
}
