"""
Real-time deduplication using MinHash + exact hashes.
Finds near-duplicate documents, not just exact copies.
"""
import mmh3
import hashlib
import re
from typing import Set


class Deduplicator:
    """
    Two-level deduplication:
    Level 1: Exact SHA-256 hash (fast, catches identical docs)
    Level 2: Simhash (catches near-duplicates like re-published articles)
    """

    def __init__(self):
        self.seen_hashes:   Set[str] = set()
        self.seen_simhashes:Set[int] = set()
        self.total_seen    = 0
        self.total_duped   = 0

    def is_duplicate(self, text: str) -> bool:
        if not text:
            return True
        self.total_seen += 1

        # Level 1: exact hash
        exact = hashlib.sha256(text.encode()).hexdigest()
        if exact in self.seen_hashes:
            self.total_duped += 1
            return True

        # Level 2: simhash (near-duplicate)
        simhash = self._simhash(text)
        for seen_sim in self.seen_simhashes:
            if self._hamming_distance(simhash, seen_sim) <= 3:
                self.total_duped += 1
                return True

        # Not a duplicate — register
        self.seen_hashes.add(exact)
        self.seen_simhashes.add(simhash)
        return False

    def _simhash(self, text: str, bits: int = 64) -> int:
        """Fast simhash using MurmurHash3."""
        # Get shingles (3-gram word tokens)
        words    = re.sub(r'\s+', ' ', text.lower()).split()
        shingles = [" ".join(words[i:i+3]) for i in range(len(words)-2)]
        if not shingles:
            shingles = words

        v = [0] * bits
        for shingle in shingles:
            h = mmh3.hash64(shingle)[0]
            for i in range(bits):
                v[i] += 1 if (h >> i) & 1 else -1

        return sum(1 << i for i in range(bits) if v[i] > 0)

    def _hamming_distance(self, a: int, b: int) -> int:
        return bin(a ^ b).count('1')

    @property
    def dupe_rate(self) -> float:
        return self.total_duped / max(self.total_seen, 1)

    def stats(self) -> dict:
        return {
            "seen":      self.total_seen,
            "duped":     self.total_duped,
            "unique":    self.total_seen - self.total_duped,
            "dupe_rate": f"{self.dupe_rate:.1%}",
        }
