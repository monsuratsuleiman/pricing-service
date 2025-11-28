# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

Load test harness for a pricing service. Contains a mock Rust/Axum service that can be swapped with the real pricing service for load testing with k6.

## Architecture

```
├── mock-service/       # Rust/Axum mock service
│   ├── src/main.rs     # GET /introspect, POST /execute endpoints
│   ├── Cargo.toml
│   └── Dockerfile
├── load-test/
│   └── test.js         # k6 load test script (targets 500k iterations)
├── nginx.conf          # Load balancer config (least_conn)
└── docker-compose.yml  # Orchestration with scaling support
```

## Commands

### Build and run
```bash
docker compose up --build
```

### Scale mock service instances
```bash
docker compose up --build --scale mock-service=4
```

### Run load test
```bash
docker compose --profile test up --build
```

### Run load test with custom parameters
```bash
ITERATIONS=100000 VUS=50 docker compose --profile test up --build
```

### Add simulated latency to mock service
```bash
LATENCY_MS=10 docker compose up --build
```

## Environment Variables

| Variable | Default | Description |
|----------|---------|-------------|
| `LATENCY_MS` | 0 | Simulated processing latency in mock service |
| `ITERATIONS` | 500000 | Total k6 test iterations |
| `VUS` | 100 | k6 virtual users (concurrency) |

## Swapping to Real Service

Replace in `docker-compose.yml`:
```yaml
mock-service:
  build: ./mock-service
```
With:
```yaml
mock-service:
  build: /path/to/real/pricing-service
  # or
  image: your-registry/pricing-service:tag
```

The real service must implement:
- `GET /introspect` - returns service metadata
- `POST /execute` - accepts JSON `{product_id, quantity, customer_tier}`, returns `{status, price, currency, request_id}`
