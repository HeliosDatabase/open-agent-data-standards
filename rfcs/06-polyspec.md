# OADS-006: PolySpec (`dbstack.yaml`) — Declarative Single-Binary Multi-Database Data-Twin Standard

## 1. RFC Metadata Header

| Field | Value |
|---|---|
| **Standard ID** | `OADS-006` |
| **Standard Name** | **PolySpec** (`dbstack.yaml` — Declarative Multi-Database Data-Twin Specification) |
| **Status** | `v0.1 Draft RFC` — **Wave 1 (Q1 2027 Roadmap; Wave 1C Target: Mar 2027)** |
| **CLI Tool** | `polyspec` (`--from-compose`, `up`, `branch`, `fidelity`, `ci`) |
| **Dedicated Public Repo** | `github.com/HeliosDatabase/polyspec` (and canonical spec in `github.com/HeliosDatabase/open-agent-data-standards`) |
| **License** | Specification: `CC-BY-4.0` · `polyspec` CLI, Compose Compiler & Test Plugins: `Apache-2.0` (`MIT` for pytest/vitest thin plugins) |
| **Zenodo Plan** | **Omnibus Master DOI** (all 20 `OADS` specs, Dec 2026) + **Dedicated DOI (`DOI #6`)** on Wave 1C release |
| **Authors** | HeliosDB Research & Engineering (`HeliosDatabase`, `support@heliosdb.com`) |
| **Reference Engine** | Powered by HeliosDB (`HeliosDB-Nano`, `HeliosDB-Lite`, `HeliosDB-Full`) |

> **Claims Discipline — Shipped Today vs. v0.1 Open RFC:**
> - **SHIPPED TODAY (`HeliosDB-Nano v5.3.1` & `HeliosProxy v3.1.0`):** Single-binary multi-protocol ACID execution and sub-millisecond branching are shipped and verified today in `HeliosDB-Nano v5.3.1`: PG + MySQL + SQLite + HTTP/REST/Auth/Realtime + persistent `0 B`-RAM PQ vectors + BM25 + AST code-graph + built-in MCP in one binary, `~0.45 ms` O(1) 5-mode branching (`SOFT`/`ADAPTIVE`/`EAGER`/`HARD`/`EPHEMERAL`), `~1.00×` main OLTP (`62,724 TPS` @ `c=8` with 100 live branches), `8.25×` PG 18.4 / `14.93×` PG 19.0 durable TPC-B (`c=128`), `1.97×` Oracle 26ai (`ora35`), and `HeliosProxy v3.1.0` programmable wire interception.
> - **v0.1 OPEN RFC (2027 ROADMAP):** The vendor-neutral `dbstack.yaml` schema, `polyspec --from-compose` compiler, Cross-Protocol Fidelity Certification Matrix runner (`polyspec fidelity`), pytest/vitest/CI branch-per-test adapters, and `oads-tck` conformance suite are **v0.1 draft standards** scheduled for Wave 1C (Q1 2027).

---

## 2. Abstract & Unowned Market Vacuum (Before vs. After)

### Abstract

Modern enterprise applications and AI coding-agent sandboxes depend on sprawling polyglot data stacks: a `docker-compose.yml` spinning up **PostgreSQL + MySQL + Oracle + Redis + MongoDB + Kafka + MinIO/S3 + Snowflake emulator + Pinecone** routinely consumes **12–16+ GB of RAM**, takes **45–180 seconds** to cold-boot in CI, leaves tests stepping on each other's dirty state, and makes parallel AI coding agents (`10` agents editing and testing one repo concurrently on a laptop or CI worker) completely unworkable.

**PolySpec (`OADS-006`)** defines **`dbstack.yaml`**, a vendor-neutral declarative specification for a **Single-Binary Multi-Database Data Twin**, paired with `polyspec --from-compose`—a compiler that inspects an existing multi-container `docker-compose.yml` and maps its heterogeneous database services onto **1 single ~50 MB ACID binary** booting in **`~80 ms`** with **`0.45 ms` branch-per-test** isolation. To eliminate the #1 developer fear around multi-protocol emulation ("does it silently diverge from real Postgres/Oracle/Redis?"), PolySpec mandates an explicit, machine-verifiable **Cross-Protocol Fidelity Certification Matrix** with `--strict-fidelity` CI guardrails and automatic passthrough fallback for any uncertified service.

