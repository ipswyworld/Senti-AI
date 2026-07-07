# Retiring Java Validation Service Survey & Inventory

This document surveys the retiring Java validation service (`core/validation/java_validation_service/`) to prepare for its future Rust replacement.

---

### 1. What schemas does it validate against? List every CBK and SASRA report type it handles.
- **Answer**: The service does **not** validate against any CBK or SASRA regulatory report schemas. It only validates basic string formats (KRA PIN, M-Pesa Receipt, Kenya Phone Number, Email, UUID, Period `YYYY-MM`, Date `YYYY-MM-DD`, HTML/Plain text) and SQL injection attempts.
- **CBK/SASRA reports handled**: None.

### 2. Is it validating XML, JSON, or both?
- **Answer**: It validates **JSON** only. The API controller accepts and returns JSON structures (`SanitizeRequest` and `SanitizeResponse`). It contains no XML parsing or validation code.

### 3. Are schemas XSD files, JSON Schema files, or hand-written Java validation logic?
- **Answer**: There are no formal schema files (neither XSD nor JSON Schema). All validation and sanitization rules are implemented as **hand-written Java code** using `java.util.regex.Pattern` regexes, string normalization, and the OWASP Java HTML Sanitizer library.

### 4. Does it validate structure only, or also business rules (e.g. totals must balance)?
- **Answer**: It validates **structure and format only** (regular expressions for specific fields, defense-in-depth SQL injection keywords scan, and HTML stripping). It does not validate any business rules, totals, or database state.

### 5. What does a validation failure return — error codes, field-level messages, pass/fail boolean?
- **Answer**: A validation failure returns a JSON object with:
  - `clean`: `false` (pass/fail boolean)
  - `sanitized`: `null`
  - `violation`: A string code representing the failed check (e.g., `sql_injection`, `invalid_kra_pin`, `invalid_mpesa_receipt`, `invalid_kenya_phone`, `invalid_email`, `invalid_uuid`, `invalid_period`, `invalid_date`)
  - `context`: The name of the validation context passed in the request.

### 6. Is there an existing test suite with known-good/known-bad sample documents?
- **Answer**: There is **no** existing test suite or sample documents within the Java validation service directory (no `src/test/` folder exists).

### 7. How is this service invoked today — synchronously from the Rust backend, a standalone service, triggered by the regulator export package flow?
- **Answer**: It is run as a standalone Spring Boot microservice on port `8321`. It is invoked **synchronously from the Rust backend** via HTTPS/mTLS. The Rust API gateway proxies/forwards incoming sanitization requests:
  - `/api/v2/validation/sanitize` -> proxies to `https://localhost:8321/api/v1/validation/sanitize`
  - `/api/v2/validation/sanitize/batch` -> proxies to `https://localhost:8321/api/v1/validation/sanitize/batch`
