// swarms/governance/src/permissions.rs
// Permission enum definition matching governance specs

use serde::{Serialize, Deserialize};

// Layer 10: added Hash (needed by authorization.rs's real
// HashSet<Permission> per-tenant grant set — this enum had no
// real caller before this pass, so the omission was never surfaced).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Permission {
    Read,
    Write,
    Execute,
    Approve,
    Schedule,
    Spawn,
    Audit,
    Configure,
    Delete,
    SuperAdmin,
}
