# Senti AI V2 — Complete System Walkthrough

We have successfully aligned the Senti Control Center architecture to the finalized target architecture.

---

## 1. Unified Frontend Renaming
- **Directory Rename:** Moved `apps/web/cto/` to `apps/web/control_center/` to reflect that the front-office is a generic, unified platform shell rather than a role-specific application.
- **Root Workspace Integration:** Updated workspace declarations and build scripts inside [package.json](file:///c:/Users/LENOVO/Desktop/senti_v2/package.json) to reference `"apps/web/control_center"`.
- **Package Manifest Renaming:** Renamed the package definition inside [package.json](file:///c:/Users/LENOVO/Desktop/senti_v2/apps/web/control_center/package.json) to `"senti-control-center"`.

---

## 2. Dynamic Template-Driven Dashboard
- **Deprecation of Static Configurations:** Deleted the hardcoded workstation configuration mappings file `workstations.ts` entirely.
- **Refactoring of [Dashboard.tsx](file:///c:/Users/LENOVO/Desktop/senti_v2/apps/web/control_center/src/pages/Dashboard.tsx):**
  - Integrated the Workspace Composer layout query directly into the dashboard.
  - Dynamically renders metric cards and detailed operational widgets (health scores, incidents logs, security events, Kafka topics lag, revenue margins, HR onboard tokens, and access request queues) based on the presence of matching string tokens in the user's composed `components` list.
  - Renders a generic welcome ready-state card if no operational layout metrics are composed.

---

## 3. Database Schema & Seeding (`migrations/`)
- Updated [20250101000020_senti_control_center.sql](file:///c:/Users/LENOVO/Desktop/senti_v2/migrations/20250101000020_senti_control_center.sql) to define `platform_roles` and seed all 100+ operational roles (Leadership, Engineering, AI & ML, Data, Product, Finance, Markets, Legal, Compliance, Security, Operations, Support, Sales, Marketing, HR, Admin) with risk levels, default workstations, and approval gate flags dynamically.

---

## 4. Loader & Hydration Subsystem
- **`definition.rs`:** Defines `AgentDefinition`, `AgentCategory`, `AgentTemplateKind`, `LifecycleMode`, `MemoryScope`, `ToolBinding`, `WorkerBinding`, and `PermissionSet` to represent the rest state of all agents in TOML configurations.
- **`definition_loader.rs`:** Implements `DefinitionLoader` to recursively walk directory configurations, skip Rust workspace build targets/dependency directories, parse valid agent TOML files using `toml`, and index them into `AgentRegistry`.
- **`hydrator.rs`:** Implements `AgentHydrator::hydrate` to translate parsed static `AgentDefinition` configurations into live `BaseAgent` templates ready for execution.

---

## 5. Swarms & Agents Orchestration
- **Team Swarms:** Resident operational swarms representing Senti departments (Executive, Finance, Engineering, Support, Sales, Marketing).
- **Platform Swarms:** Core system planners, evaluators, memory fabric, security compliance, and observabilities running for the lifetime of the process.
- **Dynamic Swarms:** Specialist agents spawned dynamically on customer dispatch based on customer tier (Personal, Business, Institutional) and auto-destroyed at mission completion to conserve runtime memory.

---

## 6. Compilation Status
- **TypeScript Frontend:** Verified compilation success with `npx tsc --noEmit` inside the new folder `apps/web/control_center/`.
- **Backend Cargo Workspace:** Verified compilation success across all Rust agent, parser, and router crates.
