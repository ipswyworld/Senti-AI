"""Strict, dependency-free parsing helpers for accounting CSV exports.

Design rule: never guess. Anything ambiguous or malformed raises ValueError so
the caller can reject the row with a reason.
"""
from __future__ import annotations

import csv
import io
import re
from dataclasses import dataclass, field
from datetime import date
from decimal import Decimal, InvalidOperation
from typing import Iterable, Optional

# --------------------------------------------------------------------------- amounts

_CCY = r"(?:KES|KSHS?\.?|SH\.?|USD|EUR|GBP|ZAR|UGX|TZS)"
_AMOUNT_RE = re.compile(
    r"^\(?\s*(?P<neg>-)?\s*(?:(?P<cp>" + _CCY + r")\s*)?(?P<neg2>-)?\s*"
    r"(?P<num>\d{1,3}(?:,\d{3})+(?:\.\d+)?|\d+(?:\.\d+)?|\.\d+)\s*(?P<cs>" + _CCY + r")?\s*\)?$",
    re.IGNORECASE,
)


def parse_amount(raw: Optional[str]) -> Decimal:
    """Parse a KES-style money string into a Decimal.

    Accepts: 1234.5, 1,234.50, KES 1,234.50, Ksh1,234, -1,234.50, (1,234.50)
    (accounting negative). Rejects: empty, 1.234,50 (European), 1,23 (bad
    grouping), 12abc, multiple sign markers, currency given twice.
    """
    if raw is None:
        raise ValueError("amount is empty")
    s = raw.strip().replace(chr(0xA0), " ")
    if not s:
        raise ValueError("amount is empty")
    m = _AMOUNT_RE.match(s)
    if not m:
        raise ValueError(f"unparseable amount {raw!r}")
    if s.startswith("(") != s.endswith(")"):
        raise ValueError(f"unbalanced parentheses in amount {raw!r}")
    parens = s.startswith("(")
    neg_marks = sum(1 for g in (m.group("neg"), m.group("neg2")) if g)
    if neg_marks + (1 if parens else 0) > 1:
        raise ValueError(f"conflicting sign markers in amount {raw!r}")
    if m.group("cp") and m.group("cs"):
        raise ValueError(f"currency given twice in amount {raw!r}")
    try:
        val = Decimal(m.group("num").replace(",", ""))
    except InvalidOperation:  # pragma: no cover - regex already guards
        raise ValueError(f"unparseable amount {raw!r}")
    return -val if (neg_marks or parens) else val


def amount_currency_hint(raw: Optional[str]) -> Optional[str]:
    """Currency token embedded in the amount string (e.g. 'KES 1,000'), else None."""
    m = _AMOUNT_RE.match((raw or "").strip())
    if not m:
        return None
    tok = (m.group("cp") or m.group("cs") or "").upper().rstrip(".")
    if not tok:
        return None
    return "KES" if tok in ("KSH", "KSHS", "SH") else tok


def fmt_money(d: Decimal) -> str:
    return f"{d.quantize(Decimal('0.01')):f}"


# --------------------------------------------------------------------------- dates

_ISO_RE = re.compile(
    r"^(\d{4})-(\d{1,2})-(\d{1,2})(?:[T ]\d{2}:\d{2}(?::\d{2})?(?:\.\d+)?(?:Z|[+-]\d{2}:?\d{2})?)?$"
)
_DMY_RE = re.compile(r"^(\d{1,2})[/.\-](\d{1,2})[/.\-](\d{4})$")
_MONTHS = {m: i + 1 for i, m in enumerate(
    ["jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec"])}
_DMON_RE = re.compile(r"^(\d{1,2})[ \-]([A-Za-z]{3})[a-z]*[ \-,]+(\d{4})$")


def parse_date(raw: Optional[str]) -> date:
    """ISO (yyyy-mm-dd) or day-first (dd/mm/yyyy, dd-mm-yyyy, dd.mm.yyyy, 5 Mar 2024).

    Slash/dash/dot dates are ALWAYS read day-first (Kenyan convention), so a
    value like 03/25/2024 is rejected (month 25) rather than reinterpreted.
    Two-digit years are rejected.
    """
    if raw is None or not raw.strip():
        raise ValueError("date is empty")
    s = raw.strip()
    m = _ISO_RE.match(s)
    if m:
        y, mo, d = (int(x) for x in m.groups())
        return _mk(y, mo, d, raw)
    m = _DMY_RE.match(s)
    if m:
        d, mo, y = (int(x) for x in m.groups())
        return _mk(y, mo, d, raw)
    m = _DMON_RE.match(s)
    if m:
        mon = m.group(2).lower()
        if mon not in _MONTHS:
            raise ValueError(f"unknown month in date {raw!r}")
        return _mk(int(m.group(3)), _MONTHS[mon], int(m.group(1)), raw)
    raise ValueError(f"unrecognised date format {raw!r} (expected yyyy-mm-dd or dd/mm/yyyy)")


def _mk(y: int, mo: int, d: int, raw: str) -> date:
    try:
        return date(y, mo, d)
    except ValueError:
        raise ValueError(f"invalid calendar date {raw!r}")


# --------------------------------------------------------------------------- CSV reading

def norm_header(h: str) -> str:
    return re.sub(r"[^a-z0-9]+", " ", (h or "").replace(chr(0xFEFF), "").lower()).strip()


