import pytest

from packs.compile_to_mcp import compile_all, compile_pack

CONTRACT = {"dataset": "invoices", "purpose": "sync", "allowed_fields": ["invoice_number"], "retention_days": 30,
            "processing_location": "Kenya"}


def manifest(**mcp):
    return {"pack_key": "integration.demo", "display_name": "Demo",
            "mcp": {"server_url": "https://mcp.example.com/rpc", "auth_type": "bearer", "contract": CONTRACT, **mcp}}


def test_a_pack_with_a_server_becomes_a_registration():
    entry = compile_pack(manifest())
    assert entry["connection"] == {"item_slug": "integration.demo", "server_name": "Demo",
                                   "server_url": "https://mcp.example.com/rpc", "auth_type": "bearer"}
    assert entry["contract"] == CONTRACT


def test_a_pack_without_a_server_is_not_registered():
    assert compile_pack({"pack_key": "x", "display_name": "X"}) is None


@pytest.mark.parametrize("bad", [
    {"server_url": "http://mcp.example.com"},
    {"server_url": "https://user:pw@mcp.example.com"},
    {"access_token": "secret"},
    {"auth_type": "magic"},
    {"contract": None},
    {"contract": {**CONTRACT, "retention_days": -1}},
    {"contract": {**CONTRACT, "retention_days": True}},
])
def test_unsafe_or_incomplete_manifests_are_refused(bad):
    with pytest.raises(ValueError):
        compile_pack(manifest(**bad))


def test_every_manifest_in_the_repo_compiles():
    assert compile_all()["errors"] == []
