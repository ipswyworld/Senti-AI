//! core/src/pack_common/contracts.rs
//!
//! The 12 categories match packs/'s own real, already-scaffolded
//! subdirectory names exactly (verified directly against the filesystem
//! before writing this, not guessed) - `agent/`, `business_function/`,
//! `capability/`, `developer/`, `domain/`, `foundation/`, `industry/`,
//! `integration/`, `jurisdiction/`, `marketplace/`, `template/`,
//! `workflow/`. plugin_sdk.rs's existing `plugin_type` field only covered
//! 5 of these (agent|dashboard|connector|workflow|industry_pack) - this
//! is the canonical superset, and plugin_sdk.rs now validates against it
//! (see validation.rs) instead of accepting an arbitrary string.

use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PackCategory {
    Agent,
    BusinessFunction,
    Capability,
    Developer,
    Domain,
    Foundation,
    Industry,
    Integration,
    Jurisdiction,
    Marketplace,
    Template,
    Workflow,
}

impl PackCategory {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Agent            => "agent",
            Self::BusinessFunction => "business_function",
            Self::Capability       => "capability",
            Self::Developer        => "developer",
            Self::Domain           => "domain",
            Self::Foundation       => "foundation",
            Self::Industry         => "industry",
            Self::Integration      => "integration",
            Self::Jurisdiction     => "jurisdiction",
            Self::Marketplace      => "marketplace",
            Self::Template         => "template",
            Self::Workflow         => "workflow",
        }
    }

    pub fn from_str_loose(s: &str) -> Option<Self> {
        match s.to_lowercase().replace('-', "_").as_str() {
            "agent"                             => Some(Self::Agent),
            "business_function" | "businessfunction" => Some(Self::BusinessFunction),
            "capability"                         => Some(Self::Capability),
            "developer"                          => Some(Self::Developer),
            "domain"                             => Some(Self::Domain),
            "foundation"                         => Some(Self::Foundation),
            "industry" | "industry_pack"          => Some(Self::Industry), // plugin_sdk.rs's
                                                                              // legacy "industry_pack"
                                                                              // value maps here
            "integration" | "connector"           => Some(Self::Integration), // legacy "connector" maps here
            "jurisdiction"                        => Some(Self::Jurisdiction),
            "marketplace"                         => Some(Self::Marketplace),
            "template" | "dashboard"              => Some(Self::Template), // legacy "dashboard" maps here -
                                                                              // a dashboard is a template a
                                                                              // pack installs, not a distinct category
            "workflow"                            => Some(Self::Workflow),
            _ => None,
        }
    }
}

impl fmt::Display for PackCategory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// A capability a pack declares it provides - the same concept
/// `core/api/src/capabilities/registry.rs`'s `CapabilityDef` already
/// models for built-in capabilities; a pack manifest declares which
/// capability keys it registers so the Capability Registry can be
/// populated from an installed pack rather than only from code.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackCapability {
    pub capability_key: String,
    pub display_name:    String,
    pub description:      Option<String>,
}

/// Which lifecycle hooks a pack implementation declares - a manifest
/// only needs to list the hooks it actually handles; PackLifecycle's
/// default (no-op) trait methods below cover the rest, so a minimal pack
/// doesn't need to implement all five.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PackLifecycleHook {
    OnInstall,
    OnActivate,
    OnDeactivate,
    OnUninstall,
    OnUpgrade,
}

/// The manifest every pack declares - validated (not just parsed) before
/// a pack is ever persisted to the `plugins` table, via validate_manifest()
/// in validation.rs.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackManifest {
    pub pack_key:      String,
    pub display_name:   String,
    pub description:     Option<String>,
    pub category:        PackCategory,
    /// Real semver string (e.g. "1.2.0") - validated via the `semver`
    /// crate in validation.rs, not just accepted as an opaque string.
    pub version:         String,
    pub capabilities:    Vec<PackCapability>,
    pub required_permissions: Vec<String>,
    pub lifecycle_hooks:  Vec<PackLifecycleHook>,
}

/// Async lifecycle trait a concrete pack implementation provides -
/// default no-op bodies mean a pack only overrides what it actually
/// declared in `lifecycle_hooks`. This is the "interfaces/" piece of the
/// pack_common/{contracts,events,interfaces,schemas,utils}/ ask - kept in
/// contracts.rs alongside PackManifest rather than a separate file, since
/// the trait and the manifest that declares which of its methods matter
/// are tightly coupled and reading them together is clearer than split
/// across files for a contract this size.
#[async_trait::async_trait]
pub trait PackLifecycle: Send + Sync {
    async fn on_install(&self, _manifest: &PackManifest) -> Result<(), String> { Ok(()) }
    async fn on_activate(&self, _manifest: &PackManifest) -> Result<(), String> { Ok(()) }
    async fn on_deactivate(&self, _manifest: &PackManifest) -> Result<(), String> { Ok(()) }
    async fn on_uninstall(&self, _manifest: &PackManifest) -> Result<(), String> { Ok(()) }
    async fn on_upgrade(&self, _manifest: &PackManifest, _from_version: &str) -> Result<(), String> { Ok(()) }
}
