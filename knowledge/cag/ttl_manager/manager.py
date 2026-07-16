"""
knowledge/cag/ttl_manager/manager.py

Generic TTL Cache Invalidation Manager for Cache-Augmented Generation (CAG).
Supports Redis (using redis.asyncio) with a thread-safe local memory fallback
when Redis is unavailable or unconfigured, ensuring resilient execution.
"""

import os
import json
import logging
import time
import asyncio
import threading
from typing import Any, Dict, Optional, Tuple, Callable, Union, List
import functools
import redis.asyncio as aioredis
from redis.exceptions import ConnectionError as RedisConnectionError, TimeoutError as RedisTimeoutError

logger = logging.getLogger("senti.knowledge.cag.ttl_manager")


class LocalMemoryCache:
    """Thread-safe local memory cache with TTL expiration."""

    def __init__(self):
        self._data: Dict[str, Tuple[Any, float]] = {}  # key -> (serialized_value, expire_timestamp)
        self._lock = threading.Lock()
        self._hits = 0
        self._misses = 0
        self._sets = 0
        self._deletes = 0

    def get(self, key: str) -> Optional[Any]:
        with self._lock:
            if key not in self._data:
                self._misses += 1
                return None
            val, expires = self._data[key]
            if expires is not None and time.time() > expires:
                del self._data[key]
                self._misses += 1
                return None
            self._hits += 1
            return json.loads(val) if val is not None else None

    def set(self, key: str, value: Any, ttl: Optional[int] = None) -> None:
        serialized = json.dumps(value)
        expires = time.time() + ttl if ttl is not None else None
        with self._lock:
            self._data[key] = (serialized, expires)
            self._sets += 1

    def delete(self, key: str) -> bool:
        with self._lock:
            if key in self._data:
                del self._data[key]
                self._deletes += 1
                return True
            return False

    def exists(self, key: str) -> bool:
        with self._lock:
            if key not in self._data:
                return False
            _, expires = self._data[key]
            if expires is not None and time.time() > expires:
                del self._data[key]
                return False
            return True

    def clear(self) -> None:
        with self._lock:
            self._data.clear()

    def invalidate_prefix(self, prefix: str) -> int:
        count = 0
        with self._lock:
            keys_to_del = [k for k in self._data.keys() if k.startswith(prefix)]
            for k in keys_to_del:
                del self._data[k]
                count += 1
            self._deletes += count
        return count

    def get_stats(self) -> Dict[str, int]:
        with self._lock:
            return {
                "hits": self._hits,
                "misses": self._misses,
                "sets": self._sets,
                "deletes": self._deletes,
                "size": len(self._data)
            }


