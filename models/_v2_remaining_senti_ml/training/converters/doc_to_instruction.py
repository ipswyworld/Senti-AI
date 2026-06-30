"""
Document → Instruction Converter
Converts real scraped documents into training examples
for Senti-Shujaa V2 (LLM + Reasoner format).

Key principle:
  FEE numbers: only from fee_engine.py (verified)
  Knowledge:   from scraped documents (cited)
  Safety:      from safety_generator.py (hard-coded)
"""
import re
import random
import yake
from typing import Optional
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).parent.parent))
from system_prompt import SYSTEM_PROMPT

random.seed(42)

# ── KEYWORD EXTRACTOR ────────────────────────────────────────

_yake = yake.KeywordExtractor(lan="en", n=3, top=5)

def extract_topics(text: str) -> list[str]:
    """Extract top keywords/topics from a document."""
    # Fast fallback: find capitalized phrases (e.g., proper nouns, Act names, agencies)
    matches = re.findall(r'\b[A-Z][a-zA-Z0-9]+(?:\s+[A-Z][a-zA-Z0-9]+){0,2}\b', text[:1000])
    topics = [m.strip() for m in matches if len(m) > 4]
    # Deduplicate while preserving order
    seen = set()
    dedup = [x for x in topics if not (x.lower() in seen or seen.add(x.lower()))]
    if dedup:
        return dedup[:5]
    # Fallback to simple words if no capitalized phrases found
    words = re.findall(r'\b[a-zA-Z]{5,15}\b', text[:1000])
    return list(dict.fromkeys(words))[:5]


def extract_first_paragraph(text: str, max_chars: int = 400) -> str:
    """Get the first meaningful paragraph."""
    paragraphs = [p.strip() for p in text.split('\n\n') if len(p.strip()) > 100]
    if paragraphs:
        return paragraphs[0][:max_chars]
    return text[:max_chars]


def extract_key_section(text: str, keyword: str, window: int = 600) -> Optional[str]:
    """Find text around a keyword for focused QA."""
    pos = text.lower().find(keyword.lower())
    if pos == -1:
        return None
    start = max(0, pos - 100)
    end   = min(len(text), pos + window)
    return text[start:end].strip()


# ── QUESTION TEMPLATES BY DOCUMENT TYPE ─────────────────────

LEGISLATION_TEMPLATES = [
    ("What does {act} say about {topic}?",
     "Knowledge query — legislation"),
    ("Under {act}, what are the requirements for {topic}?",
     "Regulatory requirement query"),
    ("Summarize the key provisions of {act} regarding {topic}.",
     "Legislation summary"),
    ("What penalties does {act} specify for {topic}?",
     "Penalty/compliance query"),
    ("How does {act} define {topic}?",
     "Definition query — legal"),
    ("What compliance obligations does {act} impose on {topic}?",
     "Compliance query"),
]

CBK_TEMPLATES = [
    ("What are CBK's requirements for {topic}?",
     "Regulatory requirement query"),
    ("Explain the CBK guidelines on {topic}.",
     "CBK guideline query"),
    ("What does the Central Bank of Kenya say about {topic}?",
     "CBK authority query"),
    ("How should banks comply with CBK rules on {topic}?",
     "CBK compliance query"),
    ("What are the CBK prudential guidelines regarding {topic}?",
     "Prudential guidelines query"),
]

KRA_TEMPLATES = [
    ("What is KRA's position on {topic}?",
     "KRA tax guidance query"),
    ("How should I handle {topic} for KRA compliance?",
     "KRA compliance query"),
    ("What are the tax implications of {topic} in Kenya?",
     "Tax implication query"),
    ("KRA requirement for {topic} — explain.",
     "KRA explanation query"),
]

SASRA_TEMPLATES = [
    ("What are SASRA's requirements for {topic}?",
     "SASRA regulatory query"),
    ("How should SACCOs comply with SASRA guidelines on {topic}?",
     "SASRA compliance query"),
    ("What does SASRA say about {topic} for Tier 1 SACCOs?",
     "SASRA tier compliance"),
    ("Explain the SASRA regulation on {topic}.",
     "SASRA explanation query"),
]

NEWS_TEMPLATES = [
    ("What happened with {topic} in Kenya's finance sector?",
     "News query — recent event"),
    ("Summarize the key points about {topic} in Kenya.",
     "Summary query"),
    ("What is the current situation with {topic} in Kenya?",
     "Current affairs query"),
    ("How has {topic} affected Kenya's financial sector?",
     "Impact analysis query"),
]

