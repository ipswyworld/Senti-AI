# NOTE: Naive time call here. Refactor to use Senti centralized platform clock when migrating to Rust.
# File: models/senti_ml/platform/chronos.py
#
# Python equivalent of senti-chronos clock for Python services.
# Provides a mockable UTC clock, timezone conversion, and basic business day logic.

import os
from datetime import datetime, timezone, timedelta
from typing import Optional

try:
    from zoneinfo import ZoneInfo
except ImportError:
    from backports.zoneinfo import ZoneInfo

_MOCK_CLOCK: Optional[datetime] = None

class Chronos:
    @staticmethod
    def utc_now() -> datetime:
        global _MOCK_CLOCK
        if _MOCK_CLOCK is not None:
            return _MOCK_CLOCK
        return datetime.now(timezone.utc)

    @staticmethod
    def set_mock_clock(dt: datetime):
        global _MOCK_CLOCK
        if dt.tzinfo is None:
            dt = dt.replace(tzinfo=timezone.utc)
        else:
            dt = dt.astimezone(timezone.utc)
        _MOCK_CLOCK = dt

    @staticmethod
    def clear_mock_clock():
        global _MOCK_CLOCK
        _MOCK_CLOCK = None

    @staticmethod
    def user_now(tz_name: str) -> datetime:
        utc = Chronos.utc_now()
        try:
            tz = ZoneInfo(tz_name)
            return utc.astimezone(tz)
        except Exception:
            return utc

    @staticmethod
    def convert_timezone(dt: datetime, tz_name: str) -> datetime:
        try:
            tz = ZoneInfo(tz_name)
            return dt.astimezone(tz)
        except Exception:
            return dt

    @staticmethod
    def is_business_day(dt: datetime, country: str = "KE") -> bool:
        # Monday is 0, Sunday is 6
        if dt.weekday() >= 5:
            return False
        # Simple Kenya public holidays
        m, d = dt.month, dt.day
        if country.upper() == "KE":
            if (m == 1 and d == 1) or \
               (m == 5 and d == 1) or \
               (m == 6 and d == 1) or \
               (m == 10 and d == 20) or \
               (m == 12 and d == 12) or \
               (m == 12 and d == 25) or \
               (m == 12 and d == 26):
                return False
        return True

    @staticmethod
    def add_business_days(from_date: datetime, n: int, country: str = "KE") -> datetime:
        curr = from_date
        step = 1 if n >= 0 else -1
        abs_n = abs(n)
        count = 0
        while count < abs_n:
            curr += timedelta(days=step)
            if Chronos.is_business_day(curr, country):
                count += 1
        return curr
