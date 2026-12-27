// core/src/mcp_client/mod.rs
pub mod loader;
pub mod router;
// Track 2 Wave 1.8: MCP Layer completion — registry (CRUD over
// mcp_connections), discovery (real tools/list calls + schema-version
// tracking), permissions (per-tool enable/disable).
pub mod registry;
pub mod discovery;
pub mod permissions;
pub mod contract;
pub mod secret;
pub mod egress;
// Track 2 [AI/LLM Infrastructure] #14, second pass: the remaining named
// connectors/ai/mcp/{...}/ sub-components from SENTI_TODO.md — quotas
// (per-connection call-rate limits), caching (tool-result cache with
// per-call-site TTL), authentication (token expiry tracking + refresh
// bookkeeping), health (periodic connection health checks), audit
// (connection lifecycle/administrative event log). `server` (Senti acting
// as an MCP server rather than a client) remains a separate, larger,
// not-yet-attempted concern.
pub mod quotas;
pub mod caching;
pub mod authentication;
pub mod health;
pub mod audit;