ECONOMICS_TEMPLATES = [
    ("How has {topic} affected Kenya's economy?",
     "Economic impact query"),
    ("What are the economic implications of {topic} for Kenya?",
     "Economic analysis"),
    ("Explain {topic} in the context of Kenya's financial system.",
     "Economic explanation"),
    ("What do economists say about {topic} in Kenya?",
     "Economic commentary"),
]

SWAHILI_TEMPLATES = [
    ("Elezea {topic} kwa lugha rahisi.",
     "Swahili explanation query"),
    ("Nini maana ya {topic} katika mfumo wa fedha wa Kenya?",
     "Swahili definition query"),
    ("Je, {topic} inaathirije wafanyabiashara wa Kenya?",
     "Swahili impact query"),
    ("Niambie kuhusu {topic} nchini Kenya.",
     "Swahili information query"),
    ("Kwa muhtasari, {topic} inamaanisha nini?",
     "Swahili summary query"),
]

# ── DOCUMENT CONVERTER ───────────────────────────────────────

def make_instruction_example(
    question:  str,
    answer:    str,
    think:     str,
    language:  str = "en",
    domain:    str = "general",
    source:    str = "scraped",
) -> dict:
    return {
        "messages": [
            {"role": "system",    "content": SYSTEM_PROMPT},
            {"role": "user",      "content": question},
            {"role": "assistant", "content": f"<think>\n{think}\n</think>\n\n{answer}"},
        ],
        "language": language,
        "domain":   domain,
        "source":   source,
        "verified": False,  # Real scraped data — not FEE-verified
    }


def build_think(
    intent:   str,
    domain:   str,
    language: str,
    source:   str,
    extra:    str = "",
) -> str:
    return (
        f"Intent: {intent}\n"
        f"Domain: {domain}\n"
        f"Source: {source}\n"
        f"Language: {'Swahili' if language == 'sw' else 'English'}\n"
        f"FEE: Not needed — knowledge query from verified source\n"
        f"Safety: None\n"
        f"{extra}"
        f"Format: Clear, concise explanation based on source document"
    )


def convert_document(doc: dict) -> list[dict]:
    """
    Convert one scraped document into 2-4 training examples.
    Returns list of instruction examples.
    """
    text      = doc.get("text", "")
    source    = doc.get("source", "scraped")
    language  = doc.get("language", "en")
    domains   = doc.get("domains", ["general"])
    doc_type  = doc.get("doc_type", "article")
    url       = doc.get("url", "")
    quality   = doc.get("quality_score", 0.5)

    # Skip low-quality documents
    if quality < 0.35 or len(text) < 200:
        return []

    domain     = domains[0] if domains else "general"
    topics     = extract_topics(text)
    first_para = extract_first_paragraph(text)
    examples   = []

    if not topics:
        return []

    # Determine template set by source/doc_type
    if "kenya_law" in source or "kenyalaw" in url or doc_type in ("legislation", "court_case"):
        templates = LEGISLATION_TEMPLATES
        act_name  = _extract_act_name(text) or "this legislation"
        topic     = topics[0]
        for q_template, think_hint in random.sample(templates, min(3, len(templates))):
            q = q_template.format(act=act_name, topic=topic)
            section = extract_key_section(text, topic) or first_para
            think = build_think(
                "LegalQuery", domain, language, source,
                f"Doc type: {doc_type}\nAct: {act_name}\n"
            )
            examples.append(make_instruction_example(
                question=q,
                answer=_format_legal_answer(section, act_name, topic),
                think=think,
                language=language, domain=domain, source=source,
            ))

    elif "cbk" in source or "centralbank" in url:
        templates = CBK_TEMPLATES
        topic     = topics[0]
        for q_template, think_hint in random.sample(templates, min(2, len(templates))):
            q     = q_template.format(topic=topic)
            ans   = _format_cbk_answer(first_para, topic)
            think = build_think("LegalQuery", "banking", language, source)
            examples.append(make_instruction_example(
                question=q, answer=ans, think=think,
                language=language, domain="banking", source=source,
            ))

    elif "kra" in source or "kra.go.ke" in url:
        templates = KRA_TEMPLATES
        topic     = topics[0]
        for q_template, _ in random.sample(templates, min(2, len(templates))):
            q     = q_template.format(topic=topic)
            ans   = _format_kra_answer(first_para, topic)
            think = build_think("CheckTaxPaye", "tax", language, source,
                                "Note: FEE handles calculations — this is guidance only\n")
            examples.append(make_instruction_example(
                question=q, answer=ans, think=think,
                language=language, domain="tax", source=source,
            ))

    elif "sasra" in source or "sasra.go.ke" in url:
        templates = SASRA_TEMPLATES
        topic     = topics[0]
        for q_template, _ in random.sample(templates, min(2, len(templates))):
            q     = q_template.format(topic=topic)
            ans   = _format_sasra_answer(first_para, topic)
            think = build_think("SaccoQuery", "credit", language, source)
            examples.append(make_instruction_example(
                question=q, answer=ans, think=think,
                language=language, domain="credit", source=source,
            ))

    elif language in ("sw", "sheng"):
        templates = SWAHILI_TEMPLATES
        topic     = topics[0]
        for q_template, _ in random.sample(templates, min(2, len(templates))):
            q     = q_template.format(topic=topic)
            ans   = _format_swahili_answer(first_para, topic)
            think = build_think("GeneralQuery", domain, language, source)
            examples.append(make_instruction_example(
                question=q, answer=ans, think=think,
                language=language, domain=domain, source=source,
            ))

    elif doc_type in ("news_article",):
        templates = NEWS_TEMPLATES
        topic     = topics[0]
        for q_template, _ in random.sample(templates, min(2, len(templates))):
            q     = q_template.format(topic=topic)
            ans   = _format_news_answer(first_para, topic)
            think = build_think("GeneralQuery", domain, language, source)
            examples.append(make_instruction_example(
                question=q, answer=ans, think=think,
                language=language, domain=domain, source=source,
            ))

    else:
        # Generic economics / report
        templates = ECONOMICS_TEMPLATES
        topic     = topics[0]
        for q_template, _ in random.sample(templates, min(2, len(templates))):
            q     = q_template.format(topic=topic)
            ans   = _format_generic_answer(first_para, topic, source)
            think = build_think("GeneralQuery", domain, language, source)
            examples.append(make_instruction_example(
                question=q, answer=ans, think=think,
                language=language, domain=domain, source=source,
            ))

    return examples[:3]  # Max 3 per document to avoid over-representation


