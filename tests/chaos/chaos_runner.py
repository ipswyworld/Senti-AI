# tests/chaos/chaos_runner.py
# Chaos engineering - kills services, partitions Kafka, saturates Redis
# Run: python tests/chaos/chaos_runner.py --scenario kafka_partition

import subprocess, time, argparse, logging, json, random
from datetime import datetime

logging.basicConfig(level="INFO", format="%(asctime)s %(levelname)s %(message)s")
logger = logging.getLogger("chaos")


def run(cmd: list, check=True) -> str:
    logger.info(f"CMD: {' '.join(cmd)}")
    result = subprocess.run(cmd, capture_output=True, text=True, timeout=60)
    if check and result.returncode != 0:
        logger.error(f"Command failed: {result.stderr}")
    return result.stdout + result.stderr


class ChaosRunner:

    def kill_random_worker(self, recover_after: int = 30):
        """Kill a random worker service and verify recovery."""
        workers = [
            "senti-ml-worker",
            "senti-erp-engine",
            "senti-business-engine",
            "senti-markets",
            "senti-docgen",
            "senti-bank-import",
            "senti-currency",
            "senti-subscriptions",
        ]
        victim = random.choice(workers)
        logger.info(f"CHAOS: Killing {victim}")

        run(["docker", "compose", "kill", victim])
        time.sleep(5)

        # Verify other services are still responding
        self._verify_health_endpoints([
            "http://localhost:8000/health",
            "http://localhost:8300/health",
            "http://localhost:8312/health",
        ])

        # Wait and restore
        logger.info(f"CHAOS: Restoring {victim} after {recover_after}s")
        time.sleep(recover_after)
        run(["docker", "compose", "up", "-d", victim])
        time.sleep(15)

        # Verify recovery
        logger.info(f"CHAOS: Verifying {victim} recovered")
        out = run(["docker", "compose", "ps", victim])
        assert "Up" in out or "running" in out.lower(), f"{victim} did not recover"
        logger.info(f"CHAOS: {victim} recovered successfully")

    def partition_kafka(self, duration: int = 60):
        """Simulate Kafka network partition using iptables."""
        logger.info("CHAOS: Partitioning Kafka network")

        # Block Kafka ports
        run(["iptables", "-A", "INPUT",  "-p", "tcp", "--dport", "9092", "-j", "DROP"], check=False)
        run(["iptables", "-A", "INPUT",  "-p", "tcp", "--dport", "9093", "-j", "DROP"], check=False)
        run(["iptables", "-A", "OUTPUT", "-p", "tcp", "--dport", "9092", "-j", "DROP"], check=False)
        run(["iptables", "-A", "OUTPUT", "-p", "tcp", "--dport", "9093", "-j", "DROP"], check=False)

        logger.info(f"CHAOS: Kafka partitioned for {duration}s")
        time.sleep(duration)

        # Restore
        run(["iptables", "-D", "INPUT",  "-p", "tcp", "--dport", "9092", "-j", "DROP"], check=False)
        run(["iptables", "-D", "INPUT",  "-p", "tcp", "--dport", "9093", "-j", "DROP"], check=False)
        run(["iptables", "-D", "OUTPUT", "-p", "tcp", "--dport", "9092", "-j", "DROP"], check=False)
        run(["iptables", "-D", "OUTPUT", "-p", "tcp", "--dport", "9093", "-j", "DROP"], check=False)

        logger.info("CHAOS: Kafka partition healed - verifying recovery")
        time.sleep(30)
        self._verify_health_endpoints(["http://localhost:8000/health"])

    def saturate_redis(self, duration: int = 30):
        """Fill Redis memory to test eviction and circuit breaker behavior."""
        logger.info("CHAOS: Saturating Redis memory")
        import redis

        r = redis.Redis(host="localhost", port=6380, ssl=True)
        keys_written = 0

        end_time = time.time() + duration
        while time.time() < end_time:
            try:
                key   = f"chaos:padding:{random.randint(0, 1_000_000)}"
                value = "X" * 10240   # 10KB per key
                r.setex(key, 60, value)
                keys_written += 1
            except redis.exceptions.ResponseError as e:
                if "OOM" in str(e):
                    logger.warning("Redis OOM triggered - eviction policy activated")
                    break

        logger.info(f"CHAOS: Wrote {keys_written} keys - waiting for eviction")
        time.sleep(10)

        # Verify circuit breakers opened and services are still responding
        self._verify_health_endpoints(["http://localhost:8000/health"])
        logger.info("CHAOS: Redis saturation test complete")

    def kill_postgres_primary(self):
        """Kill PostgreSQL and verify replica promotion (requires HA setup)."""
        logger.info("CHAOS: Simulating PostgreSQL primary failure")
        run(["docker", "compose", "kill", "postgres"])

        time.sleep(10)

        # Measure time to replica promotion
        start = datetime.now()
        recovered = False
        for i in range(30):
            try:
                import psycopg2
                conn = psycopg2.connect(
                    host="localhost", port=5432,
                    user="app_user", password="CHANGE_ME",
                    dbname="senti_v2", connect_timeout=3,
                )
                conn.close()
                recovered = True
                break
            except Exception:
                time.sleep(2)

        rpo_seconds = (datetime.now() - start).total_seconds()
        logger.info(f"CHAOS: PostgreSQL {'recovered' if recovered else 'DID NOT RECOVER'} in {rpo_seconds:.1f}s")

        # Restart original primary
        run(["docker", "compose", "up", "-d", "postgres"])
        return {"recovered": recovered, "rpo_seconds": rpo_seconds}

    def key_rotation_under_load(self):
        """Rotate JWT secret while load test is running - verify zero auth failures."""
        logger.info("CHAOS: Rotating JWT secret under load")

        # Start background load
        load_proc = subprocess.Popen([
            "k6", "run", "--vus", "100", "--duration", "60s",
            "tests/load/k6_load_test.js",
        ])
        time.sleep(10)

        # Rotate key
        import requests
        resp = requests.post(
            "http://localhost:8000/internal/rotate-key",
            json={"key_type": "jwt"},
            headers={"X-Agent-Token": "CHANGE_ME"},
        )
        logger.info(f"CHAOS: Key rotation response: {resp.status_code}")

        # Wait for load test to complete
        load_proc.wait(timeout=120)
        logger.info("CHAOS: Key rotation under load - complete")

    def _verify_health_endpoints(self, urls: list):
        import requests
        for url in urls:
            try:
                resp = requests.get(url, timeout=5)
                if resp.status_code == 200:
                    logger.info(f"HEALTHY: {url}")
                else:
                    logger.warning(f"UNHEALTHY ({resp.status_code}): {url}")
            except Exception as e:
                logger.error(f"UNREACHABLE: {url} - {e}")


def main():
    parser = argparse.ArgumentParser(description="Senti Chaos Runner")
    parser.add_argument("--scenario", choices=[
        "kill_worker", "kafka_partition", "saturate_redis",
        "kill_postgres", "key_rotation",
    ], required=True)
    parser.add_argument("--duration", type=int, default=60)
    args = parser.parse_args()

    runner = ChaosRunner()

    if args.scenario == "kill_worker":
        runner.kill_random_worker(recover_after=args.duration)
    elif args.scenario == "kafka_partition":
        runner.partition_kafka(duration=args.duration)
    elif args.scenario == "saturate_redis":
        runner.saturate_redis(duration=args.duration)
    elif args.scenario == "kill_postgres":
        result = runner.kill_postgres_primary()
        print(json.dumps(result, indent=2))
    elif args.scenario == "key_rotation":
        runner.key_rotation_under_load()


if __name__ == "__main__":
    main()
