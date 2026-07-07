// swarms/governance/src/permissions.rs
// Permission enum definition matching governance specs

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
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
