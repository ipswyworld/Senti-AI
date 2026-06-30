# Senti AI V2 — Deployment Targets

## Requirements (all platforms)
- Docker 24.0+
- Docker Compose 2.0+
- 4 GB RAM minimum (8 GB recommended)
- 20 GB disk

## Linux/Ubuntu
  cd senti_v2
  cp .env.example .env
  # Edit .env with your values
  docker-compose up -d
  cargo build --release
  ./target/release/backend

## Windows (Docker Desktop)
  cd senti_v2
  copy .env.example .env
  # Edit .env
  docker-compose up -d
  cargo build --release
  .\target\release\backend.exe

## macOS
  Same as Linux

## Multi-Server (Docker Swarm)
  docker swarm init
  docker stack deploy -c docker-compose.prod.yml senti

## Cloud
  GCP:   see infra/gcp/
  AWS:   see infra/aws/
  Azure: see infra/azure/

## Hugging Face Spaces (Docker Space)
Senti AI V2 can be deployed directly to Hugging Face Spaces as a Docker-based space.

### 1. Requirements & Settings
- **SDK**: Docker
- **Instance**: CPU basic (free) or CPU upgrade (recommended for production workloads)
- **Exposed Port**: Hugging Face Spaces exposes port `7860`. The internal server must listen on `0.0.0.0:7860`.

### 2. Configuration & Secrets
In your Hugging Face Space Settings page, add the following Secrets:
- `DATABASE_URL`: Connection string for PostgreSQL database
- `REDIS_URL`: Connection string for Redis cache
- `QDRANT_URL`: Connection string for Qdrant vector database
- `CLICKHOUSE_URL`: Connection string for ClickHouse OLAP server
- `JWT_SECRET`: Secret key for JWT generation

### 3. Dockerfile for Hugging Face Space
Create a root-level `Dockerfile` (or select standard build context) mapping Nginx to port `7860` and routing to the backend and MCP server:

```dockerfile
# Build stage
FROM rust:1.75-slim AS builder
WORKDIR /app
COPY . .
RUN cargo build --release --workspace

# Runtime stage
FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y nginx ca-certificates curl && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY --from=builder /app/target/release/backend /app/backend
COPY --from=builder /app/target/release/senti_mcp /app/senti_mcp
COPY infra/nginx/nginx.conf /etc/nginx/nginx.conf

# Configure Nginx to run on port 7860 (Hugging Face requirement)
RUN sed -i 's/listen 80;/listen 7860;/g' /etc/nginx/nginx.conf
RUN sed -i 's/listen 443 ssl http2;//g' /etc/nginx/nginx.conf

# Start script
COPY <<-"EOF" /app/start.sh
#!/bin/bash
/app/backend &
/app/senti_mcp &
nginx -g "daemon off;"
EOF
RUN chmod +x /app/start.sh

EXPOSE 7860
CMD ["/app/start.sh"]
```
