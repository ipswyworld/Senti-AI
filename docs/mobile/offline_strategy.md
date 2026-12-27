# Mobile offline data strategy (audit A-20)

Scope: `apps/mobile/personal` and `apps/mobile/business` (bare React Native 0.74, not Expo).
Status: in the personal app, the write queue, the read cache and error telemetry are wired in; the business app has its sale queue and error telemetry. Nothing here has been run on a device or emulator (section 8).

## 1. What exists today

| Concern | Personal | Business |
|---|---|---|
| HTTP client | `src/lib/api.ts` (`fetch`, bearer token, now `ApiError`) | `src/lib/api.ts` (`sentiFetch`, `ApiError`) |
| Reads | transactions, month summary, thread list and the last opened thread keep their last answer (`cachedGet`), shown with the time it was saved | approvals, outstanding Madeni, capacity and the ledger summary keep their last answer for 24 h (`savedGet`), shown with the time it was saved; Approve/Reject are off while it is shown |
| Writes | expenses go through the write queue (`src/lib/offlineSync.ts`); chat messages are online-only and a failure is shown | sale posting has an AsyncStorage queue (`src/lib/offlineQueue.ts`) but no UI calls it yet |
| Connectivity | `OfflineBanner` via NetInfo | NetInfo in `offlineQueue.watchAndFlush` |
| Token | platform keystore (`src/lib/secureToken.ts`) | same |
| Crash reporting | `reportError.ts` to `POST /api/v2/client-errors` once signed in | same |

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

The two personal rows are implemented by `cachedGet(name, maxAge, fetcher, keep)` in `offlineSync.ts`: AsyncStorage entries `{savedAt, data}` keyed by account (the `sub` of the session token), so a second account on the device never sees the first one's data, and wiped on sign-out. It always asks the server first and falls back to the saved copy only when the server is unreachable or answers 5xx. The business rows are implemented the same way by `savedGet` in `src/lib/savedReads.ts`; only the Madeni total is kept, not who owes it.

## 4. What NOT to cache or persist

- Access tokens in AsyncStorage. They live in the platform keystore (`secureToken.ts`), which also moves a token left by an older build.
- Anything returned by auth endpoints other than the token (no cached `/auth/me` beyond display name and workspace id).
- Phone numbers, OTPs, passkey payloads, biometric state beyond the boolean opt-in flag.
- Chat message bodies older than the cached thread, and any `blocks` payload containing account numbers.
- The write queue and read cache hold amounts and descriptions. Both are encrypted with AES-256-GCM (`encryptedStorage.ts`), with the key in the platform keystore. In the personal app both are wiped on sign-out (the user is warned when expenses have not been sent). In the business app the reads are wiped and unsent sales stay, tied to the account that made them.
- Error telemetry never includes bodies, tokens, phone numbers or other long digit runs (scrubbed in `reportError`).

## 4a. Storage decision

AsyncStorage, encrypted, stays the store for the cache and the write queue for now (simple, already a dependency, survives restarts). A SQLite/WatermelonDB store is worth it only when offline querying (search, filters across months) becomes a requirement; the queue's storage is injected, so swapping it later does not change its API.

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

Which calls use the queue:

- Business: `POST /workspace/ledger/sale`, `/ledger/adjust-stock` (server already dedupes on `idempotency_key`); no screen enters sales yet.
- Personal: `POST /me/transactions`, from the Budget screen. The server stores the key and the row in one database transaction, scoped to the user, so a replay after a lost response returns the first answer. The body carries `occurred_at`, so an expense sent later keeps the time it was typed. Chat messages are not queued (replaying a question hours later is surprising); show "not sent, tap to retry" instead.
- Never queue: login/register, anything approving or rejecting (needs fresh server state), payment initiation (mobile-money push): those must be online and explicit.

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
- Default transport: console, plus `POST /api/v2/client-errors` when someone is signed in (errors before sign-in stay on the console). Personal can send to `ERROR_REPORT_URL` instead, without the session token. No SDK, no DSN, no secret in the repo.
- Server side (`core/api/src/client_errors.rs`): one counted row per problem, app and release, scrubbed again, 30 reports a minute per user, no user identifier stored. Staff see them under Releases & tests in the Control Centre. Native crashes (JVM/Obj-C, outside JS) are not covered; that needs a native SDK (Crashlytics/Sentry) and a device build, which can be plugged in through `configureErrorReporter({transport})`.

## 8. Not done / next steps

1. Business: sale entry screen on top of `offlineQueue.ts`, and the two business rows of the read cache.
2. Encrypted storage for the queue and the read cache.
3. Backend: distinguish idempotency-in-progress from business conflict in the 409 body.
4. Device tests (Maestro/Detox) for airplane-mode flows: nothing here was run on a device or emulator.

## 9. Dependency advisories (A-52), unchanged

`npm audit --omit=dev` on the two mobile workspaces reports 23 (19 moderate, 4 high). The high ones come from `react-native-bootsplash` -> `sharp`/`@xmldom/xmldom`/`image-size` (fix is `react-native-bootsplash@7`, a major bump) and `xcode` -> `uuid` (moderate). These are build-tooling dependencies, not runtime code paths on the device, and bumping them needs a native build to verify, so they were deliberately not bumped in A-20.

## 10. Test setup

`npm test -w apps/mobile/personal` and `npm test -w apps/mobile/business` (Jest 29, `react-native` preset, `@testing-library/react-native` 12.9, fetch replaced per test by `jest/fakeApi.ts`; an unmocked request fails the test). RNTL 12 is flagged deprecated upstream; v13+ is the upgrade path once React Native is bumped. Jest binaries are hoisted to the repo-root `node_modules`; if `npx jest` cannot find the binary after an install, run `npm rebuild jest`.
