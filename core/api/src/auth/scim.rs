// SCIM 2.0 user provisioning stub
//
// Real state (confirmed by this session's capability audit): these are DTOs
// only - no handler functions exist, and this module is never mounted to
// any route in routes.rs. No enterprise customer trigger exists yet for
// real SCIM auto-provisioning/deprovisioning. Left deliberately unmounted
// rather than half-wired - build the real endpoints (Users/Groups CRUD per
// the SCIM 2.0 spec, bearer-token auth scoped to the provisioning IdP) when
// an actual enterprise customer needs it, not speculatively ahead of that.

use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct ScimUser {
    pub user_name:  String,
    pub name:       ScimName,
    pub emails:     Vec<ScimEmail>,
    pub active:     Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct ScimName {
    pub formatted: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ScimEmail {
    pub value:   String,
    pub primary: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct ScimResponse {
    pub id:       String,
    pub active:   bool,
    pub status:   u16,
}
