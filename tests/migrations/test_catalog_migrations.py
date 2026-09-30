"""Migrations 20250101000112..115: template lifecycle/inheritance, institutional catalog,
widget catalog, layout presets.

Runs against a throwaway Postgres already migrated through these files
(default postgres://postgres:test@localhost:5544/senti, override with SENTI_TEST_DSN).
Every test works inside a transaction that is rolled back, so the database is left untouched.
Skipped automatically when the database is unreachable.
"""
import os

import psycopg2
import psycopg2.errors as pgerr
import pytest

DSN = os.environ.get("SENTI_TEST_DSN", "postgres://postgres:test@localhost:5544/senti")


@pytest.fixture
def cur():
    try:
        conn = psycopg2.connect(DSN, connect_timeout=3)
    except psycopg2.OperationalError as exc:  # pragma: no cover
        pytest.skip(f"test database unreachable: {exc}")
    conn.autocommit = False
    c = conn.cursor()
    try:
        yield c
    finally:
        conn.rollback()
        conn.close()


def one(cur, sql, *args):
    cur.execute(sql, args)
    return cur.fetchone()[0]


def expect_error(cur, exc_type, sql, *args):
    """Run sql inside a savepoint and assert it raises exc_type."""
    cur.execute("SAVEPOINT expect_err")
    with pytest.raises(exc_type):
        cur.execute(sql, args)
    cur.execute("ROLLBACK TO SAVEPOINT expect_err")


# ── seeded counts ────────────────────────────────────────────

def test_business_catalog_seeded_and_published(cur):
    assert one(cur, "SELECT count(*) FROM business_template_catalog WHERE status = 'published'") >= 14
    assert one(cur, "SELECT count(*) FROM business_template_catalog WHERE template_key IN ('retail','supermarket')") == 2
    assert one(cur, "SELECT count(*) FROM business_template_catalog WHERE parent_template_key = 'retail'") >= 5


def test_institutional_catalog_seeded(cur):
    assert one(cur, "SELECT count(*) FROM institutional_template_catalog") >= 17
    assert one(cur, "SELECT count(*) FROM institutional_template_catalog WHERE is_abstract") == 2
    assert one(cur, "SELECT count(*) FROM institutional_template_browse") >= 15
    cur.execute("SELECT template_key, regulators FROM institutional_template_catalog WHERE template_key = ANY(%s)",
                (["bank", "sacco_federation", "insurance_company", "pension_fund_administrator", "asset_manager"],))
    regs = {k: r for k, r in cur.fetchall()}
    assert regs == {"bank": ["CBK"], "sacco_federation": ["SASRA"], "insurance_company": ["IRA"],
                    "pension_fund_administrator": ["RBA"], "asset_manager": ["CMA"]}


def test_widget_catalog_seeded(cur):
    assert one(cur, "SELECT count(*) FROM widget_catalog") >= 64
    assert one(cur, "SELECT count(*) FROM widget_catalog WHERE implementation_status = 'available'") >= 17
    # every widget referenced by a catalog default_widgets is registered
    assert one(cur, "SELECT count(*) FROM template_widgets") >= 89
    assert one(cur, """SELECT count(*) FROM business_template_catalog c, jsonb_array_elements(c.default_widgets) e
                       WHERE NOT EXISTS (SELECT 1 FROM widget_catalog w WHERE w.widget_key = e->>'widget_key')""") == 0
    assert one(cur, """SELECT count(*) FROM institutional_template_catalog c, jsonb_array_elements(c.default_widgets) e
                       WHERE NOT EXISTS (SELECT 1 FROM widget_catalog w WHERE w.widget_key = e->>'widget_key')""") == 0


def test_layout_presets_seeded(cur):
    cur.execute("SELECT preset_key FROM layout_presets WHERE tenant_id IS NULL ORDER BY 1")
    assert [r[0] for r in cur.fetchall()] == ["analyst", "executive", "minimal", "three_column"]


# ── inheritance flattening ───────────────────────────────────

def test_resolve_business_template_flattens_parent(cur):
    cur.execute("SELECT chain, widgets, terminology FROM resolve_business_template('mini_market')")
    chain, widgets, terminology = cur.fetchone()
    assert chain == ["retail", "mini_market"]
    keys = [w["widget_key"] for w in widgets]
    assert set(keys) == {"POS_GRID", "STOCK_COUNTER", "DEBT_LEDGER", "SHIFT_CASHDROP"}
    assert [w["display_order"] for w in widgets] == list(range(len(widgets)))
    assert terminology["shift"] == "cashier shift" and terminology["customer"] == "customer"
    assert one(cur, "SELECT count(*) FROM resolve_business_template('does_not_exist')") == 0


