# Mobile offline data strategy (audit A-20)

Scope: `apps/mobile/personal` and `apps/mobile/business` (bare React Native 0.74, not Expo).
Status: design + two implemented pieces (write queue, error telemetry). Read-side caching is a design only.

## 1. What exists today

| Concern | Personal | Business |
|---|---|---|
| HTTP client | `src/lib/api.ts` (`fetch`, bearer token, now `ApiError`) | `src/lib/api.ts` (`sentiFetch`, `ApiError`) |
| Reads | fetched on screen mount / pull-to-refresh; nothing cached; a failed read shows an empty state | same |
| Writes | online-only (`transactionsApi.create`, `chatApi.sendMessage`); failure is shown to the user, nothing retried | sale posting has an AsyncStorage queue (`src/lib/offlineQueue.ts`) but no UI calls it yet |
| Connectivity | `OfflineBanner` via NetInfo | NetInfo in `offlineQueue.watchAndFlush` |
| Token | AsyncStorage key `senti_access_token` | AsyncStorage key `senti_business_token` |
| Crash reporting | none before A-20 | none before A-20 |

## 2. Principles

1. Never lose a user's money write. A write is persisted before the first network attempt.
2. Never double-apply. Every replayable write carries a client-generated idempotency key, created once at enqueue time and reused on every retry.
3. Order matters. Writes replay in the order the user made them; a blocked head blocks the queue.
4. Never fabricate. Cached data is shown only with a "last updated" stamp and is never presented as live.
5. Sensitive material is not cached.

## 3. What to cache (reads)

Cache with stale-while-revalidate (show cache instantly, refresh in background, stamp "updated 14:02"):

| Data | Endpoint | Max age shown | Notes |
|---|---|---|---|
| Transaction list + month summary (personal) | `GET /api/v2/me/transactions`, `/summary` | 7 days | last 50 rows only |
| Thread list + last opened thread (personal) | `GET /api/v2/chat/thread`, `/thread/{id}` | 7 days | lets the chat open offline, read-only |
| Approvals pending list (business) | `GET /api/v2/approvals` | 24 h, and Approve/Reject disabled while stale | decisions must hit the server |
| Workspace capacity, outstanding Madeni (business) | `/workspace/capacity`, `/workspace/entities` | 24 h | display only |

Implementation shape: a tiny `cachedGet(key, fetcher)` over AsyncStorage holding `{savedAt, body}`, keyed by user hash so a second account on the device never sees the first one's data, and wiped on sign-out. Not implemented yet (see section 8).

## 4. What NOT to cache or persist

- Access tokens in AsyncStorage: this is the current state and it is the wrong place. AsyncStorage is unencrypted, plain files on the device. `docs/security/MASVS_AUDIT.md` (MASVS-STORAGE-7) claims the JWT lives in Keychain/Keystore; the code (`src/lib/api.ts`, `business/src/lib/api.ts`) uses AsyncStorage, so that audit row is currently inaccurate. Target: `react-native-keychain` (iOS Keychain, Android Keystore) behind the existing `getToken/setToken/clearToken` functions, which is a native dependency and needs a device build to verify, so it was not changed in A-20. Until then, nothing else sensitive may be added next to the token.
- Anything returned by auth endpoints other than the token (no cached `/auth/me` beyond display name).
- Phone numbers, OTPs, passkey payloads, biometric state beyond the boolean opt-in flag.
- Chat message bodies older than the cached thread, and any `blocks` payload containing account numbers.
- The write queue stores request bodies (amounts, descriptions). That is financial data at rest: keep bodies minimal, clear the queue and failed list on sign-out, and move the queue to the same encrypted store as the token when Keychain lands.
- Error telemetry never includes bodies, tokens, phone numbers or other long digit runs (scrubbed in `reportError`).

## 4a. Storage decision

AsyncStorage stays the store for non-secret cache and the write queue for now (simple, already a dependency, survives restarts). A SQLite/WatermelonDB store is worth it only when offline querying (search, filters across months) becomes a requirement; the queue's storage is injected, so swapping it later does not change its API.

## 5. Offline writes: the queue

Implemented in `apps/mobile/personal/src/lib/writeQueue.ts` (pure TS, injected storage/fetch/clock; 24 tests). Business keeps its sale-specific `offlineQueue.ts` (fixed in A-20, 14 tests) because it predates this module and posts to a single endpoint.

Lifecycle of a write:

1. `enqueue(method, path, body)` persists `{id, idempotencyKey, method, path, body, attempts, nextAttemptAt}` before any network call.
2. `flush()` (call on app start, on NetInfo reconnect, and after sign-in) replays the head, in order, single-flight.
3. The key is sent twice on every attempt: header `Idempotency-Key` (read by `core/api/src/idempotency.rs`, used by MoMo/loan submission) and body field `idempotency_key` (read by the ledger `sale` and `adjust-stock` handlers). The body field is never overwritten if the caller already set it.
4. Outcomes:

