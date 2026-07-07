# senti_ml/integrations/erp/canonical.py
# Canonical data models - the single truth layer

from dataclasses import dataclass, field, asdict
from datetime import datetime, date
from typing import Optional
try:
    from platform.chronos import Chronos
except (ImportError, ModuleNotFoundError):
    try:
        from senti_ml.platform.chronos import Chronos
    except (ImportError, ModuleNotFoundError):
        from models.senti_ml.platform.chronos import Chronos


@dataclass
class CanonicalCustomer:
    name:         str
    tenant_id:    str
    external_ids: dict      = field(default_factory=dict)
    canonical_id: Optional[str] = None
    email:        Optional[str] = None
    phone:        Optional[str] = None
    address:      dict      = field(default_factory=dict)
    currency:     str       = "KES"
    tax_number:   Optional[str] = None   # KRA PIN
    credit_limit: Optional[float] = None
    balance:      float     = 0.0
    is_active:    bool      = True
    version:      int       = 1

    def to_dict(self): return asdict(self)


@dataclass
class CanonicalInvoice:
    invoice_number: str
    date:           str
    total:          float
    tenant_id:      str
    external_ids:   dict    = field(default_factory=dict)
    canonical_id:   Optional[str] = None
    customer_id:    Optional[str] = None
    due_date:       Optional[str] = None
    line_items:     list    = field(default_factory=list)
    subtotal:       float   = 0.0
    tax_amount:     float   = 0.0
    amount_paid:    float   = 0.0
    balance:        float   = 0.0
    currency:       str     = "KES"
    status:         str     = "draft"
    payment_terms:  Optional[str] = None
    notes:          Optional[str] = None
    version:        int     = 1

    def to_dict(self): return asdict(self)


@dataclass
class CanonicalPayment:
    amount:       float
    date:         str
    tenant_id:    str
    external_ids: dict    = field(default_factory=dict)
    canonical_id: Optional[str] = None
    invoice_id:   Optional[str] = None
    customer_id:  Optional[str] = None
    currency:     str     = "KES"
    method:       str     = "bank"     # mpesa|bank|cash|card|cheque
    reference:    Optional[str] = None
    mpesa_receipt:Optional[str] = None
    status:       str     = "settled"
    version:      int     = 1

    @classmethod
    def from_mpesa(cls, receipt: str, amount: float, date: str, tenant_id: str, **kwargs):
        return cls(
            amount=amount, date=date, tenant_id=tenant_id,
            method="mpesa", mpesa_receipt=receipt, reference=receipt,
            status="settled", **kwargs,
        )

    def to_dict(self): return asdict(self)


@dataclass
class CanonicalAccount:
    name:           str
    account_type:   str    # asset|liability|equity|revenue|expense
    tenant_id:      str
    external_ids:   dict   = field(default_factory=dict)
    canonical_id:   Optional[str] = None
    code:           Optional[str] = None
    account_subtype:Optional[str] = None
    currency:       str    = "KES"
    balance:        float  = 0.0
    is_active:      bool   = True
    version:        int    = 1

    def to_dict(self): return asdict(self)


@dataclass
class SyncEvent:
    connection_id:  str
    tenant_id:      str
    direction:      str     # inbound|outbound
    entity_type:    str
    event_type:     str     # create|update|delete|conflict
    payload:        dict
    trace_id:       str     = field(default_factory=lambda: __import__('uuid').uuid4().hex)
    timestamp:      str     = field(default_factory=lambda: Chronos.utc_now().isoformat())