class TTLManager:
    """
    Asynchronous Cache-Augmented Generation (CAG) cache manager.
    Coordinates Redis and local memory caching layers.
    """

    def __init__(self, namespace: str = "senti:cag"):
        self.namespace = namespace
        self.redis_url = os.getenv("REDIS_URL", "redis://:senti_redis_dev@localhost:6379")
        self._redis: Optional[aioredis.Redis] = None
        self._local_cache = LocalMemoryCache()
        self._use_redis = True
        self._redis_tested = False
        self._lock = asyncio.Lock()

    async def _get_redis(self) -> Optional[aioredis.Redis]:
        """Lazy initialization of the Redis client with resilience testing."""
        if not self._use_redis:
            return None

        async with self._lock:
            if self._redis is not None:
                return self._redis

            try:
                client = aioredis.from_url(
                    self.redis_url,
                    decode_responses=True,
                    socket_connect_timeout=2.0,
                    socket_timeout=2.0
                )
                # Verify connection
                await client.ping()
                self._redis = client
                self._redis_tested = True
                logger.info(f"TTLManager: Successfully connected to Redis at {self.redis_url}")
                return self._redis
            except (RedisConnectionError, RedisTimeoutError, OSError) as e:
                self._use_redis = False
                logger.warning(f"TTLManager: Redis connection failed ({e}). Falling back to local memory.")
                return None

    def _qualify_key(self, key: str) -> str:
        """Prefixed qualified key namespaced for Senti CAG."""
        return f"{self.namespace}:{key}"

    async def get(self, key: str) -> Optional[Any]:
        """Retrieve key from cache (JSON deserialized)."""
        qkey = self._qualify_key(key)
        redis_client = await self._get_redis()
        if redis_client:
            try:
                val = await redis_client.get(qkey)
                if val is not None:
                    return json.loads(val)
                return None
            except Exception as e:
                logger.warning(f"TTLManager.get failed on Redis for key {qkey}: {e}. Falling back to memory.")
                return self._local_cache.get(qkey)
        return self._local_cache.get(qkey)

    async def set(self, key: str, value: Any, ttl: Optional[int] = None) -> None:
        """Store key in cache (JSON serialized) with an optional TTL (seconds)."""
        qkey = self._qualify_key(key)
        redis_client = await self._get_redis()
        if redis_client:
            try:
                serialized = json.dumps(value)
                if ttl:
                    await redis_client.setex(qkey, ttl, serialized)
                else:
                    await redis_client.set(qkey, serialized)
                return
            except Exception as e:
                logger.warning(f"TTLManager.set failed on Redis for key {qkey}: {e}. Falling back to memory.")
        
        # Fallback to local memory cache
        self._local_cache.set(qkey, value, ttl)

    async def delete(self, key: str) -> bool:
        """Remove key from cache."""
        qkey = self._qualify_key(key)
        redis_client = await self._get_redis()
        deleted = False
        if redis_client:
            try:
                res = await redis_client.delete(qkey)
                deleted = res > 0
            except Exception as e:
                logger.warning(f"TTLManager.delete failed on Redis for key {qkey}: {e}. Falling back to memory.")
        
        local_deleted = self._local_cache.delete(qkey)
        return deleted or local_deleted

    async def exists(self, key: str) -> bool:
        """Check if key exists and has not expired."""
        qkey = self._qualify_key(key)
        redis_client = await self._get_redis()
        if redis_client:
            try:
                res = await redis_client.exists(qkey)
                return res > 0
            except Exception as e:
                logger.warning(f"TTLManager.exists failed on Redis for key {qkey}: {e}. Falling back to memory.")
        return self._local_cache.exists(qkey)

    async def invalidate_prefix(self, prefix: str) -> int:
        """
        Invalidate all keys matching the prefix.
        In Redis, uses SCAN to avoid blocking the server, which is memory-saving.
        """
        qualified_prefix = self._qualify_key(prefix)
        redis_client = await self._get_redis()
        deleted_count = 0
        if redis_client:
            try:
                cursor = 0
                while True:
                    cursor, keys = await redis_client.scan(cursor=cursor, match=f"{qualified_prefix}*", count=100)
                    if keys:
                        res = await redis_client.delete(*keys)
                        deleted_count += res
                    if cursor == 0:
                        break
            except Exception as e:
                logger.warning(f"TTLManager.invalidate_prefix failed on Redis for {qualified_prefix}: {e}.")

        local_deleted = self._local_cache.invalidate_prefix(qualified_prefix)
        return deleted_count + local_deleted

    async def clear(self) -> None:
        """Clear all keys under this manager's namespace."""
        await self.invalidate_prefix("")

    async def get_stats(self) -> Dict[str, Any]:
        """Fetch cache statistics."""
        stats = {
            "local_memory": self._local_cache.get_stats(),
            "redis_connected": self._redis is not None,
            "using_redis": self._use_redis
        }
        if self._redis:
            try:
                info = await self._redis.info("memory")
                stats["redis_memory"] = info.get("used_memory_human", "unknown")
            except Exception:
                stats["redis_memory"] = "error"
        return stats

    def cached(self, ttl: Optional[int] = None, prefix: str = ""):
        """
        A decorator to cache async function results.
        Generates keys based on function arguments.
        """
        def decorator(func: Callable):
            @functools.wraps(func)
            async def wrapper(*args, **kwargs):
                # Build key based on function name, prefix, arguments
                key_parts = [prefix or func.__name__]
                if args:
                    key_parts.append(str(args))
                if kwargs:
                    key_parts.append(str(sorted(kwargs.items())))
                cache_key = ":".join(key_parts)
                
                cached_val = await self.get(cache_key)
                if cached_val is not None:
                    return cached_val
                
                result = await func(*args, **kwargs)
                await self.set(cache_key, result, ttl)
                return result
            return wrapper
        return decorator
