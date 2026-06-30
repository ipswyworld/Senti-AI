"""
Senti AI Data Pipeline Configuration.
All sources, rate limits, keywords, domains.
"""
from pathlib import Path

# ── PATHS ────────────────────────────────────────────────────
BASE_DIR    = Path(__file__).parent
DATA_DIR    = BASE_DIR / "data"
RAW_DIR     = DATA_DIR / "raw"
CLEAN_DIR   = DATA_DIR / "clean"
SUPER_DIR   = DATA_DIR / "superpacks"
DB_PATH     = DATA_DIR / "tracker.db"
LOG_DIR     = BASE_DIR / "logs"

for d in [RAW_DIR, CLEAN_DIR, SUPER_DIR, LOG_DIR]:
    d.mkdir(parents=True, exist_ok=True)

# ── RATE LIMITS (seconds between requests per domain) ────────
RATE_LIMITS = {
    "kenyalaw.org":              1.5,
    "centralbank.go.ke":         2.0,
    "kra.go.ke":                 2.0,
    "treasury.go.ke":            2.0,
    "parliament.go.ke":          2.0,
    "nse.co.ke":                 1.5,
    "sasra.go.ke":               2.0,
    "cma.or.ke":                 2.0,
    "ira.go.ke":                 2.0,
    "knbs.or.ke":                2.0,
    "businessdailyafrica.com":   2.5,
    "standardmedia.co.ke":       2.5,
    "nation.africa":             2.5,
    "theeastafrican.co.ke":      2.5,
    "tuko.co.ke":                2.0,
    "mwakilishi.com":            2.0,
    "worldbank.org":             3.0,
    "imf.org":                   3.0,
    "default":                   2.0,
}

# ── TARGET VOLUMES ────────────────────────────────────────────
MIN_DOCS_PER_SOURCE = 500
TARGET_TOTAL_DOCS   = 200_000
MIN_CHARS_PER_DOC   = 200
MAX_CHARS_PER_DOC   = 100_000

# ── DATE RANGE ────────────────────────────────────────────────
START_YEAR = 2000
END_YEAR   = 2025

# ── FINANCE KEYWORDS (English) ────────────────────────────────
FINANCE_KEYWORDS_EN = {
    "tax", "paye", "income tax", "vat", "excise", "kra", "revenue",
    "loan", "credit", "interest rate", "mortgage", "debt", "repayment",
    "bank", "banking", "lender", "borrower", "deposit", "withdrawal",
    "sacco", "cooperative", "chama", "microfinance", "mfi",
    "insurance", "premium", "policy", "claim", "underwrite", "actuarial",
    "pension", "retirement", "nssf", "provident fund", "annuity",
    "investment", "stock", "share", "equity", "bond", "securities",
    "nse", "nairobi stock", "capital market", "cma", "dividend",
    "forex", "exchange rate", "usd", "eur", "currency", "cbk",
    "budget", "spending", "fiscal", "monetary", "treasury",
    "inflation", "deflation", "gdp", "economy", "economic",
    "profit", "loss", "revenue", "expense", "balance sheet",
    "audit", "accounting", "bookkeeping", "ledger", "financial statement",
    "mpesa", "mobile money", "payment", "transfer", "remittance",
    "microfinance", "agency banking", "digital finance", "fintech",
    "sasra", "par", "portfolio at risk", "non-performing loan", "npl",
    "sha", "nhif", "housing levy", "tot", "turnover tax",
    "finance act", "central bank", "prudential", "regulatory",
    "aml", "kyc", "money laundering", "financial crime", "fraud",
    "ipo", "rights issue", "rights offer", "prospectus",
    "debenture", "commercial paper", "treasury bill", "t-bill",
    "money market", "unit trust", "mutual fund", "etf",
    "safaricom", "equity bank", "kcb", "cooperative bank", "ncba",
    "dtb", "stanbic", "barclays", "standard chartered", "cfc stanbic",
    "ifc", "world bank", "imf", "afdb", "adb", "eac", "comesa",
    "nairobi", "kenya", "mombasa", "kisumu", "nakuru", "eldoret",
}

# ── FINANCE KEYWORDS (Swahili) ────────────────────────────────
FINANCE_KEYWORDS_SW = {
    "kodi", "ushuru", "mapato", "mauzo", "faida", "hasara",
    "mkopo", "deni", "riba", "malipo", "akaunti", "benki",
    "pesa", "fedha", "mtaji", "uwekezaji", "hisa", "dhamana",
    "bima", "mfuko", "hifadhi", "akiba", "taslimu",
    "bajeti", "matumizi", "mapato ya serikali", "hazina",
    "uchumi", "ukuaji", "mfumuko", "bei", "soko",
    "sacco", "chama", "wanachama", "mchango", "gawio",
    "mpesa", "simu ya benki", "malipo ya simu",
    "mkopo wa nyumba", "dhamana ya nyumba", "ardhi",
    "akili ya fedha", "usimamizi wa fedha", "mipango ya fedha",
    "nssf", "bima ya afya", "sha", "nhif",
    "biashara", "kampuni", "ushirikiano", "soko la hisa",
    "thamani", "uuzaji", "ununuzi", "mazungumzo ya biashara",
    "hatua za kiuchumi", "sera ya fedha", "benki kuu",
    "senti", "shilingi", "dola", "euro", "pauni",
}

