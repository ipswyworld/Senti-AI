// core/api/src/world_model.rs
//
// Track 2 Wave 3.18: World Model — entity/relationship graph first slice,
// built directly on Wave 1.7's kg_entities/kg_relationships (not a
// separate graph store — the whole point of consolidating the Knowledge
// Graph first was so World Model didn't need its own). What this adds on
// top of the generic KG: canonical, validated entity-type schemas for
// Senti's actual domain (business/person/tax_obligation/financial_
// instrument) instead of freeform properties, and transitive relationship
// inference (ownership/control chains) — the two things a "world model"
// needs beyond a bare graph store. Simulation/collective-intelligence
// sub-areas are explicitly out of scope here (LOW/MEDIUM in the backlog
// already).

use axum::extract::{State, Path};
use axum::Json;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;
use std::collections::HashSet;
use crate::{AppState, error::AppError, auth::Claims};

/// Canonical entity types the World Model validates against — a narrower,
/// domain-specific subset of whatever freeform `entity_type` string
/// kg_entities otherwise allows. Adding a new canonical type is a code
/// change here, not a schema migration, since `kg_entities.entity_type`
/// is already just TEXT.
pub fn canonical_entity_schemas() -> Vec<(&'static str, Vec<&'static str>)> {
    vec![
        ("business", vec!["name", "kra_pin", "registration_number", "sector"]),
        ("person", vec!["name", "national_id", "role"]),
        ("tax_obligation", vec!["tax_type", "period", "amount_due", "due_date"]),
        ("financial_instrument", vec!["instrument_type", "issuer", "currency"]),
    ]
}

// ── ONTOLOGY / TAXONOMY (Track 2 [AI/LLM Infrastructure] #2) ─────────
//
// canonical_entity_schemas() above validates properties per type, flat -
// it has no concept of one type being a specialization of another, and
// nothing validates which relationship_type is meaningful between which
// pair of entity types (kg_relationships accepts any relationship_type
// string between any two entities today). This section adds both: a real
// type hierarchy (taxonomy) and relationship-type constraints (ontology),
// following the same "Rust function, not a migration" pattern the entity
// schemas above already established and explicitly justified - kept
// consistent rather than introducing a second, DB-persisted ontology
// system alongside it.
//
// Types chosen to match what's already real elsewhere in this codebase:
// bank/sacco (connectors/banking/*, agents/customer/{banking,sacco}/),
// regulator (CBK/SASRA/KRA - referenced throughout compliance.rs and
// jurisdictions/*/legal_pack.json), account/transaction (the concepts
// sentinel.rs's detection queries and company_memory.rs already operate
// over, even though neither persisted them as typed KG entities before).

/// (child_type, parent_type) - a real is-a hierarchy, not just a flat
/// list. `is_subtype_of` walks this to answer "is a Bank a
/// FinancialInstitution" without every caller needing to know the full
/// chain.
pub fn entity_type_hierarchy() -> Vec<(&'static str, &'static str)> {
    vec![
        ("business",             "organization"),
        ("financial_institution","organization"),
        ("bank",                 "financial_institution"),
        ("sacco",                "financial_institution"),
        ("regulator",            "organization"),
        ("account",              "financial_instrument"),
        ("transaction",          "financial_event"),
        ("tax_obligation",       "financial_event"),
    ]
}

/// Walks entity_type_hierarchy() from `child` to see whether `ancestor`
/// appears anywhere in its parent chain - e.g. is_subtype_of("bank",
/// "organization") is true via bank -> financial_institution ->
/// organization, not just a direct-parent check. Bounded to 10 hops so a
/// misconfigured cyclic hierarchy (a real risk if this list is edited by
/// hand later) fails closed (returns false) rather than looping forever.
pub fn is_subtype_of(child: &str, ancestor: &str) -> bool {
    if child == ancestor {
        return true;
    }
    let hierarchy = entity_type_hierarchy();
    let mut current = child.to_string();
    for _ in 0..10 {
        match hierarchy.iter().find(|(c, _)| *c == current) {
            Some((_, parent)) => {
                if *parent == ancestor {
                    return true;
                }
                current = parent.to_string();
            }
            None => return false,
        }
    }
    false
}

