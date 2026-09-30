"""O-4: the FX impact loop. A rate move -> the entities exposed to it -> the shilling impact -> a readable chain.

    USD/KES 129.00 -> 135.00
      Loan "Equity USD term loan" (liability, USD 50,000.00)      -> KES -300,000.00
      Receivable "Acme export invoice" (asset, USD 10,000.00)     -> KES  +60,000.00
    Net effect on the business: KES -240,000.00

The walk follows `exposed_to` edges in the ontology (kg_entities / kg_relationships, schema in world_model.rs).
A business-level exposure expands to the assets it `owns` and the liabilities that are `liability_of` it.

Rules this module keeps, because a wrong number here is worse than no number:
  * exact Decimal arithmetic, rounded half-up to 2 dp only at the end;
  * an exposed entity with a missing amount, a missing currency, or a DIFFERENT currency is reported under
    `skipped` with the reason; it is never priced by assumption;
  * tenant-isolated: only this tenant's entities and relationships are read;
  * no fx_rate entity, or a non-positive rate, is an error (ValueError), not a silent zero.
The impact of a holding is amount x (new_rate - old_rate), positive for an asset and negative for a liability.
"""
from __future__ import annotations

from dataclasses import dataclass, field
from decimal import ROUND_HALF_UP, Decimal, InvalidOperation
from typing import Any, Optional

TWO_DP = Decimal("0.01")

# entity types that are assets / liabilities, mirroring the hierarchy in core/api/src/world_model.rs
_LIABILITY_TYPES = {"liability", "loan", "tax_obligation"}
_ASSET_TYPES = {"asset", "inventory_item", "account"}


def _money(x: Decimal) -> Decimal:
    return x.quantize(TWO_DP, rounding=ROUND_HALF_UP)


def _dec(value: Any) -> Optional[Decimal]:
    if value is None or isinstance(value, bool):
        return None
    try:
        d = Decimal(str(value).replace(",", "").strip())
    except (InvalidOperation, ValueError):
        return None
    return d if d.is_finite() else None


def shilling_impact(amount: Decimal, old_rate: Decimal, new_rate: Decimal, side: str) -> Decimal:
    """KES effect of a rate move on one holding. side: 'asset' (gains when the rate rises) or 'liability' (loses)."""
    if old_rate <= 0 or new_rate <= 0:
        raise ValueError("exchange rates must be positive")
    if side not in ("asset", "liability"):
        raise ValueError("side must be 'asset' or 'liability'")
    delta = amount * (new_rate - old_rate)
    return _money(delta if side == "asset" else -delta)


@dataclass(frozen=True)
class Exposure:
    entity_id: str
    entity_type: str
    name: str
    side: str
    currency: str
    amount: Decimal
    impact_kes: Decimal
    via: str            # how it was reached: "exposed_to" (direct) or "owns" / "liability_of" (through the business)


@dataclass(frozen=True)
class Skipped:
    entity_id: str
    name: str
    reason: str


@dataclass
class FxImpactReport:
    currency: str
    old_rate: Decimal
    new_rate: Decimal
    exposures: list[Exposure] = field(default_factory=list)
    skipped: list[Skipped] = field(default_factory=list)

    @property
    def pct_move(self) -> Decimal:
        return ((self.new_rate - self.old_rate) / self.old_rate * 100).quantize(TWO_DP, rounding=ROUND_HALF_UP)

    @property
    def net_impact_kes(self) -> Decimal:
        return _money(sum((e.impact_kes for e in self.exposures), Decimal("0")))

    def explain(self) -> str:
        sign = "+" if self.pct_move >= 0 else ""
        lines = [f"{self.currency}/KES moved {self.old_rate} -> {self.new_rate} ({sign}{self.pct_move}%)."]
        for e in sorted(self.exposures, key=lambda x: x.impact_kes):
            lines.append(f'  {e.entity_type} "{e.name}" ({e.side}, {e.currency} {e.amount:,.2f}) -> KES {e.impact_kes:+,.2f}')
        lines.append(f"Net effect: KES {self.net_impact_kes:+,.2f}.")
        for s in self.skipped:
            lines.append(f'  NOT PRICED: "{s.name}": {s.reason}')
        return "\n".join(lines)