### The Unowned Market Vacuum: Before vs. After

| Dimension | Before (16 GB Multi-Container `docker-compose.yml`) | After (`OADS-006: PolySpec / dbstack.yaml`) |
|---|---|---|
| **Memory & Binary Footprint** | 6–9 separate database containers consuming **12–16 GB RAM** and 8+ GB of container images. | **1 single ~50 MB ACID binary** (`Nano` ~71 MB / `Lite` ~60 MB / `Full` ~31 MB+) consuming `<150 MB` RAM. |
| **Cold Boot Time (Laptop & CI)** | `45 s – 180 s` (image pull, JVM/Oracle/Kafka startup, healthcheck waits, seed scripts). | **`~80 ms`** cold start from pre-seeded snapshot; instant CI readiness. |
| **Test & Agent Isolation** | Shared mutable state, slow `TRUNCATE` scripts, or flaky `sleep 5` retries between tests. | **`0.45 ms` branch-per-test** (`EPHEMERAL` mode): 1,000 parallel unit/integration tests or 20 coding agents run simultaneously with zero collision. |
| **Cross-Store Atomicity in Tests** | Impossible to roll back Postgres + Redis + Mongo + Kafka together after a test fails. | Single ACID MVCC snapshot rolls back or forks **every protocol simultaneously** in one `0.45 ms` operation. |
| **Emulation Trust & Honesty** | Ad-hoc mocks (LocalStack, pg-mem, mongomock) silently diverge from prod and create false-green CI runs. | Published, TCK-verified **Cross-Protocol Fidelity Certification Matrix** + `--strict-fidelity` + selective container passthrough. |

---

## 3. Formal Specification

### 3.1 Declarative `dbstack.yaml` Schema (`oads.polyspec/v0.1`)

```yaml
apiVersion: oads.polyspec/v0.1
kind: DataTwinStack
metadata:
  name: "acme-checkout-twin"
  source_compose: "./docker-compose.yml"
runtime:
  target_tier: "auto"                # auto | nano | lite | full | hybrid-passthrough
  boot_timeout_ms: 500
  strict_fidelity: "L2"              # Fail fast if any required protocol is below L2 (or passthrough)
  branching:
    mode: "EPHEMERAL"
    branch_per_test: true
    default_ttl: "10m"
services:
  primary_pg:
    protocol: "postgresql"
    compat_version: "17"
    listen: "127.0.0.1:5432"
    database: "orders"
    migrations: ["./db/pg/migrations/*.sql"]
    seed: "./db/pg/seed.parquet"
    fidelity_required: "L3"
  legacy_mysql:
    protocol: "mysql"
    compat_version: "8.4"
    listen: "127.0.0.1:3306"
    database: "catalog"
    migrations: ["./db/mysql/schema.sql"]
    fidelity_required: "L2"
  erp_oracle:
    protocol: "oracle"
    compat_version: "23ai"
    listen: "127.0.0.1:1521"
    service_name: "FREEPDB1"
    fidelity_required: "L2"          # Auto-selects Lite/Full or passthrough container if on Nano
  session_cache:
    protocol: "redis"
    compat_version: "7.2"
    listen: "127.0.0.1:6379"
    fidelity_required: "L2"          # Auto-selects Full or passthrough container if on Nano/Lite
  vec_search:
    protocol: "pinecone-http"
    listen: "127.0.0.1:8081"
    dimensions: 1536
    metric: "cosine"
    fidelity_required: "L2"
  doc_store:
    protocol: "mongodb"
    listen: "127.0.0.1:27017"
    fidelity_required: "L2"
  event_bus:
    protocol: "kafka"
    listen: "127.0.0.1:9092"
    topics: ["orders.created", "payments.settled"]
    fidelity_required: "L2"
  blob_store:
    protocol: "s3-http"
    listen: "127.0.0.1:9000"
    buckets: ["invoices-pdf"]
    fidelity_required: "L2"
  warehouse:
    protocol: "snowflake-sql"
    listen: "127.0.0.1:8084"
    fidelity_required: "L1"
```

