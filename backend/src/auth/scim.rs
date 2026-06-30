// SCIM 2.0 user provisioning stub
// Full implementation: Phase 6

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
