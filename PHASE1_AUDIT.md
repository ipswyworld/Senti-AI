# Senti Phase 1 — Language Boundary Audit Report

This report documents the findings of the language boundary audit across the Senti V2 codebase, classifying hits into false positives and genuine violations, and outlining the remediation steps.

---

## Part A: Python Language Boundary Audit

Scanning `.py` files for forbidden operations (Authentication, Permissions, Payments, Ledger, Billing):

### 1. Ledger Writes (Genuine Violation)
- **Files**:
  - `models/senti_ml/business/gl/engine.py` (Lines 92, 161, 189)
  - `models/senti_ml/business/business_main.py` (Line 111)
  - `models/senti_ml/business/payroll/engine.py` (Line 246)
  - `models/senti_ml/business/pos/clinic.py` (Line 422)
  - `models/senti_ml/business/pos/engine.py` (Lines 534, 569)
  - `models/senti_ml/business/pos/pharmacy.py` (Line 403)
- **Details**: The Python `gl/engine.py` directly executes SQL writes to PostgreSQL (`gl_journal_entries`, `gl_journal_lines`) and checks double-entry balance constraints.
- **Remediation**:
  1. Implement a new ledger endpoint `/api/v2/gl/journal/post` in the Rust control plane (`core/api`).
  2. Implement double-entry validation and PostgreSQL database writes in Rust.
  3. Modify the Python code to perform an HTTP POST request to the Rust control plane to post journal entries instead of writing to the database directly.

### 2. Payments Processing (Genuine Violation)
- **Files**:
  - `models/senti_ml/payments/mpesa.py` (Lines 55, 65, 81, 89, 98, 112, 194)
- **Details**: The Python worker directly implements the Safaricom Daraja M-Pesa client integration (generating OAuth tokens, calculating passwords, triggering STK push requests).
- **Remediation**:
  1. Port the M-Pesa Daraja client client, credentials generation, STK push, and B2C payout logic to Rust (in `core` or `core/api`).
  2. Expose the payments endpoints `/api/v2/payments/stk-push`, `/api/v2/payments/b2c`, and `/api/v2/payments/status/:id` directly from the Rust API Gateway.
  3. Retire and delete the Python `mpesa.py` service.

### 3. False Positives (Allowed)
- **Zoho Books OAuth & Journal Sync**:
  - `connectors/ml_integrations/erp/base_connector.py`
  - `connectors/ml_integrations/erp/erp_main.py`
  - `connectors/ml_integrations/erp/connectors/zoho_books.py`
  - *Justification*: These files manage external Zoho Books integration credentials and sync Senti-calculated journal entries out to Zoho API. This is data sync, not internal Senti authentication or authoritative ledger writes.
- **Telegram Bot Session Register**:
  - `models/senti_ml/bots/telegram_bot.py` (Lines 22-44)
  - *Justification*: The Python bot client does not decide or perform authentication. It simply calls the Rust API's `/api/v2/auth/telegram/login` endpoint to register/retrieve a JWT.
- **Local Dev / Script Credentials**:
  - `models/senti_ml/business/pos/test_pos_verticals.py`, `scratch/*.py`
  - *Justification*: Local script connection strings for testing databases, not application logic.

---

## Part B: Go File Audit

Scanning `.go` files outside `sdk/go/`:

### 1. Node Monitoring Daemon (Genuine Violation)
- **File**: `infrastructure/agent/main.go`
- **Details**: A Go daemon that runs on nodes, collects OS/hardware metrics, and polls the control plane for shell execution commands.
- **Remediation**: Port the Go agent daemon to a new Rust binary crate `senti-agent` at `swarms/control_plane/agent/` and register it in the Cargo workspace.

### 2. Cloud Provider Adapters (Genuine Violation)
- **Files**: `infrastructure/adapters/*.go`
- **Details**: Cloud integration files for querying cloud providers (AWS, GCP, HuggingFace).
- **Remediation**: Relocate these Go files to `sdk/go/adapters/` as they represent Go SDK integrations rather than active internal daemons.

---

## Part C: Java File Audit

Scanning `.java` files outside the retiring Java validation service:
- **Result**: Zero unexpected `.java` files found in the repository (excluding `node_modules` dependencies).
