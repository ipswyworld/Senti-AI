# intelligence/domain_intelligence/research/knowledge_base.py
#
# Superpacks — research domain. Per Track 0's own resolution: "Senti
# Research (the pack) has no engine anywhere" — this is the specialist
# knowledge/methodology layer that pack would eventually draw on (how to
# do rigorous research), distinct from `swarms/team_swarm/src/research.rs`
# (Senti's own internal R&D team agent, an unrelated thing entirely).

KNOWLEDGE_BASE = {
    "primary_vs_secondary_research": {
        "name": "Primary vs. Secondary Research",
        "regulatory_basis": "General research methodology, not statute",
        "authority": "General practice",
        "description": (
            "Primary research (original data collection — surveys, interviews, direct "
            "observation) answers questions secondary research (synthesizing existing "
            "published sources) cannot, at the cost of significantly more time/effort — "
            "the right choice depends on whether an adequate existing evidence base already "
            "exists for the specific question being asked."
        ),
        "common_edge_cases": [
            "Treating a single secondary source as settled fact without checking its own underlying primary sources or methodology can propagate an error that originated much further upstream — a common failure mode in fast-turnaround research.",
        ],
    },
    "source_credibility_assessment": {
        "name": "Source Credibility Assessment",
        "regulatory_basis": "General research/information-literacy practice",
        "authority": "General practice",
        "description": (
            "Author expertise/affiliation, publication venue's editorial standards, "
            "recency (especially for fast-moving topics), and whether a claim is corroborated "
            "by independent sources are the standard credibility dimensions — this is directly "
            "the same evaluative lens the Trust & Explainability Layer (core/src/brain/"
            "explainability.rs) applies at a smaller scale to a single answer's sources."
        ),
        "common_edge_cases": [
            "A source can be genuinely authoritative on one topic and unreliable on an adjacent one (e.g. a respected industry analyst writing outside their specific area of expertise) — credibility isn't a single global property of a source, it's topic-specific.",
        ],
    },
    "research_synthesis_and_bias_awareness": {
        "name": "Research Synthesis and Bias Awareness",
        "regulatory_basis": "General research methodology",
        "authority": "General practice",
        "description": (
            "Confirmation bias (favoring sources that support a pre-existing conclusion) and "
            "availability bias (overweighting easily-found sources over harder-to-find but more "
            "relevant ones) are the most common distortions in research synthesis — actively "
            "searching for disconfirming evidence, not just supporting evidence, is the "
            "standard mitigation."
        ),
        "common_edge_cases": [
            "A synthesis that only cites sources agreeing with the conclusion it reaches, with no acknowledgment of contrary evidence that exists and was found during the search, is a red flag for confirmation bias regardless of how well-cited it otherwise looks.",
        ],
    },
}


def list_topics() -> list[str]:
    return list(KNOWLEDGE_BASE.keys())
