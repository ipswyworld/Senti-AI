# packs/template/__init__.py
from packs.pack_common.contract import PackLifecycleHook

class TemplatePackMetadata(PackLifecycleHook):
    """Category specific metadata and lifecycle hooks for template."""
    category = "template"
    subcategory = ""
