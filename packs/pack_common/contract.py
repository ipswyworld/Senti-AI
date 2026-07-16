from enum import Enum
from dataclasses import dataclass, field
from typing import List, Optional

class PackCategory(Enum):
    AGENT = "agent"
    BUSINESS_FUNCTION = "business_function"
    CAPABILITY = "capability"
    DEVELOPER = "developer"
    DOMAIN = "domain"
    FOUNDATION = "foundation"
    INDUSTRY = "industry"
    INTEGRATION = "integration"
    JURISDICTION = "jurisdiction"
    MARKETPLACE = "marketplace"
    TEMPLATE = "template"
    WORKFLOW = "workflow"

    @classmethod
    def from_str_loose(cls, s: str) -> Optional["PackCategory"]:
        if not s or not isinstance(s, str):
            return None
        norm = s.lower().replace("-", "_")
        if norm == "agent":
            return cls.AGENT
        elif norm in ("business_function", "businessfunction"):
            return cls.BUSINESS_FUNCTION
        elif norm == "capability":
            return cls.CAPABILITY
        elif norm == "developer":
            return cls.DEVELOPER
        elif norm == "domain":
            return cls.DOMAIN
        elif norm == "foundation":
            return cls.FOUNDATION
        elif norm in ("industry", "industry_pack"):
            return cls.INDUSTRY
        elif norm in ("integration", "connector"):
            return cls.INTEGRATION
        elif norm == "jurisdiction":
            return cls.JURISDICTION
        elif norm == "marketplace":
            return cls.MARKETPLACE
        elif norm in ("template", "dashboard"):
            return cls.TEMPLATE
        elif norm == "workflow":
            return cls.WORKFLOW
        return None


class PackLifecycleHookType(Enum):
    ON_INSTALL = "on_install"
    ON_ACTIVATE = "on_activate"
    ON_DEACTIVATE = "on_deactivate"
    ON_UNINSTALL = "on_uninstall"
    ON_UPGRADE = "on_upgrade"

    @classmethod
    def from_str_loose(cls, s: str) -> Optional["PackLifecycleHookType"]:
        if not s or not isinstance(s, str):
            return None
        norm = s.lower().replace("-", "_")
        if norm in ("on_install", "oninstall", "install"):
            return cls.ON_INSTALL
        elif norm in ("on_activate", "onactivate", "activate"):
            return cls.ON_ACTIVATE
        elif norm in ("on_deactivate", "ondeactivate", "deactivate"):
            return cls.ON_DEACTIVATE
        elif norm in ("on_uninstall", "onuninstall", "uninstall"):
            return cls.ON_UNINSTALL
        elif norm in ("on_upgrade", "onupgrade", "upgrade"):
            return cls.ON_UPGRADE
        return None


@dataclass
class PackCapability:
    capability_key: str
    display_name: str
    description: Optional[str] = None

    @classmethod
    def from_dict(cls, data: dict) -> "PackCapability":
        return cls(
            capability_key=data["capability_key"],
            display_name=data["display_name"],
            description=data.get("description")
        )

    def to_dict(self) -> dict:
        return {
            "capability_key": self.capability_key,
            "display_name": self.display_name,
            "description": self.description
        }


@dataclass
class PackManifest:
    pack_key: str
    display_name: str
    category: PackCategory
    version: str
    description: Optional[str] = None
    capabilities: List[PackCapability] = field(default_factory=list)
    required_permissions: List[str] = field(default_factory=list)
    lifecycle_hooks: List[PackLifecycleHookType] = field(default_factory=list)
    dependencies: dict = field(default_factory=dict)

    @classmethod
    def from_dict(cls, data: dict) -> "PackManifest":
        category_val = data["category"]
        if isinstance(category_val, str):
            category = PackCategory.from_str_loose(category_val) or PackCategory(category_val)
        else:
            category = category_val

        capabilities = [
            PackCapability.from_dict(c) if isinstance(c, dict) else c
            for c in data.get("capabilities", [])
        ]
        
        lifecycle_hooks = []
        for h in data.get("lifecycle_hooks", []):
            if isinstance(h, str):
                hook_type = PackLifecycleHookType.from_str_loose(h) or PackLifecycleHookType(h)
            else:
                hook_type = h
            lifecycle_hooks.append(hook_type)

        # Handle dependencies format: dict or list of dicts
        raw_deps = data.get("dependencies", {})
        dependencies = {}
        if isinstance(raw_deps, dict):
            dependencies = {str(k): str(v) for k, v in raw_deps.items()}
        elif isinstance(raw_deps, list):
            for dep in raw_deps:
                if isinstance(dep, dict) and "pack_key" in dep:
                    dependencies[dep["pack_key"]] = dep.get("version", "*")

        return cls(
            pack_key=data["pack_key"],
            display_name=data["display_name"],
            category=category,
            version=data.get("version", "1.0.0"),
            description=data.get("description"),
            capabilities=capabilities,
            required_permissions=data.get("required_permissions", []),
            lifecycle_hooks=lifecycle_hooks,
            dependencies=dependencies
        )

    def to_dict(self) -> dict:
        return {
            "pack_key": self.pack_key,
            "display_name": self.display_name,
            "description": self.description,
            "category": self.category.value,
            "version": self.version,
            "capabilities": [c.to_dict() for c in self.capabilities],
            "required_permissions": self.required_permissions,
            "lifecycle_hooks": [h.value for h in self.lifecycle_hooks],
            "dependencies": self.dependencies
        }


class PackLifecycleHook:
    """Base class for pack lifecycle hooks."""
    
    async def on_install(self, manifest: PackManifest) -> None:
        """Called when the pack is installed."""
        pass

    async def on_activate(self, manifest: PackManifest) -> None:
        """Called when the pack is activated."""
        pass

    async def on_deactivate(self, manifest: PackManifest) -> None:
        """Called when the pack is deactivated."""
        pass

    async def on_uninstall(self, manifest: PackManifest) -> None:
        """Called when the pack is uninstalled."""
        pass

    async def on_upgrade(self, manifest: PackManifest, from_version: str) -> None:
        """Called when the pack is upgraded from another version."""
        pass
