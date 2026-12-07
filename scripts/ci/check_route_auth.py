#!/usr/bin/env python3
"""Route-auth guard: every core/api route must say WHO is calling it (MASTER_WORK_QUEUE.md A-08 / A-49 / A-53).

Why this exists. core/api has no per-route auth layer. Identity comes from three places:
  1. rls_context_middleware (middleware/rls_context.rs) wraps the WHOLE merged router. It 401s any request
     without a valid JWT of ANY tier, except a small exact/prefix allowlist of genuinely anonymous paths.
  2. require_staff_middleware + middleware/staff_routes.rs: /api/v2/admin/* (minus two node paths) and the
     STAFF_ONLY_ROUTES table need a tier == "staff" token.
  3. The handler itself, through an extractor (Claims, AuthUser, OptionalAuthUser, ServiceAccount, RlsContext).
So a handler with NO identity extractor is not anonymous, it is "any logged-in user of any tier, acting as
nobody in particular". That is how 7 /api/v2/team/* handlers let any customer grant staff roles, and how 44
handlers took `_claims: Claims` and ignored it. This guard makes that class visible and stops it growing.

What it does (python stdlib only, no cargo):
  * parses every `.route("/path", get(h).post(h2))` in core/api/src/api/routes.rs into (method, path, handler),
    remembering which Router block (`public` / `protected`) it was registered in;
  * finds each handler's fn definition under core/api/src and classifies what it does with the caller's identity:
        identity         a Claims/AuthUser/ServiceAccount/RlsContext extractor that the body actually uses
        inline_auth      no extractor but the body verifies a JWT / API key / signature itself
        unused_identity  the extractor is `_claims`, `_`, or never referenced in the body
        none             no identity extractor at all
  * exempts routes that are staff-gated (staff_routes.rs tables, parsed from the source) and routes on the
    deliberate PUBLIC_ALLOWLIST below (login, webhooks, WebSocket upgrades, node-secret endpoints);
  * reports violations: ANONYMOUS (path is on rls_context's anonymous list, not allowlisted, no identity),
    NO_IDENTITY (plus PROXY_NO_IDENTITY for `proxy_*` pass-throughs), UNUSED_IDENTITY, UNRESOLVED (handler
    definition not found, so the guard is blind).

It is a RATCHET like check_tool_backends.py: scripts/ci/route_auth_baseline.json records the current known
violations. The check fails on a NEW violation (fix the handler, or, only for a genuinely public route, add it
to PUBLIC_ALLOWLIST) and on a STALE baseline entry (the handler was fixed or the route removed: run --prune).

Known limits: "uses claims" is not "authorizes correctly" (a handler can log the claim and still act on a body
field). The forged-identity list (--inventory) is a heuristic grep of request structs, not a proof. Only core/api
is analysed; the other services that register routes (see --list-route-files) have their own auth.

Usage:
  python scripts/ci/check_route_auth.py                     check against the baseline (exit 1 on new/stale)
  python scripts/ci/check_route_auth.py --prune             drop stale baseline entries, refresh line numbers
  python scripts/ci/check_route_auth.py --init              (re)create the baseline from the current code
  python scripts/ci/check_route_auth.py --inventory FILE    write the markdown triage report
  python scripts/ci/check_route_auth.py --list-route-files  every .rs file in the repo that registers routes
"""
import argparse
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
API_SRC = ROOT / "core" / "api" / "src"
ROUTES_FILE = API_SRC / "api" / "routes.rs"
STAFF_FILE = API_SRC / "middleware" / "staff_routes.rs"
RLS_FILE = API_SRC / "middleware" / "rls_context.rs"
BASELINE = ROOT / "scripts" / "ci" / "route_auth_baseline.json"

METHODS = ("get", "post", "put", "delete", "patch", "head", "options")
STATE_CHANGING = {"POST", "PUT", "PATCH", "DELETE"}

