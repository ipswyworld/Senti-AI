import os
import json
import uuid
import sys
import importlib.util
from datetime import datetime, timezone
from typing import Dict, Any, List, Optional

from packs.pack_common.contract import PackManifest, PackLifecycleHook, PackCategory
from packs.pack_common.event import PackEventKind
from packs.pack_common.schema import validate_manifest_json
from packs.pack_common.utils import match_version

class PackMarketplaceManager:
    def __init__(self, packs_root: Optional[str] = None):
        if packs_root is None:
            # Default to the parent directory of this file's directory (i.e. 'packs/')
            self.packs_root = os.path.abspath(os.path.join(os.path.dirname(__file__), ".."))
        else:
            self.packs_root = os.path.abspath(packs_root)
            
        self.storage_dir = self.packs_root
        
    def _load_installed_file(self) -> Dict[str, Dict[str, Any]]:
        path = os.path.join(self.storage_dir, "installed.json")
        if not os.path.exists(path):
            return {}
        try:
            with open(path, "r", encoding="utf-8") as f:
                data = json.load(f)
                if isinstance(data, dict):
                    return data
                return {}
        except Exception:
            return {}

    def _save_installed_file(self, installed: Dict[str, Dict[str, Any]]) -> None:
        path = os.path.join(self.storage_dir, "installed.json")
        try:
            with open(path, "w", encoding="utf-8") as f:
                json.dump(installed, f, indent=2)
        except Exception:
            pass

    def _get_db_connection(self):
        db_url = os.environ.get("DATABASE_URL")
        if not db_url:
            return None
        if db_url.startswith("postgres://"):
            db_url = "postgresql://" + db_url[len("postgres://"):]
        try:
            import psycopg2
            conn = psycopg2.connect(db_url, connect_timeout=2)
            conn.autocommit = True
            return conn
        except Exception:
            return None

    def _scan_available_packs(self) -> Dict[str, PackManifest]:
        available = {}
        # Scan standard category directories under packs_root
        categories = [cat.value for cat in PackCategory]
        
        for category in categories:
            cat_dir = os.path.join(self.packs_root, category)
            if not os.path.exists(cat_dir) or not os.path.isdir(cat_dir):
                continue
                
            for pack_name in os.listdir(cat_dir):
                pack_dir = os.path.join(cat_dir, pack_name)
                if not os.path.isdir(pack_dir):
                    continue
                
                manifest_path = os.path.join(pack_dir, "manifest.json")
                if os.path.exists(manifest_path):
                    try:
                        with open(manifest_path, "r", encoding="utf-8") as f:
                            raw = json.load(f)
                        raw.setdefault("category", category)
                        raw.setdefault("pack_key", pack_name)
                        
                        validated = validate_manifest_json(raw)
                        manifest = PackManifest.from_dict(validated)
                        available[manifest.pack_key] = manifest
                    except Exception:
                        pass
        return available

    def _load_pack_hooks(self, pack_key: str, category: str) -> Optional[PackLifecycleHook]:
        pack_dir = os.path.join(self.packs_root, category, pack_key)
        if not os.path.exists(pack_dir):
            return None

        hooks_file = None
        for filename in ["hooks.py", "__init__.py"]:
            path = os.path.join(pack_dir, filename)
            if os.path.exists(path):
                hooks_file = path
                break

        if not hooks_file:
            return None

        try:
            module_name = f"packs_dynamic_{pack_key}"
            spec = importlib.util.spec_from_file_location(module_name, hooks_file)
            if spec is None or spec.loader is None:
                return None
            module = importlib.util.module_from_spec(spec)
            sys.modules[module_name] = module
            spec.loader.exec_module(module)

            # 1. Search for subclass of PackLifecycleHook
            for attr_name in dir(module):
                attr = getattr(module, attr_name)
                if (isinstance(attr, type) and 
                        issubclass(attr, PackLifecycleHook) and 
                        attr is not PackLifecycleHook):
                    return attr()

            # 2. Search for common hook class names
            for name in ["LifecycleHooks", "PackLifecycle", "LifecycleHook", "Hooks"]:
                if hasattr(module, name):
                    attr = getattr(module, name)
                    if isinstance(attr, type):
                        return attr()

            # 3. Functional hook wrapper
            class FunctionalHook(PackLifecycleHook):
                def __init__(self, mod):
                    self.mod = mod
                async def on_install(self, manifest: PackManifest) -> None:
                    if hasattr(self.mod, "on_install"):
                        res = getattr(self.mod, "on_install")(manifest)
                        if hasattr(res, "__await__"):
                            await res
                async def on_activate(self, manifest: PackManifest) -> None:
                    if hasattr(self.mod, "on_activate"):
                        res = getattr(self.mod, "on_activate")(manifest)
                        if hasattr(res, "__await__"):
                            await res
                async def on_deactivate(self, manifest: PackManifest) -> None:
                    if hasattr(self.mod, "on_deactivate"):
                        res = getattr(self.mod, "on_deactivate")(manifest)
                        if hasattr(res, "__await__"):
                            await res
                async def on_uninstall(self, manifest: PackManifest) -> None:
                    if hasattr(self.mod, "on_uninstall"):
                        res = getattr(self.mod, "on_uninstall")(manifest)
                        if hasattr(res, "__await__"):
                            await res
                async def on_upgrade(self, manifest: PackManifest, from_version: str) -> None:
                    if hasattr(self.mod, "on_upgrade"):
                        res = getattr(self.mod, "on_upgrade")(manifest, from_version)
                        if hasattr(res, "__await__"):
                            await res

            return FunctionalHook(module)
        except Exception as e:
            raise ImportError(f"Failed to load lifecycle hooks from {hooks_file}: {e}") from e

    async def list_packs(self) -> Dict[str, List[Dict[str, Any]]]:
        """
        Lists all available and installed packs.
        """
        available_manifests = self._scan_available_packs()
        installed_map = self._load_installed_file()
        
        # Merge with database state if available
        conn = self._get_db_connection()
        if conn:
            try:
                cur = conn.cursor()
                cur.execute(
                    "SELECT plugin_id, plugin_key, display_name, description, plugin_type, version, manifest, is_active FROM plugins"
                )
                for row in cur.fetchall():
                    pid, pkey, dname, desc, ptype, ver, manifest_db, active = row
                    
                    # Convert manifest
                    if isinstance(manifest_db, str):
                        try:
                            manifest_dict = json.loads(manifest_db)
                        except Exception:
                            manifest_dict = {}
                    elif isinstance(manifest_db, dict):
                        manifest_dict = manifest_db
                    else:
                        manifest_dict = {}
                        
                    manifest_dict.setdefault("pack_key", pkey)
                    manifest_dict.setdefault("display_name", dname)
                    manifest_dict.setdefault("description", desc)
                    manifest_dict.setdefault("category", ptype)
                    manifest_dict.setdefault("version", ver)
                    
                    installed_map[pkey] = {
                        "plugin_id": str(pid),
                        "pack_key": pkey,
                        "display_name": dname,
                        "category": ptype,
                        "version": ver,
                        "is_active": bool(active),
                        "manifest": manifest_dict,
                        "source": "database"
                    }
                cur.close()
                conn.close()
            except Exception:
                pass

        available_list = [m.to_dict() for m in available_manifests.values()]
        installed_list = list(installed_map.values())
        
        return {
            "available": available_list,
            "installed": installed_list
        }

    async def install_pack(self, pack_id: str, version: Optional[str] = None) -> Dict[str, Any]:
        """
        Installs a pack, checking dynamic dependencies and running lifecycle hooks.
        `pack_id` refers to the `pack_key` of the available pack.
        """
        available = self._scan_available_packs()
        if pack_id not in available:
            raise ValueError(f"Pack '{pack_id}' is not available in the marketplace.")
            
        manifest = available[pack_id]
        
        # 1. Validate version match if constraint is specified
        if version and version != "latest" and version != "*":
            if not match_version(manifest.version, version):
                raise ValueError(
                    f"Available version '{manifest.version}' of pack '{pack_id}' "
                    f"does not satisfy the requested version requirement '{version}'"
                )
                
        # 2. Check dynamic dependencies
        installed_info = await self.list_packs()
        installed_dict = {item["pack_key"]: item for item in installed_info["installed"]}
        
        for dep_key, dep_constraint in manifest.dependencies.items():
            if dep_key not in installed_dict:
                raise ValueError(
                    f"Dependency check failed: Pack '{pack_id}' requires dependency "
                    f"'{dep_key}' (version constraint: '{dep_constraint}'), which is not installed."
                )
            
            dep_installed_ver = installed_dict[dep_key]["version"]
            if not match_version(dep_installed_ver, dep_constraint):
                raise ValueError(
                    f"Dependency check failed: Pack '{pack_id}' requires dependency "
                    f"'{dep_key}' (version constraint: '{dep_constraint}'), but the installed "
                    f"version is '{dep_installed_ver}'."
                )

        # 3. Load hooks and run on_install or on_upgrade
        hooks = self._load_pack_hooks(manifest.pack_key, manifest.category.value)
        
        is_upgrade = pack_id in installed_dict
        old_version = installed_dict[pack_id]["version"] if is_upgrade else None
        
        if hooks:
            if is_upgrade and old_version != manifest.version:
                await hooks.on_upgrade(manifest, old_version)
            else:
                await hooks.on_install(manifest)
            await hooks.on_activate(manifest)
            
        # 4. Persist installation status
        plugin_uuid = installed_dict[pack_id].get("plugin_id") if is_upgrade else str(uuid.uuid4())
        
        installed_map = self._load_installed_file()
        installed_map[pack_id] = {
            "plugin_id": plugin_uuid,
            "pack_key": manifest.pack_key,
            "display_name": manifest.display_name,
            "category": manifest.category.value,
            "version": manifest.version,
            "is_active": True,
            "manifest": manifest.to_dict(),
            "installed_at": datetime.now(timezone.utc).isoformat()
        }
        self._save_installed_file(installed_map)
        
        conn = self._get_db_connection()
        if conn:
            try:
                cur = conn.cursor()
                manifest_json_str = json.dumps(manifest.to_dict())
                
                # Check if exists
                cur.execute("SELECT plugin_id FROM plugins WHERE plugin_key = %s", (manifest.pack_key,))
                exists = cur.fetchone()
                
                if exists:
                    cur.execute(
                        """UPDATE plugins 
                           SET display_name = %s, description = %s, version = %s, manifest = %s, is_active = TRUE, updated_at = NOW()
                           WHERE plugin_key = %s""",
                        (manifest.display_name, manifest.description, manifest.version, manifest_json_str, manifest.pack_key)
                    )
                else:
                    cur.execute(
                        """INSERT INTO plugins (plugin_id, plugin_key, display_name, description, plugin_type, version, manifest, is_active, tenant_id, created_at, updated_at)
                           VALUES (%s, %s, %s, %s, %s, %s, %s, TRUE, NULL, NOW(), NOW())""",
                        (plugin_uuid, manifest.pack_key, manifest.display_name, manifest.description, manifest.category.value, manifest.version, manifest_json_str)
                    )
                
                event_uuid = str(uuid.uuid4())
                event_kind = PackEventKind.UPGRADE_COMPLETED if is_upgrade else PackEventKind.INSTALLED
                cur.execute(
                    """INSERT INTO pack_events (event_id, pack_id, kind, detail, occurred_at)
                       VALUES (%s, %s, %s, %s, NOW())""",
                    (event_uuid, plugin_uuid, event_kind, json.dumps({"version": manifest.version, "old_version": old_version}))
                )
                cur.close()
                conn.close()
            except Exception:
                pass
                
        return installed_map[pack_id]

    async def uninstall_pack(self, pack_id: str) -> Dict[str, Any]:
        """
        Uninstalls a pack and runs uninstall lifecycle hooks.
        `pack_id` refers to the `pack_key` of the installed pack.
        """
        installed_map = self._load_installed_file()
        
        conn = self._get_db_connection()
        db_installed = None
        if conn:
            try:
                cur = conn.cursor()
                cur.execute(
                    "SELECT plugin_id, plugin_key, display_name, description, plugin_type, version, manifest, is_active FROM plugins WHERE plugin_key = %s",
                    (pack_id,)
                )
                row = cur.fetchone()
                if row:
                    pid, pkey, dname, desc, ptype, ver, manifest_db, active = row
                    if isinstance(manifest_db, str):
                        try:
                            manifest_dict = json.loads(manifest_db)
                        except Exception:
                            manifest_dict = {}
                    elif isinstance(manifest_db, dict):
                        manifest_dict = manifest_db
                    else:
                        manifest_dict = {}
                        
                    db_installed = {
                        "plugin_id": str(pid),
                        "pack_key": pkey,
                        "display_name": dname,
                        "category": ptype,
                        "version": ver,
                        "is_active": bool(active),
                        "manifest": manifest_dict
                    }
                cur.close()
            except Exception:
                pass
        
        if pack_id not in installed_map and not db_installed:
            raise ValueError(f"Pack '{pack_id}' is not installed.")
            
        pack_data = installed_map.get(pack_id) or db_installed
        manifest = PackManifest.from_dict(pack_data["manifest"])
        
        # Load hooks and run on_deactivate and on_uninstall
        hooks = self._load_pack_hooks(manifest.pack_key, manifest.category.value)
        if hooks:
            try:
                await hooks.on_deactivate(manifest)
                await hooks.on_uninstall(manifest)
            except Exception:
                pass
                
        # Remove from local storage
        if pack_id in installed_map:
            del installed_map[pack_id]
            self._save_installed_file(installed_map)
            
        # Update database row to is_active = FALSE and record event
        if conn:
            try:
                cur = conn.cursor()
                plugin_uuid = pack_data["plugin_id"]
                
                cur.execute("UPDATE plugins SET is_active = FALSE, updated_at = NOW() WHERE plugin_id = %s", (plugin_uuid,))
                
                event_uuid = str(uuid.uuid4())
                cur.execute(
                    """INSERT INTO pack_events (event_id, pack_id, kind, detail, occurred_at)
                       VALUES (%s, %s, %s, %s, NOW())""",
                    (event_uuid, plugin_uuid, PackEventKind.UNINSTALLED, json.dumps({"version": manifest.version}))
                )
                cur.close()
                conn.close()
            except Exception:
                pass
                
        return pack_data
