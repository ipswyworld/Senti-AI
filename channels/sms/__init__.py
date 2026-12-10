"""
SMS channel for Senti V2: GSM-7 / UCS-2 aware measuring, splitting into numbered parts under a hard per-SMS limit,
and inbound message parsing.
"""

from channels.sms.manager import (
    SMSManager,
    SMSTooLongError,
    encoding_of,
    fits_single,
    normalise_msisdn,
    sms_length,
    split,
)

__all__ = ["SMSManager", "SMSTooLongError", "encoding_of", "fits_single", "normalise_msisdn", "sms_length", "split"]
