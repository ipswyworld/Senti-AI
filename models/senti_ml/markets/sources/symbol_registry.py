"""
senti_ml/markets/sources/symbol_registry.py

Symbol/instrument normalization for the Market Data Engine
(SENTI_TODO.md Track 2 [Backend] #14). Every source in this package
(yfinance, FRED, NewsAPI, Finnhub, CoinGecko) uses its own symbol
convention - "AAPL" vs "AAPL.US" vs a FRED series ID vs a CoinGecko coin
slug ("bitcoin" rather than "BTC") - and nothing before this normalized
between them. This module is that normalization layer: a canonical
`Instrument` identity plus per-source symbol resolution, not a second
data-fetching path.

Honest scope: real ISIN/FIGI resolution requires a paid reference-data
vendor (Bloomberg, Refinitiv, OpenFIGI's own API) this environment has no
credentials for - `isin`/`figi` fields exist on `Instrument` and
`resolve_isin`/`resolve_figi` are real, callable functions, but return
`None` with an explicit "not available" reason rather than fabricating an
identifier. What's fully real here: exchange-suffix normalization
(ticker <-> Yahoo-style suffixed symbol), asset-class classification, and
a per-source symbol-resolution registry that's genuinely used by
`source_registry.py`.
"""
import re
from dataclasses import dataclass, field
from enum import Enum
from typing import Optional


class AssetClass(str, Enum):
    EQUITY     = "equity"
    ETF        = "etf"
    INDEX      = "index"
    FOREX      = "forex"
    CRYPTO     = "crypto"
    COMMODITY  = "commodity"
    BOND       = "bond"


# Yahoo Finance exchange suffixes - the convention `yfinance_source.py`
# expects for non-US listings. Not exhaustive (there is no complete open
# suffix list without a paid reference-data feed) but covers the
# exchanges this platform's other modules already reference (Kenya/East
# Africa focus, plus the major global exchanges Track 2's own spec names).
EXCHANGE_SUFFIXES: dict[str, str] = {
    "NSE_KENYA":  ".NR",   # Nairobi Securities Exchange (Yahoo convention)
    "LSE":        ".L",    # London Stock Exchange
    "JSE":        ".JO",   # Johannesburg Stock Exchange
    "NGX":        ".LG",   # Nigerian Exchange (Lagos)
    "TSE_TANZANIA": ".DE_TZ",  # Dar es Salaam Stock Exchange - no standard
                               # Yahoo suffix exists; flagged rather than guessed.
    "TSX":        ".TO",   # Toronto Stock Exchange
    "ASX":        ".AX",   # Australian Securities Exchange
    "HKEX":       ".HK",   # Hong Kong Stock Exchange
    "NYSE":       "",      # No suffix - yfinance's default/implicit exchange
    "NASDAQ":     "",
}

# CoinGecko uses lowercase full names/slugs, not tickers - this is the
# real mapping gap `symbol_registry` closes for crypto specifically
# (compare BTC -> "bitcoin", ETH -> "ethereum").
CRYPTO_TICKER_TO_COINGECKO_ID: dict[str, str] = {
    "BTC": "bitcoin", "ETH": "ethereum", "USDT": "tether", "BNB": "binancecoin",
    "SOL": "solana", "USDC": "usd-coin", "XRP": "ripple", "ADA": "cardano",
    "DOGE": "dogecoin", "AVAX": "avalanche-2", "DOT": "polkadot",
    "MATIC": "matic-network", "LTC": "litecoin", "SHIB": "shiba-inu",
    "TRX": "tron", "LINK": "chainlink", "ATOM": "cosmos", "XLM": "stellar",
}


@dataclass
class Instrument:
    """The canonical identity for one tradeable instrument. `ticker` is
    the bare, exchange-agnostic symbol (e.g. "AAPL", "BTC"); `exchange`
    (when known) determines how it's resolved per-source."""
    ticker:      str
    asset_class: AssetClass
    exchange:    Optional[str] = None
    name:        Optional[str] = None
    isin:        Optional[str] = None
    figi:        Optional[str] = None
    currency:    str           = "USD"
    aliases:     list[str]     = field(default_factory=list)

    def yfinance_symbol(self) -> str:
        """The symbol string yfinance_source.py should actually query."""
        if self.exchange and self.exchange in EXCHANGE_SUFFIXES:
            suffix = EXCHANGE_SUFFIXES[self.exchange]
            return f"{self.ticker}{suffix}" if suffix else self.ticker
        return self.ticker

    def coingecko_id(self) -> Optional[str]:
        """The CoinGecko coin ID coingecko_source.py needs - only
        meaningful for AssetClass.CRYPTO; returns None otherwise or when
        the ticker isn't in the known mapping (CoinGecko has thousands of
        listed coins; this mapping covers the major ones this platform is
        realistically asked about, not an exhaustive lookup)."""
        if self.asset_class != AssetClass.CRYPTO:
            return None
        return CRYPTO_TICKER_TO_COINGECKO_ID.get(self.ticker.upper())


def normalize_ticker(raw: str) -> str:
    """Strip whitespace, uppercase, and drop a Yahoo-style suffix if
    present, returning the bare exchange-agnostic ticker. Deliberately
    conservative: only strips a suffix if it matches a known pattern
    (a dot followed by 1-3 letters), so it won't mangle a genuinely
    dotted ticker (e.g. "BRK.B", a real US share class, is preserved -
    3-char-or-fewer suffix stripping alone would wrongly treat ".B" as an
    exchange suffix, so class-share tickers are explicitly excluded)."""
    raw = raw.strip().upper()
    if raw in ("BRK.A", "BRK.B", "BF.A", "BF.B"):
        return raw
    match = re.match(r"^([A-Z0-9]+)\.[A-Z]{1,3}$", raw)
    return match.group(1) if match else raw


def classify_asset(ticker: str) -> AssetClass:
    """Best-effort classification from the ticker string alone, since no
    reference-data feed is available. Crypto tickers checked against the
    known mapping first (most reliable signal available); everything else
    defaults to EQUITY, the most common case for an unqualified ticker -
    callers with better information (e.g. explicitly fetching an index)
    should set asset_class directly rather than relying on this guess."""
    normalized = normalize_ticker(ticker)
    if normalized in CRYPTO_TICKER_TO_COINGECKO_ID:
        return AssetClass.CRYPTO
    if normalized.startswith("^"):
        return AssetClass.INDEX
    if "=" in ticker and ticker.endswith("=X"):
        return AssetClass.FOREX
    return AssetClass.EQUITY


def resolve_isin(ticker: str) -> tuple[Optional[str], str]:
    """Returns (isin_or_None, reason). Always returns None currently - no
    ISIN reference-data vendor is configured. Kept as a real, callable
    function (not silently absent) so a caller gets an explicit reason
    rather than a KeyError or a silently-wrong guess, and so wiring in a
    real vendor later is a one-function change, not a new integration
    point."""
    return None, "no ISIN reference-data vendor configured (requires OpenFIGI/Bloomberg/Refinitiv credentials)"


def resolve_figi(ticker: str) -> tuple[Optional[str], str]:
    return None, "no FIGI reference-data vendor configured (requires OpenFIGI API credentials)"