def _side(entity_type: str) -> Optional[str]:
    if entity_type in _LIABILITY_TYPES:
        return "liability"
    if entity_type in _ASSET_TYPES:
        return "asset"
    return None


def compute_fx_impact(conn, tenant_id: str, currency: str, new_rate: Any, old_rate: Any = None) -> FxImpactReport:
    """Reads this tenant's ontology from Postgres (psycopg connection) and prices the exposures to `currency`.

    `old_rate` defaults to the rate stored on the tenant's fx_rate entity for `currency` -> KES.
    """
    new = _dec(new_rate)
    if new is None or new <= 0:
        raise ValueError("new_rate must be a positive number")

    fx = conn.execute(
        "SELECT entity_id, properties FROM kg_entities WHERE tenant_id = %s AND entity_type = 'fx_rate' "
        "AND properties->>'base_currency' = %s AND properties->>'quote_currency' = 'KES' "
        "ORDER BY updated_at DESC LIMIT 1",
        (tenant_id, currency),
    ).fetchone()
    if fx is None:
        raise ValueError(f"no {currency}/KES fx_rate entity for this tenant; nothing can be exposed to it")
    fx_id, fx_props = fx
    old = _dec(old_rate) if old_rate is not None else _dec((fx_props or {}).get("rate"))
    if old is None or old <= 0:
        raise ValueError("old_rate is missing or not positive (set it on the fx_rate entity or pass it)")

    report = FxImpactReport(currency=currency, old_rate=old, new_rate=new)
    seen: set[str] = set()

    def consider(entity_id, entity_type, name, props, via):
        key = str(entity_id)
        if key in seen:
            return
        seen.add(key)
        side = _side(entity_type)
        if side is None:
            report.skipped.append(Skipped(key, name, f"a '{entity_type}' is not an asset or a liability, so it cannot be priced"))
            return
        amount = _dec((props or {}).get("amount", (props or {}).get("value")))
        ccy = ((props or {}).get("currency") or "").upper()
        if amount is None:
            report.skipped.append(Skipped(key, name, "no amount recorded"))
        elif not ccy:
            report.skipped.append(Skipped(key, name, "no currency recorded"))
        elif ccy != currency.upper():
            report.skipped.append(Skipped(key, name, f"denominated in {ccy}, not {currency}"))
        else:
            report.exposures.append(Exposure(
                key, entity_type, name, side, ccy, _money(amount), shilling_impact(amount, old, new, side), via))

    direct = conn.execute(
        "SELECT e.entity_id, e.entity_type, e.name, e.properties FROM kg_relationships r "
        "JOIN kg_entities e ON e.entity_id = r.from_entity_id AND e.tenant_id = r.tenant_id "
        "WHERE r.tenant_id = %s AND r.relationship_type = 'exposed_to' AND r.to_entity_id = %s",
        (tenant_id, fx_id),
    ).fetchall()
    for entity_id, entity_type, name, props in direct:
        if entity_type == "business":
            # a business-level exposure means "everything this business holds in that currency"
            for aid, atype, aname, aprops in conn.execute(
                "SELECT a.entity_id, a.entity_type, a.name, a.properties FROM kg_relationships r "
                "JOIN kg_entities a ON a.entity_id = r.to_entity_id AND a.tenant_id = r.tenant_id "
                "WHERE r.tenant_id = %s AND r.from_entity_id = %s AND r.relationship_type = 'owns'",
                (tenant_id, entity_id)).fetchall():
                consider(aid, atype, aname, aprops, "owns")
            for lid, ltype, lname, lprops in conn.execute(
                "SELECT l.entity_id, l.entity_type, l.name, l.properties FROM kg_relationships r "
                "JOIN kg_entities l ON l.entity_id = r.from_entity_id AND l.tenant_id = r.tenant_id "
                "WHERE r.tenant_id = %s AND r.to_entity_id = %s AND r.relationship_type = 'liability_of'",
                (tenant_id, entity_id)).fetchall():
                consider(lid, ltype, lname, lprops, "liability_of")
        else:
            consider(entity_id, entity_type, name, props, "exposed_to")
    return report