# Routes that are deliberately reachable without the caller's token being read by the handler. Every entry
# must match a registered route (a dangling entry fails the check, like staff_routes). (method or "*", path, why)
PUBLIC_ALLOWLIST = [
    ("GET", "/health", "liveness probe"),
    ("GET", "/metrics", "prometheus scrape"),
    ("*", "/api/v2/auth/register", "no token exists yet"),
    ("*", "/api/v2/auth/login", "no token exists yet"),
    ("*", "/api/v2/auth/telegram/register", "no token exists yet"),
    ("*", "/api/v2/auth/telegram/login", "no token exists yet"),
    ("*", "/api/v2/auth/business/register", "no token exists yet"),
    ("*", "/api/v2/auth/business/login", "no token exists yet"),
    ("*", "/api/v2/auth/institutional/register", "no token exists yet"),
    ("*", "/api/v2/auth/institutional/login", "no token exists yet"),
    ("*", "/api/v2/auth/passkey/register/start", "passkey ceremony, no token yet"),
    ("*", "/api/v2/auth/passkey/register/complete", "passkey ceremony, no token yet"),
    ("*", "/api/v2/auth/passkey/auth/start", "passkey ceremony, no token yet"),
    ("*", "/api/v2/auth/passkey/auth/complete", "passkey ceremony, no token yet"),
    ("GET", "/api/v2/auth/oidc/start", "OIDC redirect, no token yet"),
    ("GET", "/api/v2/auth/oidc/callback", "OIDC redirect, no token yet"),
    ("*", "/api/v2/auth/staff/login", "no token exists yet"),
    ("*", "/api/v2/auth/staff/register", "bootstrap-only then superadmin-only, authorised inline"),
    ("*", "/api/v2/auth/staff/passkey/login/start", "passkey ceremony, no token yet"),
    ("*", "/api/v2/auth/staff/passkey/login/complete", "passkey ceremony, no token yet"),
    ("*", "/api/v2/webhook/whatsapp", "Meta webhook, verify token / signature"),
    ("*", "/api/v2/integrations/slack/webhook", "Slack signature"),
    ("*", "/api/v2/integrations/teams/webhook", "Teams signature"),
    ("*", "/api/v2/mpesa/callback", "provider callback"),
    ("*", "/api/v2/mpesa/result", "provider callback"),
    ("*", "/api/v2/ws", "WebSocket upgrade, ?token= checked in handler"),
    ("*", "/api/v2/ws/user", "WebSocket upgrade, ?token= checked in handler"),
    ("*", "/api/v2/ws/staff", "WebSocket upgrade, ?token= checked in handler"),
    ("*", "/api/v2/ws/markets/:symbol", "WebSocket upgrade, public market ticks"),
    ("*", "/api/v2/ws/collaboration", "WebSocket upgrade, ?token= checked in handler"),
    ("*", "/internal/agent/register", "node-to-API, node secret"),
    ("*", "/internal/agent/heartbeat", "node-to-API, node secret"),
    ("*", "/internal/agent/commands", "node-to-API, node secret"),
    ("*", "/internal/agent/command-result", "node-to-API, node secret"),
    ("*", "/api/v2/analytics/track", "anonymous by design, takes Option<AuthUser>"),
    ("*", "/api/v2/pricing", "public price list"),
]

IDENTITY_TYPES = {
    "Claims": "claims", "AuthUser": "auth_user", "OptionalAuthUser": "optional_auth_user",
    "ServiceAccount": "service_account", "RlsContext": "rls_context",
}
# Bodies that authenticate the caller themselves. Matched on string-blanked code.
INLINE_AUTH = re.compile(
    r"jwt::verify|extract_from_header|validate_api_key|verify_\w*(?:secret|signature|token|hmac|webhook)|hmac_sha256|"
    r"\bAuthorization\b|X-Senti-Key|node_secret|NODE_SECRET|verify_token|verify_webhook|rls_ctx\s*\("
)
INLINE_AUTH_STR = re.compile(r"Authorization|X-Senti-Key|x-hub-signature|x-slack-signature|X-Node-Secret", re.I)

# Identity-ish request fields. `user_id` is often a target rather than an actor, so it is reported as "possible".
ACTOR_FIELD = re.compile(
    r"^(?:\w+_by|requested_by|requester_id|requester|actor|actor_id|approver_id|approver|author_id|maker_id|"
    r"checker_id|initiator|initiator_id|caller_id|principal_id|acting_user)$"
)
POSSIBLE_FIELD = re.compile(r"^(?:user_id|user_hash|userid|owner_id|member_user_id)$")

DANGER_WORDS = [
    "payment", "ledger", "journal", "approve", "grant", "role", "quota", "delete", "secret", "key", "token",
    "transfer", "refund", "kyc", "decide", "credential", "rotate", "tenant", "member", "backup", "execute",
    "dispatch", "settle", "payout", "withdraw", "reverse", "password", "mfa", "permission", "billing", "invite",
    "momo", "b2c", "payroll", "treasury",
]
# money movement / privilege / node control: weighted higher than the general words above
SEVERE_WORDS = ["momo", "b2c", "transfer", "payout", "withdraw", "refund", "journal", "payroll", "treasury",
                "dispatch", "grant", "role", "secret", "password", "credential", "deactivate", "remove"]


# ---------------------------------------------------------------------------------------------- lexing
_TOKEN = re.compile(r"""//[^\n]*|/\*|\br(#*)"|"(?:\\.|[^"\\])*"|'(?:\\.[^']*|[^'\\])'""", re.S)


def _blank(seg: str) -> str:
    return "".join(ch if ch == "\n" else " " for ch in seg)


def strip_comments(text: str, blank_strings: bool = False) -> str:
    """Replace comments (and optionally string contents) with spaces. Newlines and offsets are preserved."""
    out, pos, n = [], 0, len(text)
    while pos < n:
        m = _TOKEN.search(text, pos)
        if not m:
            out.append(text[pos:])
            break
        out.append(text[pos:m.start()])
        tok = m.group(0)
        end = m.end()
        if tok.startswith("//"):
            out.append(" " * len(tok))
        elif tok == "/*":
            depth, j = 1, end
            while j < n and depth:
                if text.startswith("/*", j):
                    depth += 1
                    j += 2
                elif text.startswith("*/", j):
                    depth -= 1
                    j += 2
                else:
                    j += 1
            out.append(_blank(text[m.start():j]))
            end = j
        elif tok.startswith("r") and m.group(1) is not None:          # raw string r#"..."#
            closer = '"' + m.group(1)
            j = text.find(closer, end)
            j = n if j < 0 else j + len(closer)
            seg = text[m.start():j]
            out.append(_blank(seg) if blank_strings else seg)
            end = j
        elif tok.startswith('"'):
            out.append('"' + _blank(tok[1:-1]) + '"' if blank_strings else tok)
        else:                                                          # char literal
            out.append(" " * len(tok))
        pos = end
    return "".join(out)


