# OADS-018: SemanticSQL — Sub-Millisecond Write-Time Semantic Relational Integrity & Auto-Embedding Inside ACID Transactions

> **Claims Discipline:**  
> - **SHIPPED TODAY:** `HeliosDB-Nano v5.3.1` (`0 B`-RAM persistent PQ-HNSW + `f32` HNSW, SMFI ZoneMaps, BM25, AST code-graph, `0.45 ms` 5-mode branching, `8.25×` PG 18.4 / `14.93×` PG 19.0 durable OLTP, PG/MySQL/HTTP/MCP wire) and `HeliosProxy v3.1.0` (programmable wire interception & WASM plugin data-plane).  
> - **THIS DOCUMENT (`OADS-018`):** **v0.1 Draft Open RFC** on the **Wave 3 (Q4 2027+)** roadmap. Published openly for community review and defensive prior-art attribution; not yet shipped as native DDL constraints.

---

## 1. RFC Metadata Header

| Field | Value |
|---|---|
| **RFC ID** | `OADS-018` |
| **Standard Name** | **SemanticSQL** (Write-Time Semantic Relational Integrity Standard) |
| **Reference CLI / Preprocessor** | `semanticsql` (vendor-neutral, zero `-DB` suffix) |
| **Status** | `v0.1 Draft RFC` — **Wave 3 (Q4 2027+ Roadmap)** |
| **License** | Specification: `CC-BY-4.0` · Reference Tool & Schemas: `Apache-2.0` |
| **Repositories** | RFC & TCK: `HeliosDatabase/open-agent-data-standards` · Reference Tool: Shared Public Workspace `HeliosDatabase/agent-data-tools` (`crates/semanticsql`) |
| **Zenodo Plan** | Protected in **Omnibus DOI (#0)** (`00-OMNIBUS-OPEN-AGENT-DATA-STANDARDS-WHITEPAPER`); eligible for standalone follow-on DOI at Wave 3 release |
| **Authors** | HeliosDB Research & Engineering (`HeliosDatabase`, `support@heliosdb.com`) |
| **Reference Engine** | Powered by HeliosDB (`Nano`, `Lite`, `Full`) |

---

## 2. Abstract & Unowned Market Vacuum (Before vs. After)

Relational databases enforce lexical integrity (`UNIQUE`, `CHECK`, `FOREIGN KEY`, `JOIN ON =`) in microseconds inside ACID transactions—but remain completely blind to **meaning**. Conversely, existing "AI SQL" frameworks (e.g., LOTUS, Snowflake Cortex, BigQuery AI) invoke slow, expensive, non-deterministic external LLM APIs at *read time* (`500 ms–5,000 ms` per row, \$0.01+ per query), making them unusable for OLTP write-path data integrity.

As a result, AI-powered SaaS apps and autonomous agent memory stores drown in:
- **Semantic Duplicate Pollution:** Agents insert `"Customer requested refund for duplicate charge"` and `"User asked for money back due to double billing"` as two separate tickets/memories because `UNIQUE(title)` only checks exact bytes.
- **Unenforced Policy Boundaries:** Sensitive PII descriptions, off-policy instructions, or prohibited entity categories slip into tables unless slow application middleware calls an LLM before every write.
- **Brittle External Embedding Pipelines:** Teams maintain async Celery/Kafka jobs to generate vectors after `COMMIT`, causing permanent embedding drift when rows are updated or rolled back.

**SemanticSQL (`OADS-018`)** introduces **sub-millisecond, zero-LLM-call semantic relational integrity directly inside ACID transactions**, defining four portable SQL extensions:
1. **`SEMANTIC UNIQUE (emb) THRESHOLD 0.94`:** Atomic write-time semantic deduplication with phantom-safe concurrency control.
2. **`CHECK (NOT SEMANTIC_MATCH(...))`:** Write-time policy/safety/taxonomy enforcement in microseconds.
3. **`JOIN ... ON SEMANTIC(a, b) > 0.88`:** Relational-semantic fuzzy join with index pushdown and `TOP_K` cardinality control.
4. **`GENERATED ALWAYS AS (EMBED(col, 'local:...')) STORED`:** Deterministic in-engine local embedding generation inside the same ACID transaction as the row mutation.

### Before vs. After SemanticSQL

| Dimension | Before SemanticSQL (Async Embedding Pipelines + LLM Read Checks) | After SemanticSQL (`OADS-018` Standard) |
|---|---|---|
| **Duplicate Prevention** | `UNIQUE(text)` misses paraphrases; async dedup batch jobs run hours later | **`SEMANTIC UNIQUE (emb) THRESHOLD 0.94`** blocks near-duplicates atomically at `INSERT`/`UPDATE` in `<1 ms` |
| **Policy & Guardrail Checks** | Fragile app middleware or `800 ms` LLM judge calls | **`CHECK (NOT SEMANTIC_MATCH(...))`** enforces semantic constraints inside ACID `COMMIT` with **zero LLM calls** |
| **Cross-Table Entity Linking** | Manual Python retrieval loops stitching two SQL tables | Declarative **`JOIN ... ON SEMANTIC(a.emb, b.emb) > 0.88`** with PQ-HNSW + SMFI pushdown |
| **Embedding Freshness** | Out-of-band Kafka/worker lag; stale vectors after `UPDATE`/`ROLLBACK` | **`GENERATED ALWAYS AS (EMBED(col, 'local:...')) STORED`** — always transactionally consistent |
| **Concurrent Race Safety** | Two parallel inserts bypass app-level similarity checks | **Voronoi / Semantic Bucket Locking** guarantees `SERIALIZABLE` semantic uniqueness |

---

## 3. Formal Specification

### 3.1 SQL / DDL Grammar (EBNF)

```ebnf
generated_embed  ::= ident "VECTOR" "(" int_lit ")"
                     "GENERATED" "ALWAYS" "AS"
                     "(" "EMBED" "(" expr "," string_lit ["," embed_opt]* ")" ")"
                     "STORED"

embed_opt        ::= "NORMALIZE" ("TRUE" | "FALSE")
                   | "QUANTIZE" ("NONE" | "PQ16" | "SQ8" | "BINARY")

sem_unique_ddl   ::= ["CONSTRAINT" ident]
                     "SEMANTIC" "UNIQUE" "(" ident ")"
                     "THRESHOLD" float_lit
                     ["METRIC" ("COSINE" | "DOT" | "L2")]
                     ["SCOPE" "(" ident ("," ident)* ")"]
                     ["ON" "CONFLICT" ("REJECT" | "MERGE_UPDATE" | "LINK_CANONICAL")]

sem_check_ddl    ::= ["CONSTRAINT" ident]
                     "CHECK" "(" ["NOT"] sem_pred ")"

sem_pred         ::= "SEMANTIC_MATCH" "(" expr "," expr "," float_lit ")"
                   | "SEMANTIC_IN" "(" expr "," string_lit "," float_lit ")"

sem_join_clause  ::= ["LEFT" | "INNER"] "JOIN" table_ref
                     "ON" "SEMANTIC" "(" expr "," expr ")" (">" | ">=") float_lit
                     ["TOP_K" int_lit]
                     ["AND" sql_boolean_expr]
```

#### Concrete SQL Example

```sql
CREATE TABLE agent_memories (
    memory_id   BIGINT PRIMARY KEY,
    tenant_id   UUID NOT NULL,
    category    TEXT NOT NULL,
    content     TEXT NOT NULL,
    content_emb VECTOR(384) GENERATED ALWAYS AS (
        EMBED(content, 'local:bge-small-en-v1.5-int8', NORMALIZE TRUE, QUANTIZE PQ16)
    ) STORED,

    -- Block near-duplicate memories per tenant atomically inside ACID INSERT/UPDATE
    CONSTRAINT uq_mem_semantic
        SEMANTIC UNIQUE (content_emb)
        THRESHOLD 0.94
        METRIC COSINE
        SCOPE (tenant_id)
        ON CONFLICT REJECT,

    -- Zero-LLM write-time safety guardrail against credential/PII storage
    CONSTRAINT chk_no_secret_leak
        CHECK (NOT SEMANTIC_MATCH(content_emb, POLICY_CENTROID('secrets_and_credentials'), 0.86))
);

-- Declarative relational-semantic join with HNSW + SMFI predicate pushdown
SELECT t.ticket_id, k.article_id, SEMANTIC_SCORE(t.issue_emb, k.body_emb) AS match_score
FROM support_tickets t
INNER JOIN kb_articles k
    ON SEMANTIC(t.issue_emb, k.body_emb) > 0.88 TOP_K 3
   AND t.tenant_id = k.tenant_id
WHERE t.status = 'OPEN';
```

### 3.2 Wire / Error / MCP Protocol Specification

When a `SEMANTIC UNIQUE` or `CHECK (NOT SEMANTIC_MATCH(...))` constraint aborts a transaction, compliant engines and `semanticsql` proxies return standard SQLSTATE diagnostics with structured semantic violation payloads:
- `SQLSTATE 23505` (`unique_violation`) extended with `OADS_CONSTRAINT_KIND = 'SEMANTIC_UNIQUE'`, `CONFLICTING_PK`, `OBSERVED_SIMILARITY` (e.g., `0.962`), and `THRESHOLD` (`0.940`).
- `SQLSTATE 23514` (`check_violation`) extended with `OADS_CONSTRAINT_KIND = 'SEMANTIC_CHECK'`, `MATCHED_POLICY`, and `OBSERVED_SIMILARITY`.
- **MCP Introspection (`semanticsql.describe_constraints`):** Exposes active `SEMANTIC UNIQUE`, `CHECK`, and `EMBED` model digests so AI coding agents respect semantic invariants automatically.

### 3.3 Core Data Structures & Algorithms

```rust
/// Compiled semantic constraint catalog entry (zero heap alloc on hot path)
pub struct SemanticConstraintMeta {
    pub constraint_id: u64,
    pub kind: SemanticConstraintKind, // Unique | CheckNotMatch | CheckInSet
    pub column_id: u16,
    pub scope_column_ids: [u16; 4],   // Optional partition columns (e.g. tenant_id)
    pub threshold_f32: f32,           // e.g., 0.94
    pub metric: DistanceMetric,       // Cosine | Dot | L2
    pub hnsw_index_id: u64,           // Persistent PQ-HNSW + SMFI backing index
    pub policy_centroid_set_id: u64,  // Precomputed quantized policy anchor vectors
    pub conflict_action: ConflictAction,
}

/// Coarse Voronoi cell lock key preventing concurrent semantic-duplicate phantoms
#[repr(C)]
pub struct SemanticCellLockKey {
    pub index_id: u64,
    pub scope_hash: u64,              // XXH3-64 of SCOPE columns (e.g. tenant_id)
    pub ivf_centroid_id: u32,         // Nearest coarse centroid(s) within margin delta
}
```

#### Algorithm 1: Phantom-Safe `SEMANTIC UNIQUE` Enforcement Inside ACID `INSERT`/`UPDATE`

A naive read-then-insert HNSW check fails under concurrency: Transactions $T_1$ and $T_2$ inserting near-identical vectors $\mathbf{v}_1, \mathbf{v}_2$ ($\cos(\mathbf{v}_1, \mathbf{v}_2) = 0.97$) simultaneously would neither see the other before committing. SemanticSQL solves this via **Multi-Probe Voronoi Cell Locking**:
1. **Local Deterministic `EMBED()`:** Compute normalized vector $\mathbf{v}$ and PQ code $\mathbf{q}$ in-process via quantized ONNX/GGUF local model (batch-vectorized SIMD, `<0.6 ms` for short text on CPU; cached by `BLAKE3(text || model_digest)`).
2. **Acquire Coarse Cell Locks:** Identify coarse IVF/Voronoi centroids $\mathcal{C}(\mathbf{v}, \tau)$ whose boundary hyperplane lies within angular margin $\arccos(\tau)$ of $\mathbf{v}$ (typically 1–3 centroids for $\tau \ge 0.90$). Acquire lightweight **ordered** semantic-cell locks on `(index_id, scope_hash, c)` in ascending `c` order (deadlock-free!).
3. **Two-Phase Exact-Verified ANN Probe:**
   - **Phase 1 (SMFI + PQ-HNSW Filter):** Scan scoped PQ-HNSW neighborhood (`ef_search = 32`) using SIMD asymmetric distance computation (ADC) with a conservative lower-bound margin $\tau - \delta_{\text{PQ}}$.
   - **Phase 2 (Exact Rerank):** For any candidate passing Phase 1 (typically 0–4 rows), verify exact cosine similarity against full `f32`/`f16` vector (or uncommitted write-set buffer in the same Voronoi cell).
4. **Commit or Reject:** If any visible or locked candidate has $\text{sim}(\mathbf{v}, \mathbf{u}) \ge \tau$, trigger `ON CONFLICT` (`REJECT` with `SQLSTATE 23505` + `CONFLICTING_PK`, or `MERGE_UPDATE`). Otherwise insert into table + persistent PQ-HNSW and release semantic-cell locks on `COMMIT`.

#### Algorithm 2: `JOIN ... ON SEMANTIC(a, b) > τ TOP_K k` Physical Operator

1. **Cost-Based Side Selection:** Pick smaller/filtered outer relation $R$ (after SMFI ZoneMap & relational predicate pushdown) and indexed inner relation $S$.
2. **Scoped Batch PQ-HNSW Probe:** Stream outer vectors in SIMD batches of 64, probing $S$'s persistent PQ-HNSW index filtered by relational join predicates (`t.tenant_id = k.tenant_id`).
3. **Adaptive Cutoff:** Prune early once similarity drops below $\tau$ or `TOP_K` exact-reranked matches per outer tuple are satisfied.

---

## 4. 60-Second Drop-In Adapter (`semanticsql`)

Teams on **PostgreSQL (`pgvector`), MySQL 9 (`VECTOR`), or Oracle 23ai/26ai (`VECTOR`)** can adopt SemanticSQL in 60 seconds using the Apache-2.0 `semanticsql` CLI & wire preprocessor.

### 60-Second Quickstart

```bash
# 1. Install vendor-neutral CLI & proxy
cargo install semanticsql   # or: docker run -p 5442:5442 ghcr.io/heliosdatabase/semanticsql

# 2. Compile SemanticSQL DDL into PG/MySQL/Oracle migration + start wire proxy
semanticsql compile --dialect postgres schema.sem.sql -o migration_001.sql
semanticsql proxy \
  --upstream "postgres://app:pass@prod-pg:5432/app" \
  --listen 127.0.0.1:5442 \
  --local-model bge-small-en-v1.5-int8

# 3. Run standard SQL with SEMANTIC UNIQUE & SEMANTIC JOIN transparently
psql "postgres://app:pass@127.0.0.1:5442/app" -f demo_inserts.sql
```

### Proxy / Preprocessor Emulation Mechanics & Honest Performance Cliff

| SemanticSQL Feature | Emulation Over PG / MySQL / Oracle (`semanticsql`) | Trade-Off / Performance Cliff |
|---|---|---|
| **`GENERATED ... EMBED()`** | Proxy intercepts `INSERT`/`UPDATE`, computes local ONNX vector, injects `VECTOR` column value | Works cleanly on day 1; bypassed if non-proxy clients write directly unless enforced via DB trigger |
| **`SEMANTIC UNIQUE`** | Emulated via advisory lock (`pg_advisory_xact_lock(scope_hash)`) + `pgvector` HNSW top-1 query before `INSERT` | Coarse table/tenant lock serializes concurrent writes (`10×–50×` throughput drop) and adds `3–12 ms` per write |
| **`CHECK (NOT SEMANTIC_MATCH)`** | Compiled into `BEFORE INSERT/UPDATE` SQL trigger comparing cosine distance against policy anchor table | Extra trigger overhead; no SIMD NVMe pushdown for large policy banks |
| **`JOIN ... ON SEMANTIC`** | Rewritten into `LATERAL` top-$k$ `ORDER BY a.emb <=> b.emb LIMIT k` subquery | Planner struggles with combined relational+vector selectivity; high RAM pressure holding full `f32` HNSW |

---

## 5. 1,000× Native Architecture Across HeliosDB Nano, Lite, and Full

### Native Feature Matrix

| Capability | **HeliosDB-Nano** (`Apache-2.0`, Single-Binary) | **HeliosDB-Lite** (`Commercial HeliosCore`) | **HeliosDB-Full** (`Commercial Sovereign Distributed`) |
|---|---|---|---|
| **Vector Index Engine** | Persistent **`0 B`-RAM PQ-HNSW** + `f32` HNSW + **SMFI** ZoneMaps (runs on laptops with zero RAM blowup) | Pure-Rust `HeliosCore` **`O_DIRECT` NVMe SIMD pushdown (`AVX-512`/`NEON`)** + `16× PQ` verification | **10-modality semantic constraints** (text, image, audio, video, code-AST, graph, time-series, tables, 3D, tabular) + **GPU kernel fusion** |
| **Write-Time `SEMANTIC UNIQUE`** | Sub-millisecond persistent PQ-HNSW check + Voronoi cell locks inside ACID commit (`0.45 ms` branch-safe!) | NVMe-Direct billion-scale semantic uniqueness + **ZKE** tenant-isolated indexes + **Oracle TNS/PL-SQL** wire compatibility | Distributed Multi-Raft `"Helios Cubits"` sharded semantic-cell locking + `Wasmtime` custom domain similarity metrics |
| **Local `EMBED()` Execution** | Deterministic quantized CPU ONNX/SIMD runtime embedded in single binary | Pooled hardware-accelerated embedding workers + L3 semantic cache (`HeliosProxy`) deduplicating repeated text | Batched **GPU-resident multi-modal encoders** fused with ingest pipeline + **AMOQO** adaptive quantization |
| **Scale & Governance** | Single-node ACID (`8.25×` PG 18.4 OLTP) | `0-MB` hibernation for 100k multi-tenant semantic schemas | **20 simultaneous protocols** (enforce `SEMANTIC UNIQUE` even when writes arrive via Mongo/Redis/HTTP/SQL!) + PQ audit logs |

### The `1 Container = 1 Engine` Simplification

```mermaid
flowchart LR
    subgraph LEGACY["Legacy Semantic Integrity Stack (5+ Services, Eventual & Racy)"]
        L1["PostgreSQL<br/>(Lexical Only)"]
        L2["Kafka + Celery<br/>(Async Embeddings)"]
        L3["Pinecone / Qdrant<br/>(Out-of-Sync Vectors)"]
        L4["LLM Guardrail API<br/>(500ms+ / High Cost)"]
    end
    subgraph HELIOS["1 Container = 1 HeliosDB Engine (Nano / Lite / Full)"]
        H1["ACID Storage + In-Engine EMBED() + Persistent PQ-HNSW + SMFI<br/>Sub-Millisecond SEMANTIC UNIQUE · CHECK · SEMANTIC JOIN<br/>Zero LLM Calls · Zero Sync Drift"]
    end
    LEGACY ==>|"Zero-rewrite OADS-018 upgrade"| HELIOS
```

---

## 6. Security Model, Failure Modes & Conformance Test Matrix (TCK)

### Security Model
- **Deterministic Pinned Embedding Models:** Every `EMBED(..., 'local:...')` declaration pins an immutable model content digest (`sha256:...`). Silent model upgrades cannot corrupt existing cosine thresholds or bypass `CHECK (NOT SEMANTIC_MATCH(...))` constraints.
- **Adversarial Perturbation Defense:** Pairing lexical/BM25 normalization with normalized semantic centroids and configurable `CONFLICT` quarantine reduces homoglyph/synonym evasion attacks that bypass regex `CHECK` constraints.
- **RLS & Multi-Tenant Scope Enforcement:** `SEMANTIC UNIQUE` and `SEMANTIC JOIN` strictly obey `SCOPE (tenant_id)` and row-level security predicates so an attacker cannot probe another tenant's rows via `SQLSTATE 23505` semantic collision oracles!

### Failure Modes & Recovery Matrix

| Failure Mode | Detection Mechanism | Automated Recovery Guarantee |
|---|---|---|
| **Concurrent Near-Duplicate Race** | Multi-Probe Voronoi Cell Locking | Deterministic serialization on overlapping coarse cells; exactly one tx commits, the second receives `SQLSTATE 23505` |
| **Embedding Model Version Upgrade** | Catalog records `model_digest` per column | Explicit `ALTER TABLE ... REBUILD EMBEDDING` runs online inside a shadow branch (`SpecTX` compatible) before atomic swap |
| **PQ Approximation False Negative** | Conservative Stage-1 margin ($\tau - \delta_{\text{PQ}}$) + exact Stage-2 rerank | Guaranteed zero false-positive rejections and bounded $<10^{-5}$ recall miss rate (configurable to exact IVF fallback) |
| **Transaction Rollback After `EMBED()`** | Vector index delta bound to MVCC transaction WAL | Aborted writes leave zero orphaned vectors in PQ-HNSW |

### Conformance Test Suite (`oads-tck --suite oads-018`)

| Test ID | Target Behavior Verified | Required Pass Tiers |
|---|---|---|
| `SEMSQL-TCK-001` | `GENERATED ALWAYS AS (EMBED(...)) STORED` produces identical normalized vectors across insert, update, and rollback | Adapter (PG/MySQL/Oracle) + Nano + Lite + Full |
| `SEMSQL-TCK-002` | `SEMANTIC UNIQUE` rejects semantic paraphrase (`sim >= 0.94`) with `SQLSTATE 23505` and accepts distinct meaning (`sim < 0.80`) | All tiers |
| `SEMSQL-TCK-003` | Concurrency stress test: 32 parallel writers inserting paraphrased rows produce exactly 1 committed row per cluster | All tiers |
| `SEMSQL-TCK-004` | Tenant isolation: Tenant B inserting identical meaning to Tenant A succeeds when `SCOPE (tenant_id)` is declared (zero cross-tenant oracle) | All tiers |
| `SEMSQL-TCK-005` | `CHECK (NOT SEMANTIC_MATCH(...))` blocks prohibited semantic payloads inside ACID transaction with **0 external network/LLM calls** | All tiers |
| `SEMSQL-TCK-006` | `JOIN ... ON SEMANTIC(a, b) > 0.88 TOP_K 3` matches exact brute-force baseline at $\ge 0.98$ recall | All tiers (`<2 ms` gate on Nano/Lite/Full) |

---

## 7. Day-1 Viral Launch Plan

1. **Flagship 20-Second Visual Hook — *"SQL Constraints Just Learned English (in 0.4 Milliseconds, With Zero LLM Calls)"*:**
   - Show a 4-line SQL DDL snippet:
     `SEMANTIC UNIQUE (content_emb) THRESHOLD 0.94`
   - Run two inserts:
     1. `INSERT INTO tickets (body) VALUES ('My credit card was charged twice for order 91');` → `INSERT 0 1 (0.6 ms)`
     2. `INSERT INTO tickets (body) VALUES ('Duplicate billing on my card for order #91');` → `ERROR 23505: semantic unique violation (similarity=0.961 > 0.940, conflicts with ticket_id=1) (0.4 ms)`
2. **Narrative Wedge (SQL Developers + AI Engineers):**
   - Headline: *"Why are we paying LLMs \$0.01 and waiting 900ms to deduplicate agent memories when PostgreSQL's `UNIQUE` can become `SEMANTIC UNIQUE` in 0.4ms? Meet SemanticSQL (Apache-2.0)."*
   - Instant visual clarity for every backend, Postgres, and AI engineer on Hacker News, Reddit r/PostgreSQL, and X.
3. **Interactive Browser Playground & 60-Sec Postgres Adapter:**
   - Ship an instant WASM/Nano live SQL sandbox + `semanticsql` drop-in proxy for `pgvector` users so anyone can test `SEMANTIC UNIQUE` against their own database in under a minute.

---

## 8. Zenodo Citation & Attribution Block

[![DOI](https://zenodo.org/badge/DOI/10.5281/zenodo.XXXXXXX.svg)](https://doi.org/10.5281/zenodo.XXXXXXX)  
*(Covered under the **OADS Omnibus Master Preprint DOI #0**; standalone Wave 3 DOI reserved upon reference release.)*

```bibtex
@techreport{heliosdb2026oads018,
  author       = {{HeliosDB Research \& Engineering}},
  title        = {{OADS-018: SemanticSQL — Sub-Millisecond Write-Time Semantic Relational Integrity and Deterministic Auto-Embedding Inside ACID Transactions}},
  institution  = {HeliosDatabase},
  year         = {2026},
  month        = dec,
  type         = {Open Standard Draft RFC (v0.1)},
  number       = {OADS-018},
  note         = {Part of the Open Agent-Data Standards (OADS-001 to OADS-020) Omnibus Preprint. Reference implementation: Powered by HeliosDB.},
  doi          = {10.5281/zenodo.XXXXXXX},
  url          = {https://doi.org/10.5281/zenodo.XXXXXXX}
}
```

**Attribution:** Authored by **HeliosDB Research & Engineering** (`HeliosDatabase`, `support@heliosdb.com`).  
**Reference Engine:** **Powered by HeliosDB**. Open specification licensed under `CC-BY-4.0`; reference CLI & proxy (`semanticsql`) licensed under `Apache-2.0`.