def test_resolve_institutional_template_unions_modules_and_regulators(cur):
    cur.execute("SELECT chain, modules, regulators, widgets FROM resolve_institutional_template('bank')")
    chain, modules, regulators, widgets = cur.fetchone()
    assert chain == ["institution_base", "lending_institution_base", "bank"]
    assert {"ledger", "tenant_admin", "loans", "aml", "treasury", "branch_ops"} <= set(modules)
    assert regulators == ["CBK"]
    assert {"CORE_LEDGER_VIEW", "LOAN_ORIGINATION", "BRANCH_TELLER_PORTAL"} <= {w["widget_key"] for w in widgets}


def test_resolve_workspace_template_matches_compose_walk(cur):
    cur.execute("SELECT chain, components, capabilities FROM resolve_workspace_template('ceo')")
    chain, components, capabilities = cur.fetchone()
    assert chain == ["default", "executive", "ceo"]
    assert "revenue_widget" in components and "my_day" in components
    assert "approve_budget" in capabilities


def test_resolved_template_widgets_marks_inherited_source(cur):
    cur.execute("SELECT widget_key, inherited_from FROM resolved_template_widgets('business', 'mini_market')")
    src = dict(cur.fetchall())
    assert src["DEBT_LEDGER"] == "retail" and src["SHIFT_CASHDROP"] == "mini_market"


# ── cycle protection ─────────────────────────────────────────

def test_self_parent_rejected(cur):
    expect_error(cur, pgerr.CheckViolation,
                 "UPDATE business_template_catalog SET parent_template_key = 'retail' WHERE template_key = 'retail'")


def test_cycle_rejected_business(cur):
    # mini_market -> retail already; making retail -> mini_market closes a loop
    expect_error(cur, pgerr.CheckViolation,
                 "UPDATE business_template_catalog SET parent_template_key = 'mini_market' WHERE template_key = 'retail'")


def test_cycle_rejected_institutional_and_workspace(cur):
    expect_error(cur, pgerr.CheckViolation,
                 "UPDATE institutional_template_catalog SET parent_template_key = 'bank' WHERE template_key = 'institution_base'")
    expect_error(cur, pgerr.CheckViolation,
                 "UPDATE workspace_templates SET parent_template_key = 'superadmin' WHERE template_key = 'default'")


def test_depth_over_six_rejected(cur):
    prev = "retail"
    for i in range(1, 6):   # zz_depth_k has k ancestors (retail is the root)
        cur.execute("INSERT INTO business_template_catalog (template_key, display_name, category, parent_template_key)"
                    " VALUES (%s, 'x', 'test', %s)", (f"zz_depth_{i}", prev))
        prev = f"zz_depth_{i}"
    # 6 ancestors is the cap; a 7th is rejected.
    cur.execute("INSERT INTO business_template_catalog (template_key, display_name, category, parent_template_key)"
                " VALUES ('zz_depth_6', 'x', 'test', %s)", (prev,))
    expect_error(cur, pgerr.CheckViolation,
                 "INSERT INTO business_template_catalog (template_key, display_name, category, parent_template_key)"
                 " VALUES ('zz_depth_7', 'x', 'test', 'zz_depth_6')")
    expect_error(cur, pgerr.CheckViolation,
                 "INSERT INTO business_template_catalog (template_key, display_name, category, parent_template_key)"
                 " VALUES ('zz_depth_8', 'x', 'test', 'zz_depth_6')")


def test_chain_function_terminates_on_preexisting_cycle(cur):
    # Force a cycle past the guard (as if written by a bulk load) and prove the readers still terminate.
    cur.execute("ALTER TABLE business_template_catalog DISABLE TRIGGER trg_template_parent_guard")
    cur.execute("UPDATE business_template_catalog SET parent_template_key = 'mini_market' WHERE template_key = 'retail'")
    cur.execute("SELECT template_key FROM template_chain('business', 'mini_market')")
    keys = [r[0] for r in cur.fetchall()]
    assert sorted(keys) == ["mini_market", "retail"]          # each visited once
    assert one(cur, "SELECT count(*) FROM resolve_business_template('mini_market')") == 1


def test_unknown_chain_kind_rejected(cur):
    expect_error(cur, pgerr.InvalidParameterValue, "SELECT * FROM template_chain('nope', 'x')")


# ── lifecycle + CHECK constraints ────────────────────────────

def test_bad_template_status_rejected(cur):
    expect_error(cur, pgerr.CheckViolation,
                 "UPDATE business_template_catalog SET status = 'archived' WHERE template_key = 'kiosk'")
    expect_error(cur, pgerr.CheckViolation,
                 "UPDATE institutional_template_catalog SET status = 'live' WHERE template_key = 'bank'")
    expect_error(cur, pgerr.CheckViolation,
                 "UPDATE layout_presets SET status = 'retired' WHERE preset_key = 'executive'")


