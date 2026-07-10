//! core/src/pack_common/mod.rs
//!
//! SENTI_TODO.md Open Items: `packs/pack_common/{contracts, events,
//! interfaces, schemas, utils}/` - "the shared contract every pack
//! (marketplace or flagship) conforms to (lifecycle hooks, event schemas,
//! capability declarations)... the natural foundation for the Plugin SDK."
//!
//! `plugin_sdk.rs` (Track 2 Wave 5) already does real install/list/
//! uninstall CRUD against a real `plugins` table - but accepts any
//! manifest/plugin_type with zero validation and has no lifecycle event
//! trail, confirmed by reading it directly before writing this. This
//! module is that missing contract, and it's wired directly into
//! `plugin_sdk.rs`'s handlers (see the diff there), not left as an
//! unused parallel definition nothing actually calls.
//!
//! Lives in the `core` crate (not `core/api`) so it's usable by anything
//! that needs to validate a pack manifest, not just the HTTP layer -
//! matching where `policies/`, `state_machine/`, `tools/registry.rs`
//! already live as shared infrastructure `core/api` builds handlers
//! around, not the other way around.

pub mod contracts;
pub mod events;
pub mod validation;

pub use contracts::{PackCategory, PackManifest, PackCapability, PackLifecycleHook};
pub use events::{PackEvent, PackEventKind};
pub use validation::{validate_manifest, PackValidationError};
