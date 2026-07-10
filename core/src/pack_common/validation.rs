//! core/src/pack_common/validation.rs
//!
//! Real manifest validation - plugin_sdk.rs's install_plugin accepted any
//! `manifest: Option<serde_json::Value>` and any `plugin_type: String`
//! with zero validation before this (confirmed directly). This is the
//! "schemas/" + "utils/" piece of the pack_common ask: parse a raw
//! JSON manifest into the real PackManifest contract, or reject it with
//! a specific, actionable reason.

use serde::Deserialize;
use thiserror::Error;
use crate::pack_common::contracts::{PackCategory, PackManifest, PackCapability, PackLifecycleHook};

#[derive(Debug, Error)]
pub enum PackValidationError {
    #[error("pack manifest missing required field '{0}'")]
    MissingField(String),
    #[error("pack category '{0}' is not a recognized category - valid: agent, business_function, capability, developer, domain, foundation, industry, integration, jurisdiction, marketplace, template, workflow")]
    UnknownCategory(String),
    #[error("pack version '{0}' is not valid semver: {1}")]
    InvalidVersion(String, String),
    #[error("pack_key '{0}' is invalid - must be non-empty, lowercase, and use only letters/digits/underscore/dot/hyphen")]
    InvalidKey(String),
}

/// Raw manifest shape as received over the wire (before validation) -
/// mirrors PackManifest's fields but with everything optional/stringly
/// typed, matching what a caller can actually be expected to send in
/// JSON before this function does the real validation work.
#[derive(Debug, Deserialize)]
struct RawManifest {
    pack_key:      Option<String>,
    display_name:   Option<String>,
    description:     Option<String>,
    category:         Option<String>,
    version:          Option<String>,
    #[serde(default)]
    capabilities:      Vec<PackCapability>,
    #[serde(default)]
    required_permissions: Vec<String>,
    #[serde(default)]
    lifecycle_hooks:   Vec<PackLifecycleHook>,
}

fn is_valid_key(key: &str) -> bool {
    !key.is_empty()
        && key.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '.' || c == '-')
}

/// Parses and validates a raw manifest JSON value into a real
/// PackManifest, or a specific PackValidationError explaining exactly
/// what's wrong - never a generic "invalid manifest" the caller has to
/// guess about.
pub fn validate_manifest(raw: &serde_json::Value) -> Result<PackManifest, PackValidationError> {
    let parsed: RawManifest = serde_json::from_value(raw.clone())
        .map_err(|_| PackValidationError::MissingField("manifest is not a valid JSON object".to_string()))?;

    let pack_key = parsed.pack_key.ok_or_else(|| PackValidationError::MissingField("pack_key".to_string()))?;
    if !is_valid_key(&pack_key) {
        return Err(PackValidationError::InvalidKey(pack_key));
    }

    let display_name = parsed.display_name
        .ok_or_else(|| PackValidationError::MissingField("display_name".to_string()))?;
    if display_name.trim().is_empty() {
        return Err(PackValidationError::MissingField("display_name".to_string()));
    }

    let category_str = parsed.category.ok_or_else(|| PackValidationError::MissingField("category".to_string()))?;
    let category = PackCategory::from_str_loose(&category_str)
        .ok_or_else(|| PackValidationError::UnknownCategory(category_str.clone()))?;

    let version = parsed.version.unwrap_or_else(|| "1.0.0".to_string());
    semver::Version::parse(&version)
        .map_err(|e| PackValidationError::InvalidVersion(version.clone(), e.to_string()))?;

    Ok(PackManifest {
        pack_key,
        display_name,
        description: parsed.description,
        category,
        version,
        capabilities: parsed.capabilities,
        required_permissions: parsed.required_permissions,
        lifecycle_hooks: parsed.lifecycle_hooks,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_manifest_parses() {
        let raw = serde_json::json!({
            "pack_key": "kenya-tax-pack",
            "display_name": "Kenya Tax Pack",
            "category": "jurisdiction",
            "version": "1.2.0",
            "capabilities": [{"capability_key": "tax.compute", "display_name": "Tax Compute", "description": null}],
        });
        let manifest = validate_manifest(&raw).expect("should parse");
        assert_eq!(manifest.category, PackCategory::Jurisdiction);
        assert_eq!(manifest.version, "1.2.0");
        assert_eq!(manifest.capabilities.len(), 1);
    }

    #[test]
    fn missing_pack_key_is_rejected() {
        let raw = serde_json::json!({"display_name": "X", "category": "agent"});
        let err = validate_manifest(&raw).unwrap_err();
        assert!(matches!(err, PackValidationError::MissingField(f) if f == "pack_key"));
    }

    #[test]
    fn invalid_semver_is_rejected() {
        let raw = serde_json::json!({
            "pack_key": "x", "display_name": "X", "category": "agent", "version": "not-a-version",
        });
        let err = validate_manifest(&raw).unwrap_err();
        assert!(matches!(err, PackValidationError::InvalidVersion(_, _)));
    }

    #[test]
    fn unknown_category_is_rejected() {
        let raw = serde_json::json!({
            "pack_key": "x", "display_name": "X", "category": "not_a_real_category", "version": "1.0.0",
        });
        let err = validate_manifest(&raw).unwrap_err();
        assert!(matches!(err, PackValidationError::UnknownCategory(_)));
    }

    #[test]
    fn legacy_plugin_type_values_map_correctly() {
        // plugin_sdk.rs's original plugin_type values (dashboard,
        // connector, industry_pack) must still resolve via the loose
        // mapping so existing callers aren't broken by this validation
        // being added.
        assert_eq!(PackCategory::from_str_loose("dashboard"), Some(PackCategory::Template));
        assert_eq!(PackCategory::from_str_loose("connector"), Some(PackCategory::Integration));
        assert_eq!(PackCategory::from_str_loose("industry_pack"), Some(PackCategory::Industry));
    }

    #[test]
    fn invalid_pack_key_characters_rejected() {
        let raw = serde_json::json!({
            "pack_key": "Has Spaces!", "display_name": "X", "category": "agent", "version": "1.0.0",
        });
        let err = validate_manifest(&raw).unwrap_err();
        assert!(matches!(err, PackValidationError::InvalidKey(_)));
    }
}