def match_close(text: str, open_idx: int) -> int:
    """Index of the bracket that closes text[open_idx]; text must already be comment-stripped."""
    pairs = {"(": ")", "[": "]", "{": "}"}
    stack = [pairs[text[open_idx]]]
    i, n = open_idx + 1, len(text)
    while i < n and stack:
        c = text[i]
        if c == '"':
            i += 1
            while i < n and text[i] != '"':
                i += 2 if text[i] == "\\" else 1
        elif c in pairs:
            stack.append(pairs[c])
        elif c == stack[-1]:
            stack.pop()
        i += 1
    return i - 1 if not stack else n


def split_top(text: str, sep: str = ",") -> list:
    parts, depth, cur, i = [], 0, [], 0
    while i < len(text):
        c = text[i]
        if c == '"':
            j = i + 1
            while j < len(text) and text[j] != '"':
                j += 2 if text[j] == "\\" else 1
            cur.append(text[i:j + 1])
            i = j + 1
            continue
        if c in "([{<":
            depth += 1
        elif c in ")]}>":
            if not (c == ">" and i > 0 and text[i - 1] == "-"):   # the arrow in `-> T`
                depth -= 1
        if c == sep and depth == 0:
            parts.append("".join(cur))
            cur = []
        else:
            cur.append(c)
        i += 1
    tail = "".join(cur)
    if tail.strip():
        parts.append(tail)
    return parts


def line_of(text: str, idx: int) -> int:
    return text.count("\n", 0, idx) + 1


# ---------------------------------------------------------------------------------------------- routes
def parse_routes(text: str, file: str) -> list:
    """[{method, path, handler, file, line, block}] from comment-stripped-or-raw Rust source."""
    src = strip_comments(text)
    cut = re.search(r"#\[cfg\(test\)\]\s*\n?\s*mod\s", src)
    if cut:
        src = src[:cut.start()]
    blocks = [(m.start(), m.group(1)) for m in re.finditer(r"let\s+(?:mut\s+)?(\w+)\s*(?::[^=;]+)?=\s*Router::new\(\)", src)]
    routes = []
    for m in re.finditer(r"\.route\(", src):
        open_idx = m.end() - 1
        close = match_close(src, open_idx)
        args = split_top(src[open_idx + 1:close])
        if len(args) < 2:
            continue
        pm = re.fullmatch(r'\s*"([^"]*)"\s*', args[0])
        if not pm:
            routes.append({"method": "?", "path": args[0].strip(), "handler": "<dynamic path>", "file": file,
                           "line": line_of(src, m.start()), "block": "?"})
            continue
        path = pm.group(1)
        chain = ",".join(args[1:])
        block = "other"
        for pos, name in blocks:
            if pos < m.start():
                block = name
        for meth, handler in parse_chain(chain):
            routes.append({"method": meth.upper(), "path": path, "handler": handler, "file": file,
                           "line": line_of(src, m.start()), "block": block})
    return routes


def parse_chain(chain: str) -> list:
    """`get(a).post(b).layer(x)` -> [("get","a"),("post","b")]"""
    out, i, n = [], 0, len(chain)
    while i < n:
        m = re.compile(r"[\s.]*([A-Za-z_][\w:]*)\s*\(").match(chain, i)
        if not m:
            i += 1
            continue
        name = m.group(1).split("::")[-1]
        open_idx = m.end() - 1
        close = match_close(chain, open_idx)
        if name in METHODS:
            arg = chain[open_idx + 1:close].strip()
            out.append((name, arg if re.fullmatch(r"[A-Za-z_][\w:]*", arg) else "<inline>"))
        i = close + 1
    return out


# ---------------------------------------------------------------------------------------------- fn index
FN_RE = re.compile(r"\bfn\s+(\w+)\s*(?:<[^{(;]*?>)?\s*\(")


def index_fns(sources: dict, wanted=None) -> dict:
    """{fn_name: [def]} where def has file, line, params(list of (pattern,type)), body, body_str."""
    idx = {}
    pre = re.compile(r"\bfn\s+(?:" + "|".join(re.escape(w) for w in sorted(wanted)) + r")\b") if wanted else None
    for file, text in sources.items():
        if wanted is not None and not (pre and pre.search(text)):
            continue
        full = strip_comments(text)
        code = strip_comments(text, blank_strings=True)
        for m in FN_RE.finditer(code):
            if wanted is not None and m.group(1) not in wanted:
                continue
            open_idx = m.end() - 1
            close = match_close(code, open_idx)
            j = close + 1
            while j < len(code) and code[j] not in "{;":
                j += 1
            if j >= len(code) or code[j] == ";":
                continue
            end = match_close(code, j)
            params = []
            for p in split_top(code[open_idx + 1:close]):
                p = p.strip()
                if not p or p in ("self", "&self", "&mut self", "mut self"):
                    continue
                k = _colon(p)
                if k < 0:
                    continue
                params.append((p[:k].strip(), p[k + 1:].strip()))
            idx.setdefault(m.group(1), []).append({
                "file": file, "line": line_of(code, m.start()), "params": params,
                "body": code[j:end + 1], "body_str": full[j:end + 1],
                "sig": code[m.start():j],
            })
    return idx