#[derive(Debug, Clone)]
pub struct RelationshipTypeSchema {
    pub relationship_type: &'static str,
    /// Entity type (or ancestor type, via is_subtype_of) the relationship
    /// must originate from.
    pub from_type:          &'static str,
    /// Entity type (or ancestor type) the relationship must point to.
    pub to_type:             &'static str,
    pub cardinality:        &'static str, // "one_to_one" | "one_to_many" | "many_to_many"
}

/// Canonical relationship types - which entity type pairs a given
/// relationship_type is meaningful between. Grounded in relationships
/// this codebase's own logic already assumes exist even though nothing
/// validated them before: sentinel.rs's ownership-chain detection queries
/// assume an "owns"/"controls" edge between businesses/persons;
/// world_model's own inferred_ownership_chain (below) is generic over
/// relationship_type precisely because nothing constrained what a valid
/// one looked like until now.
pub fn canonical_relationship_schemas() -> Vec<RelationshipTypeSchema> {
    vec![
        RelationshipTypeSchema { relationship_type: "owns",           from_type: "person",   to_type: "business",              cardinality: "many_to_many" },
        RelationshipTypeSchema { relationship_type: "owns",           from_type: "business", to_type: "business",              cardinality: "many_to_many" },
        RelationshipTypeSchema { relationship_type: "controls",       from_type: "person",   to_type: "organization",          cardinality: "many_to_many" },
        RelationshipTypeSchema { relationship_type: "employs",        from_type: "business", to_type: "person",                cardinality: "one_to_many"  },
        RelationshipTypeSchema { relationship_type: "regulates",      from_type: "regulator",to_type: "organization",          cardinality: "one_to_many"  },
        RelationshipTypeSchema { relationship_type: "holds_account_at", from_type: "person",  to_type: "financial_institution", cardinality: "many_to_many" },
        RelationshipTypeSchema { relationship_type: "issued_by",      from_type: "financial_instrument", to_type: "organization", cardinality: "one_to_many" },
        RelationshipTypeSchema { relationship_type: "owes",           from_type: "business", to_type: "tax_obligation",        cardinality: "one_to_many"  },
        RelationshipTypeSchema { relationship_type: "owes",           from_type: "person",   to_type: "tax_obligation",        cardinality: "one_to_many"  },
    ]
}

#[derive(Debug, Serialize)]
pub struct RelationshipValidation {
    pub relationship_type:  String,
    pub is_canonical:       bool,
    pub from_type_valid:    Option<bool>,
    pub to_type_valid:      Option<bool>,
    pub cardinality:        Option<String>,
}

/// Validate a proposed relationship against the ontology - like
/// validate_entity_schema, this doesn't block kg_relationships from
/// accepting something non-canonical (the substrate stays permissive),
/// it gives a caller a real signal about whether "owns" from a
/// "tax_obligation" to a "person" (backwards, and a type pairing that
/// doesn't appear above) actually matches how "owns" is meant to be used
/// elsewhere in the graph.
pub fn validate_relationship_schema(
    relationship_type: &str,
    from_entity_type: &str,
    to_entity_type: &str,
) -> RelationshipValidation {
    let schemas = canonical_relationship_schemas();
    let matching: Vec<&RelationshipTypeSchema> = schemas.iter()
        .filter(|s| s.relationship_type == relationship_type)
        .collect();

    if matching.is_empty() {
        return RelationshipValidation {
            relationship_type: relationship_type.to_string(),
            is_canonical: false, from_type_valid: None, to_type_valid: None, cardinality: None,
        };
    }

    // A relationship_type can have more than one valid (from, to) pairing
    // above (e.g. "owns" from either person or business) - valid if ANY
    // schema entry matches, using taxonomy so a subtype (e.g. "bank")
    // satisfies a schema declared against its ancestor ("financial_institution").
    let exact_match = matching.iter().find(|s| {
        is_subtype_of(from_entity_type, s.from_type) && is_subtype_of(to_entity_type, s.to_type)
    });

    match exact_match {
        Some(s) => RelationshipValidation {
            relationship_type: relationship_type.to_string(),
            is_canonical: true, from_type_valid: Some(true), to_type_valid: Some(true),
            cardinality: Some(s.cardinality.to_string()),
        },
        None => {
            // Canonical relationship_type exists, but this specific type
            // pairing doesn't match any of its schema entries - report
            // which side(s) failed against the first schema entry, so the
            // caller gets an actionable signal rather than just "invalid".
            let first = matching[0];
            RelationshipValidation {
                relationship_type: relationship_type.to_string(),
                is_canonical: true,
                from_type_valid: Some(is_subtype_of(from_entity_type, first.from_type)),
                to_type_valid: Some(is_subtype_of(to_entity_type, first.to_type)),
                cardinality: Some(first.cardinality.to_string()),
            }
        }
    }
}