### 3.2 `polyspec --from-compose` Compiler Mapping Rules

`polyspec --from-compose docker-compose.yml` parses Compose v2/v3 service definitions, inspects container image identifiers (`postgres:*`, `mysql:*`, `gvenzl/oracle-free:*`, `redis:*`, `mongo:*`, `confluentinc/cp-kafka:*`, `minio/minio:*`, `qdrant/*`, `neo4j:*`), extracts `ports`, `environment` (DB name/credentials), `volumes` (init SQL scripts), and emits:
1. A clean, human-editable **`dbstack.yaml`** file,
2. A **Tier & Fidelity Report** declaring which services collapse natively into the active engine (`Nano`, `Lite`, or `Full`) and which (if any, e.g., an exotic custom service or Oracle/Kafka on Nano-only mode) either upgrade the target tier or remain in **hybrid passthrough** so zero tests silently break.

### 3.3 Published Cross-Protocol Fidelity Certification Matrix

PolySpec strictly classifies protocol fidelity into four audited tiers, never blurring **SHIPPED TODAY** vs. **2027 RFC / Commercial Edition**:

- **`L3 — Wire + Semantic Certified`:** Native wire protocol, ACID transactions, standard driver suite passes (`psycopg3`/`pgx`/`JDBC`/`mysql2`/`oracledb`), deterministic DDL/DML parity.
- **`L2 — Core API / SQL Certified`:** Native wire listener + core CRUD/index/query operations certified against TCK; documented edge-case exclusions surfaced by `polyspec fidelity`.
- **`L1 — Adapter / Proxy Emulated`:** Translated via `polyspec` / `HeliosProxy` gateway onto underlying ACID tables/vectors.
- **`PT — Hybrid Passthrough`:** Service runs in its original Docker container automatically wired into the same `polyspec` control plane when native fidelity is below `fidelity_required`.

| Protocol / Engine | **HeliosDB-Nano** (`Apache-2.0`, ~71 MB) | **HeliosDB-Lite** (Commercial `HeliosCore`, ~60 MB) | **HeliosDB-Full** (Commercial 20-Protocol, ~31 MB+) | Status Classification |
|---|---|---|---|---|
| **PostgreSQL Wire (`v3.0`)** | **`L3`** (SHIPPED TODAY) | **`L3`** | **`L3`** | **SHIPPED TODAY** (`Nano v5.3.1`) |
| **MySQL Wire** | **`L2/L3`** (SHIPPED TODAY) | **`L3`** | **`L3`** | **SHIPPED TODAY** (`Nano v5.3.1`) |
| **SQLite / HTTP REST / Auth / Realtime** | **`L3`** (SHIPPED TODAY) | **`L3`** | **`L3`** | **SHIPPED TODAY** (`Nano v5.3.1`) |
| **Vector (`Pinecone`/`Qdrant`/`pgvector` API)** | **`L2`** native `0 B`-RAM PQ + `L1` Pinecone HTTP shim | **`L3`** (`16× PQ` + NVMe SIMD) | **`L3`** (10-modality + GPU fusion) | Core PQ **SHIPPED TODAY**; Pinecone HTTP shim `v0.1 RFC` |
| **Full-Text Search (BM25 / Elastic-like)** | **`L2`** native BM25 (SHIPPED TODAY) | **`L3`** (BM25 + SMFI + FSST) | **`L3`** (BM25 + RRF) | Core BM25 **SHIPPED TODAY**; REST shim `v0.1 RFC` |
| **Graph (`Neo4j` Bolt / ISO `GQL`)** | **`L1`** (AST code-graph + SQL walks shipped) | **`L2`** (SQL BFS/Dijkstra/A*) | **`L3`** (Native Bolt + ISO `GQL` `10M+`-node) | AST graph **SHIPPED TODAY**; Bolt/GQL in `Full` |
| **Oracle (`TNS` / `PL-SQL`)** | `PT` (passthrough) | **`L3`** (Native `HeliosCore` Oracle compat) | **`L3`** | Native in **`Lite` & `Full`** |
| **Redis (`RESP2`/`RESP3`)** | `L1` (HTTP/KV shim) or `PT` | `L1` (`KVSQL`) or `PT` | **`L3`** (Native `RESP` wire) | Native in **`Full`** |
| **MongoDB Wire / Kafka / S3 / Snowflake / Iceberg** | `PT` (passthrough) | `PT` (passthrough) | **`L2/L3`** (Native 20-protocol ACID store) | Native in **`Full`** |

