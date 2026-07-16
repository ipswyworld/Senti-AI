import re
from typing import Dict, Any, List
from packs.pack_common.contract import PackCategory, PackLifecycleHookType

class PackValidationError(ValueError):
    """Exception raised when a pack manifest fails validation."""
    pass


MANIFEST_JSON_SCHEMA = {
    "$schema": "http://json-schema.org/draft-07/schema#",
    "title": "PackManifest",
    "type": "object",
    "properties": {
        "pack_key": {
            "type": "string",
            "pattern": "^[a-z0-9_.-]+$"
        },
        "display_name": {
            "type": "string",
            "minLength": 1
        },
        "description": {
            "type": ["string", "null"]
        },
        "category": {
            "type": "string"
        },
        "version": {
            "type": "string"
        },
        "capabilities": {
            "type": "array",
            "items": {
                "type": "object",
                "properties": {
                    "capability_key": {"type": "string"},
                    "display_name": {"type": "string"},
                    "description": {"type": ["string", "null"]}
                },
                "required": ["capability_key", "display_name"]
            }
        },
        "required_permissions": {
            "type": "array",
            "items": {"type": "string"}
        },
        "lifecycle_hooks": {
            "type": "array",
            "items": {
                "type": "string"
            }
        },
        "dependencies": {
            "type": ["object", "array"]
        }
    },
    "required": ["pack_key", "display_name", "category"]
}

def is_valid_key(key: str) -> bool:
    return bool(key and re.match(r'^[a-z0-9_.-]+$', key))

def validate_manifest_json(raw: Dict[str, Any]) -> Dict[str, Any]:
    """
    Validates a raw manifest dictionary against standard schemas and rules.
    Returns a cleaned, validated manifest dictionary with defaults populated.
    Raises PackValidationError if validation fails.
    """
    if not isinstance(raw, dict):
        raise PackValidationError("Manifest must be a JSON object")

    # 1. pack_key
    if "pack_key" not in raw:
        raise PackValidationError("pack manifest missing required field 'pack_key'")
    pack_key = raw["pack_key"]
    if not isinstance(pack_key, str) or not is_valid_key(pack_key):
        raise PackValidationError(
            f"pack_key '{pack_key}' is invalid - must be non-empty, lowercase, "
            "and use only letters/digits/underscore/dot/hyphen"
        )

    # 2. display_name
    if "display_name" not in raw:
        raise PackValidationError("pack manifest missing required field 'display_name'")
    display_name = raw["display_name"]
    if not isinstance(display_name, str) or not display_name.strip():
        raise PackValidationError("pack manifest missing required field 'display_name' or it is empty")

    # 3. category
    if "category" not in raw:
        raise PackValidationError("pack manifest missing required field 'category'")
    category_str = raw["category"]
    if not isinstance(category_str, str):
        raise PackValidationError("category must be a string")
    
    category_enum = PackCategory.from_str_loose(category_str)
    if category_enum is None:
        raise PackValidationError(
            f"pack category '{category_str}' is not a recognized category - valid: "
            "agent, business_function, capability, developer, domain, foundation, "
            "industry, integration, jurisdiction, marketplace, template, workflow"
        )
    category = category_enum.value

    # 4. version
    version = raw.get("version", "1.0.0")
    if not isinstance(version, str):
        raise PackValidationError("version must be a string")
    
    from packs.pack_common.utils import parse_semver
    try:
        parse_semver(version)
    except ValueError as e:
        raise PackValidationError(f"pack version '{version}' is not valid semver: {str(e)}")

    # 5. capabilities
    capabilities = raw.get("capabilities", [])
    if not isinstance(capabilities, list):
        raise PackValidationError("capabilities must be a list")
    
    validated_caps = []
    for cap in capabilities:
        if not isinstance(cap, dict):
            raise PackValidationError("Each capability must be an object")
        if "capability_key" not in cap or "display_name" not in cap:
            raise PackValidationError("Capability missing required field 'capability_key' or 'display_name'")
        validated_caps.append({
            "capability_key": str(cap["capability_key"]),
            "display_name": str(cap["display_name"]),
            "description": cap.get("description")
        })

    # 6. required_permissions
    required_permissions = raw.get("required_permissions", [])
    if not isinstance(required_permissions, list):
        raise PackValidationError("required_permissions must be a list")
    validated_perms = [str(p) for p in required_permissions]

    # 7. lifecycle_hooks
    lifecycle_hooks = raw.get("lifecycle_hooks", [])
    if not isinstance(lifecycle_hooks, list):
        raise PackValidationError("lifecycle_hooks must be a list")
    
    validated_hooks = []
    for hook in lifecycle_hooks:
        if not isinstance(hook, str):
            raise PackValidationError("lifecycle_hooks must be a list of strings")
        hook_enum = PackLifecycleHookType.from_str_loose(hook)
        if hook_enum is None:
            raise PackValidationError(f"Unknown lifecycle hook: '{hook}'")
        validated_hooks.append(hook_enum.value)

    # 8. dependencies
    dependencies = raw.get("dependencies", {})
    if not isinstance(dependencies, (dict, list)):
        raise PackValidationError("dependencies must be a dictionary or a list")

    validated_deps = {}
    if isinstance(dependencies, dict):
        for k, v in dependencies.items():
            if not isinstance(k, str) or not isinstance(v, str):
                raise PackValidationError("Dependency pack_key and version constraint must be strings")
            validated_deps[k] = v
    elif isinstance(dependencies, list):
        for dep in dependencies:
            if not isinstance(dep, dict):
                raise PackValidationError("Each dependency in a list must be an object")
            if "pack_key" not in dep:
                raise PackValidationError("Dependency object missing required field 'pack_key'")
            k = dep["pack_key"]
            v = dep.get("version", "*")
            if not isinstance(k, str) or not isinstance(v, str):
                raise PackValidationError("Dependency pack_key and version constraint must be strings")
            validated_deps[k] = v

    return {
        "pack_key": pack_key,
        "display_name": display_name,
        "description": raw.get("description"),
        "category": category,
        "version": version,
        "capabilities": validated_caps,
        "required_permissions": validated_perms,
        "lifecycle_hooks": validated_hooks,
        "dependencies": validated_deps
    }