| Response | Action |
|---|---|
| 2xx | remove, continue with next |
| 401 | stop, keep everything, report `auth_required`; UI sends the user to sign in, then `flush()` |
| 409 | retry later, same key (see section 6) |
| 408 / 425 / 5xx / network error | retry with exponential backoff, 1 s base, 5 min cap, jittered to [50%,100%] |
| 429 | retry after `Retry-After` when present, else backoff |
| other 4xx (400/403/404/422) | move to `failed` (dead letter) with status and reason; continue with the next write |
| retryable error after `maxAttempts` (8) | move to `failed`, stop |

`snapshot()` exposes `pending` and `failed` for a "N changes waiting to sync / M failed" UI; `retryFailed(id)` and `discardFailed(id)` let the user act on dead letters.

Which calls should use the queue (not yet wired; requires product + backend agreement per endpoint):

- Business: `POST /workspace/ledger/sale`, `/ledger/adjust-stock` (server already dedupes on `idempotency_key`).
- Personal: `POST /me/transactions` is NOT yet idempotent server-side. Do not queue it until the handler accepts and dedupes an idempotency key, otherwise a replay after a lost response would duplicate the expense. Chat messages are not queued (replaying a question hours later is surprising); show "not sent, tap to retry" instead.
- Never queue: login/register, anything approving or rejecting (needs fresh server state), payment initiation (MoMo/NairobiPay push): those must be online and explicit.

## 6. Conflict handling with the API's 409

`core/api` returns HTTP 409 `{"error":{"code":"CONFLICT","message":...}}` (`AppError::Conflict`). Two distinct meanings exist and the client must treat them differently:

1. Idempotency in-flight: another request with the same `Idempotency-Key` is still running (`idempotency::Outcome::Conflict`). Safe to retry with the SAME key after a delay; once the first finishes the retry replays its stored response. The queue does this. (Business `flushQueue` used to drop the sale on any 4xx, including this 409; fixed.)
2. Business conflict: the resource changed or was already decided (for example an approval someone else already approved). Retrying cannot help. Approvals: the business store now removes the stale card and shows "That request was already decided." For queued writes, a 409 that persists past `maxAttempts` is dead-lettered so it surfaces instead of retrying forever.

Rule of thumb: same key + 409 + short time = wait; 409 that persists = surface to the user. There is no server field yet to tell the two apart; adding `code: "IDEMPOTENCY_IN_PROGRESS"` vs `"CONFLICT"` would let the client stop guessing (backend follow-up, not done here).

Read conflicts are out of scope: reads are last-write-wins from the server; the cache is replaced wholesale on refresh.

## 7. Error telemetry

`src/lib/reportError.ts` in both apps (identical module, no shared package exists yet):

- `reportError(err, context?, level?)`: never throws; scrubs bearer tokens, JWT-shaped strings, `token=` query values and 9+ digit runs; redacts context keys named token/password/phone/otp/pin/authorization; drops duplicate fingerprints inside 30 s; caps 20 events/minute (fatals are never dropped).
- `installGlobalErrorHandler()` hooks RN `ErrorUtils` (reports, then delegates to the previous handler, so the red box and native crash behaviour are unchanged) and RN's promise rejection tracker. Installed in both `App.tsx` files.
- Default transport: console. Personal also POSTs a JSON event to `ERROR_REPORT_URL` (react-native-config, from `.env`, unset by default). No SDK, no DSN, no secret in the repo.
- Backend gap: `core/api` has no client-error ingest endpoint. To use the POST transport one must be added (authenticated, rate-limited, size-capped). Native crashes (JVM/Obj-C, outside JS) are not covered; that needs a native SDK (Crashlytics/Sentry) and a device build, which can be plugged in through `configureErrorReporter({transport})`.

## 8. Not done / next steps

1. Wire the queue into real call sites (business sale entry UI does not exist yet; personal needs a server-side idempotent `POST /me/transactions` first).
2. `cachedGet` read cache + "last updated" stamps + wipe on sign-out.
3. Move tokens (and the queue blob) to Keychain/Keystore via `react-native-keychain`; fix the MASVS-STORAGE-7 claim either way.
4. Backend: client-error ingest endpoint; distinguish idempotency-in-progress from business conflict in the 409 body; accept `idempotency_key` on personal transactions.
5. Device tests (Maestro/Detox) for airplane-mode flows: nothing here was run on a device or emulator.

## 9. Dependency advisories (A-52), unchanged

`npm audit --omit=dev` on the two mobile workspaces reports 23 (19 moderate, 4 high). The high ones come from `react-native-bootsplash` -> `sharp`/`@xmldom/xmldom`/`image-size` (fix is `react-native-bootsplash@7`, a major bump) and `xcode` -> `uuid` (moderate). These are build-tooling dependencies, not runtime code paths on the device, and bumping them needs a native build to verify, so they were deliberately not bumped in A-20.

## 10. Test setup

`npm test -w apps/mobile/personal` and `npm test -w apps/mobile/business` (Jest 29, `react-native` preset, `@testing-library/react-native` 12.9, fetch replaced per test by `jest/fakeApi.ts`; an unmocked request fails the test). RNTL 12 is flagged deprecated upstream; v13+ is the upgrade path once React Native is bumped. Jest binaries are hoisted to the repo-root `node_modules`; if `npx jest` cannot find the binary after an install, run `npm rebuild jest`.