def _colon(p: str) -> int:
    depth = 0
    for i, c in enumerate(p):
        if c in "([{<":
            depth += 1
        elif c in ")]}>":
            depth -= 1
        elif c == ":" and depth == 0 and p[i:i + 2] != "::" and (i == 0 or p[i - 1] != ":"):
            return i
    return -1


def resolve(handler: str, idx: dict, route_file: str):
    parts = handler.split("::")
    name = parts[-1]
    cands = idx.get(name, [])
    if len(cands) <= 1:
        return cands[0] if cands else None
    if len(parts) >= 2:
        seg = parts[-2]
        for c in cands:
            p = Path(c["file"])
            if p.stem == seg or p.parent.name == seg:
                return c
    return None          # ambiguous: surface it as UNRESOLVED rather than guess


# ---------------------------------------------------------------------------------------------- classify
def type_base(t: str) -> str:
    t = t.replace("&", "").replace("mut ", "").strip()
    m = re.match(r"([\w:]+)", t)
    return m.group(1).split("::")[-1] if m else ""


def identity_params(fn: dict) -> list:
    out = []
    for pat, typ in fn["params"]:
        base = type_base(typ)
        inner = None
        if base in ("Option", "Extension", "Result"):
            im = re.search(r"<\s*([\w:]+)", typ)
            inner = im.group(1).split("::")[-1] if im else None
        kind = IDENTITY_TYPES.get(base) or IDENTITY_TYPES.get(inner or "")
        if kind:
            out.append({"pattern": pat, "type": typ, "kind": kind, "optional": base == "Option"})
    return out


def pattern_used(pat: str, body: str) -> bool:
    if pat.strip() == "_":
        return False
    names = [n for n in re.findall(r"\b[a-z_]\w*\b", pat) if n not in ("mut", "ref", "_")]
    if not names:
        return False
    cleaned = body
    for n in names:
        cleaned = re.sub(r"let\s+_\s*=\s*&?" + re.escape(n) + r"\s*;", " ", cleaned)
    return any(re.search(r"(?<![\w.])" + re.escape(n) + r"\b", cleaned) for n in names)


def classify_fn(fn: dict) -> dict:
    ids = identity_params(fn)
    req_style = any(type_base(t) == "Request" for _, t in fn["params"]) and "rls_ctx" in fn["body"]
    for d in ids:
        d["used"] = pattern_used(d["pattern"], fn["body"])
    if any(d["used"] for d in ids) or req_style:
        kind = "identity"
    elif INLINE_AUTH.search(fn["body"]) or INLINE_AUTH_STR.search(fn["body_str"]) or _header_auth(fn):
        kind = "inline_auth"
    elif ids:
        kind = "unused_identity"
    else:
        kind = "none"
    return {"kind": kind, "identity_params": ids}


def _header_auth(fn: dict) -> bool:
    """A HeaderMap/Query-token handler that reads credentials itself."""
    has_hdr = any(type_base(t) == "HeaderMap" for _, t in fn["params"])
    return has_hdr and bool(re.search(r"headers?\.get|\.get\(", fn["body"]))


# ---------------------------------------------------------------------------------------------- gating tables
def parse_staff(text: str) -> dict:
    src = strip_comments(text)
    start = src.index("const STAFF_ONLY_ROUTES")
    table = src[start:src.index("];", start)]
    entries = re.findall(r'\(\s*"([A-Za-z]+)"\s*,\s*"(/[^"]+)"\s*\)', table)
    pa = re.search(r'const\s+PUBLIC_ADMIN_PATHS[^=]*=\s*&\[(.*?)\]', src, re.S)
    pub_admin = re.findall(r'"([^"]+)"', pa.group(1)) if pa else []
    pm = re.search(r'const\s+ADMIN_PATH_PREFIX[^=]*=\s*"([^"]+)"', src)
    return {"entries": [(m.upper(), p) for m, p in entries], "public_admin": pub_admin,
            "prefix": pm.group(1) if pm else "/api/v2/admin/"}


def pattern_match(pattern: str, path: str) -> bool:
    a, b = pattern.split("/"), path.split("/")
    if len(a) != len(b):
        return False
    return all((p.startswith(":") and s != "") or p == s for p, s in zip(a, b))


def is_staff_only(staff: dict, method: str, path: str) -> bool:
    concrete = re.sub(r":\w+", "x", path)       # a route pattern stands in for one real path
    if path in staff["public_admin"]:
        return False
    if path.startswith(staff["prefix"]):
        return True
    return any(m == method.upper() and pattern_match(p, path) for m, p in staff["entries"])


