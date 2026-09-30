"""Tests for check_route_auth.py. Run: python -m pytest scripts/ci/test_check_route_auth.py -q
(or: python -m unittest discover -s scripts/ci -p "test_*.py" -v)

Every classification the guard makes is proved against small synthetic Rust snippets, so the checker itself
cannot silently stop catching the class (a handler with no identity extractor) it exists to catch."""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_route_auth as chk  # noqa: E402

STAFF = '''
const ADMIN_PATH_PREFIX: &str = "/api/v2/admin/";
const PUBLIC_ADMIN_PATHS: &[&str] = &["/api/v2/admin/nodes"];
const STAFF_ONLY_ROUTES: &[(&str, &str)] = &[
    ("POST", "/api/v2/team/members"),
    ("DELETE", "/api/v2/team/members/:id/roles/:key"),
];
'''
RLS = '''
let is_public = matches!(
    path,
    "/health"
    | "/api/v2/auth/login"
    | "/api/v2/admin/nodes"
) || path.starts_with("/internal/agent/");
'''


def analyze(routes: str, handlers: str, allow=()):
    return chk.analyze({"routes.rs": routes}, {"routes.rs": routes, "h.rs": handlers}, STAFF, RLS, allow=list(allow))


def cat(result, method, path):
    (r,) = [r for r in result["routes"] if r["method"] == method and r["path"] == path]
    return r["category"], r


def one_route(handler_sig_and_body: str, path="/api/v2/things", method="post", allow=(), name="h", extra_routes=""):
    routes = f'let protected = Router::new().route("{path}", {method}(h::{name})){extra_routes};'
    return analyze(routes, handler_sig_and_body, allow)


class Classification(unittest.TestCase):
    def test_handler_without_any_extractor_is_caught(self):
        res = one_route("pub async fn h(State(s): State<AppState>, Json(b): Json<Value>) -> impl IntoResponse { do_it(b) }")
        self.assertEqual(cat(res, "POST", "/api/v2/things")[0], "NO_IDENTITY")

    def test_zero_argument_handler_is_caught(self):
        res = one_route("pub async fn h() -> Json<Value> { Json(json!({})) }", method="get")
        self.assertEqual(cat(res, "GET", "/api/v2/things")[0], "NO_IDENTITY")

    def test_used_claims_is_clean(self):
        res = one_route("pub async fn h(State(s): State<AppState>, claims: Claims) { let t = claims.tenant_id; }")
        self.assertIsNone(cat(res, "POST", "/api/v2/things")[0])

    def test_underscore_claims_is_unused(self):
        res = one_route("pub async fn h(State(s): State<AppState>, _claims: Claims) { go(); }")
        self.assertEqual(cat(res, "POST", "/api/v2/things")[0], "UNUSED_IDENTITY")

    def test_claims_never_referenced_is_unused(self):
        res = one_route("pub async fn h(claims: crate::auth::Claims) { go(); }")
        self.assertEqual(cat(res, "POST", "/api/v2/things")[0], "UNUSED_IDENTITY")

    def test_claims_only_in_comment_or_string_is_unused(self):
        res = one_route('pub async fn h(claims: Claims) { // claims.sub is checked elsewhere\n'
                        '  tracing::info!("claims ok"); go(); }')
        self.assertEqual(cat(res, "POST", "/api/v2/things")[0], "UNUSED_IDENTITY")

    def test_let_underscore_does_not_count_as_use(self):
        res = one_route("pub async fn h(claims: Claims) { let _ = claims; go(); }")
        self.assertEqual(cat(res, "POST", "/api/v2/things")[0], "UNUSED_IDENTITY")

    def test_auth_user_and_service_account_and_rls_context_count(self):
        for sig in ("pub async fn h(u: AuthUser) { use_it(u.user_hash); }",
                    "pub async fn h(sa: ServiceAccount) { log(sa.name); }",
                    "pub async fn h(Extension(ctx): Extension<RlsContext>) { use_it(ctx.tenant_id); }",
                    "pub async fn h(user: Option<AuthUser>) { if let Some(u) = user { use_it(u); } }"):
            with self.subTest(sig=sig):
                self.assertIsNone(cat(one_route(sig), "POST", "/api/v2/things")[0])

    def test_request_style_handler_using_rls_ctx_is_identity(self):
        res = one_route("pub async fn h(req: Request) { let c = rls_ctx(&req).unwrap(); use_it(c); }")
        self.assertIsNone(cat(res, "POST", "/api/v2/things")[0])

    def test_inline_jwt_verification_counts(self):
        res = one_route("pub async fn h(headers: HeaderMap) { let c = jwt::verify(tok(&headers), secret); }")
        self.assertIsNone(cat(res, "POST", "/api/v2/things")[0])

    def test_proxy_handlers_get_their_own_category(self):
        res = one_route("pub async fn proxy_thing(headers: HeaderMap, Json(b): Json<Value>) { fwd(headers, b).await }",
                        name="proxy_thing")
        self.assertEqual(cat(res, "POST", "/api/v2/things")[0], "PROXY_NO_IDENTITY")

    def test_unknown_handler_is_unresolved_not_silently_ok(self):
        res = one_route("pub async fn other() {}")
        self.assertEqual(cat(res, "POST", "/api/v2/things")[0], "UNRESOLVED")

    def test_same_fn_name_in_two_modules_is_disambiguated_by_module(self):
        routes = 'let p = Router::new().route("/a", post(ledger::post_journal)).route("/b", post(widgets::post_journal));'
        res = chk.analyze(
            {"routes.rs": routes},
            {"routes.rs": routes,
             "src/ledger.rs": "pub async fn post_journal(sa: ServiceAccount) { log(sa.name); }",
             "src/widgets.rs": "async fn post_journal(Json(b): Json<Value>) { go(b); }"},
            STAFF, RLS, allow=[])
        self.assertIsNone(cat(res, "POST", "/a")[0])
        self.assertEqual(cat(res, "POST", "/b")[0], "NO_IDENTITY")


