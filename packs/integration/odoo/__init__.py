# packs/integration/odoo/__init__.py
from packs.pack_common.contract import PackLifecycleHook

class OdooPackMetadata(PackLifecycleHook):
    """Category specific metadata and lifecycle hooks for integration.odoo."""
    category = "integration"
    subcategory = "odoo"
