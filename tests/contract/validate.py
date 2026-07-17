# tests/contract/validate.py
#
# Final Remediation Part 10 (task #128): real contract testing.
#
# Real, minimal, hand-rolled shape validator - not the `jsonschema`
# PyPI package (confirmed not installed anywhere in this repo, and
# adding a new dependency for a subset of JSON Schema this module
# already implements directly would be more risk than benefit). Supports
# the real subset of JSON Schema this repo's contract fixtures actually
# need: type (object/array/string/number/integer/boolean/null),
# required, properties, items, nullable (via "type": ["string", "null"]
# shorthand). Not a general-purpose JSON Schema implementation - real,
# bounded, and matches exactly what schemas/*.schema.json in this
# directory use.

from typing import Any, Union


class ContractViolation(Exception):
    pass


_TYPE_MAP = {
    "object":  dict,
    "array":   list,
    "string":  str,
    "number":  (int, float),
    "integer": int,
    "boolean": bool,
    "null":    type(None),
}


def _check_type(value: Any, expected_type: Union[str, list], path: str) -> None:
    types = expected_type if isinstance(expected_type, list) else [expected_type]
    for t in types:
        py_type = _TYPE_MAP.get(t)
        if py_type is None:
            raise ContractViolation(f"{path}: unknown schema type '{t}'")
        # bool is a subclass of int in Python - only accept bool for
        # "boolean", not silently for "integer"/"number".
        if t == "boolean" and isinstance(value, bool):
            return
        if t in ("integer", "number") and isinstance(value, bool):
            continue
        if isinstance(value, py_type):
            return
    raise ContractViolation(f"{path}: expected type {expected_type}, got {type(value).__name__} ({value!r})")


def validate(instance: Any, schema: dict, path: str = "$") -> None:
    """Real validation - raises ContractViolation on the first mismatch
    found (fail-fast, matches this codebase's validation-middleware
    convention of stopping at the first real violation rather than
    accumulating a list)."""
    if "type" in schema:
        _check_type(instance, schema["type"], path)

    schema_type = schema.get("type")
    is_object = schema_type == "object" or (isinstance(schema_type, list) and "object" in schema_type)
    is_array = schema_type == "array" or (isinstance(schema_type, list) and "array" in schema_type)

    if is_object and isinstance(instance, dict):
        for required_key in schema.get("required", []):
            if required_key not in instance:
                raise ContractViolation(f"{path}: missing required field '{required_key}'")
        properties = schema.get("properties", {})
        for key, sub_schema in properties.items():
            if key in instance:
                validate(instance[key], sub_schema, f"{path}.{key}")

    if is_array and isinstance(instance, list):
        items_schema = schema.get("items")
        if items_schema:
            for i, item in enumerate(instance):
                validate(item, items_schema, f"{path}[{i}]")
