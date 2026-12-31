from pydantic import BaseModel, Field, validator
from typing import Optional, List, Any
import json

# ── REQUESTS ─────────────────────────────────────────────

class FhpHandleIn(BaseModel):
    """One FEE figure as a fact handle (fhp_bridge builds the FactHandle from the shared rule files)."""
    id:        str = Field(..., pattern=r"^f[0-9]+$")
    label:     str
    unit:      str
    value:     float
    mandatory: bool = False

class FhpFacts(BaseModel):
    """Fact-Handle Protocol: a FEE result's figures bound to the rule version that produced them."""
    handles:       List[FhpHandleIn] = Field(..., min_length=1)
    rule_version:  str
    question_date: str                    # ISO date the rule version was selected for
    jurisdiction:  str = "kenya"
    formula_id:    str
    lang:          str = "en"             # "en" | "sw"
    channel:       Optional[str] = None   # None (web) | "sms" | "ussd"

class LlmRequest(BaseModel):
    query:           str
    context:         str = ""
    fee_results:     Optional[str] = None   # JSON string of FEE calculations
    self_description:Optional[str] = None   # SelfDescription.to_prompt_context()
    max_tokens:      int = Field(default=512, ge=1, le=2048)
    fhp:             Optional[FhpFacts] = None   # when set, the model never sees the values (fhp_bridge.py)

class FhpRenderRequest(BaseModel):
    query: str
    fhp:   FhpFacts

class EmbeddingRequest(BaseModel):
    text:      str
    operation: str = Field(..., pattern="^(store|search)$")
    user_hash: str
    intent:    Optional[str] = None
    response:  Optional[str] = None   # required for store operation
    top_k:     int = Field(default=3, ge=1, le=10)

class RlmRequest(BaseModel):
    query:   str
    domain:  str
    context: str = ""

class IntentRequest(BaseModel):
    query:        str
    context_hint: str = ""

class SummaryRequest(BaseModel):
    messages:        List[str]
    current_summary: str = ""

class SuperpackRequest(BaseModel):
    query:  str
    domain: str

# Layer 10: real agent execution. /narrate is hardwired to one fixed
# SYSTEM_PROMPT (FEE narration only, "never calculate, never invent
# numbers") and a fixed request shape (query/context/fee_results) - not
# reusable for arbitrary agent system prompts. This is the generic
# sibling: any caller-supplied system prompt + user message, for the 404
# real agent definitions (agents/customer/**/*.toml etc.) that need to
# actually call an LLM with their own real, agent-specific system prompt
# rather than the narration worker's one hardcoded persona.
class CompletionRequest(BaseModel):
    system_prompt: str
    user_message:  str
    max_tokens:    int = Field(default=1024, ge=1, le=4096)
    temperature:   float = Field(default=0.2, ge=0.0, le=1.0)

# ── RESPONSES ────────────────────────────────────────────

class NarrationResponse(BaseModel):
    narration:     str
    model_version: str
    tokens_used:   int = 0
    fhp_status:    Optional[str] = None   # "rendered" | "declined" | "fallback:<why>" | "refused:<code>" when the FHP path ran
    # R-5 Agent Challenge Loop over the FEE figures (challenge_bridge.py), when the FHP path ran:
    # {"status": "agreed"|"caveats"|"challenged"|"shadow"|"not_applicable"|"skipped:<why>"|"error",
    #  "run_id": claim-log run id or null, "reasons": [...], "caveats": [...]}. "challenged" means the gateway must
    # not show the figures.
    challenge:     Optional[dict] = None

    @validator("narration")
    def must_not_be_empty(cls, v):
        if not v.strip():
            raise ValueError("narration cannot be empty")
        return v.strip()

class CompletionResponse(BaseModel):
    text:          str
    model_version: str
    tokens_used:   int = 0

class FhpRenderResponse(BaseModel):
    text:   str
    status: str   # "rendered" | "refused:<code>"

class EmbeddingStoreResponse(BaseModel):
    stored: bool

class SemanticResult(BaseModel):
    query:     str
    response:  str
    intent:    str
    score:     float = Field(..., ge=0.0, le=1.0)
    timestamp: str

class EmbeddingSearchResponse(BaseModel):
    results: List[SemanticResult] = []

class AnalysisDraftResponse(BaseModel):
    decision_draft: str
    justification:  str
    confidence:     float = Field(..., ge=0.0, le=1.0)
    evidence:       List[str] = []
    model_version:  str

    @validator("decision_draft", "justification")
    def must_not_be_empty(cls, v):
        if not v.strip():
            raise ValueError("field cannot be empty")
        return v.strip()

class IntentAlternative(BaseModel):
    intent:     str
    confidence: float = Field(..., ge=0.0, le=1.0)

class IntentProposalResponse(BaseModel):
    proposed_intent: str
    confidence:      float = Field(..., ge=0.0, le=1.0)
    alternatives:    List[IntentAlternative] = []

class SummaryResponse(BaseModel):
    updated_summary: str
    key_facts:       List[str] = []

class SuperpackResponse(BaseModel):
    domain:     str
    score:      float = Field(..., ge=0.0, le=1.0)
    confidence: float = Field(..., ge=0.0, le=1.0)

# ── VALID INTENTS ─────────────────────────────────────────
# Rust gate only accepts these — nothing else passes
VALID_INTENTS = {
    "CheckTaxPaye", "CheckTaxTot", "CheckTaxVat",
    "CheckTaxNssf", "CheckTaxSha", "CheckTaxHousingLevy",
    "CalculateLoanEmi", "BuildBudget", "CalculatePar", "CashRunway",
    "CreditScore", "MarketAnalysis", "LegalQuery", "RiskAssessment",
    "IslamicFinance", "PensionQuery", "RemittanceQuery", "InsuranceQuery",
    "AccountingQuery", "WealthQuery", "SaccoQuery", "BusinessQuery",
    "GeneralQuery", "DistressSignal",
}

VALID_DOMAINS = {
    "tax", "credit", "risk", "law", "markets", "planning",
    "banking", "insurance", "pensions", "remittances", "islamic",
    "accounting", "analysis", "wealth", "biz", "corporate",
    "global", "community", "coach",
}