def test_lifecycle_timestamps_and_browse_filter(cur):
    cur.execute("INSERT INTO business_template_catalog (template_key, display_name, category, status)"
                " VALUES ('zz_draft', 'Draft', 'test', 'draft')")
    assert one(cur, "SELECT published_at IS NULL FROM business_template_catalog WHERE template_key = 'zz_draft'")
    assert one(cur, "SELECT count(*) FROM business_template_browse WHERE template_key = 'zz_draft'") == 0
    cur.execute("UPDATE business_template_catalog SET status = 'published' WHERE template_key = 'zz_draft'")
    assert one(cur, "SELECT published_at IS NOT NULL FROM business_template_catalog WHERE template_key = 'zz_draft'")
    assert one(cur, "SELECT count(*) FROM business_template_browse WHERE template_key = 'zz_draft'") == 1
    cur.execute("UPDATE business_template_catalog SET status = 'deprecated' WHERE template_key = 'zz_draft'")
    assert one(cur, "SELECT deprecated_at IS NOT NULL FROM business_template_catalog WHERE template_key = 'zz_draft'")
    assert one(cur, "SELECT count(*) FROM business_template_browse WHERE template_key = 'zz_draft'") == 0


def test_institutional_regulator_check_rejects_invented_body(cur):
    expect_error(cur, pgerr.CheckViolation,
                 "UPDATE institutional_template_catalog SET regulators = ARRAY['FOO'] WHERE template_key = 'bank'")


def test_widget_catalog_checks(cur):
    base = ("INSERT INTO widget_catalog (widget_key, display_name, category, {col}) VALUES ('ZZ_W', 'w', 'c', %s)")
    expect_error(cur, pgerr.CheckViolation, base.format(col="required_tier"), "enterprise")
    expect_error(cur, pgerr.CheckViolation, base.format(col="implementation_status"), "beta")
    expect_error(cur, pgerr.CheckViolation,
                 "INSERT INTO widget_catalog (widget_key, display_name, category) VALUES ('lower_case', 'w', 'c')")
    expect_error(cur, pgerr.CheckViolation,
                 "INSERT INTO widget_catalog (widget_key, display_name, category, default_w, min_w) VALUES ('ZZ_W', 'w', 'c', 2, 5)")
    expect_error(cur, pgerr.CheckViolation,
                 "INSERT INTO widget_catalog (widget_key, display_name, category, default_w, max_w) VALUES ('ZZ_W', 'w', 'c', 6, 20)")


def test_template_widgets_integrity(cur):
    expect_error(cur, pgerr.ForeignKeyViolation,
                 "INSERT INTO template_widgets (template_kind, template_key, widget_key) VALUES ('business','kiosk','NO_SUCH_WIDGET')")
    expect_error(cur, pgerr.ForeignKeyViolation,
                 "INSERT INTO template_widgets (template_kind, template_key, widget_key) VALUES ('business','no_such_tpl','POS_GRID')")
    expect_error(cur, pgerr.CheckViolation,
                 "INSERT INTO template_widgets (template_kind, template_key, widget_key) VALUES ('staff','x','POS_GRID')")


def test_widget_allowed_gate(cur):
    assert one(cur, "SELECT widget_allowed('AML_SCREENING_DASHBOARD','institutional',ARRAY['admin'])") is True
    assert one(cur, "SELECT widget_allowed('AML_SCREENING_DASHBOARD','business',ARRAY['admin'])") is False
    assert one(cur, "SELECT widget_allowed('AML_SCREENING_DASHBOARD','institutional',ARRAY['member'])") is False
    assert one(cur, "SELECT widget_allowed('POS_GRID','business')") is True
    assert one(cur, "SELECT widget_allowed('NO_SUCH','business')") is False


def test_layout_preset_checks(cur):
    expect_error(cur, pgerr.CheckViolation,
                 "INSERT INTO layout_presets (preset_key, display_name, size_mode) VALUES ('p1','P','huge')")
    expect_error(cur, pgerr.CheckViolation,
                 "INSERT INTO layout_presets (preset_key, display_name, columns) VALUES ('p2','P',0)")
    expect_error(cur, pgerr.CheckViolation,
                 "INSERT INTO layout_presets (preset_key, display_name) VALUES ('Bad Key','P')")
    expect_error(cur, pgerr.UniqueViolation,
                 "INSERT INTO layout_presets (preset_key, display_name) VALUES ('executive','dup')")


# ── apply_layout_preset ──────────────────────────────────────