def norm_name(s: str) -> str:
    return re.sub(r"\s+", " ", (s or "").strip()).casefold()


def decode_bytes(data: bytes) -> tuple[str, list[str]]:
    """UTF-8 (BOM tolerated) first; cp1252 fallback (common for Sage/Excel exports), with a warning."""
    warnings: list[str] = []
    if data.startswith(b"\xef\xbb\xbf"):
        return data.decode("utf-8-sig"), warnings
    if data.startswith((b"\xff\xfe", b"\xfe\xff")):
        return data.decode("utf-16"), warnings
    try:
        return data.decode("utf-8"), warnings
    except UnicodeDecodeError:
        warnings.append("file is not valid UTF-8; decoded as cp1252")
        try:
            return data.decode("cp1252"), warnings
        except UnicodeDecodeError:
            raise ValueError("file is neither UTF-8 nor cp1252 text")


@dataclass
class RawRow:
    line: int                     # 1-based physical line where the record ends (csv line_num)
    cells: dict[str, str]         # canonical field name -> stripped cell text ("" if absent)
    raw: list[str]                # original cells


@dataclass
class ParsedTable:
    dialect: str
    header_line: int
    rows: list[RawRow] = field(default_factory=list)
    skipped_summary_rows: int = 0
    warnings: list[str] = field(default_factory=list)


class FileFormatError(ValueError):
    """The whole file is unusable (no recognisable header, missing required columns...)."""


def read_table(text: str, specs: dict[str, dict], required: Iterable, dialect: str = "auto") -> ParsedTable:
    """Locate the header among the first 15 records and map columns via `specs`.

    specs: {dialect: {field: [header aliases]}}; required: field names that must
    be present. Dialect 'auto' tries each and picks the first that satisfies
    `required`. Title rows above the header (QuickBooks report exports) and
    'Total' footer rows are tolerated; everything else is validated per row.
    """
    required = list(required)  # str, or tuple of alternatives
    if dialect != "auto" and dialect not in specs:
        raise FileFormatError(f"unknown dialect {dialect!r}; expected one of {sorted(specs)} or 'auto'")
    records: list[tuple[int, list[str]]] = []
    rdr = csv.reader(io.StringIO(text, newline=""), skipinitialspace=True)
    try:
        for rec in rdr:
            records.append((rdr.line_num, rec))
    except csv.Error as e:
        raise FileFormatError(f"malformed CSV: {e}")
    if not any(any(c.strip() for c in r) for _, r in records):
        raise FileFormatError("file is empty")

    candidates = [dialect] if dialect != "auto" else list(specs)
    best_missing: Optional[list[str]] = None
    found: Optional[tuple[int, int, dict[str, int], str, int]] = None  # (score, idx, colmap, dialect, ncols)
    for dia in candidates:
        alias_map = {f: {norm_header(a) for a in al} for f, al in specs[dia].items()}
        for idx, (_ln, rec) in enumerate(records[:15]):
            hdr = [norm_header(c) for c in rec]
            colmap: dict[str, int] = {}
            for f, aliases in alias_map.items():
                for ci, h in enumerate(hdr):
                    if h in aliases and f not in colmap:
                        colmap[f] = ci
            missing = [
                (r if isinstance(r, str) else " or ".join(r))
                for r in required
                if not (r in colmap if isinstance(r, str) else any(x in colmap for x in r))
            ]
            if not missing:
                # highest number of recognised columns wins the dialect; ties keep the earlier dialect
                if found is None or len(colmap) > found[0]:
                    found = (len(colmap), idx, colmap, dia, len(rec))
                break
            if colmap and (best_missing is None or len(missing) < len(best_missing)):
                best_missing = missing
    if found is not None:
        _score, idx, colmap, dia, ncols = found
        return _collect(records, idx, colmap, dia, ncols)
    if best_missing is not None:
        raise FileFormatError(f"required column(s) not found: {', '.join(best_missing)}")
    expected = "; ".join(
        f"{dia}: " + ", ".join(
            (specs[dia][r][0] if isinstance(r, str) else " | ".join(specs[dia][x][0] for x in r if x in specs[dia]))
            for r in required if (isinstance(r, str) and r in specs[dia]) or (not isinstance(r, str) and any(x in specs[dia] for x in r))
        )
        for dia in candidates
    )
    raise FileFormatError(f"no recognisable header row in the first 15 lines (expected columns such as {expected})")


def _collect(records, hdr_idx: int, colmap: dict[str, int], dialect: str, ncols: int) -> ParsedTable:
    tbl = ParsedTable(dialect=dialect, header_line=records[hdr_idx][0])
    for lineno, rec in records[hdr_idx + 1:]:
        if not any(c.strip() for c in rec):
            continue
        first = next((c.strip() for c in rec if c.strip()), "")
        if first.casefold() in ("total", "grand total", "totals"):
            tbl.skipped_summary_rows += 1
            continue
        cells = {f: (rec[i].strip() if i < len(rec) else "") for f, i in colmap.items()}
        if len(rec) > ncols and any(c.strip() for c in rec[ncols:]):
            cells["__extra_cells__"] = "1"
        tbl.rows.append(RawRow(line=lineno, cells=cells, raw=rec))
    return tbl