### 3.4 Control-Plane HTTP & MCP JSON-RPC Protocol

- `POST /v1/polyspec/up` — Boot single-binary twin from `dbstack.yaml` (target `~80 ms` cold start)
- `POST /v1/polyspec/branches` — Create `0.45 ms` cross-protocol test branch (`{ "test_id": "test_checkout_refund", "mode": "EPHEMERAL" }`), returning connection strings/branch routing headers for all active protocols
- `DELETE /v1/polyspec/branches/{id}` — Instant `O(1)` cleanup after test completion
- `GET /v1/polyspec/fidelity` — Returns machine-readable JSON fidelity scorecard for every service in `dbstack.yaml`
- **MCP JSON-RPC 2.0 Tools:** `polyspec/up`, `polyspec/branch_test`, `polyspec/reset_test`, `polyspec/fidelity_report`, `polyspec/diff_stack`

### 3.5 Core Data Structures & Compilation Flow

```rust
pub struct DbStackSpec {
    pub api_version: String,            // "oads.polyspec/v0.1"
    pub name: String,
    pub target_tier: RuntimeTier,       // Auto | Nano | Lite | Full | HybridPassthrough
    pub strict_fidelity: FidelityLevel, // L1 | L2 | L3
    pub services: Vec<ServiceTwinSpec>,
}

pub struct TestBranchLease {
    pub lease_id: [u8; 16],
    pub test_name: String,
    pub branch_name: String,            // Unified branch across ALL protocols in stack
    pub protocol_endpoints: Vec<(String, String)>, // e.g., ("postgresql", "postgres://.../?options=-c%20branch=t1")
    pub created_us: u64,
}
```

```mermaid
flowchart LR
    DC["Legacy docker-compose.yml\n9 Containers · 16 GB RAM · 90s Boot\nPG + MySQL + Oracle + Redis + Mongo + Kafka + S3 + Snowflake + Pinecone"]
    COMP["polyspec --from-compose\nGenerates dbstack.yaml + Fidelity Scorecard"]
    TWIN["1 Single ~50 MB ACID Binary\n~80 ms Cold Boot · Unified MVCC Store\nNano / Lite / Full"]
    BR["0.45 ms Branch-Per-Test\npytest · vitest · Go test · 20 AI Coding Agents"]
    PT["Optional Hybrid Passthrough\nOnly for Uncertified Custom Services"]

    DC --> COMP
    COMP --> TWIN
    COMP -.->|"Only if fidelity < strict_fidelity"| PT
    TWIN --> BR
```

---

## 4. 60-Second Drop-In Adapter (`polyspec`)

Developers can replace heavy local and CI database Compose stacks in 60 seconds—without rewriting a single SQL query, ORM model, or test file:

### 60-Second CLI Quickstart

```bash
# 1. Install Apache-2.0 polyspec CLI
curl -fsSL https://get.openagentdata.org/polyspec | sh

# 2. Compile your existing 16 GB docker-compose.yml into dbstack.yaml
polyspec --from-compose ./docker-compose.yml --out ./dbstack.yaml

# 3. Inspect exact Cross-Protocol Fidelity Certification Matrix before running
polyspec fidelity ./dbstack.yaml

# 4. Boot the entire stack in ~80 ms inside 1 single container (with hybrid passthrough if needed)
polyspec up ./dbstack.yaml

# 5. Run pytest / vitest / cargo test with automatic 0.45 ms branch-per-test isolation!
polyspec exec --branch-per-test -- pytest -n 32
```

