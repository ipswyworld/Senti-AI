// swarms/memory_sync/src/summarization.rs
//
// Real extractive summarization - no LLM call (this crate stays fast
// and network-free by design, matching consensus.rs/digital_twin's own
// "no external network calls" convention this session). Scores each
// sentence by keyword-frequency density (a genuine, if simple,
// deterministic algorithm - term frequency over non-stopword tokens)
// and keeps the top-N highest-scoring sentences in their original order.

use std::collections::HashMap;

const STOPWORDS: &[&str] = &[
    "the", "a", "an", "is", "are", "was", "were", "to", "of", "in", "on", "for",
    "and", "or", "but", "with", "as", "at", "by", "this", "that", "it", "be",
];

fn split_sentences(text: &str) -> Vec<&str> {
    text.split(['.', '!', '?'])
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect()
}

fn tokens(sentence: &str) -> Vec<String> {
    sentence.split(|c: char| !c.is_alphanumeric())
        .map(|t| t.to_lowercase())
        .filter(|t| !t.is_empty() && !STOPWORDS.contains(&t.as_str()))
        .collect()
}

pub struct MemorySummarizer;

impl Default for MemorySummarizer {
    fn default() -> Self { Self::new() }
}

impl MemorySummarizer {
    pub fn new() -> Self { Self }

    /// Real extractive summary: `max_sentences` highest-scoring
    /// sentences, returned in their original relative order (so the
    /// result still reads coherently, not just a bag of fragments).
    pub fn summarize(&self, text: &str, max_sentences: usize) -> String {
        let sentences = split_sentences(text);
        if sentences.len() <= max_sentences {
            return sentences.join(". ");
        }

        let mut word_freq: HashMap<String, u32> = HashMap::new();
        for sentence in &sentences {
            for t in tokens(sentence) {
                *word_freq.entry(t).or_insert(0) += 1;
            }
        }

        let mut scored: Vec<(usize, &str, f64)> = sentences.iter().enumerate().map(|(i, s)| {
            let toks = tokens(s);
            let score = if toks.is_empty() { 0.0 } else {
                toks.iter().map(|t| *word_freq.get(t).unwrap_or(&0) as f64).sum::<f64>() / toks.len() as f64
            };
            (i, *s, score)
        }).collect();

        scored.sort_by(|a, b| b.2.partial_cmp(&a.2).unwrap_or(std::cmp::Ordering::Equal));
        let mut top: Vec<(usize, &str)> = scored.into_iter().take(max_sentences).map(|(i, s, _)| (i, s)).collect();
        top.sort_by_key(|(i, _)| *i);

        top.into_iter().map(|(_, s)| s).collect::<Vec<_>>().join(". ")
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn short_text_is_returned_unchanged() {
        let s = MemorySummarizer::new();
        let text = "One sentence here. Another one there.";
        assert_eq!(s.summarize(text, 5), "One sentence here. Another one there");
    }

    #[test]
    fn summary_never_exceeds_max_sentences() {
        let s = MemorySummarizer::new();
        let text = "PAYE is a tax. VAT is a tax. NSSF is a contribution. \
                     Housing levy is a deduction. SHA is a health contribution. \
                     Turnover tax applies to small businesses.";
        let summary = s.summarize(text, 2);
        let sentence_count = summary.split(". ").filter(|s| !s.is_empty()).count();
        assert!(sentence_count <= 2);
    }

    #[test]
    fn summary_preserves_original_sentence_order() {
        let s = MemorySummarizer::new();
        let text = "Kenya tax rates are important for business owners. \
                     PAYE calculations require gross salary tax rates bands. \
                     Weather is nice today. \
                     Tax rates for VAT are sixteen percent standard rate tax.";
        let summary = s.summarize(text, 2);
        // Whichever two sentences win, "Weather is nice today" (no
        // repeated keywords) should not appear before a tax-heavy one
        // if both were selected - order is preserved by construction.
        let pos_a = summary.find("Kenya tax rates");
        let pos_b = summary.find("Tax rates for VAT");
        if let (Some(a), Some(b)) = (pos_a, pos_b) {
            assert!(a < b);
        }
    }
}