class Exemptions(unittest.TestCase):
    NOBODY = "pub async fn h(Json(b): Json<Value>) { go(b); }"

    def test_staff_route_table_exempts_a_handler_without_extractor(self):
        res = one_route(self.NOBODY, path="/api/v2/team/members")
        cat_, rec = cat(res, "POST", "/api/v2/team/members")
        self.assertIsNone(cat_)
        self.assertTrue(rec["staff_gated"])

    def test_staff_table_is_method_and_pattern_exact(self):
        # GET is not in the table for this path, and a wildcard segment matches exactly one segment
        self.assertEqual(cat(one_route(self.NOBODY, path="/api/v2/team/members", method="get"), "GET", "/api/v2/team/members")[0],
                         "NO_IDENTITY")
        res = one_route(self.NOBODY, path="/api/v2/team/members/:id/roles/:key", method="delete")
        self.assertIsNone(cat(res, "DELETE", "/api/v2/team/members/:id/roles/:key")[0])

    def test_admin_prefix_is_staff_gated_but_node_paths_are_not(self):
        self.assertIsNone(cat(one_route(self.NOBODY, path="/api/v2/admin/dashboard"), "POST", "/api/v2/admin/dashboard")[0])
        # /admin/nodes is on the RLS anonymous list and takes no identity: the worst category
        self.assertEqual(cat(one_route(self.NOBODY, path="/api/v2/admin/nodes"), "POST", "/api/v2/admin/nodes")[0], "ANONYMOUS")

    def test_staff_gated_route_with_unused_claims_is_exempt_too(self):
        res = one_route("pub async fn h(_claims: Claims) { go(); }", path="/api/v2/team/members")
        self.assertIsNone(cat(res, "POST", "/api/v2/team/members")[0])

    def test_public_allowlist_exempts_and_is_not_a_blanket(self):
        allow = [("*", "/api/v2/auth/login", "no token yet")]
        self.assertIsNone(cat(one_route(self.NOBODY, path="/api/v2/auth/login", allow=allow), "POST", "/api/v2/auth/login")[0])
        # same handler on a non-allowlisted path is still caught
        self.assertEqual(cat(one_route(self.NOBODY, path="/api/v2/auth/other", allow=allow), "POST", "/api/v2/auth/other")[0],
                         "NO_IDENTITY")

    def test_anonymous_path_not_on_allowlist_is_anonymous_category(self):
        self.assertEqual(cat(one_route(self.NOBODY, path="/internal/agent/x"), "POST", "/internal/agent/x")[0], "ANONYMOUS")

    def test_dangling_allowlist_entry_is_reported(self):
        res = one_route(self.NOBODY, allow=[("*", "/api/v2/typo", "x")])
        self.assertEqual(res["dangling_allowlist"], [("*", "/api/v2/typo", "x")])

    def test_dangling_staff_entry_is_reported(self):
        res = one_route(self.NOBODY, path="/api/v2/elsewhere")
        self.assertIn(("POST", "/api/v2/team/members"), res["dangling_staff"])


