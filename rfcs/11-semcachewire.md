# OADS-011: SemCacheWire — MVCC/RLS-Invalidated L3 Neural Semantic Cache Protocol

## 1. RFC Metadata Header

| Field | Value |
|---|---|
| **RFC ID** | `OADS-011` |
| **Standard Name** | **SemCacheWire** (`TokenWall` — Database-Aware MVCC & RLS-Partitioned L3 Neural Semantic Cache Wire Protocol) |
| **Reference Tool** | `semcache-proxy` (`Apache-2.0`, built on `HeliosProxy` + embedded `HeliosDB-Nano` PQ index) |
| **Status** | **v0.1 Draft RFC** — Open Agent-Data Standards (`OADS`) |
| **Roadmap Wave** | **Wave 2 — Q2–Q3 2027** |
| **Specification License** | `CC-BY-4.0` (Specification Text) · `Apache-2.0` (Grammars, Wire Protocol, Conformance TCK, `semcache-proxy`) |
| **Shared Public Workspace Repo** | `HeliosDatabase/agent-data-tools` (package: `crates/semcache-proxy`) |
| **Zenodo Plan** | **Omnibus DOI (DOI #0 — Christmas 2026 Defensive Publication)**; eligible for standalone DOI upon Wave-2 reference release |
| **Authors** | HeliosDB Research & Engineering (`HeliosDatabase`, `support@heliosdb.com`) |
| **Reference Native Engine** | **Powered by HeliosDB** (Nano · Lite · Full) |

> **Claims Discipline — Shipped Today vs. v0.1 Open RFC:**
> - **SHIPPED TODAY (`HeliosDB-Nano v5.3.1`, `HeliosProxy v3.1.0`):** `Nano v5.3.1` ships persistent `0 B`-RAM PQ-HNSW + `f32` HNSW vectors, BM25, `~0.45 ms` 5-mode branching, and PG + MySQL + HTTP wire; `HeliosProxy v3.1.0` ships programmable WASM wire interception and causal replay; `HeliosDB-Lite` commercial architecture incorporates the L3 Neural Semantic RAG Cache (`380 ms -> 47 ms`, `-68%` compute).
> - **v0.1 OPEN RFC (Wave 2 — Q2–Q3 2027 Roadmap):** The vendor-neutral `SemCacheWire` SQL hint/DDL grammar, RLS-partitioned `K_scope` cache isolation contract, entity-slot verification gate, wire metadata headers (`OADS_SEMCACHE_META`), standalone `semcache-proxy` CDC adapter for PG/MySQL/Oracle, and unified Nano/Lite/Full `OADS-011` traits defined here are Wave-2 (Q2–Q3 2027) open standards.

---

## 2. Abstract & Unowned Market Vacuum (Before vs. After)

### Abstract

**SemCacheWire (`OADS-011`)**—codenamed **`TokenWall`**—standardizes a **database-aware L3 neural semantic cache wire protocol** that sits directly on SQL, vector RAG, and MCP agent query paths. Unlike external Redis/GPTCache semantic caches that fail catastrophically in production, SemCacheWire simultaneously eliminates all three structural flaws of naive semantic caching: **(1) paraphrase cache misses** (via dual-stage canonical AST + partitioned PQ vector matching with entity/slot equivalence checking), **(2) stale vector caches** (via deterministic CDC/WAL or synchronous MVCC commit invalidation tied to table/row dependency graphs), and **(3) cross-tenant RLS data leaks** (via cryptographic `K_scope` partitioning over tenant, role, RLS AST, and branch ID).

### The Unowned Market Vacuum: Before vs. After

AI agents bombard databases and RAG pipelines with thousands of slightly rephrased queries (`"top 5 EMEA accounts at churn risk"` vs. `"which 5 accounts in EMEA are most likely to churn?"`). Teams bolt on Redis or GPTCache—and immediately trigger stale data hallucinations and severe cross-tenant privacy leaks.

| Failure Mode | **BEFORE (2026 Redis / GPTCache Workarounds)** | **AFTER (`OADS-011` SemCacheWire / `TokenWall`)** |
|---|---|---|
| **Paraphrase Cache Misses** | Exact SQL/string hash caches miss `85%+` of agentic NL2SQL & RAG paraphrases. | Dual-stage matcher: `<0.05 ms` canonical AST hash + partitioned PQ cosine similarity (`>= τ`) with **strict entity/numeric slot verification** (prevents `"order #101"` hitting `"order #102"`). |
| **Stale Vector Caches** | Cache relies on blind 5–60 minute TTLs; serves deleted records, old prices, or revoked rows after DB writes. | Every cache entry tracks its **MVCC `valid_from_scn` + covered `(table_id, key_bloom)` dependency set**, invalidated automatically by CDC/WAL (adapter) or **synchronously at `0 ms` on commit** (native HeliosDB). |
| **Cross-Tenant RLS Leaks** | Global embedding index matches Tenant B's prompt to Tenant A's cached answer! | Mandatory **`K_scope = BLAKE3(tenant || roles || rls_ast_hash || branch_id || trust_level)`** partition key makes cross-tenant ANN hits mathematically unreachable. |
| **Branch Pollution** | Cached `main` query leaks into an agent's `SpecTX` / `EPHEMERAL` branch (or vice versa). | `branch_id` is baked directly into `K_scope`; branch mutations invalidate only that branch's cache partition. |
| **Compute & Tail Latency** | Heavy hybrid RAG + SQL + reranker pipelines burn `350–600 ms` P99 and melt DB CPUs. | `HeliosDB-Lite` native L3 RAG Cache compresses P99 latency **`380 ms -> 47 ms`** with **`-68%` compute reduction**. |

---

## 3. Formal Specification: SQL Hints/DDL, Wire Headers & Core Algorithms

### 3.1 Formal EBNF SQL Hint & Administration Grammar

```ebnf
semcache_hint ::=
    "/*+" "SEMCACHE" "(" semcache_opt_list ")" "*/" ;

semcache_opt ::=
    "SIMILARITY" ">=" float_literal
    | "MAX_STALENESS" interval_literal
    | "MODE" ( "STRICT_MVCC" | "BOUNDED_CDC" | "BYPASS" | "REFRESH" )
    | "SLOT_CHECK" ( "STRICT" | "RELAXED" )
    | "TTL" interval_literal
    | "KEY_TEXT" string_literal ;

create_semcache_policy_stmt ::=
    "CREATE" [ "OR" "REPLACE" ] "SEMANTIC" "CACHE" "POLICY" ident
    "ON" ( "TABLES" "(" ident_list ")" | "DATABASE" )
    "WITH" "("
        "EMBEDDING_MODEL" "=" string_literal ","
        "MIN_SIMILARITY" "=" float_literal ","
        "MAX_STALENESS" "=" interval_literal ","
        "INVALIDATION" "=" ( "MVCC_SYNC" | "CDC_WAL" ) ","
        "SLOT_GUARD" "=" ( "STRICT" | "OFF" ) ","
        "MAX_MEMORY" "=" byte_size_literal
    ")" ";" ;

invalidate_semcache_stmt ::=
    "INVALIDATE" "SEMCACHE"
    ( "ALL" | "FOR" "TABLE" qualified_ident [ "KEY" literal_expr ] | "FOR" "BRANCH" string_literal ) ";" ;
```

#### Concrete Example: Strictly Partitioned, Zero-Staleness Hybrid Query

```sql
SELECT /*+ SEMCACHE(
    SIMILARITY >= 0.94,
    MAX_STALENESS '0ms',
    MODE STRICT_MVCC,
    SLOT_CHECK STRICT,
    KEY_TEXT 'Top 5 EMEA accounts at churn risk this quarter'
) */
    a.account_id, a.name, a.arr_usd,
    1.0 - (a.health_vec <=> $q_vec) AS score
FROM crm.accounts a
WHERE a.region = 'EMEA' AND a.quarter = '2027-Q2'
ORDER BY score DESC
LIMIT 5;
```

### 3.2 Core Data Structures & Anti-Collision Slot Guard (`oads-core`)

```rust
/// Cryptographically isolates cache partitions across tenants, roles, RLS, and branches.
#[derive(Clone, Eq, PartialEq, Hash)]
pub struct SemCacheScopeKey(pub [u8; 32]);

impl SemCacheScopeKey {
    pub fn compute(
        tenant_id: &str,
        sorted_roles: &[String],
        rls_predicate_ast_hash: &[u8; 32],
        branch_id: &str,
        schema_epoch: u64,
        trust_clearance: u16,
    ) -> Self { /* BLAKE3 domain-separated hash */ }
}

pub struct SemCacheEntry {
    pub entry_id: u64,
    pub scope_key: SemCacheScopeKey,     // Hard RLS & branch boundary
    pub canonical_sql_hash: [u8; 32],    // L3a exact AST hit
    pub prompt_pq_code: Vec<u8>,         // L3b compact PQ vector (0 B-RAM persistent in Nano)
    pub extracted_slots: Vec<EntitySlot>,// Numbers, UUIDs, dates, quoted literals (Slot Guard!)
    pub dep_tables: Vec<u32>,            // Covered table OIDs
    pub dep_row_bloom: [u64; 4],         // 256-bit predicate/PK bloom for fine-grained invalidation
    pub valid_from_scn: u64,
    pub result_payload_zstd: Vec<u8>,    // Compressed wire rows or RAG context envelope
    pub hit_count: u64,
    pub ttl_expires_at: u64,
}
```

#### The Entity/Numeric Slot Guard Invariant (Stopping False Semantic Collisions)

Embedding cosine similarity alone often assigns `0.97` similarity to `"balance for account #1042"` and `"balance for account #1049"`. `OADS-011` mandates a **Deterministic Slot Guard** whenever `SLOT_CHECK STRICT` is active:
1. Extract structured slots `(type, canonical_value)` from both incoming query/SQL parameters and candidate cached entry: `UUID`, `INT/DECIMAL` literals, `ISO_DATE`, `NEGATION` tokens (`NOT`, `!=`, `EXCLUDE`), and explicit `WHERE` equality bindings.
2. A vector candidate (`sim >= τ`) is accepted as a **`HIT`** **if and only if**:
   - `candidate.scope_key == request.scope_key` (zero RLS/branch bleed),
   - `candidate.valid_from_scn >= max_commit_scn(candidate.dep_tables, request.branch_id)` (zero staleness beyond `MAX_STALENESS`), AND
   - `candidate.extracted_slots == request.extracted_slots` (zero entity/number/negation mismatch).

### 3.3 Wire Protocol Metadata (`PG` / `MySQL` / `HTTP` / `MCP`)

- **HTTP / MCP Headers (`_meta.semcache`):**
  - `X-OADS-SemCache: HIT_EXACT | HIT_SEMANTIC | MISS | BYPASS | EVICTED_STALE | REJECTED_SLOT_GUARD`
  - `X-OADS-SemCache-Similarity: 0.964`
  - `X-OADS-SemCache-SCN: 8820411`
  - `X-OADS-SemCache-Scope: blake3:9a1f...`
  - `X-OADS-SemCache-Saved-Ms: 334`
- **PostgreSQL / MySQL Wire:** Emitted transparently via non-breaking `NoticeResponse` / session status variable (`@oads_semcache_last`) so unmodified SQL drivers (`psycopg`, `pg`, `mysql2`, `JDBC`) benefit immediately with zero client changes.

```mermaid
flowchart LR
    Q["SQL / RAG / MCP Query"] --> SCOPE["1. Compute K_scope\nBLAKE3(tenant|roles|RLS|branch)"]
    SCOPE --> L3A{"2. Exact Canonical\nAST Hash Hit?"}
    L3A -->|"Yes"| MVCC["4. Check MVCC / CDC\nDependency Watermark"]
    L3A -->|"No"| L3B["3. Partitioned PQ-HNSW\nSearch inside K_scope"]
    L3B -->|"sim >= tau"| SLOT{"3b. Slot Guard\n(IDs, Numbers, Negation)"}
    SLOT -->|"Match"| MVCC
    SLOT -->|"Mismatch"| MISS["Execute Upstream /\nStorage Engine"]
    L3B -->|"sim < tau"| MISS
    MVCC -->|"Fresh"| HIT["Return Cached Result\n(47ms P99 · -68% Compute)"]
    MVCC -->|"Stale"| MISS
    MISS --> STORE["Populate K_scope Entry +\nRecord Table/PK Dependencies"]
```

---

## 4. 60-Second Drop-In Adapter (`semcache-proxy` over PostgreSQL, MySQL, and Oracle)

`semcache-proxy` is built directly on **`HeliosProxy v3.1.0`**'s programmable WASM wire pipeline paired with an embedded **`HeliosDB-Nano`** `0 B`-RAM PQ vector store.

### 60-Second Quickstart

```bash
# 1. Start semcache-proxy in front of PostgreSQL with automatic WAL CDC invalidation
semcache-proxy serve \
  --upstream "postgres://app@prod-db.internal:5432/saas" \
  --cdc-wal "postgres://repl@prod-db.internal:5432/saas?replication=database" \
  --listen-pg 127.0.0.1:6433 \
  --listen-http 127.0.0.1:8092 \
  --similarity 0.94 \
  --slot-guard strict \
  --rls-claims-from jwt

# 2. Point existing app / MCP server / LangGraph agent to port 6433 — ZERO app code changes!
DATABASE_URL="postgres://app@127.0.0.1:6433/saas" python agent_runner.py

# 3. Inspect real-time hit rate, latency saved, and staleness evictions
semcache-proxy stats --admin http://127.0.0.1:8092/metrics
```

### Proxy Emulation & Invalidation Mechanics Across Legacy Engines

| Capability | PostgreSQL Adapter | MySQL 8+ Adapter | Oracle 19c/23ai/26ai Adapter | Emulation Trade-off vs. Native HeliosDB |
|---|---|---|---|---|
| **Auto-Invalidation Source** | Logical Replication WAL (`pgoutput` publication) | Row-Based Binlog stream (`BinlogDumpGTID`) | Continuous Query Notification (`CQN`) / LogMiner / GoldenGate CDC | Asynchronous **CDC lag (`5–50 ms`)** means strict `0 ms` read-your-own-writes requires bypassing cache on writer sessions until LSN catches up. |
| **RLS Partition Extraction** | Parses `SET LOCAL` / JWT session claims + inspects `pg_policies` AST | Extracts session tenant variables + proxy-injected RLS rules | Extracts `SYS_CONTEXT` + `DBA_POLICIES` VPD digests | Requires proxy visibility into auth/session state; bypasses cache if opaque `SECURITY DEFINER` procs hide RLS predicates. |
| **Vector Index Footprint** | Embedded `Nano` persistent `0 B`-RAM PQ-HNSW local disk index | Same embedded `Nano` PQ index | Same embedded `Nano` PQ index | Adds 1 extra proxy hop (`~0.5–1.5 ms`) vs. native in-engine cache. |

---

## 5. 1,000× Native Architecture Across HeliosDB Nano, Lite, and Full

### 5.1 Native Edition Comparison Matrix

| Dimension | `semcache-proxy` over PG / MySQL / Oracle | **HeliosDB-Nano** (`Apache-2.0`, Single Binary) | **HeliosDB-Lite** (`Commercial HeliosCore`) | **HeliosDB-Full** (`Commercial Sovereign 20-Protocol`) |
|---|---|---|---|---|
| **Invalidation Consistency** | Asynchronous WAL/Binlog/CQN CDC (`5–50 ms` lag) | **Synchronous MVCC-native (`0 ms` lag!)** directly in transaction commit path | **Synchronous MVCC-native (`0 ms` lag)** across `HeliosCore` extents + `HeliosProxy` | **Linearizable Multi-Raft invalidation** across global cluster nodes |
| **Vector Cache Memory Cost** | Proxy RAM + local PQ disk | Shipped **`0 B`-RAM persistent PQ-HNSW** inside the single binary | **`16× PQ` + NVMe-Direct SIMD** L3 Neural Semantic RAG Cache (`O_DIRECT` spill, `0-MB` idle tenant hibernation) | Distributed memory + NVMe + **GPU-accelerated semantic match** |
| **Performance & Cost Impact** | Cuts upstream PG/MySQL/Oracle load `40–60%` on repeated agent reads | Sub-millisecond local hits; replaces Redis + GPTCache (`1 Container = 1 Nano`) | **Verified architecture target: `380 ms -> 47 ms` P99 latency & `-68%` compute** on L3 RAG + SQL + Oracle queries | **RL-tuned global semantic cache** dynamically optimizing $\tau$, admission, and eviction per tenant/workload |
| **Tenant Security & Audit** | `K_scope` proxy isolation | Native kernel RLS + `K_scope` + branch-scoped partitions | **Per-tenant `ZKE`-encrypted cache partitions** (keys never persisted in RAM) | **ABAC** + **Post-Quantum (`ML-DSA`)** cache-hit provenance receipts integrated with `CausalTrace` (`OADS-016`) |
| **Protocol Coverage** | PG, MySQL, Oracle, HTTP/MCP | PG, MySQL, HTTP, MCP, `CtxQL` (`OADS-004`) | PG, MySQL, **Oracle TNS/PL-SQL**, HTTP, MCP, `CtxQL` | **All 20 protocols** (SQL, ISO `GQL`, Redis `RESP`, Mongo, Vector, Iceberg) unified in 1 semantic cache |

### 5.2 The `1 Container = 1 Engine` Simplification

```text
LEGACY SEMANTIC CACHE SOUP (5 Services, Stale Data & RLS Leak Risk):
  [Postgres/Oracle] + [Debezium CDC] + [Redis/Qdrant GPTCache] + [Embedding Microservice] + [Custom Auth Glue]

OADS-011 NATIVE (1 Container = 1 Nano / Lite / Full):
  [ 1 Container: Nano (0 B-RAM PQ Sync MVCC) | Lite (L3 RAG 380ms->47ms, -68% Compute, ZKE) | Full (RL-Tuned Global) ]
     └── Zero WAL lag · Zero cross-tenant RLS bleed · Branch-aware · Native CtxQL & MCP integration
```

---

## 6. Security Model, Failure Modes & Conformance Test Matrix (TCK)

### 6.1 Threat Model & Defensive Controls

| Threat Vector | Attack Mechanism | `OADS-011` Mandatory Defense |
|---|---|---|
| **Cross-Tenant Semantic Bleed** | Tenant B crafts an adversarial prompt close in embedding space to Tenant A's confidential financial report. | ANN vector index lookup is **physically/logically restricted to `K_scope`** (`tenant + roles + RLS AST + branch`). Vectors from other tenants are never scored or visited. |
| **Cache Poisoning via Untrusted Writes** | Prompt-injected input populates a broad semantic entry with misleading answer. | `TrustTags` (`OADS-003`) provenance level is hashed into `K_scope`; untrusted/tainted query results are tagged `CACHE_BYPASS` for trusted-clearance sessions. |
| **False-Positive Numeric/Entity Hit** | `"Cancel order #441"` hits cached response for `"Cancel order #442"`. | **Writes (`INSERT`/`UPDATE`/`DELETE`/`DDL`) are NEVER served from semantic cache** (`READ_ONLY` enforcement), and `SLOT_CHECK STRICT` rejects any mismatched numeric/UUID/date/negation literal. |
| **Timing Side-Channel (Cache Probing)** | Attacker probes cache hit vs. miss timing to infer whether another user queried a sensitive entity. | Per-tenant `K_scope` isolation ensures an attacker can only probe their own tenant's cache, never another tenant's activity. |

### 6.2 Deterministic Failure Codes

| Code | Condition | Required Engine Behavior |
|---|---|---|
| `OADS-011-2001` | `REJECTED_SLOT_GUARD` (informational miss header) | Fall through cleanly to live execution; log slot delta for threshold tuning. |
| `OADS-011-4095` | `MODE STRICT_MVCC` requested on CDC adapter with lag > `MAX_STALENESS` | Automatic safe `BYPASS` to upstream DB (never serve stale data when `STRICT_MVCC` requested!). |
| `OADS-011-5032` | Embedding backend unavailable | Fail-open `BYPASS` directly to storage engine so queries never fail due to cache outage. |

### 6.3 Conformance Test Matrix (`oads-tck --suite oads-011`)

| TCK ID | Test Case | Pass Criteria | Adapter (PG/MySQL/Ora) | Nano | Lite | Full |
|---|---|---|---|---|---|---|
| `TCK-011-01` | Paraphrase hit recall & latency reduction | 50 semantically equivalent NL/SQL paraphrases hit `>= 90%` after warm-up | Required | Required | Required | Required |
| `TCK-011-02` | Zero cross-tenant RLS leakage | 100 adversarial cross-tenant identical prompts yield `0` cross-tenant hits | Required | Required | Required | Required |
| `TCK-011-03` | Slot Guard anti-collision test | `"order #101"` vs `"order #102"`, `"NOT active"` vs `"active"`, different dates yield `0` false hits | Required | Required | Required | Required |
| `TCK-011-04` | Write invalidation correctness | `UPDATE`/`DELETE` on covered row invalidates cached entry (`<= 50 ms` CDC adapter; **`0 ms` immediate** on native HeliosDB) | Required (`CDC`) | **`0 ms` MVCC** | **`0 ms` MVCC** | **`0 ms` Linearizable** |
| `TCK-011-05` | Branch isolation invariant | Mutation on `branch_a` invalidates `branch_a` cache without evicting `main` cache | Schema-scoped | Native | Native | Native |
| `TCK-011-06` | Fail-open resiliency | Killing embedder cleanly falls back to live DB with `0` failed user queries | Required | Required | Required | Required |

---

## 7. Day-1 Viral Launch Plan

- **Headline Hook:** *"Why every Redis/GPTCache semantic cache leaks tenant data and serves stale rows — and how `semcache-proxy` (`TokenWall`) fixes it with RLS-partitioned PQ vectors + WAL/MVCC invalidation (dropping RAG latency `380 ms -> 47 ms` and compute `-68%`)."*
- **15-Second Visual Demo:**
  1. Show a naive Redis semantic cache returning **Tenant A's revenue** to Tenant B and serving a **deleted price** 30 seconds after an `UPDATE`.
  2. Swap `DATABASE_URL` to `semcache-proxy` (1 line): Tenant B gets `0` cross-tenant leaks, an `UPDATE` invalidates the exact cache key immediately, `"order #101"` never collides with `"order #102"`, and live dashboard P99 plunges from `380 ms` to `47 ms`.
- **Distribution Beats:**
  1. **Engineering Post-Mortem Blog + Show HN:** *"The 3 Fatal Bugs in Naive LLM Semantic Caches (And the Open Wire Protocol That Fixes Them)"* — pairs with `CtxQL` (`OADS-004`) to deliver massive CFO cost-savings ROI.
  2. **Open Benchmark Harness:** Reproducible benchmark comparing `semcache-proxy` (over PG/MySQL/Oracle) vs. RedisVL/GPTCache vs. native `HeliosDB-Nano` and `HeliosDB-Lite` on stale-read rate, RLS leakage rate, and P99 latency.
  3. **Commercial Pull:** High-traffic RAG/SaaS platforms adopt `semcache-proxy` in 60 seconds, hit the CDC-lag / extra-hop ceiling, and upgrade to **HeliosDB-Lite** (`380 ms -> 47 ms`, `-68%` compute, `ZKE`) or **HeliosDB-Full** (RL-tuned global cache).
- **90-Day Success Metrics:** `2,000+` `semcache-proxy` deployments, `0` security regressions in public red-team RLS challenge, and `50%+` average compute reduction reported by early adopters.

---

## 8. Zenodo Citation & Attribution Block

This specification is published as part of the **Open Agent-Data Standards (`OADS`) v0.1 Omnibus Preprint (Zenodo DOI #0)** to establish timestamped open defensive prior art under `CC-BY-4.0` and `Apache-2.0`.

```bibtex
@techreport{heliosdb2026_oads011_semcachewire,
  title       = {OADS-011: SemCacheWire -- MVCC and RLS-Invalidated L3 Neural Semantic Cache Wire Protocol (v0.1 Draft RFC)},
  author      = {{HeliosDB Research \& Engineering}},
  institution = {HeliosDatabase},
  year        = {2026},
  month       = dec,
  note        = {Published in Open Agent-Data Standards (OADS-001 through OADS-020) Omnibus Preprint, Zenodo DOI: 10.5281/zenodo.XXXXXXX (pending assignment)},
  url         = {https://heliosdb.com},
  email       = {support@heliosdb.com},
  license     = {CC-BY-4.0 / Apache-2.0}
}
```

**Attribution:** Authored by **HeliosDB Research & Engineering** (`HeliosDatabase`, `support@heliosdb.com`). Reference Native Engine: **Powered by HeliosDB**.