def parse_rls_public(text: str) -> dict:
    src = strip_comments(text)
    m = re.search(r"let\s+is_public\s*=(.*?);", src, re.S)
    body = m.group(1) if m else ""
    mm = re.search(r"matches!\(\s*path\s*,(.*?)\)\s*(?:\|\||$)", body, re.S)
    exact = re.findall(r'"([^"]+)"', mm.group(1)) if mm else []
    prefixes = re.findall(r'path\.starts_with\(\s*"([^"]+)"\s*\)', body)
    return {"exact": exact, "prefixes": prefixes}


def rls_is_public(rls: dict, path: str) -> bool:
    concrete = re.sub(r":\w+", "x", path)
    return concrete in rls["exact"] or any(concrete.startswith(p) for p in rls["prefixes"])


def on_allowlist(allow: list, method: str, path: str) -> bool:
    return any(p == path and m in ("*", method) for m, p, _ in allow)


# ---------------------------------------------------------------------------------------------- analysis
def rel(p) -> str:
    try:
        return str(Path(p).resolve().relative_to(ROOT)).replace("\\", "/")
    except ValueError:
        return str(p).replace("\\", "/")


def _norm(path) -> str:
    return str(path).replace("\\", "/")


def _pins_caller(text: str) -> bool:
    """True when the file's `proxy_to` takes the caller from RlsContext and pins it with pin_field (A-60), or, for a
    service that is not tenant-scoped, replaces the caller headers with the verified caller via bind_caller."""
    a = text.find("async fn proxy_to(")
    if a < 0:
        return False
    z = text.find("\n}\n", a)
    body = text[a:z if z > 0 else len(text)]
    return "RlsContext" in body and ("pin_field(" in body or "bind_caller(" in body)


def analyze(route_sources: dict, fn_sources: dict, staff_text: str, rls_text: str, allow=None) -> dict:
    allow = PUBLIC_ALLOWLIST if allow is None else allow
    staff = parse_staff(staff_text)
    rls = parse_rls_public(rls_text)
    routes = []
    for f, t in route_sources.items():
        routes += parse_routes(t, f)
    wanted = {r["handler"].split("::")[-1] for r in routes if not r["handler"].startswith("<")}
    idx = index_fns(fn_sources, wanted)
    pinned = {_norm(f) for f, t in fn_sources.items() if _pins_caller(t)}
    results = []
    for r in routes:
        rec = dict(r)
        rec["registered_at"] = f"{r['file']}:{r['line']}"
        fn = resolve(r["handler"], idx, r["file"]) if not r["handler"].startswith("<") else None
        rec["staff_gated"] = is_staff_only(staff, r["method"], r["path"])
        rec["allowlisted"] = on_allowlist(allow, r["method"], r["path"])
        rec["rls_anonymous"] = rls_is_public(rls, r["path"])
        if fn is None:
            rec.update(kind="unresolved", file=r["file"], line=r["line"], fn=None, identity_params=[])
        else:
            c = classify_fn(fn)
            # A pass-through whose module's proxy_to pins tenant/user from the verified RlsContext binds identity.
            if c["kind"] == "none" and _norm(fn["file"]) in pinned and "proxy_to(" in fn["body"]:
                c["kind"] = "identity"
            rec.update(kind=c["kind"], identity_params=c["identity_params"], file=fn["file"], line=fn["line"], fn=fn)
        rec["category"] = categorize(rec)
        results.append(rec)
    dangling = [(m, p, w) for m, p, w in allow if not any(
        r["path"] == p and m in ("*", r["method"]) for r in routes)]
    return {"routes": results, "staff": staff, "rls": rls, "dangling_allowlist": dangling,
            "dangling_staff": [(m, p) for m, p in staff["entries"]
                               if not any(r["method"] == m and r["path"] == p for r in routes)]}


def categorize(rec: dict):
    """None when the route is fine, else the violation category."""
    if rec["staff_gated"]:
        return None
    if rec["kind"] == "unresolved":
        return "UNRESOLVED"
    if rec["kind"] in ("identity", "inline_auth"):
        return None
    if rec["allowlisted"]:
        return None
    if rec["kind"] == "unused_identity":
        return "UNUSED_IDENTITY"
    if rec["rls_anonymous"]:
        return "ANONYMOUS"
    # Pass-through to a downstream service: the gateway forwards the caller's headers (including a client-set
    # X-Tenant-Id) and never decides who is calling. Tracked separately so the ~150 of them do not bury the rest.
    if rec["handler"].split("::")[-1].startswith("proxy_"):
        return "PROXY_NO_IDENTITY"
    return "NO_IDENTITY"


def vkey(r: dict) -> str:
    return f"{r['method']} {r['path']} | {r['handler']}"


def violations(analysis: dict) -> list:
    return [r for r in analysis["routes"] if r["category"]]


def to_entry(r: dict) -> dict:
    return {"key": vkey(r), "method": r["method"], "path": r["path"], "handler": r["handler"],
            "file": rel(r["file"]), "line": r["line"], "category": r["category"]}


def load_sources():
    fn_sources = {}
    for p in sorted(API_SRC.rglob("*.rs")):
        fn_sources[rel(p)] = p.read_text(encoding="utf-8", errors="replace")
    route_sources = {rel(ROUTES_FILE): fn_sources[rel(ROUTES_FILE)]}
    return route_sources, fn_sources