# ── ANSWER FORMATTERS ────────────────────────────────────────

def _extract_act_name(text: str) -> Optional[str]:
    patterns = [
        r'(The\s+[A-Z][A-Za-z\s]+Act,?\s+\d{4})',
        r'([A-Z][A-Za-z\s]+Act\s+(?:Cap\s+\d+|\d{4}))',
        r'(Finance\s+Act,?\s+\d{4})',
        r'(Banking\s+Act)',
    ]
    for p in patterns:
        m = re.search(p, text[:500])
        if m:
            return m.group(1).strip()
    return None


def _format_legal_answer(section: str, act: str, topic: str) -> str:
    clean = _clean_passage(section)
    return (
        f"Under {act}, regarding {topic}:\n\n"
        f"{clean}\n\n"
        f"Source: {act}. For the full text, refer to Kenya Law (kenyalaw.org)."
    )


def _format_cbk_answer(section: str, topic: str) -> str:
    clean = _clean_passage(section)
    return (
        f"CBK's position on {topic}:\n\n"
        f"{clean}\n\n"
        f"Source: Central Bank of Kenya. For official guidance, refer to "
        f"www.centralbank.go.ke."
    )


def _format_kra_answer(section: str, topic: str) -> str:
    clean = _clean_passage(section)
    return (
        f"KRA guidance on {topic}:\n\n"
        f"{clean}\n\n"
        f"For official tax guidance, use KRA iTax portal or contact "
        f"KRA at 0800 720 469 (free)."
    )


def _format_sasra_answer(section: str, topic: str) -> str:
    clean = _clean_passage(section)
    return (
        f"SASRA requirements on {topic} for Kenya SACCOs:\n\n"
        f"{clean}\n\n"
        f"Source: SASRA (www.sasra.go.ke). SASRA regulates Tier 1 SACCOs "
        f"with deposits above KES 100M."
    )


def _format_swahili_answer(section: str, topic: str) -> str:
    clean = _clean_passage(section)
    return f"Kuhusu {topic}:\n\n{clean}"


def _format_news_answer(section: str, topic: str) -> str:
    clean = _clean_passage(section)
    return (
        f"Regarding {topic} in Kenya's financial sector:\n\n"
        f"{clean}"
    )


def _format_generic_answer(section: str, topic: str, source: str) -> str:
    clean = _clean_passage(section)
    return (
        f"On {topic} in Kenya:\n\n"
        f"{clean}\n\n"
        f"Source: {source}"
    )


def _clean_passage(text: str) -> str:
    """Clean a passage for use in answers."""
    text = re.sub(r'\n{3,}', '\n\n', text)
    text = re.sub(r' {2,}',  ' ',    text)
    text = text.strip()
    if len(text) > 1200:
        text = text[:1200] + "..."
    return text
