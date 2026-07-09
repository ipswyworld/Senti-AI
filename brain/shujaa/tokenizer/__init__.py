"""
tokenizer/ - per the brain/shujaa/ architecture: "Manages token counting,
chunking, truncation, context budgeting, prompt compression, and model-
specific tokenization strategies."

Honest limitation stated up front: estimate_tokens() below is an
approximation (~4 characters per token, a well-known rough heuristic for
English text), not a real tokenizer. No trained Shujaa checkpoint exists
yet, so there's no real tokenizer.json / model-specific vocabulary to load
- wiring in an exact tokenizer (tiktoken, sentencepiece, or the real
Shujaa tokenizer once one exists) is real follow-up work, not something to
fake here. What IS real and fully deterministic: the chunking, truncation,
and budget-accounting logic, which only depends on estimate_tokens()
being roughly right, not exact - a 10-20% margin of error doesn't break
"try to stay under N tokens", it just means the true count might be
somewhat under or over the target.
"""
import re
from dataclasses import dataclass

CHARS_PER_TOKEN_ESTIMATE = 4.0  # rough English-text heuristic, see module docstring


def estimate_tokens(text: str) -> int:
    if not text:
        return 0
    return max(1, round(len(text) / CHARS_PER_TOKEN_ESTIMATE))


@dataclass
class TokenBudget:
    context_window:      int
    reserved_for_output:  int

    @property
    def available_for_input(self) -> int:
        return max(0, self.context_window - self.reserved_for_output)


def chunk_text(text: str, max_tokens_per_chunk: int) -> list[str]:
    """Splits on paragraph boundaries first, falling back to sentence
    boundaries for any paragraph that alone exceeds the budget, and to a
    hard character cut only as a last resort (a single "sentence" longer
    than the whole budget, e.g. a huge run-on line with no punctuation).
    Never returns a chunk of raw empty content."""
    if estimate_tokens(text) <= max_tokens_per_chunk:
        return [text] if text.strip() else []

    chunks: list[str] = []
    for paragraph in re.split(r"\n\s*\n", text):
        paragraph = paragraph.strip()
        if not paragraph:
            continue
        if estimate_tokens(paragraph) <= max_tokens_per_chunk:
            chunks.append(paragraph)
            continue
        # paragraph itself too big - fall back to sentence-level splitting
        sentences = re.split(r"(?<=[.!?])\s+", paragraph)
        current = ""
        for sentence in sentences:
            candidate = f"{current} {sentence}".strip() if current else sentence
            if estimate_tokens(candidate) <= max_tokens_per_chunk:
                current = candidate
            else:
                if current:
                    chunks.append(current)
                if estimate_tokens(sentence) <= max_tokens_per_chunk:
                    current = sentence
                else:
                    # a single sentence longer than the whole budget - hard cut
                    max_chars = int(max_tokens_per_chunk * CHARS_PER_TOKEN_ESTIMATE)
                    for i in range(0, len(sentence), max_chars):
                        chunks.append(sentence[i:i + max_chars])
                    current = ""
        if current:
            chunks.append(current)

    return chunks


def truncate_to_budget(text: str, max_tokens: int, suffix: str = "...") -> str:
    """Truncates to fit max_tokens, preferring to end at a sentence
    boundary within the budget rather than cutting mid-sentence, falling
    back to a hard character cut only if no sentence boundary exists
    within budget at all."""
    if estimate_tokens(text) <= max_tokens:
        return text

    max_chars = int(max_tokens * CHARS_PER_TOKEN_ESTIMATE)
    candidate = text[:max_chars]

    sentence_ends = list(re.finditer(r"[.!?]\s", candidate))
    if sentence_ends:
        cut_at = sentence_ends[-1].end()
        return candidate[:cut_at].rstrip()

    return candidate.rstrip() + suffix