### How It Works Alongside Existing PostgreSQL, MySQL & Oracle Production Systems

- **Zero Production Migration Required:** `polyspec` targets **local development, CI/CD pipelines, preview environments, and AI coding-agent sandboxes** first. Production can stay on existing PG/MySQL/Oracle while developers enjoy `~80 ms` boot and `0.45 ms` test branches—and `polyspec capture --from-pg / --from-mysql / --from-oracle` refreshes anonymized schemas/seeds straight from staging.
- **Honest Hybrid Passthrough:** If a Compose stack includes a custom proprietary container (or Oracle/Kafka when running solely on free Apache-2.0 Nano), `polyspec` transparently starts only that single passthrough container while collapsing all natively certified protocols into 1 binary—guaranteeing zero false-green surprises.

---

## 5. 1,000× Native Architecture Across HeliosDB Nano, Lite, and Full

| PolySpec Capability | 9-Container `docker-compose.yml` | **HeliosDB-Nano** (`Apache-2.0`, ~71 MB) | **HeliosDB-Lite** (Commercial `HeliosCore`, ~60 MB) | **HeliosDB-Full** (Commercial 20-Protocol, ~31 MB+) |
|---|---|---|---|---|
| **Binary / Image Size & Cold Boot** | `8+ GB` images · `12–16 GB` RAM · `45–180 s` boot | **~71 MB container · `~80 ms` boot** | **~60 MB container · `~80 ms` boot** | **~31 MB+ binary · `~80 ms` boot** |
| **Branch-Per-Test Isolation** | None (`TRUNCATE` / container restart: seconds) | **`~0.45 ms` O(1)** 5-mode CoW branching (`0%` main tax @ 100 live branches — SHIPPED TODAY) | **`<1 ms` multi-TB NVMe-Direct** staging twins + **`0-MB` hibernating PR preview environments** | **`<2 ms` cross-protocol atomic branches** spanning all 20 protocols simultaneously |
| **Native Protocols Collapsed into 1 Binary** | 1 service per container | PG + MySQL + SQLite + HTTP/REST/Auth/Realtime + `0 B`-RAM PQ Vectors + BM25 + AST Graph | Nano stack + **Oracle TNS/PL-SQL** + `16× PQ` + L3 cache + **ZKE** + enforced RLS | **All 20 protocols in 1 ACID binary** (PG, MySQL, Oracle, Redis RESP, Mongo, Kafka, S3, Bolt/ISO GQL, Snowflake SQL, Iceberg, Pinecone/Vector, HTTP/MCP) |
| **Cross-Store Rollback & `SpecTX`/`BranchGym`** | Impossible across independent containers | Native `SpecTX` + `BranchGym` across SQL + Vector + BM25 + Graph | Multi-TB `SpecTX` + `BranchGym` including Oracle PL-SQL | Single-commit atomic rollback & `RACE` across **SQL + Redis + Mongo + Kafka + S3 + Graph** |

### The `1 Container = 1 Engine` Simplification

PolySpec turns the thesis **"replace a broken soup of Pinecone, Postgres, Neo4j, Redis, and YAML with `1 Container = 1 Nano / Lite / Full`"** into an automated CLI command (`polyspec --from-compose`). Start in GitHub Actions and on developer laptops with **1 free Apache-2.0 `HeliosDB-Nano` container**; scale staging and Oracle twins seamlessly to **1 `HeliosDB-Lite` container**; collapse the entire 9-service enterprise polyglot data plane (PG+MySQL+Oracle+Redis+Mongo+Kafka+S3+Snowflake+Pinecone) into **1 `HeliosDB-Full` ACID engine** with zero test-code changes.

---

## 6. Security Model, Failure Modes & Conformance Test Matrix (TCK)

