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
        // the original four
        ("business", vec!["name", "kra_pin", "registration_number", "sector"]),
        ("person", vec!["name", "national_id", "role"]),
        ("tax_obligation", vec!["tax_type", "period", "amount_due", "due_date"]),
        ("financial_instrument", vec!["instrument_type", "issuer", "currency"]),
        // counterparties and documents: what an accounting import or a bank statement produces
        ("customer", vec!["name"]),
        ("supplier", vec!["name"]),
        ("invoice", vec!["number", "amount", "currency", "issue_date"]),
        ("bill", vec!["number", "amount", "currency", "issue_date"]),
        ("payment", vec!["amount", "currency", "paid_on"]),
        ("transaction", vec!["amount", "currency", "occurred_on"]),
        ("account", vec!["name", "currency"]),
        // the balance sheet side: what a business owns and owes
        ("asset", vec!["name", "asset_class", "value"]),
        ("liability", vec!["name", "liability_type", "amount"]),
        ("loan", vec!["principal", "currency", "interest_rate"]),
        ("inventory_item", vec!["name", "sku", "quantity"]),
        // planning, agreements, structure
        ("contract", vec!["title", "counterparty", "start_date"]),
        ("budget", vec!["name", "period", "amount"]),
        ("employee", vec!["name", "role"]),
        ("branch", vec!["name"]),
        // market data, for exposure chains (O-4)
        ("fx_rate", vec!["base_currency", "quote_currency", "rate", "as_of"]),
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
        ("payment",              "financial_event"),
        // A tax obligation used to stand in for every liability. It is now a kind of liability, next to loans,
        // so "what does this business owe" is one query over `liability` instead of a hunt for stand-ins.
        ("tax_obligation",       "liability"),
        ("loan",                 "liability"),
        ("liability",            "balance_item"),
        ("asset",                "balance_item"),
        ("inventory_item",       "asset"),
        ("customer",             "counterparty"),
        ("supplier",             "counterparty"),
        ("invoice",              "financial_document"),
        ("bill",                 "financial_document"),
        ("employee",             "person"),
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
    pub cardinality:        &'static str, // "one_to_one" | "one_to_many" | "many_to_one" | "many_to_many"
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
    let r = |relationship_type, from_type, to_type, cardinality| RelationshipTypeSchema { relationship_type, from_type, to_type, cardinality };
    vec![
        // ownership, control, employment, regulation (the original set)
        r("owns",             "person",    "business",              "many_to_many"),
        r("owns",             "business",  "business",              "many_to_many"),
        r("controls",         "person",    "organization",          "many_to_many"),
        r("employs",          "business",  "person",                "one_to_many"),
        r("regulates",        "regulator", "organization",          "one_to_many"),
        r("holds_account_at", "person",    "financial_institution", "many_to_many"),
        r("issued_by",        "financial_instrument", "organization", "one_to_many"),
        r("owes",             "business",  "tax_obligation",        "one_to_many"),
        r("owes",             "person",    "tax_obligation",        "one_to_many"),
        // documents and money movements (the direction the importers write)
        r("billed_to",        "invoice",   "customer",              "many_to_one"),
        r("billed_by",        "bill",      "supplier",              "many_to_one"),
        r("settles",          "payment",   "financial_document",    "many_to_many"),
        r("received_from",    "payment",   "customer",              "many_to_one"),
        r("paid_to",          "payment",   "supplier",              "many_to_one"),
        r("deposited_to",     "payment",   "account",               "many_to_one"),
        // supply chain and agreements
        r("supplies",         "supplier",  "business",              "many_to_many"),
        r("party_to",         "counterparty", "contract",           "many_to_many"),
        r("party_to",         "business",  "contract",              "many_to_many"),
        // balance sheet
        r("owns",             "business",  "asset",                 "one_to_many"),
        r("owns",             "person",    "asset",                 "one_to_many"),
        r("liability_of",     "liability", "business",              "many_to_one"),
        r("liability_of",     "liability", "person",                "many_to_one"),
        r("secured_by",       "loan",      "asset",                 "many_to_many"),
        r("lent_by",          "loan",      "financial_institution", "many_to_one"),
        r("account_at",       "account",   "financial_institution", "many_to_one"),
        // planning and structure
        r("budgeted_for",     "budget",    "business",              "many_to_one"),
        r("part_of",          "branch",    "business",              "many_to_one"),
        r("held_at",          "inventory_item", "branch",           "many_to_one"),
        // exposure: what a rate move touches (the FX impact chain)
        r("exposed_to",       "balance_item", "fx_rate",            "many_to_many"),
        r("exposed_to",       "business",  "fx_rate",               "many_to_many"),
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    /// Every type the model knows by name: the canonical schemas, plus the abstract ancestors that only appear
    /// in the hierarchy (organization, counterparty, ...), plus the institution kinds.
    fn known_types() -> HashSet<&'static str> {
        let mut t: HashSet<&'static str> = canonical_entity_schemas().iter().map(|(n, _)| *n).collect();
        for (c, p) in entity_type_hierarchy() {
            t.insert(c);
            t.insert(p);
        }
        t.extend(["regulator", "financial_institution", "bank", "sacco"]);
        t
    }

    #[test]
    fn the_model_is_about_twenty_types_and_twenty_five_relationships() {
        assert!(canonical_entity_schemas().len() >= 20, "{}", canonical_entity_schemas().len());
        let rels: HashSet<&str> = canonical_relationship_schemas().iter().map(|r| r.relationship_type).collect();
        assert!(rels.len() >= 23, "distinct relationship types: {}", rels.len());
        assert!(canonical_relationship_schemas().len() >= 25);
    }

    #[test]
    fn no_entity_type_is_declared_twice() {
        let mut seen = HashSet::new();
        for (t, _) in canonical_entity_schemas() {
            assert!(seen.insert(t), "duplicate canonical type {t}");
        }
    }

    #[test]
    fn every_relationship_endpoint_is_a_type_the_model_knows() {
        // A typo'd endpoint (e.g. "suplier") would make that relationship unsatisfiable, silently.
        let known = known_types();
        for r in canonical_relationship_schemas() {
            assert!(known.contains(r.from_type), "{} from_type '{}' is unknown", r.relationship_type, r.from_type);
            assert!(known.contains(r.to_type), "{} to_type '{}' is unknown", r.relationship_type, r.to_type);
        }
    }

    #[test]
    fn the_hierarchy_has_no_cycles_and_every_chain_ends() {
        for (child, _) in entity_type_hierarchy() {
            let mut cur = child;
            let mut hops = 0;
            while let Some((_, parent)) = entity_type_hierarchy().into_iter().find(|(c, _)| *c == cur) {
                cur = parent;
                hops += 1;
                assert!(hops <= 5, "hierarchy from '{child}' does not terminate (cycle?)");
            }
        }
    }

    #[test]
    fn a_tax_obligation_is_a_real_liability_not_a_stand_in() {
        assert!(is_subtype_of("tax_obligation", "liability"));
        assert!(is_subtype_of("loan", "liability"));
        assert!(is_subtype_of("tax_obligation", "balance_item"));
        assert!(!is_subtype_of("asset", "liability"));
        assert!(is_subtype_of("inventory_item", "asset"));
    }

    fn ok(rel: &str, from: &str, to: &str) -> bool {
        let v = validate_relationship_schema(rel, from, to);
        v.is_canonical && v.from_type_valid == Some(true) && v.to_type_valid == Some(true)
    }

    #[test]
    fn everything_the_accounting_importer_and_bank_projection_write_validates() {
        // connectors/accounting/specs.py and connectors/ml_integrations/ontology_projection.py
        assert!(ok("billed_to", "invoice", "customer"));
        assert!(ok("billed_by", "bill", "supplier"));
        assert!(ok("settles", "payment", "invoice"));
        assert!(ok("settles", "payment", "bill"));
        assert!(ok("received_from", "payment", "customer"));
        assert!(ok("paid_to", "payment", "supplier"));
        assert!(ok("deposited_to", "payment", "account"));
    }

    #[test]
    fn backwards_or_mismatched_relationships_are_rejected() {
        assert!(!ok("billed_to", "customer", "invoice"), "direction matters");
        assert!(!ok("paid_to", "payment", "customer"), "a payment is paid TO a supplier");
        assert!(!ok("received_from", "payment", "supplier"));
        assert!(!ok("supplies", "business", "supplier"));
        assert!(ok("supplies", "supplier", "business"));
        let unknown = validate_relationship_schema("befriends", "person", "person");
        assert!(!unknown.is_canonical);
    }

    #[test]
    fn balance_sheet_and_exposure_relationships_hold() {
        assert!(ok("owes", "business", "tax_obligation"));
        assert!(ok("liability_of", "loan", "business"), "a loan is a liability via the hierarchy");
        assert!(ok("liability_of", "tax_obligation", "business"));
        assert!(ok("secured_by", "loan", "asset"));
        assert!(ok("secured_by", "loan", "inventory_item"), "a subtype of asset satisfies asset");
        assert!(ok("exposed_to", "loan", "fx_rate"), "a USD loan is exposed through balance_item");
        assert!(ok("exposed_to", "business", "fx_rate"));
        assert!(!ok("exposed_to", "invoice", "fx_rate"), "documents are not balance items");
        assert!(ok("held_at", "inventory_item", "branch"));
        assert!(ok("part_of", "branch", "business"));
    }

    #[test]
    fn an_employee_is_a_person_so_employment_and_ownership_still_apply() {
        assert!(ok("employs", "business", "employee"));
        assert!(ok("owns", "employee", "business"));
    }
}
