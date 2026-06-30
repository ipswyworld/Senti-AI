# scripts/security/pki/cert_rotation_monitor.py
# Monitors cert expiry and alerts via Kafka/Slack when < 30 days remaining

import asyncpg, asyncio, os, json, logging
from datetime import datetime, timezone, timedelta
from confluent_kafka import Producer

logger = logging.getLogger("cert_monitor")
logging.basicConfig(level="INFO")

DATABASE_URL  = os.getenv("DATABASE_URL", "")
KAFKA_BROKERS = os.getenv("KAFKA_BROKERS", "localhost:9092")
WARN_DAYS     = 30


async def check_cert_expiry():
    db = await asyncpg.connect(DATABASE_URL)
    producer = Producer({"bootstrap.servers": KAFKA_BROKERS})

    rows = await db.fetch(
        """SELECT service_name, common_name, fingerprint, expires_at
           FROM service_certificates
           WHERE revoked = FALSE
             AND expires_at < NOW() + ($1 * INTERVAL '1 day')
           ORDER BY expires_at ASC""",
        WARN_DAYS,
    )

    for row in rows:
        days_left = (row["expires_at"].replace(tzinfo=timezone.utc) - datetime.now(timezone.utc)).days
        severity  = "critical" if days_left <= 7 else "high" if days_left <= 14 else "medium"
        logger.warning(f"Cert expiring: {row['service_name']} in {days_left} days")

        producer.produce(
            "senti.security.alerts",
            key=row["service_name"].encode(),
            value=json.dumps({
                "alert_type":   "cert_expiry",
                "service":      row["service_name"],
                "common_name":  row["common_name"],
                "fingerprint":  row["fingerprint"],
                "expires_at":   row["expires_at"].isoformat(),
                "days_left":    days_left,
                "severity":     severity,
            }).encode(),
        )
        producer.poll(0)

    producer.flush()
    await db.close()
    logger.info(f"Cert expiry check complete. {len(rows)} certs expiring within {WARN_DAYS} days.")


if __name__ == "__main__":
    asyncio.run(check_cert_expiry())