### Security Model

1. **No Production Secrets in `dbstack.yaml`:** `polyspec --from-compose` automatically strips plaintext passwords/API tokens from Compose files and substitutes ephemeral, deterministic local-twin credentials (`polyspec_dev_only_*`), failing linting if live cloud credentials or non-loopback production endpoints are detected.
2. **Loopback-Only Default Binding:** All emulated listeners bind strictly to `127.0.0.1` unless `--bind-all` is explicitly supplied with TLS enabled, preventing accidental LAN exposure of dev/CI twins.
3. **Production Capture Anonymization:** `polyspec capture` applies deterministic PII masking (integrating with `OADS-009 GhostBranch`) before writing seed Parquet/snapshot files, ensuring CI runners and coding-agent sandboxes never touch raw customer PII.
4. **Anti-False-Green Fidelity Guardrails (`--strict-fidelity`):** Silent emulation divergence is treated as a **correctness and security defect**. Any SQL dialect feature, isolation level, or protocol command below the declared `fidelity_required` tier raises an explicit `SQLSTATE PS001 UNSUPPORTED_FIDELITY` error rather than silently returning a fake success.
5. **Ephemeral Branch Resource Caps:** CI workers running 64 parallel test branches enforce per-branch `max_delta_mb` and `default_ttl` limits to prevent runaway integration tests from OOM-killing the CI runner.

### Failure Modes

| Failure Mode | Trigger | Required Protocol Behavior |
|---|---|---|
| **Unsupported Dialect Feature in CI** | App relies on an obscure PG extension (e.g., `PostGIS` custom C binary) or Oracle feature below `strict_fidelity`. | `polyspec fidelity` flags the gap pre-boot; runtime returns `PS001` or automatically delegates that single service to **hybrid passthrough** container mode. |
| **Port Collision on Developer Laptop** | Local Postgres already listens on `127.0.0.1:5432`. | `polyspec up --auto-port` allocates ephemeral ports and exports rewritten `DATABASE_URL` / `REDIS_URL` / `S3_ENDPOINT` environment variables into `polyspec exec`. |
| **Seed Migration Drift** | Upstream `docker-compose.yml` adds a new migration or Kafka topic. | `polyspec` hashes `docker-compose.yml` + migration files into a content-addressed snapshot cache key; cache invalidates automatically on any change and rebuilds cleanly. |
| **Orphaned Test Branches in Parallel CI** | Test process terminates abruptly (`SIGKILL`). | `EPHEMERAL` TTL lease reclaims leaked branches automatically in O(1) time. |

### Conformance Test Matrix (`oads-tck --suite OADS-006`)

| Test ID | Verification Target | Required Pass Criteria |
|---|---|---|
| `OADS-006-TCK-01` | Compose-to-`dbstack.yaml` Compiler | Parses reference 9-service `docker-compose.yml` cleanly with zero leaked secrets and accurate port/seed bindings. |
| `OADS-006-TCK-02` | Cold Boot SLO | Single-binary twin boots from pre-seeded snapshot and passes health checks across all active protocols in `<250 ms` (`~80 ms` target on Nano/Lite/Full). |
| `OADS-006-TCK-03` | `0.45 ms` Branch-Per-Test Isolation | 64 concurrent `pytest` workers mutating the same PKs across SQL + Vector + Graph observe 100% isolation and 0 flaky failures. |
| `OADS-006-TCK-04` | Strict Fidelity Honesty | Requesting an uncertified protocol at `strict_fidelity: L3` either routes to hybrid passthrough or fails fast with `PS001`—never silently fakes `OK`. |
| `OADS-006-TCK-05` | Native Driver Compatibility | Official language drivers (`psycopg3`, `pgx`, `mysql2`, `node-postgres`, plus `oracledb`/`redis-py`/`pymongo` on Lite/Full) connect without custom SDKs. |
| `OADS-006-TCK-06` | Cross-Protocol Atomic Rollback | On multi-protocol twins (Full), aborting a test branch atomically reverts SQL + Redis + Mongo + S3 + Vector writes simultaneously. |
| `OADS-006-TCK-07` | Snapshot Cache Invalidation | Editing any SQL migration file deterministically invalidates cached snapshot and re-applies cleanly on next `polyspec up`. |