_CACHE = {}


def run_analysis() -> dict:
    if "a" in _CACHE:
        return _CACHE["a"]
    route_sources, fn_sources = load_sources()
    a = analyze(route_sources, fn_sources, STAFF_FILE.read_text(encoding="utf-8"), RLS_FILE.read_text(encoding="utf-8"))
    a["fn_sources"] = fn_sources
    _CACHE["a"] = a
    return a


def compare(current: list, baseline: list) -> tuple:
    cur = {vkey(r): r for r in current}
    base = {e["key"]: e for e in baseline}
    new = [cur[k] for k in sorted(cur) if k not in base]
    stale = [base[k] for k in sorted(base) if k not in cur]
    return new, stale


# ---------------------------------------------------------------------------------------------- body identity
def forged_identity(analysis: dict) -> list:
    """Handlers that read an actor/user id from the request body. Heuristic, see module docstring."""
    needed = set()
    for r in analysis["routes"]:
        for _, typ in (r.get("fn") or {"params": []})["params"]:
            if type_base(typ) in ("Json", "Query", "Form"):
                im = re.search(r"<\s*([\w:]+)", typ)
                if im:
                    needed.add(im.group(1).split("::")[-1])
    structs = {}
    pre_struct = (re.compile(r"\bstruct\s+(?:" + "|".join(re.escape(n) for n in sorted(needed)) + r")\b")
                  if needed else re.compile(r"(?!)"))
    for file, text in analysis["fn_sources"].items():
        if not pre_struct.search(text):
            continue
        code = strip_comments(text, blank_strings=True)
        for m in re.finditer(r"\bstruct\s+(\w+)\s*(?:<[^{]*>)?\s*\{", code):
            if m.group(1) not in needed:
                continue
            close = match_close(code, m.end() - 1)
            fields = []
            for f in split_top(code[m.end():close]):
                fm = re.search(r"(?:pub(?:\([^)]*\))?\s+)?(\w+)\s*:", f)
                if fm:
                    fields.append(fm.group(1))
            structs.setdefault(m.group(1), []).append((file, fields))
    out = []
    for r in analysis["routes"]:
        fn = r.get("fn")
        if not fn:
            continue
        hits = []
        for pat, typ in fn["params"]:
            base = type_base(typ)
            if base not in ("Json", "Query", "Form"):
                continue
            im = re.search(r"<\s*([\w:]+)", typ)
            tname = im.group(1).split("::")[-1] if im else ""
            binding = re.findall(r"\b[a-z_]\w*\b", pat)
            binding = [b for b in binding if b not in ("mut", "ref")]
            defs = structs.get(tname, [])
            defs = [d for d in defs if d[0] == fn["file"]] or defs
            for _, fields in defs[:1]:
                for f in fields:
                    if ACTOR_FIELD.match(f) or POSSIBLE_FIELD.match(f):
                        used = any(re.search(r"\b" + re.escape(b) + r"\.\s*" + re.escape(f) + r"\b", fn["body"])
                                   for b in binding) or bool(re.search(r"\.\s*" + re.escape(f) + r"\b", fn["body"]))
                        if used:
                            hits.append((f, "sure" if ACTOR_FIELD.match(f) else "possible"))
        for m in re.finditer(r'\[\s*"(\w+)"\s*\]|\.get\(\s*"(\w+)"\s*\)', fn["body_str"]):
            f = m.group(1) or m.group(2)
            if ACTOR_FIELD.match(f) or POSSIBLE_FIELD.match(f):
                hits.append((f, "sure" if ACTOR_FIELD.match(f) else "possible"))
        if hits:
            seen, fields = set(), []
            for f, conf in hits:
                if f not in seen:
                    seen.add(f)
                    fields.append(f"{f}" + ("" if conf == "sure" else " (?)"))
            out.append({"method": r["method"], "path": r["path"], "handler": r["handler"], "file": rel(r["file"]),
                        "line": r["line"], "fields": fields, "kind": r["kind"], "staff_gated": r["staff_gated"],
                        "sure": any(c == "sure" for _, c in hits)})
    return out


def danger_score(r: dict, forged: set) -> int:
    s = 0
    if r["method"] in STATE_CHANGING:
        s += 100
    if r["category"] == "ANONYMOUS":
        s += 60
    elif r["category"] == "NO_IDENTITY":
        s += 25
    elif r["category"] == "PROXY_NO_IDENTITY":
        s += 12
    elif r["category"] == "UNUSED_IDENTITY":
        s += 15
    blob = (r["path"] + " " + r["handler"]).lower()
    s += 6 * sum(1 for w in DANGER_WORDS if w in blob) + 14 * sum(1 for w in SEVERE_WORDS if w in blob)
    fn = r.get("fn")
    if fn and re.search(r"INSERT\s+INTO|UPDATE\s+\w+\s+SET|DELETE\s+FROM", fn["body_str"], re.I):
        s += 20
    if vkey(r) in forged:
        s += 30
    return s