/// HTTP handler counterpart to validate_relationship_schema, matching
/// validate_entity_schema's own handler shape immediately above it.
pub async fn validate_relationship_endpoint(
    Json(payload): Json<ValidateRelationshipPayload>,
) -> Json<RelationshipValidation> {
    Json(validate_relationship_schema(
        &payload.relationship_type, &payload.from_entity_type, &payload.to_entity_type,
    ))
}

#[derive(Debug, Deserialize)]
pub struct ValidateRelationshipPayload {
    pub relationship_type: String,
    pub from_entity_type:  String,
    pub to_entity_type:    String,
}

#[derive(Debug, Serialize)]
pub struct SchemaValidation {
    pub entity_type:      String,
    pub is_canonical:      bool,
    pub required_fields:   Vec<String>,
    pub missing_fields:    Vec<String>,
}

/// Validate an entity's properties against its canonical schema (if it
/// has one) before creation — a caller can still create a non-canonical
/// entity type (kg_entities itself doesn't restrict this), but gets a
/// clear signal about which required fields a *canonical* type expects,
/// rather than silently accepting an incomplete "business" record with
/// no kra_pin.
pub async fn validate_entity_schema(
    Path(entity_type): Path<String>,
    Json(properties): Json<Value>,
) -> Json<SchemaValidation> {
    let schemas = canonical_entity_schemas();
    let schema = schemas.iter().find(|(t, _)| *t == entity_type);

    let (is_canonical, required_fields) = match schema {
        Some((_, fields)) => (true, fields.iter().map(|s| s.to_string()).collect::<Vec<_>>()),
        None => (false, vec![]),
    };

    let missing_fields = required_fields.iter()
        .filter(|f| properties.get(f.as_str()).is_none())
        .cloned()
        .collect();

    Json(SchemaValidation { entity_type, is_canonical, required_fields, missing_fields })
}

#[derive(Debug, Serialize)]
pub struct InferredChain {
    pub path:              Vec<Uuid>,
    pub relationship_type: String,
}

/// Transitive closure over one relationship type starting from an entity
/// — e.g. "everything this business indirectly owns/controls," following
/// `owns`/`controls`-typed edges to arbitrary depth (bounded, same
/// pattern as `knowledge_graph::find_path`'s depth cap). This is the
/// "inference" World Model adds beyond a raw one-hop neighbor query.
pub async fn inferred_ownership_chain(
    State(state): State<AppState>,
    claims: Claims,
    Path((entity_id, relationship_type)): Path<(Uuid, String)>,
) -> Result<Json<Vec<InferredChain>>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let max_depth = 6;

    let mut chains = Vec::new();
    let mut visited: HashSet<Uuid> = HashSet::from([entity_id]);
    let mut frontier: Vec<(Uuid, Vec<Uuid>)> = vec![(entity_id, vec![entity_id])];

    for _ in 0..max_depth {
        let mut next_frontier = Vec::new();
        for (current, path) in &frontier {
            let rows = sqlx::query!(
                r#"SELECT to_entity_id FROM kg_relationships
                   WHERE tenant_id = $1 AND from_entity_id = $2 AND relationship_type = $3"#,
                tenant_id, current, relationship_type,
            )
            .fetch_all(&state.pg)
            .await
            .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

            for row in rows {
                if visited.insert(row.to_entity_id) {
                    let mut new_path = path.clone();
                    new_path.push(row.to_entity_id);
                    chains.push(InferredChain { path: new_path.clone(), relationship_type: relationship_type.clone() });
                    next_frontier.push((row.to_entity_id, new_path));
                }
            }
        }
        if next_frontier.is_empty() {
            break;
        }
        frontier = next_frontier;
    }

    Ok(Json(chains))
}
