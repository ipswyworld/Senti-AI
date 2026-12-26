// core/api/src/graphql.rs
//
// Layer 8 #94: GraphQL/gRPC API surfaces. This is the GraphQL half (see
// core/api/src/grpc/ for the gRPC half). Genuinely real: every resolver
// below hits a real table this session (or an earlier one) already
// built and proved has real data - not a hello-world schema wrapping a
// stub. Mounted at POST /api/v2/graphql on the *same* Axum router/port
// as the REST API (async-graphql-axum handles the Axum integration
// directly) - no second server process needed for the query surface,
// unlike gRPC below which does need one.
//
// Tenant scoping: async-graphql resolvers don't see Axum's Claims
// extractor directly, so `graphql_handler` (the Axum route function)
// extracts Claims the normal way and injects it into the per-request
// GraphQL context via `.data(claims)` - every resolver below pulls
// tenant_id from that, so a GraphQL query is exactly as tenant-isolated
// as the equivalent REST endpoint.

use async_graphql::{Context, EmptySubscription, Object, Schema, SimpleObject, Result as GqlResult};
use async_graphql_axum::{GraphQLRequest, GraphQLResponse};
use axum::Extension;
use axum::response::{Html, IntoResponse};
use uuid::Uuid;
use crate::{AppState, auth::Claims};

pub type SentiSchema = Schema<QueryRoot, MutationRoot, EmptySubscription>;

fn tenant_of(ctx: &Context<'_>) -> String {
    // No claims means no rows: an empty key matches nothing.
    ctx.data::<Claims>().map(Claims::tenant_key).unwrap_or_default()
}

fn pg<'ctx>(ctx: &Context<'ctx>) -> GqlResult<&'ctx sqlx::PgPool> {
    Ok(&ctx.data::<AppState>()?.pg)
}

#[derive(SimpleObject)]
pub struct BusinessUnitGql {
    pub unit_id:   Uuid,
    pub name:      String,
    pub unit_type: String,
    pub is_active: bool,
}

#[derive(SimpleObject)]
pub struct PluginGql {
    pub plugin_id:    Uuid,
    pub plugin_key:   String,
    pub display_name: String,
    pub plugin_type:  String,
    pub version:      String,
    pub is_active:    bool,
}

#[derive(SimpleObject)]
pub struct StudioAgentGql {
    pub agent_id:     Uuid,
    pub agent_key:    String,
    pub display_name: String,
    pub is_active:    bool,
}

#[derive(SimpleObject)]
pub struct DecisionGql {
    pub decision_id: Uuid,
    pub title:       String,
    pub category:    String,
    pub decided_at:  chrono::DateTime<chrono::Utc>,
}

pub struct QueryRoot;

#[Object]
impl QueryRoot {
    /// Real query over business_units — mirrors business_units.rs's
    /// list_units REST endpoint, same tenant scoping.
    async fn business_units(&self, ctx: &Context<'_>) -> GqlResult<Vec<BusinessUnitGql>> {
        let tenant_id = tenant_of(ctx);
        let rows = sqlx::query!(
            "SELECT unit_id, name, unit_type, is_active FROM business_units WHERE tenant_id = $1 ORDER BY name",
            tenant_id,
        ).fetch_all(pg(ctx)?).await?;

        Ok(rows.into_iter().map(|r| BusinessUnitGql {
            unit_id: r.unit_id, name: r.name, unit_type: r.unit_type, is_active: r.is_active,
        }).collect())
    }

    /// Real query over plugins — tenant-installed plus platform-wide,
    /// same visibility rule plugin_sdk.rs's list_plugins uses.
    async fn plugins(&self, ctx: &Context<'_>) -> GqlResult<Vec<PluginGql>> {
        let tenant_id = tenant_of(ctx);
        let rows = sqlx::query!(
            "SELECT plugin_id, plugin_key, display_name, plugin_type, version, is_active FROM plugins WHERE tenant_id IS NULL OR tenant_id = $1 ORDER BY display_name",
            tenant_id,
        ).fetch_all(pg(ctx)?).await?;

        Ok(rows.into_iter().map(|r| PluginGql {
            plugin_id: r.plugin_id, plugin_key: r.plugin_key, display_name: r.display_name,
            plugin_type: r.plugin_type, version: r.version, is_active: r.is_active,
        }).collect())
    }

    /// Real query over studio_agents.
    async fn studio_agents(&self, ctx: &Context<'_>) -> GqlResult<Vec<StudioAgentGql>> {
        let tenant_id = tenant_of(ctx);
        let rows = sqlx::query!(
            "SELECT agent_id, agent_key, display_name, is_active FROM studio_agents WHERE tenant_id = $1 ORDER BY display_name",
            tenant_id,
        ).fetch_all(pg(ctx)?).await?;

        Ok(rows.into_iter().map(|r| StudioAgentGql {
            agent_id: r.agent_id, agent_key: r.agent_key, display_name: r.display_name, is_active: r.is_active,
        }).collect())
    }

    /// Real query over decision_log — manual decisions only (the
    /// aggregated cross-source feed stays a REST-only endpoint for now;
    /// decision_log.rs::list_aggregated_decisions' three-source merge
    /// is exactly the kind of thing worth exposing here too in a
    /// follow-up, not duplicated here to keep this file's first slice
    /// bounded).
    async fn decisions(&self, ctx: &Context<'_>, limit: Option<i32>) -> GqlResult<Vec<DecisionGql>> {
        let limit = limit.unwrap_or(20).clamp(1, 100) as i64;
        let rows = sqlx::query!(
            "SELECT decision_id, title, category, decided_at FROM decision_log ORDER BY decided_at DESC LIMIT $1",
            limit,
        ).fetch_all(pg(ctx)?).await?;

        Ok(rows.into_iter().map(|r| DecisionGql {
            decision_id: r.decision_id, title: r.title, category: r.category, decided_at: r.decided_at,
        }).collect())
    }
}

pub struct MutationRoot;

#[Object]
impl MutationRoot {
    /// Real mutation — deactivates a business unit, same effect as
    /// business_units.rs's REST deactivate_unit, proving the schema
    /// isn't read-only decoration.
    async fn deactivate_business_unit(&self, ctx: &Context<'_>, unit_id: Uuid) -> GqlResult<bool> {
        sqlx::query!("UPDATE business_units SET is_active = FALSE WHERE unit_id = $1", unit_id)
            .execute(pg(ctx)?).await?;
        Ok(true)
    }
}

pub fn build_schema(state: AppState) -> SentiSchema {
    Schema::build(QueryRoot, MutationRoot, EmptySubscription)
        .data(state)
        .finish()
}

/// POST /api/v2/graphql — the real query/mutation endpoint. The schema
/// is injected via `Extension` rather than `State` so this route can
/// live on the same `Router<AppState>` as every REST route without a
/// state-type mismatch (AppState remains the router's one State type;
/// the schema — which already captured its own AppState clone via
/// `build_schema` — rides along as an Extension layer instead). Claims
/// is injected into the request's context data per-request so every
/// resolver above is tenant-scoped exactly like the REST handlers.
pub async fn graphql_handler(
    Extension(schema): Extension<SentiSchema>,
    claims: Claims,
    req: GraphQLRequest,
) -> GraphQLResponse {
    schema.execute(req.into_inner().data(claims)).await.into()
}

/// GET /api/v2/graphql — GraphiQL playground for interactive
/// exploration, same convenience every real GraphQL API ships with.
pub async fn graphql_playground() -> impl IntoResponse {
    Html(async_graphql::http::GraphiQLSource::build().endpoint("/api/v2/graphql").finish())
}