def test_apply_layout_preset_merges_into_installed_widgets(cur):
    cur.execute("INSERT INTO tenants (tenant_id, name) VALUES ('zz-lp-t1', 'lp')")
    cur.execute("INSERT INTO installed_widgets (tenant_id, widget_key, layout_config) VALUES"
                " ('zz-lp-t1','POS_GRID','{\"custom\":true}'), ('zz-lp-t1','DEBT_LEDGER','{}'), ('zz-lp-t1','FREE_TEXT_KEY','{}')")
    assert one(cur, "SELECT apply_layout_preset('zz-lp-t1', 'three_column')") == 3
    cur.execute("SELECT widget_key, layout_config FROM installed_widgets WHERE tenant_id = 'zz-lp-t1'")
    cfg = dict(cur.fetchall())
    assert cfg["POS_GRID"]["custom"] is True                  # tenant customisation preserved
    assert cfg["POS_GRID"]["zone"] == "left" and cfg["POS_GRID"]["preset"] == "three_column"
    assert cfg["POS_GRID"]["w"] <= 4                          # capped at zone_span
    assert cfg["FREE_TEXT_KEY"]["zone"] == "center" and "w" not in cfg["FREE_TEXT_KEY"]
    assert one(cur, "SELECT apply_layout_preset('zz-lp-t1', 'minimal')") == 3
    cur.execute("SELECT layout_config FROM installed_widgets WHERE tenant_id='zz-lp-t1' AND widget_key='POS_GRID'")
    assert cur.fetchone()[0]["max_visible"] == 4
    expect_error(cur, pgerr.NoDataFound, "SELECT apply_layout_preset('zz-lp-t1', 'no_such_preset')")


# ── RLS ──────────────────────────────────────────────────────

RLS_TABLES = ["business_template_catalog", "institutional_template_catalog", "widget_catalog",
              "template_widgets", "layout_presets"]


def test_rls_enabled_on_every_new_or_changed_table(cur):
    cur.execute("SELECT relname, relrowsecurity FROM pg_class WHERE relname = ANY(%s)", (RLS_TABLES,))
    assert dict(cur.fetchall()) == {t: True for t in RLS_TABLES}
    cur.execute("SELECT tablename, policyname FROM pg_policies WHERE tablename = ANY(%s)", (RLS_TABLES,))
    pol = {}
    for t, p in cur.fetchall():
        pol.setdefault(t, set()).add(p)
    for t in RLS_TABLES:
        assert "bypass_rls" in pol[t], t
    assert {"tenant_isolation_read", "tenant_isolation_write", "app_user_permissive"} <= pol["layout_presets"]


def test_app_user_can_read_but_not_write_catalogs(cur):
    cur.execute("SET LOCAL ROLE app_user")
    for t in ["business_template_catalog", "institutional_template_catalog", "widget_catalog", "template_widgets"]:
        assert one(cur, f"SELECT count(*) FROM {t}") > 0
    expect_error(cur, pgerr.InsufficientPrivilege,
                 "INSERT INTO widget_catalog (widget_key, display_name, category) VALUES ('ZZ_NEW','n','c')")
    expect_error(cur, pgerr.InsufficientPrivilege,
                 "INSERT INTO institutional_template_catalog (template_key, display_name, category) VALUES ('zz','n','c')")
    # UPDATE is granted on business_template_catalog (migration 13) but RLS leaves no write policy: 0 rows touched
    cur.execute("UPDATE business_template_catalog SET description = 'hacked' WHERE template_key = 'kiosk'")
    assert cur.rowcount == 0
    cur.execute("RESET ROLE")


def test_layout_presets_tenant_isolation(cur):
    cur.execute("INSERT INTO tenants (tenant_id, name) VALUES ('zz-lp-a','a'), ('zz-lp-b','b')")
    cur.execute("INSERT INTO layout_presets (preset_key, tenant_id, display_name) VALUES"
                " ('mine','zz-lp-a','A preset'), ('theirs','zz-lp-b','B preset')")
    cur.execute("SET LOCAL ROLE app_user")
    cur.execute("SELECT set_config('app.tenant_id', 'zz-lp-a', true)")
    cur.execute("SELECT preset_key FROM layout_presets")
    visible = {r[0] for r in cur.fetchall()}
    assert {"mine", "executive", "minimal"} <= visible          # own + global
    assert "theirs" not in visible
    expect_error(cur, pgerr.InsufficientPrivilege,
                 "INSERT INTO layout_presets (preset_key, tenant_id, display_name) VALUES ('x','zz-lp-b','x')")
    expect_error(cur, pgerr.InsufficientPrivilege,
                 "INSERT INTO layout_presets (preset_key, tenant_id, display_name) VALUES ('g',NULL,'global')")
    cur.execute("INSERT INTO layout_presets (preset_key, tenant_id, display_name) VALUES ('ok','zz-lp-a','ok')")
    cur.execute("UPDATE layout_presets SET description = 'x' WHERE preset_key = 'executive'")
    assert cur.rowcount == 0                                    # cannot edit a global preset
    cur.execute("RESET ROLE")
