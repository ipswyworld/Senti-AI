from pydantic import BaseModel, Field, validator
from typing import Optional, List, Any
import json

# ── REQUESTS ─────────────────────────────────────────────

class LlmRequest(BaseModel):
    query:           str
    context:         str = ""
    fee_results:     Optional[str] = None   # JSON string of FEE calculations
    self_description:Optional[str] = None   # SelfDescription.to_prompt_context()
    max_tokens:      int = Field(default=512, ge=1, le=2048)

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

# ── RESPONSES ────────────────────────────────────────────

class NarrationResponse(BaseModel):
    narration:     str
    model_version: str
    tokens_used:   int = 0

    @validator("narration")
    def must_not_be_empty(cls, v):
        if not v.strip():
            raise ValueError("narration cannot be empty")
        return v.strip()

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
