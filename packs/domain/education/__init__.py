# packs/domain/education/__init__.py
from packs.pack_common.contract import PackLifecycleHook

class EducationPackMetadata(PackLifecycleHook):
    """Category specific metadata and lifecycle hooks for domain.education."""
    category = "domain"
    subcategory = "education"