# ---------------------------------------------------------------------------------------------- inventory
def write_inventory(analysis: dict, path: Path) -> None:
    viols = violations(analysis)
    forged = forged_identity(analysis)
    forged_keys = {f"{f['method']} {f['path']} | {f['handler']}" for f in forged}
    routes = analysis["routes"]
    cats = {}
    for v in viols:
        cats.setdefault(v["category"], []).append(v)
    state = lambda v: v["method"] in STATE_CHANGING
    ranked = sorted(viols, key=lambda r: (-danger_score(r, forged_keys), r["path"]))[:15]
    by_file = {}
    for v in viols:
        by_file[rel(v["file"])] = by_file.get(rel(v["file"]), 0) + 1

    L = []
    L += ["# core/api route-auth inventory", "",
          "Generated by `python scripts/ci/check_route_auth.py --inventory docs/security/route_auth_inventory.md`. "
          "Do not hand-edit; re-run the script. The enforcing baseline is `scripts/ci/route_auth_baseline.json`. "
          "Work items: MASTER_WORK_QUEUE.md A-08 / A-49 / A-53.", ""]
    L += ["## How authentication is layered (what \"no extractor\" actually means)", "",
          "- There is **no per-route auth layer**. `rls_context_middleware` wraps the whole merged router and 401s any "
          "request without a valid JWT of *any* tier, except an exact/prefix allowlist of anonymous paths "
          f"({len(analysis['rls']['exact'])} exact, {len(analysis['rls']['prefixes'])} prefix) in `middleware/rls_context.rs`.",
          "- `require_staff_middleware` + `middleware/staff_routes.rs` require `tier == \"staff\"` for `/api/v2/admin/*` "
          f"(minus {len(analysis['staff']['public_admin'])} node paths) and {len(analysis['staff']['entries'])} explicit operator routes.",
          "- Everything else relies on the handler taking `Claims` / `AuthUser` / `ServiceAccount` / `RlsContext` and using it.",
          "- So a handler with **no identity extractor** is reachable by *any logged-in user of any tier, including a "
          "free personal account*, and acts as nobody in particular. `_claims: Claims` (or a `claims` never read) "
          "is the same thing with a false sense of safety.", ""]
    n_staff = sum(1 for r in routes if r["staff_gated"])
    n_ok = sum(1 for r in routes if not r["category"] and not r["staff_gated"])
    L += ["## Summary", "",
          f"- Routes analysed (method + path): **{len(routes)}** in `core/api/src/api/routes.rs`",
          f"- Staff-gated (exempt): **{n_staff}**",
          f"- Clean (uses or verifies identity, or deliberately public): **{n_ok}**",
          f"- **Violations (baseline): {len(viols)}**", ""]
    L += ["| Category | Count | State-changing (POST/PUT/PATCH/DELETE) | Meaning |", "|---|---:|---:|---|"]
    meaning = {
        "ANONYMOUS": "path is on the RLS anonymous list, handler reads no identity, not on PUBLIC_ALLOWLIST",
        "NO_IDENTITY": "any logged-in user (any tier) can call it; handler takes no Claims/AuthUser",
        "PROXY_NO_IDENTITY": "`proxy_*` pass-through to a Python service; gateway binds no identity, forwards caller headers",
        "UNUSED_IDENTITY": "takes Claims/AuthUser but `_claims` or never read in the body",
        "UNRESOLVED": "handler definition not found (closure or ambiguous name): the guard is blind here",
    }
    for c in ("ANONYMOUS", "NO_IDENTITY", "PROXY_NO_IDENTITY", "UNUSED_IDENTITY", "UNRESOLVED"):
        L.append(f"| {c} | {len(cats.get(c, []))} | {sum(1 for v in cats.get(c, []) if state(v))} | {meaning[c]} |")
    L.append(f"| **Total** | **{len(viols)}** | **{sum(1 for v in viols if state(v))}** | |")
    L += ["", "By method: " + ", ".join(f"{m} {sum(1 for v in viols if v['method'] == m)}"
                                          for m in ("GET", "POST", "PUT", "PATCH", "DELETE")
                                          if any(v["method"] == m for v in viols)), ""]
    L += ["Violations by handler file:", ""]
    for f, n in sorted(by_file.items(), key=lambda kv: (-kv[1], kv[0])):
        L.append(f"- `{f}`: {n}")
    L += ["", "## The 15 most dangerous-looking routes", "",
          "Ranked by a transparent heuristic (see `danger_score` in the script): state-changing method first, then "
          "anonymous > no identity > unused identity, then sensitive words in the path or handler name, then whether the "
          "handler writes to the database, then whether it also takes an actor id from the body.", "",
          "| # | Method | Path | Handler | Category | Def |", "|---:|---|---|---|---|---|"]
    for i, r in enumerate(ranked, 1):
        L.append(f"| {i} | {r['method']} | `{r['path']}` | `{r['handler']}` | {r['category']} | `{rel(r['file'])}:{r['line']}` |")
    L += ["", "## Forged-identity class: actor/user id read from the request body", "",
          "Handlers whose request struct (or `body[\"..\"]`) carries an identity-ish field and the handler reads it. "
          "This is the class fixed in `team.rs` (A-53): the caller says who they are. Fields marked `(?)` are "
          "`user_id`-style names that are often a *target*, not the actor, and need a human look. "
          "\"Identity\" column = what the handler does with the token (none = takes no extractor).", ""]
    sure = [f for f in forged if f["sure"]]
    poss = [f for f in forged if not f["sure"]]
    L += [f"Sure (actor-style names): **{len(sure)}**; possible (`user_id`-style): **{len(poss)}**.", "",
          "| Method | Path | Handler | Body fields | Identity | Def |", "|---|---|---|---|---|---|"]
    for f in sorted(sure, key=lambda f: (f["kind"] == "identity", f["path"])) + sorted(poss, key=lambda f: f["path"]):
        L.append(f"| {f['method']} | `{f['path']}` | `{f['handler']}` | {', '.join(f['fields'])} | "
                 f"{f['kind']}{' (staff)' if f['staff_gated'] else ''} | `{f['file']}:{f['line']}` |")
    blocked = [r for r in routes if r["allowlisted"] and not r["rls_anonymous"] and r["method"] != "?"
               and r["block"] == "public"]
    L += ["", "## Informational: `public` router routes that RLS still demands a JWT for", "",
          "These sit in the `public` Router block and are on PUBLIC_ALLOWLIST, but their path is not on "
          "`rls_context_middleware`'s anonymous list, so an anonymous caller gets `401 missing_context` before the "
          "handler runs. Either the allowlist in `rls_context.rs` is missing them (login ceremonies, webhooks and "
          "WebSocket upgrades would not work for real callers) or they are fronted by something else. Worth confirming.", "",
          "| Method | Path | Handler |", "|---|---|---|"]
    for r in blocked:
        L.append(f"| {r['method']} | `{r['path']}` | `{r['handler']}` |")
    L += ["", "## Full baseline", "", "| Category | Method | Path | Handler | Def |", "|---|---|---|---|---|"]
    for v in sorted(viols, key=lambda r: (r["category"], r["path"], r["method"])):
        L.append(f"| {v['category']} | {v['method']} | `{v['path']}` | `{v['handler']}` | `{rel(v['file'])}:{v['line']}` |")
    L.append("")
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text("\n".join(L), encoding="utf-8")


