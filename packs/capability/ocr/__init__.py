# packs/capability/ocr/__init__.py
from packs.pack_common.contract import PackLifecycleHook

class OCRPackMetadata(PackLifecycleHook):
    """Category specific metadata and lifecycle hooks for capability.ocr."""
    category = "capability"
    subcategory = "ocr"