---

## 7. Day-1 Viral Launch Plan

- **Show HN Hook:** *"Show HN: PolySpec (Apache-2.0) — Compile a 16 GB 9-container `docker-compose.yml` (PG+MySQL+Oracle+Redis+Mongo+Kafka+S3+Pinecone) into 1 ~50 MB ACID binary that boots in 80 ms with 0.45 ms branch-per-test."*
- **60-Second Reproducible Demo (`demo_16gb_compose_to_50mb.sh`):**
  1. Split-screen stopwatch terminal: Left side runs `docker compose up` on a realistic 9-container enterprise app (`15.8 GB` RAM, `114 seconds` to green, 1 serial test run).
  2. Right side runs `polyspec --from-compose docker-compose.yml && polyspec up && polyspec exec --branch-per-test -- pytest -n 32` (**`82 ms` boot, `118 MB` RAM, 32 parallel test workers each getting a `0.45 ms` clean branch, finishing the entire test suite before Docker Compose finishes pulling Postgres!**).
  3. Publish the live, auto-updated **Cross-Protocol Fidelity Certification Matrix** dashboard on GitHub Pages so HN engineers immediately trust the honesty of every green vs. passthrough cell.
- **Target Communities:** Hacker News, r/devops, r/docker, r/programming, GitHub Actions / CI speed optimization communities, Testcontainers users, Claude Code / Cursor / Devin sandbox engineering teams.
- **Funnel to Nano / Lite / Full:**
  - **Step 1 (Instant Dev/CI Relief):** Teams run `polyspec --from-compose` with free Apache-2.0 **`HeliosDB-Nano`** to cut CI minutes by 10× and let AI coding agents spin up isolated local branches in `0.45 ms`.
  - **Step 2 (Oracle & Multi-TB Preview Environments):** Enterprises needing Oracle TNS/PL-SQL CI twins and `0-MB` hibernating multi-TB GitHub PR preview DBs graduate to **`HeliosDB-Lite`**.
  - **Step 3 (Full 20-Protocol Collapse):** Polyglot enterprises running Postgres + Oracle + Redis + Mongo + Kafka + S3 + Snowflake + Pinecone collapse their entire dev, staging, and sovereign production stack into **`HeliosDB-Full`**.

---

## 8. Zenodo Citation & Attribution Block

**Attribution:** Authored and maintained by **HeliosDB Research & Engineering (`HeliosDatabase`, `support@heliosdb.com`)**. Reference native engine: **Powered by HeliosDB**.

**Zenodo Defensive Publication Plan:**
- Included in **DOI #0 — Omnibus Master Whitepaper** (*Open Agent-Data Standards `OADS-001`–`OADS-020`*, target upload: Dec 2026, `10.5281/zenodo.XXXXXXX` [pending]).
- Scheduled for **Dedicated DOI #6** (*PolySpec (`OADS-006`): Declarative `dbstack.yaml` Specification for Single-Binary Multi-Protocol ACID Data Twins*, Wave 1C, Mar 2027, `10.5281/zenodo.YYYYYYY` [pending]).

```bibtex
@techreport{heliosdb_oads006_polyspec_2026,
  title       = {{OADS-006: PolySpec (dbstack.yaml) --- Declarative Single-Binary Multi-Database Data-Twin Specification}},
  author      = {{HeliosDB Research \& Engineering}},
  institution = {HeliosDatabase},
  year        = {2026},
  month       = dec,
  type        = {Open Standard RFC v0.1},
  number      = {OADS-006},
  doi         = {10.5281/zenodo.XXXXXXX},
  url         = {https://github.com/HeliosDatabase/polyspec},
  note        = {Powered by HeliosDB. Specification licensed under CC-BY-4.0; reference CLI and Compose compiler under Apache-2.0.}
}
```
