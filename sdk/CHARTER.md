# CHARTER: sdk/

**Scope:** Client SDKs for third-party/external integration with Senti — the Plugin SDK's client-library surface ("like VS Code extensions" — Track 2 [Backend] #29).

**Existing sub-structure** (fully empty; **naming inconsistency flagged, not yet resolved**): `csharp/`, `excel/`, `go/{adapters, senti}/`, `java/`, `php/`, `py/` **and** `python/senti/` (both exist — likely one is stale), `rs/` **and** `rust/src/` (both exist — same issue), `ruby/`, `sheets/`, `ts/` **and** `typescript/src/` (same issue). Resolve the `py`/`python`, `rs`/`rust`, `ts`/`typescript` duplication (pick one naming convention) before either gets real code, so work doesn't split across both by accident.

**Canonical decision:** Was blocked on two dependencies per Track 2 #29's stated requirement — the MCP Layer (`connectors/ai/mcp/`) and the Model/Prompt/Capability Registry (`registry/` root), since the SDK's job is letting third parties register plugins/connectors/workflows through those. **Both are now confirmed resolved** (`connectors/ai/mcp/` and `registry/` are real, populated subsystems), so real SDK implementation is unblocked.

**Backlog reference:** `SENTI_TODO.md`, Track 2 [Backend] #29, **HIGH**, unblocked now that `connectors/ai/mcp/` and `registry/` have landed. Track 2 #30 (AI Studio, no-code agent builder) depends on this + Superpacks after.

**Do not build here:** The MCP protocol implementation itself (→ `connectors/ai/mcp/`), the plugin marketplace/discovery catalog (→ `registry/` root, `connectors/marketplace/`).

**Real client SDKs (status):**

| Language   | Path                    | Status | Transport                    | Notes |
|------------|--------------------------|--------|-------------------------------|-------|
| Python     | `sdk/python/senti/`      | Real   | `httpx`                       | Reference implementation. Dataclass return types. |
| TypeScript | `sdk/typescript/src/`    | Real   | `fetch`                       | Second reference implementation, same API surface in TS idiom. |
| PHP        | `sdk/php/src/`           | Real   | cURL (`curl_init`/`curl_exec`, no Composer dependency) | `Senti\Sdk\SentiClient` (PSR-4), returns associative arrays keyed to match the Python dataclass fields. |
| Ruby       | `sdk/ruby/lib/senti/`    | Real   | `Net::HTTP` (stdlib only, no external gem) | `Senti::Client`, results as keyword `Struct`s; hand-rolled constant-time webhook comparison (no Rack dependency). |
| C#         | `sdk/csharp/`            | Real   | `System.Net.Http.HttpClient` | `Senti.SentiClient` (namespace `Senti`), PascalCase POCO result types (`PayeResult`, `EmiResult`, `CurrencyResult`) with `System.Text.Json` `JsonPropertyName` wire mapping; `.csproj` targets `net8.0`. |
| Java       | `sdk/java/src/main/java/ai/senti/sdk/` | Real | `java.net.http.HttpClient` | `ai.senti.sdk.SentiClient`, builder pattern (`SentiClient.builder().apiKey(...).build()`), Jackson `record` result types, Maven `pom.xml`. |
| Excel      | `sdk/excel/`             | Real   | `WinHttp.WinHttpRequest.5.1` (VBA COM, no external install) | `SentiClient.bas` — import via Alt+F11 → Import File. Worksheet-callable functions (`PayeCalc`, `EmiCalc`, `ConvertCurrency`, etc.), regex-based JSON reader (`VBScript.RegExp`). `VerifyWebhook` is a from-spec pure-VBA SHA-256/HMAC-SHA256 (64-bit Office only, untested against RFC 4231 vectors in this environment) — documented as completeness/testing tooling, not a production guarantee; prefer server-side verification. |
| Sheets     | `sdk/sheets/`            | Real   | `UrlFetchApp.fetch()` | `SentiClient.gs` — paste via Extensions → Apps Script. Cell-callable `@customfunction`s (`SENTI_PAYE`, `SENTI_EMI`, `SENTI_CONVERT`, etc.), API key stored in Script Properties (not hardcoded). `verifyWebhook` uses `Utilities.computeHmacSha256Signature()`, a real crypto primitive — full parity with the Python reference algorithm. |

All eight hit the same endpoint paths (`/financial/paye`, `/financial/emi`, `/financial/par`, `/financial/vat`, `/financial/tot`, `/currency/convert`, `/currency/rates`, `/personal/process`, `/payments/stk_push`) with identical snake_case wire field names, and implement the same HMAC-SHA256 webhook-verification algorithm (300-second timestamp tolerance, constant-time comparison).

The remaining sub-structure (`go/`, `py/` (stale duplicate of `python/`), `rs/`/`rust/` (duplicate), `ts/` (stale duplicate of `typescript/`)) is still empty scaffolding; the `py`/`python` and `rs`/`rust`/`ts`/`typescript` naming duplication flagged above is still unresolved for those languages.
