// core/src/mcp_client/mod.rs
pub mod loader;
pub mod router;
// Track 2 Wave 1.8: MCP Layer completion — registry (CRUD over
// mcp_connections), discovery (real tools/list calls + schema-version
// tracking), permissions (per-tool enable/disable).
pub mod registry;
pub mod discovery;
pub mod permissions;
