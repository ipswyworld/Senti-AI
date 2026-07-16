"""
knowledge/cag/embeddings_cache/manager.py

Space-efficient Embeddings Cache Manager for Senti CAG.
Avoids caching large raw text blocks by using SHA-256 hashing for cache keys.
Serializes floating-point vectors into compressed binary buffers to save storage.
"""

import hashlib
import struct
import zlib
import logging
from typing import List, Optional, Dict, Any

try:
    from knowledge.cag.ttl_manager import TTLManager
except ImportError:
    from ..ttl_manager import TTLManager

logger = logging.getLogger("senti.knowledge.cag.embeddings_cache")

# Default TTL: 90 days (embeddings are highly static)
DEFAULT_EMBEDDINGS_TTL = 90 * 24 * 3600


class EmbeddingsCacheManager:
    """Manages embedding vectors in the CAG layer with memory-saving hashing & binary compression."""

    def __init__(self, model_name: str = "default-embedder", ttl_manager: Optional[TTLManager] = None):
        self.model_name = model_name
        # Use namespace senti:cag:embeddings
        self.ttl_manager = ttl_manager or TTLManager(namespace=f"senti:cag:embeddings:{model_name}")

    def _hash_text(self, text: str) -> str:
        """Generate SHA-256 hash of text for memory-saving cache keys."""
        return hashlib.sha256(text.encode("utf-8")).hexdigest()

    def _serialize_vector(self, vector: List[float]) -> str:
        """
        Compress float list to binary representation and return as hex string.
        Format: [4 bytes unsigned int (dimension)] + [dimension * 4 bytes float (f)]
        """
        dim = len(vector)
        # Pack dimension as 'I' and floats as 'f'
        packed = struct.pack(f"I{dim}f", dim, *vector)
        compressed = zlib.compress(packed)
        return compressed.hex()

    def _deserialize_vector(self, hex_str: str) -> List[float]:
        """Decompress and unpack hex string back into float list."""
        compressed = bytes.fromhex(hex_str)
        decompressed = zlib.decompress(compressed)
        # Unpack dimension first
        dim = struct.unpack("I", decompressed[:4])[0]
        # Unpack floats
        vector = struct.unpack(f"{dim}f", decompressed[4:])
        return list(vector)

    async def get_embedding(self, text: str) -> Optional[List[float]]:
        """Retrieve embedding vector for the text if cached."""
        text_hash = self._hash_text(text)
        cached_hex = await self.ttl_manager.get(text_hash)
        if not cached_hex:
            return None
        try:
            return self._deserialize_vector(cached_hex)
        except Exception as e:
            logger.error(f"Failed to deserialize embedding for model {self.model_name}: {e}")
            return None

    async def set_embedding(self, text: str, vector: List[float], ttl: Optional[int] = DEFAULT_EMBEDDINGS_TTL) -> None:
        """Store embedding vector for the text in cache."""
        if not vector:
            return
        text_hash = self._hash_text(text)
        try:
            serialized = self._serialize_vector(vector)
            await self.ttl_manager.set(text_hash, serialized, ttl)
        except Exception as e:
            logger.error(f"Failed to serialize embedding for model {self.model_name}: {e}")

    async def delete_embedding(self, text: str) -> bool:
        """Delete embedding vector from cache."""
        text_hash = self._hash_text(text)
        return await self.ttl_manager.delete(text_hash)

    async def exists(self, text: str) -> bool:
        """Check if embedding vector exists in cache."""
        text_hash = self._hash_text(text)
        return await self.ttl_manager.exists(text_hash)
