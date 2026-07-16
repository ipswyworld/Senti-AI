"""
USSD channel implementation for Senti V2.
Exposes the USSDManager to parse and handle interactive menus, session management,
account status lookups, fee calculations, and M-Pesa payments.
"""

from channels.ussd.manager import USSDManager

__all__ = ["USSDManager"]
