# senti_ml/integrations/erp/__init__.py
# ERP Integrations Package

from .base_connector import ERPConnector, ConnectionConfig
from .canonical import (
    CanonicalCustomer,
    CanonicalInvoice,
    CanonicalPayment,
    CanonicalAccount,
    SyncEvent,
)
from .sync_orchestrator import SyncOrchestrator

__all__ = [
    "ERPConnector",
    "ConnectionConfig",
    "CanonicalCustomer",
    "CanonicalInvoice",
    "CanonicalPayment",
    "CanonicalAccount",
    "SyncEvent",
    "SyncOrchestrator",
]
