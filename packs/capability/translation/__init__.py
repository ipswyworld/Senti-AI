# packs/capability/translation/__init__.py
from packs.pack_common.contract import PackLifecycleHook

class TranslationPackMetadata(PackLifecycleHook):
    """Category specific metadata and lifecycle hooks for capability.translation."""
    category = "capability"
    subcategory = "translation"
