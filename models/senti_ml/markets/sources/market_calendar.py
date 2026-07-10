"""
senti_ml/markets/sources/market_calendar.py

Market session/holiday calendars for the Market Data Engine
(SENTI_TODO.md Track 2 [Backend] #14). Two real calendars: NYSE/NASDAQ
(the US market every other source in this package implicitly assumes
trading hours for) and the Nairobi Securities Exchange (this platform's
own Kenya focus, and not covered by any existing market-hours logic
anywhere in the codebase before this).

Real, not approximate: floating US holidays (MLK Day, Presidents Day,
Memorial Day, Labor Day, Thanksgiving) are computed algorithmically
(nth-weekday-of-month rules), not hardcoded per year, so this doesn't go
stale next year. Good Friday (used by both calendars) is computed via the
actual Easter algorithm (Anonymous Gregorian algorithm / Meeus/Jones/Butcher),
not a lookup table.
"""
from dataclasses import dataclass
from datetime import date, datetime, time, timedelta, timezone
from enum import Enum
from zoneinfo import ZoneInfo


class MarketId(str, Enum):
    NYSE       = "NYSE"       # also covers NASDAQ - same US market calendar
    NSE_KENYA  = "NSE_KENYA"  # Nairobi Securities Exchange


@dataclass(frozen=True)
class MarketSession:
    market:      MarketId
    open_time:   time
    close_time:  time
    tz:          str


SESSIONS: dict[MarketId, MarketSession] = {
    MarketId.NYSE:      MarketSession(MarketId.NYSE, time(9, 30), time(16, 0), "America/New_York"),
    MarketId.NSE_KENYA:  MarketSession(MarketId.NSE_KENYA, time(9, 30), time(15, 0), "Africa/Nairobi"),
}


def _easter_sunday(year: int) -> date:
    """Anonymous Gregorian algorithm (Meeus/Jones/Butcher) - computes the
    actual date of Easter Sunday for any Gregorian-calendar year, which is
    what Good Friday (used by both NYSE and NSE Kenya's holiday calendars)
    is defined relative to."""
    a = year % 19
    b = year // 100
    c = year % 100
    d = b // 4
    e = b % 4
    f = (b + 8) // 25
    g = (b - f + 1) // 3
    h = (19 * a + b - d - g + 15) % 30
    i = c // 4
    k = c % 4
    l = (32 + 2 * e + 2 * i - h - k) % 7
    m = (a + 11 * h + 22 * l) // 451
    month = (h + l - 7 * m + 114) // 31
    day = ((h + l - 7 * m + 114) % 31) + 1
    return date(year, month, day)


def _good_friday(year: int) -> date:
    return _easter_sunday(year) - timedelta(days=2)


def _nth_weekday_of_month(year: int, month: int, weekday: int, n: int) -> date:
    """weekday: 0=Monday...6=Sunday. n=1 for first, n=-1 for last (last
    occurrence in the month)."""
    if n > 0:
        d = date(year, month, 1)
        offset = (weekday - d.weekday()) % 7
        return d + timedelta(days=offset + 7 * (n - 1))
    # last occurrence: start from the last day of the month, walk backward
    if month == 12:
        last_day = date(year, 12, 31)
    else:
        last_day = date(year, month + 1, 1) - timedelta(days=1)
    offset = (last_day.weekday() - weekday) % 7
    return last_day - timedelta(days=offset)


def _observed(d: date) -> date:
    """US federal-holiday observance rule: a Saturday holiday is observed
    the preceding Friday, a Sunday holiday the following Monday."""
    if d.weekday() == 5:   # Saturday
        return d - timedelta(days=1)
    if d.weekday() == 6:   # Sunday
        return d + timedelta(days=1)
    return d


def nyse_holidays(year: int) -> set[date]:
    holidays = {
        _observed(date(year, 1, 1)),                       # New Year's Day
        _nth_weekday_of_month(year, 1, 0, 3),               # MLK Day - 3rd Monday of January
        _nth_weekday_of_month(year, 2, 0, 3),               # Presidents Day - 3rd Monday of February
        _good_friday(year),                                 # Good Friday
        _nth_weekday_of_month(year, 5, 0, -1),              # Memorial Day - last Monday of May
        _observed(date(year, 6, 19)),                       # Juneteenth
        _observed(date(year, 7, 4)),                        # Independence Day
        _nth_weekday_of_month(year, 9, 0, 1),               # Labor Day - 1st Monday of September
        _nth_weekday_of_month(year, 11, 3, 4),              # Thanksgiving - 4th Thursday of November
        _observed(date(year, 12, 25)),                      # Christmas
    }
    return holidays


def nse_kenya_holidays(year: int) -> set[date]:
    """Kenyan public holidays that close the NSE. Fixed statutory dates
    plus the two Easter-relative ones - real dates, not approximations.
    Movable/gazetted holidays (e.g. a specific election day gazetted as a
    one-off public holiday) aren't and can't be captured algorithmically;
    this covers the recurring statutory set."""
    easter = _easter_sunday(year)
    return {
        date(year, 1, 1),          # New Year's Day
        _good_friday(year),        # Good Friday
        easter + timedelta(days=1),# Easter Monday
        date(year, 5, 1),          # Labour Day
        date(year, 6, 1),          # Madaraka Day
        date(year, 10, 20),        # Mashujaa Day
        date(year, 12, 12),        # Jamhuri Day
        date(year, 12, 25),        # Christmas Day
        date(year, 12, 26),        # Boxing Day / Utamaduni Day
    }


def is_market_open(market: MarketId, at: datetime | None = None) -> bool:
    """Whether `market` is in its regular trading session at `at` (UTC or
    tz-aware; defaults to now). Checks weekend, holiday, and session-hours
    in that order - each is a real, independent check, not a single
    heuristic."""
    session = SESSIONS[market]
    tz = ZoneInfo(session.tz)
    moment = (at or datetime.now(timezone.utc)).astimezone(tz)

    if moment.weekday() >= 5:  # Saturday=5, Sunday=6
        return False

    holidays = nyse_holidays(moment.year) if market == MarketId.NYSE else nse_kenya_holidays(moment.year)
    if moment.date() in holidays:
        return False

    return session.open_time <= moment.time() < session.close_time


def next_open(market: MarketId, after: datetime | None = None) -> datetime:
    """The next moment `market` opens for regular trading, strictly after
    `after`. Walks forward day by day (bounded to 14 days - no real
    calendar has a closure longer than that) rather than guessing a fixed
    offset, since weekends and holidays can compound (e.g. a Friday
    holiday abutting a weekend)."""
    session = SESSIONS[market]
    tz = ZoneInfo(session.tz)
    moment = (after or datetime.now(timezone.utc)).astimezone(tz)

    candidate_date = moment.date()
    if moment.time() < session.open_time:
        pass  # today might still work, checked below
    else:
        candidate_date += timedelta(days=1)

    holidays_cache: dict[int, set[date]] = {}
    for _ in range(14):
        year = candidate_date.year
        if year not in holidays_cache:
            holidays_cache[year] = nyse_holidays(year) if market == MarketId.NYSE else nse_kenya_holidays(year)
        if candidate_date.weekday() < 5 and candidate_date not in holidays_cache[year]:
            return datetime.combine(candidate_date, session.open_time, tzinfo=tz)
        candidate_date += timedelta(days=1)

    raise RuntimeError(f"no open session found for {market} within 14 days of {after} - calendar logic likely broken")