class RouteParsing(unittest.TestCase):
    def test_method_chain_and_layers(self):
        src = '''let protected = Router::new()
            .route("/a", get(m::one).post(m::two).layer(Extension(x)))
            .route("/b", axum::routing::delete(m::three));'''
        got = [(r["method"], r["path"], r["handler"]) for r in chk.parse_routes(src, "f.rs")]
        self.assertEqual(got, [("GET", "/a", "m::one"), ("POST", "/a", "m::two"), ("DELETE", "/b", "m::three")])

    def test_commented_out_routes_and_strings_are_ignored(self):
        src = '''let p = Router::new()
            // .route("/dead", get(m::dead))
            /* .route("/dead2", get(m::dead2)) */
            .route("/live", get(m::live));
            let url = "http://x/.route(\\"/nope\\", get(z))";'''
        paths = [r["path"] for r in chk.parse_routes(src, "f.rs")]
        self.assertEqual(paths, ["/live"])

    def test_block_name_tracks_the_router_variable(self):
        src = 'let public = Router::new().route("/p", get(a::p)); let protected = Router::new().route("/q", get(a::q));'
        self.assertEqual({r["path"]: r["block"] for r in chk.parse_routes(src, "f.rs")}, {"/p": "public", "/q": "protected"})

    def test_test_modules_are_not_scanned(self):
        src = 'let p = Router::new().route("/real", get(a::r));\n#[cfg(test)]\nmod tests { fn t() { Router::new().route("/test", get(h)); } }'
        self.assertEqual([r["path"] for r in chk.parse_routes(src, "f.rs")], ["/real"])

    def test_tables_are_parsed_from_the_real_sources_format(self):
        staff = chk.parse_staff(STAFF)
        self.assertEqual(staff["public_admin"], ["/api/v2/admin/nodes"])
        self.assertEqual(len(staff["entries"]), 2)
        rls = chk.parse_rls_public(RLS)
        self.assertEqual(rls["exact"], ["/health", "/api/v2/auth/login", "/api/v2/admin/nodes"])
        self.assertEqual(rls["prefixes"], ["/internal/agent/"])


class Ratchet(unittest.TestCase):
    def _viol(self, path, handler="m::h"):
        return {"method": "POST", "path": path, "handler": handler, "category": "NO_IDENTITY"}

    def test_new_violation_and_stale_entry_are_both_reported(self):
        baseline = [{"key": chk.vkey(self._viol("/old")), "category": "NO_IDENTITY"},
                    {"key": chk.vkey(self._viol("/same")), "category": "NO_IDENTITY"}]
        current = [self._viol("/same"), self._viol("/brand-new")]
        new, stale = chk.compare(current, baseline)
        self.assertEqual([v["path"] for v in new], ["/brand-new"])
        self.assertEqual([e["key"] for e in stale], [chk.vkey(self._viol("/old"))])

    def test_identical_sets_pass(self):
        new, stale = chk.compare([self._viol("/a")], [{"key": chk.vkey(self._viol("/a"))}])
        self.assertEqual((new, stale), ([], []))


class ForgedIdentity(unittest.TestCase):
    def test_actor_field_read_from_body_struct_is_listed(self):
        handlers = ('#[derive(Deserialize)] pub struct Grant { pub role_key: String, pub granted_by: String }\n'
                    'pub async fn h(claims: Claims, Json(req): Json<Grant>) { save(req.role_key, req.granted_by); }')
        res = one_route(handlers)
        res["fn_sources"] = {"h.rs": handlers}
        (hit,) = chk.forged_identity(res)
        self.assertEqual(hit["fields"], ["granted_by"])
        self.assertTrue(hit["sure"])

    def test_untrusted_value_key_is_listed_and_token_derived_one_is_not(self):
        bad = 'pub async fn h(Json(body): Json<Value>) { let who = body["approved_by"].as_str(); }'
        res = one_route(bad)
        res["fn_sources"] = {"h.rs": bad}
        self.assertEqual(len(chk.forged_identity(res)), 1)
        good = 'pub async fn h(claims: Claims, Json(body): Json<Value>) { let who = claims.sub; }'
        res = one_route(good)
        res["fn_sources"] = {"h.rs": good}
        self.assertEqual(chk.forged_identity(res), [])


class RealRepo(unittest.TestCase):
    def test_current_tree_matches_the_committed_baseline(self):
        """The same check CI runs: no new violations, no stale baseline entries."""
        self.assertEqual(chk.main([]), 0)

    def test_every_route_handler_is_resolved(self):
        a = chk.run_analysis()
        self.assertEqual([r["handler"] for r in a["routes"] if r["kind"] == "unresolved"], [])


if __name__ == "__main__":
    unittest.main()