# ---------------------------------------------------------------------------------------------- cli
def write_baseline(viols: list) -> None:
    doc = {
        "_comment": "Ratchet for scripts/ci/check_route_auth.py (A-08/A-49/A-53). Known routes whose handler reads no "
                    "caller identity. Shrink only: fix the handler, then run --prune. Never hand-add an entry.",
        "violations": sorted((to_entry(v) for v in viols), key=lambda e: e["key"]),
    }
    BASELINE.write_text(json.dumps(doc, indent=1) + "\n", encoding="utf-8")


def main(argv=None) -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--init", action="store_true")
    ap.add_argument("--prune", action="store_true")
    ap.add_argument("--inventory")
    ap.add_argument("--list-route-files", action="store_true")
    args = ap.parse_args(argv)

    if args.list_route_files:
        for p in sorted(ROOT.rglob("*.rs")):
            parts = set(p.parts)
            if {"target", "node_modules", ".claude", ".git"} & parts:
                continue
            if ".route(" in p.read_text(encoding="utf-8", errors="replace"):
                print(rel(p))
        return 0

    a = run_analysis()
    viols = violations(a)
    problems = []
    for m, p, w in a["dangling_allowlist"]:
        problems.append(f"PUBLIC_ALLOWLIST entry {m} {p} ({w}) matches no registered route; remove it")
    for m, p in a["dangling_staff"]:
        problems.append(f"staff_routes.rs entry {m} {p} matches no registered route")

    if args.inventory:
        write_inventory(a, ROOT / args.inventory if not Path(args.inventory).is_absolute() else Path(args.inventory))
        print(f"wrote {args.inventory}")
    if args.init:
        write_baseline(viols)
        print(f"baseline written: {len(viols)} violations")
        return 0

    baseline = json.loads(BASELINE.read_text(encoding="utf-8"))["violations"] if BASELINE.exists() else []
    new, stale = compare(viols, baseline)
    if args.prune:
        if new:
            print("refusing to prune: there are NEW violations (fix them, the baseline only shrinks):")
            for r in new:
                print(f"  {r['category']}: {vkey(r)}")
            return 1
        write_baseline([r for r in viols])
        print(f"baseline pruned: removed {len(stale)} stale, {len(viols)} remain")
        return 0

    for r in new:
        problems.append(f"NEW {r['category']}: {r['method']} {r['path']} -> {r['handler']} ({rel(r['file'])}:{r['line']}) "
                        "takes no caller identity. Take Claims/AuthUser and use it (or, if truly public, add to PUBLIC_ALLOWLIST).")
    for e in stale:
        problems.append(f"STALE baseline entry {e['key']} ({e['category']}): no longer a violation; run --prune")
    if problems:
        print("Route-auth check FAILED:")
        for p in problems:
            print("  " + p)
        return 1
    cats = {}
    for v in viols:
        cats[v["category"]] = cats.get(v["category"], 0) + 1
    print(f"Route-auth check passed: {len(a['routes'])} routes, {sum(1 for r in a['routes'] if r['staff_gated'])} staff-gated, "
          f"{len(viols)} known violations in baseline ({', '.join(f'{k} {v}' for k, v in sorted(cats.items()))}). "
          "No new violations.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