# ── SHENG MARKERS ────────────────────────────────────────────
SHENG_MARKERS = {
    "doh", "ma-pesa", "kapesa", "mula", "ka-pato", "nganya",
    "maze", "brare", "dem", "buda", "jamaa", "mse", "msee",
    "fala", "rada", "mtaa", "ghetto", "thao", "nane nane",
    "kitu kidogo", "jaza", "mambo vipi", "poa", "sawa sawa",
    "si mbaya", "mbaya", "toa", "weka", "lipa", "nunua",
    "bei ni ngapi", "bei gani", "ngapi", "ngoma", "mzigo",
}

# ── DATA SOURCES ─────────────────────────────────────────────
SOURCES = {
    "kenya_law": {
        "name":     "Kenya Law Reports",
        "base_url": "https://kenyalaw.org",
        "priority": 1,
        "domains":  ["tax", "law", "banking", "corporate", "insurance"],
        "date_range": (2000, 2025),
    },
    "cbk": {
        "name":     "Central Bank of Kenya",
        "base_url": "https://www.centralbank.go.ke",
        "priority": 1,
        "domains":  ["banking", "forex", "monetary_policy", "credit"],
        "date_range": (2000, 2025),
    },
    "kra": {
        "name":     "Kenya Revenue Authority",
        "base_url": "https://www.kra.go.ke",
        "priority": 1,
        "domains":  ["tax"],
        "date_range": (2000, 2025),
    },
    "treasury": {
        "name":     "National Treasury Kenya",
        "base_url": "https://www.treasury.go.ke",
        "priority": 1,
        "domains":  ["budget", "fiscal_policy", "tax"],
        "date_range": (2000, 2025),
    },
    "parliament": {
        "name":     "Kenya Parliament",
        "base_url": "https://www.parliament.go.ke",
        "priority": 2,
        "domains":  ["law", "tax", "banking"],
        "date_range": (2000, 2025),
    },
    "nse": {
        "name":     "Nairobi Securities Exchange",
        "base_url": "https://www.nse.co.ke",
        "priority": 1,
        "domains":  ["markets", "equity", "bonds"],
        "date_range": (2000, 2025),
    },
    "sasra": {
        "name":     "SASRA",
        "base_url": "https://www.sasra.go.ke",
        "priority": 1,
        "domains":  ["credit", "sacco"],
        "date_range": (2000, 2025),
    },
    "cma": {
        "name":     "Capital Markets Authority",
        "base_url": "https://www.cma.or.ke",
        "priority": 1,
        "domains":  ["markets", "corporate"],
        "date_range": (2000, 2025),
    },
    "ira": {
        "name":     "Insurance Regulatory Authority",
        "base_url": "https://www.ira.go.ke",
        "priority": 1,
        "domains":  ["insurance"],
        "date_range": (2000, 2025),
    },
    "knbs": {
        "name":     "Kenya National Bureau of Statistics",
        "base_url": "https://www.knbs.or.ke",
        "priority": 2,
        "domains":  ["economics", "analysis"],
        "date_range": (2000, 2025),
    },
    "business_daily": {
        "name":     "Business Daily Africa",
        "base_url": "https://businessdailyafrica.com",
        "priority": 2,
        "domains":  ["news", "markets", "banking", "corporate"],
        "date_range": (2007, 2025),
    },
    "standard": {
        "name":     "The Standard Business",
        "base_url": "https://www.standardmedia.co.ke/business",
        "priority": 2,
        "domains":  ["news", "economics"],
        "date_range": (2005, 2025),
    },
    "nation": {
        "name":     "Nation Africa Business",
        "base_url": "https://nation.africa/kenya/business",
        "priority": 2,
        "domains":  ["news", "economics"],
        "date_range": (2005, 2025),
    },
    "east_african": {
        "name":     "The East African",
        "base_url": "https://www.theeastafrican.co.ke/tea/business",
        "priority": 2,
        "domains":  ["regional", "global"],
        "date_range": (2005, 2025),
    },
    "tuko": {
        "name":     "Tuko.co.ke (Swahili)",
        "base_url": "https://www.tuko.co.ke",
        "priority": 3,
        "domains":  ["swahili", "news"],
        "date_range": (2010, 2025),
        "language": "sw",
    },
    "mwakilishi": {
        "name":     "Mwakilishi (Swahili)",
        "base_url": "https://mwakilishi.com",
        "priority": 3,
        "domains":  ["swahili"],
        "date_range": (2010, 2025),
        "language": "sw",
    },
    "worldbank": {
        "name":     "World Bank Kenya",
        "base_url": "https://www.worldbank.org/en/country/kenya",
        "priority": 3,
        "domains":  ["economics", "development"],
        "date_range": (2000, 2025),
    },
    "imf": {
        "name":     "IMF Kenya",
        "base_url": "https://www.imf.org/en/countries/KEN",
        "priority": 3,
        "domains":  ["economics", "monetary_policy"],
        "date_range": (2000, 2025),
    },
    "afdb": {
        "name":     "African Development Bank Kenya",
        "base_url": "https://www.afdb.org/en/countries/east-africa/kenya",
        "priority": 3,
        "domains":  ["development", "economics"],
        "date_range": (2000, 2025),
    },
}

# ── SUPERPACK DOMAINS ────────────────────────────────────────
SUPERPACK_DOMAINS = [
    "tax", "credit", "risk", "law", "markets",
    "planning", "banking", "insurance", "pensions",
    "remittances", "islamic", "accounting", "analysis",
    "wealth", "biz", "corporate", "global", "community", "coach",
]
