# CHARTER: analytics/

**Scope:** Senti Analytics — the BI/dashboards/KPI/forecast pack. A thin orchestration layer over the existing ClickHouse-based analytics infrastructure.

**Existing sub-structure** (pre-scaffolded, no implementation yet): `bi/`, `clickhouse/`, `grafana/`, `metrics/`, `prometheus/` — mirrors the already-built infrastructure (`data/warehouse/clickhouse/`, `infrastructure/grafana/`, `infrastructure/prometheus/`).

**Canonical decision (Track 0):** compose over the existing ClickHouse warehouse and Grafana/Prometheus stack — don't stand up a second analytics backend. This is the product-facing BI layer; the underlying data platform is (or will be) `data/` (Dedicated Data Platform subsystem, Track 2 [Data/Analytics] #4).

**Backlog reference:** `SENTI_TODO.md`, Track 2 [Backend] #5 (pack composition) and [Data/Analytics] #2 (Finance Data Lakehouse, which this pack surfaces).

**Do not build here:** Core warehouse/ETL infrastructure (→ `data/`, the Dedicated Data Platform), raw metrics collection config (→ `infrastructure/grafana/`, `infrastructure/prometheus/`, already built).
