use senti_fee_engine::ValidationError;

pub fn require_greater_than_zero(val: f64, name: &str) -> Result<(), ValidationError> {
    if val <= 0.0 {
        Err(ValidationError::new(format!("{} must be greater than zero", name))
            .with_field(name, "Must be > 0.0"))
    } else {
        Ok(())
    }
}

pub fn require_non_negative(val: f64, name: &str) -> Result<(), ValidationError> {
    if val < 0.0 {
        Err(ValidationError::new(format!("{} cannot be negative", name))
            .with_field(name, "Cannot be negative"))
    } else {
        Ok(())
    }
}

pub fn require_range(val: f64, min: f64, max: f64, name: &str) -> Result<(), ValidationError> {
    if val < min || val > max {
        Err(ValidationError::new(format!("{} must be between {} and {}", name, min, max))
            .with_field(name, format!("Must be in [{}, {}]", min, max)))
    } else {
        Ok(())
    }
}

pub fn require_valid_currency(cur: &str, name: &str) -> Result<(), ValidationError> {
    let clean = cur.trim().to_uppercase();
    if clean.len() != 3 || !clean.chars().all(|c| c.is_ascii_alphabetic()) {
        Err(ValidationError::new(format!("{} must be a valid ISO 3-letter currency code", name))
            .with_field(name, "Must be valid ISO-4217"))
    } else {
        Ok(())
    }
}

pub fn require_non_empty(val: &str, name: &str) -> Result<(), ValidationError> {
    if val.trim().is_empty() {
        Err(ValidationError::new(format!("{} cannot be empty", name))
            .with_field(name, "Cannot be empty"))
    } else {
        Ok(())
    }
}
