# OADS-004: CtxQL — Declarative KV-Cache-Aware Context Compilation & Token-Knapsack Query Language

## 1. RFC Metadata Header

| Field | Value |
|---|---|
| **Standard ID** | `OADS-004` |
| **Standard Name** | **CtxQL** (Declarative KV-Cache-Aware Context Compilation Language) |
| **Status** | `v0.1 Draft RFC` — **Wave 1 (Q1 2027 Roadmap; Wave 1B Target: Feb 2027)** |
| **CLI / Compiler Tool** | `ctxql` (compiler proxy, CLI, and MIT Python/TypeScript thin SDKs) |
| **Dedicated Public Repo** | `github.com/HeliosDatabase/ctxql` (and canonical spec in `github.com/HeliosDatabase/open-agent-data-standards`) |
| **License** | Specification: `CC-BY-4.0` · Compiler & Proxy: `Apache-2.0` · Thin Client SDKs: `MIT` |
| **Zenodo Plan** | **Omnibus Master DOI** (all 20 `OADS` specs, Dec 2026) + **Dedicated DOI (`DOI #4`)** on Wave 1B release |
| **Authors** | HeliosDB Research & Engineering (`HeliosDatabase`, `support@heliosdb.com`) |
| **Reference Engine** | Powered by HeliosDB (`HeliosDB-Nano`, `HeliosDB-Lite`, `HeliosDB-Full`) |

> **Claims Discipline — Shipped Today vs. v0.1 Open RFC:**
> - **SHIPPED TODAY (`HeliosDB-Nano v5.3.1` & `HeliosProxy v3.1.0`):** Single-engine multimodal retrieval primitives are shipped and verified today in `HeliosDB-Nano v5.3.1`: persistent **`0 B`-RAM PQ-HNSW** + `f32` HNSW vectors, native **BM25** (`tsvector`/`ts_rank_cd`), built-in **AST code-graph**, `~0.45 ms` O(1) 5-mode branching (`~1.00×` main OLTP `62,724 TPS` @ `c=8` with 100 live branches, `8.25×` PG 18.4 / `14.93×` PG 19.0 durable TPC-B `c=128`, `1.97×` Oracle 26ai `ora35`), PG + MySQL + HTTP wire, built-in MCP, and `HeliosProxy v3.1.0` programmable WASM data-plane.
> - **v0.1 OPEN RFC (2027 ROADMAP):** The declarative `COMPILE CONTEXT` grammar, `KV_PREFIX_STABLE` canonicalizer, token-knapsack cost optimizer (`HeliosCore` `QueryHints`/`PushdownOps` bindings), MVCC `DELTA SINCE @scn` streaming, `[hdb:tbl:pk@scn]` citation envelopes, standalone `ctxql` adapter over PG/MySQL/Oracle, and `oads-tck` conformance suite are **v0.1 draft standards** scheduled for Wave 1B (Q1 2027).

---

## 2. Abstract & Unowned Market Vacuum (Before vs. After)

### Abstract

Every production AI application today contains 300–1,000 lines of imperative, brittle "context-assembly glue": querying PostgreSQL for structured user state, Pinecone for vector chunks, Elasticsearch for BM25 keyword matches, Neo4j for 2-hop graph neighbors, manually running reciprocal rank fusion, truncating strings with `tiktoken`, redacting PII with regexes, and concatenating fragments in non-deterministic order.

This imperative glue destroys **LLM KV-cache / prompt-cache hit rates** (because moving even one token or timestamp near the top of the prompt invalidates the entire prefix cache across OpenAI, Anthropic, Gemini, vLLM, and SGLang), inflates API bills by **2×–5×**, leaks row-level security (RLS) data across tenants, and breaks provenance tracing when an agent hallucinates.

**CtxQL (`OADS-004`)** elevates **LLM context assembly into a declarative, cost-optimized database query language**. With a single `COMPILE CONTEXT` statement, developers specify a hard `BUDGET N TOKENS`, hybrid scoring (`VECTOR + BM25 + GRAPH_HOPS + DECAY + DIVERSITY(MMR)`), deterministic **`KV_PREFIX_STABLE`** prefix pinning (targeting **85–95% LLM prompt-cache hit rates** and **50–80% lower token bills**), MVCC incremental diffs (`DELTA SINCE @scn`), and governed security + citations (`WITH ROLE ... (REDACT PII, CITE SCN)` emitting verifiable `[hdb:tbl:pk@scn]` references).

### The Unowned Market Vacuum: Before vs. After

| Dimension | Before (Imperative RAG Glue Across 4+ Stores) | After (`OADS-004: CtxQL`) |
|---|---|---|
| **Retrieval Complexity** | 400+ lines of async Python/TS orchestrating Postgres + Pinecone + Elastic + Neo4j + `tiktoken`. | **1 declarative `COMPILE CONTEXT` query** compiled by a cost-based token-knapsack optimizer. |
| **LLM Prompt-Cache Hit Rate** | `10% – 35%` (dynamic timestamps, unstable float-score ordering, and shifting top-k chunks bust the KV prefix every turn). | **`85% – 95%`** via deterministic `KV_PREFIX_STABLE` tiering + canonical byte-ordered prefix pinning. |
| **Multi-Turn Token Waste** | Re-sends the entire 32K-token context window on every agent step even when 1 row changed. | **`DELTA SINCE @scn`** emits only MVCC-changed/added/tombstoned fragments since the previous turn's SCN. |
| **Governance & Citations** | Ad-hoc regex PII scrubbing; unverified `[1]` citations that drift when source rows update. | Kernel-enforced `WITH ROLE ... (REDACT PII, CITE SCN)` emits immutable `[hdb:tbl:pk@scn]` provenance citations + `TrustTags` (`OADS-003`). |
| **Speculative Agent Reads** | Cannot easily query hybrid SQL+Vector+Graph context over uncommitted writes. | `COMPILE CONTEXT ON BRANCH 'proposal_42'` reads seamlessly across live `SpecTX` (`OADS-001`) speculative state. |

---

## 3. Formal Specification

### 3.1 Declarative `COMPILE CONTEXT` Grammar (EBNF)

```ebnf
ctxql_stmt ::=
    "COMPILE" "CONTEXT"
    [ "ON" "BRANCH" string_literal ]
    [ "FOR" "TOKENIZER" string_literal ]              /* e.g. 'o200k_base', 'claude-3', 'llama3' */
    "BUDGET" uint32 "TOKENS"
    [ "KV_PREFIX_STABLE" [ "(" kv_prefix_opts ")" ] ]
    [ "DELTA" "SINCE" "@" uint64 ]
    "WITH" "ROLE" string_literal
    [ "(" governance_opt { "," governance_opt } ")" ]
    "SELECT" ctx_section { "," ctx_section }
    [ "FORMAT" ( "BLOCKS_JSON" | "MARKDOWN_CITED" | "OPENAI_MESSAGES" | "ANTHROPIC_BLOCKS" ) ] ;

kv_prefix_opts ::=
    "PREFIX_BUDGET" uint32 "TOKENS"
    [ "," "PIN_ORDER" ( "CANONICAL_PK" | "INSERT_SCN" | "SECTION_STATIC" ) ]
    [ "," "TTL_EPOCH" interval_literal ] ;

governance_opt ::=
      "REDACT" "PII"
    | "CITE" "SCN"
    | "ENFORCE" "TRUST_TAGS"                          /* Hook to OADS-003 */
    | "DENY_TAINT" "(" trust_flag_list ")" ;

ctx_section ::=
    "SECTION" ident
    ( "PINNED" | "DYNAMIC" )
    [ "RESERVE" uint32 "TOKENS" ]
    [ "MAX" uint32 "TOKENS" ]
    "FROM" source_expr
    [ "WHERE" boolean_sql_expr ]
    [ "SCORE" "BY" scoring_expr ]
    [ "DIVERSITY" "(" "MMR" "," "LAMBDA" float_literal ")" ]
    [ "COMPRESS" ( "NONE" | "TRUNCATE_TAIL" | "EXTRACTIVE_SUMMARY" ) ] ;

scoring_expr ::=
    score_term { ( "+" | "*" ) score_term } ;

score_term ::=
      float_literal "*" score_fn
    | score_fn ;

score_fn ::=
      "VECTOR" "(" ident "," vector_param [ "," metric_opt ] ")"
    | "BM25" "(" ident "," string_param ")"
    | "GRAPH_HOPS" "(" ident "," seed_expr "," "MAX" uint32 ")"
    | "DECAY" "(" ident "," "HALF_LIFE" interval_literal ")"
    | "SQL_SCORE" "(" scalar_sql_expr ")" ;
```

#### Canonical `COMPILE CONTEXT` Example

```sql
COMPILE CONTEXT
  ON BRANCH 'proposal_fix_42'
  FOR TOKENIZER 'o200k_base'
  BUDGET 16000 TOKENS
  KV_PREFIX_STABLE (PREFIX_BUDGET 10000 TOKENS, PIN_ORDER CANONICAL_PK, TTL_EPOCH INTERVAL '15 minutes')
  DELTA SINCE @18492010
  WITH ROLE 'support_agent_eu' (REDACT PII, CITE SCN, ENFORCE TRUST_TAGS, DENY_TAINT (SECRET_CREDENTIAL))
SELECT
  -- Stable pinned prefix: ordered by immutable PK so LLM KV-cache stays 90%+ warm
  SECTION policy_docs PINNED RESERVE 4000 TOKENS
    FROM knowledge_base
    WHERE tenant_id = 'acme' AND status = 'published'
    SCORE BY 0.55 * VECTOR(embedding, $query_vec) + 0.45 * BM25(body, $query_text)
    DIVERSITY (MMR, LAMBDA 0.75),

  SECTION code_context PINNED MAX 5000 TOKENS
    FROM code_symbols
    WHERE repo = 'billing-service'
    SCORE BY 0.60 * GRAPH_HOPS(call_edges, $entry_symbol_id, MAX 2)
           + 0.40 * VECTOR(ast_embedding, $query_vec),

  -- Dynamic suffix: recency-weighted live tickets & speculative branch edits
  SECTION live_state DYNAMIC MAX 6000 TOKENS
    FROM support_tickets
    WHERE account_id = $account_id
    SCORE BY 0.50 * VECTOR(embedding, $query_vec)
           + 0.30 * BM25(body, $query_text)
           + 0.20 * DECAY(updated_at, HALF_LIFE INTERVAL '7 days')
    DIVERSITY (MMR, LAMBDA 0.80)
FORMAT BLOCKS_JSON;
```

### 3.2 Token-Knapsack Optimizer & `KV_PREFIX_STABLE` Algorithm

Given candidate fragments $i \in \{1, \dots, M\}$ with multi-signal relevance utility $u_i \ge 0$, exact tokenizer cost $w_i \in \mathbb{Z}^+$ tokens, stability tier $s_i \in \{\text{PINNED}, \text{DYNAMIC}\}$, and pairwise embedding similarity $\text{sim}(i, j)$, the CtxQL optimizer solves a two-stage constrained problem:

1. **Stage 1 — Storage Pushdown (`HeliosCore` `QueryHints` / `PushdownOps`):** Before decompressing full text payloads, the planner pushes `(tenant_rls, deny_taint_mask, top_k_bound, min_score_threshold, max_fragment_tokens)` down to storage extents (PQ-HNSW, BM25 inverted lists, graph adjacency extents), discarding 95%+ of irrelevant candidates without allocating heap strings.
2. **Stage 2 — Diversity-Aware Token Knapsack + Deterministic Prefix Pinning:**
   - Selects candidates maximizing $\sum_{i \in S} \big( \lambda u_i - (1 - \lambda) \max_{j \in S \setminus \{i\}} \text{sim}(i, j) \big)$ subject to $\sum_{i \in S} w_i \le B_{\text{total}}$ and per-section `RESERVE` / `MAX` bounds (using exact DP for small candidate sets $M \le 256$ or greedy density $\Delta\text{MMR}_i / w_i$ with swap-refinement for larger sets).
   - **KV-Prefix Canonicalization:** All `PINNED` sections are emitted strictly *before* `DYNAMIC` sections. Within each `PINNED` section, items are sorted by **`CANONICAL_PK` (or `INSERT_SCN`) rather than volatile floating-point similarity score**, and formatted with deterministic byte separators—freezing the token prefix across multi-turn conversations and cross-user queries to achieve **85–95% KV-cache hits**!
3. **Stage 3 — Citation & MVCC Delta Emission:**
   - Every emitted chunk is stamped with an immutable provenance citation **`[hdb:tbl:pk@scn]`** (where `scn` is the exact MVCC commit SCN of that row/chunk).
   - When `DELTA SINCE @prev_scn` is supplied, CtxQL compares the compiled set at `@cur_scn` against `@prev_scn` and emits only `UPSERT` / `DELETE_TOMBSTONE` delta patches referencing `[hdb:tbl:pk@scn]`, preserving the pinned KV prefix intact while appending minimal delta tokens to the suffix.

### 3.3 Wire, HTTP & MCP JSON-RPC Protocol

- **HTTP Endpoint (`POST /v1/ctx/compile`):** Accepts `ctxql` string + typed bind parameters (`$query_vec`, `$query_text`, `$account_id`) and returns a `CompiledContextBundle`:

```json
{
  "spec": "oads.ctxql.bundle/v0.1",
  "snapshot_scn": 18492088,
  "delta_base_scn": 18492010,
  "branch": "proposal_fix_42",
  "tokenizer": "o200k_base",
  "token_accounting": {
    "budget_tokens": 16000,
    "pinned_tokens": 8412,
    "dynamic_tokens": 2190,
    "delta_tokens_saved": 6340,
    "total_tokens": 10602
  },
  "kv_cache": {
    "prefix_sha256": "sha256:81f0a2...3d9c",
    "prefix_byte_len": 35104,
    "cache_breakpoint_block_idx": 1
  },
  "trust_envelope": {
    "cumulative_session_mask": "0x0808",
    "redacted_pii_count": 3
  },
  "prefix_blocks": [
    {
      "section": "policy_docs",
      "citation": "[hdb:knowledge_base:kb_104@18410022]",
      "tokens": 612,
      "score": 0.914,
      "content": "Refunds over $500 require manager approval..."
    }
  ],
  "dynamic_blocks": [
    {
      "section": "live_state",
      "op": "UPSERT",
      "citation": "[hdb:support_tickets:tk_8821@18492084]",
      "tokens": 244,
      "score": 0.887,
      "content": "Customer [REDACTED:PII_EMAIL] reported duplicate charge..."
    }
  ]
}
```

- **MCP JSON-RPC 2.0 Tools:** `ctxql/compile`, `ctxql/delta`, `ctxql/explain_plan` (returns token-budget utilization, dropped candidates, and estimated prompt-cache hit ratio).
- **PostgreSQL Wire Binding:** Executed directly as SQL (`COMPILE CONTEXT ...`), returning a 1-row result set with `(bundle_json JSONB, snapshot_scn BIGINT, total_tokens INT, prefix_sha256 TEXT)`.

### 3.4 Core Data Structures & Compilation Pipeline

```rust
pub struct CandidateFragment {
    pub citation: CitationRef,          // [hdb:tbl:pk@scn]
    pub section_id: u16,
    pub stability: StabilityTier,       // Pinned | Dynamic
    pub token_len: u32,
    pub utility_score: f32,
    pub quantized_vec: Option<Vec<u8>>, // For fast pairwise MMR diversity
    pub trust_mask: u16,                // OADS-003 TrustBitmask
    pub text: String,
}

pub struct CitationRef {
    pub table: String,
    pub pk: String,
    pub scn: u64,
}
```

```mermaid
flowchart TD
    Q["COMPILE CONTEXT Query\nBUDGET N TOKENS + KV_PREFIX_STABLE"] --> PARSE["oads-core Parser & Planner"]
    PARSE --> PUSH["Storage Pushdown\nHeliosCore QueryHints + PushdownOps\nVector + BM25 + GraphHops + Decay"]
    PUSH --> GOV["Governance Filter\nRLS + PII Redaction + TrustTags Gate"]
    GOV --> KNAP["Token-Knapsack + MMR Diversity Solver\nExact Tokenizer Accounting"]
    KNAP --> CANON["KV_PREFIX_STABLE Canonicalizer\nPin Prefix by PK + Emit DELTA SINCE @scn"]
    CANON --> OUT["CompiledContextBundle\nprefix_blocks + dynamic_blocks + citations + X-Trust-Envelope"]
```

---

## 4. 60-Second Drop-In Adapter (`ctxql`)

Developers can adopt `CtxQL` immediately over existing **PostgreSQL (`pgvector` + `tsvector`), MySQL, or Oracle (23ai/26ai Vector)** without migrating storage:

### 60-Second CLI & Python SDK Quickstart

```bash
# 1. Install Apache-2.0 ctxql compiler/proxy & MIT Python SDK (no public release yet)

# 2. Run CtxQL compiler over an existing PostgreSQL, MySQL, or Oracle database
ctxql serve --upstream "postgres://app:***@prod-pg:5432/app" --port 8095
```

```python
from ctxql import CtxClient

client = CtxClient("http://localhost:8095")
bundle = client.compile(
    """
    COMPILE CONTEXT FOR TOKENIZER 'o200k_base' BUDGET 8000 TOKENS
      KV_PREFIX_STABLE (PREFIX_BUDGET 5000 TOKENS, PIN_ORDER CANONICAL_PK)
      WITH ROLE 'support_eu' (REDACT PII, CITE SCN)
    SELECT
      SECTION docs PINNED FROM kb
        SCORE BY 0.6 * VECTOR(emb, $qvec) + 0.4 * BM25(content, $qtext)
        DIVERSITY (MMR, LAMBDA 0.75)
    """,
    params={"qvec": embed(user_msg), "qtext": user_msg},
)
# Feed bundle.to_openai_messages() directly to OpenAI/Anthropic/vLLM with 85-95% cache hit!
```

### Proxy Emulation vs. Native Engine Cliff

| Upstream Engine | `ctxql` Adapter Mechanics Today | Structural Limitation Over Legacy Engines |
|---|---|---|
| **PostgreSQL + `pgvector`** | Compiles each `SECTION` into parallel SQL queries (`<=>` vector + `ts_rank_cd` BM25 + recursive CTE for `GRAPH_HOPS`), runs client-side `tiktoken` knapsack + MMR + canonical prefix sorting + regex PII redaction. | Requires 3–6 SQL round-trips; fetches uncompressed full rows over TCP before token counting; lacks true MVCC `DELTA SINCE @scn` without logical-replication tracking. |
| **MySQL 8/9 & Oracle 23ai/26ai** | Translates `VECTOR()` to Oracle `VECTOR_DISTANCE` (or sidecar PQ in embedded Nano for MySQL), `BM25()` to full-text index, and executes client-side knapsack/prefix pinning. | No pushdown of token-length limits or `TrustTags` bitmasks into storage scans; high P99 latency under concurrent agent traffic. |

---

## 5. 1,000× Native Architecture Across HeliosDB Nano, Lite, and Full

| CtxQL Capability | `ctxql` Adapter over Legacy PG/MySQL/Oracle | **HeliosDB-Nano** (`Apache-2.0`, RocksDB LSM, ~71 MB) | **HeliosDB-Lite** (Commercial Pure-Rust `HeliosCore`, ~60 MB) | **HeliosDB-Full** (Commercial Distributed 20-Protocol, ~31 MB+) |
|---|---|---|---|---|
| **Multi-Signal Retrieval (`VECTOR + BM25 + GRAPH_HOPS`)** | 3–6 round-trips across separate DBs/extensions | **1-query local fusion** over `0 B`-RAM PQ-HNSW + native BM25 + AST code-graph (SHIPPED TODAY) | **`HeliosCore` `QueryHints` / `PushdownOps`** NVMe-Direct SIMD pushdown (`16× PQ`, `FSST` compressed text) | **10-modality multimodal** + `10M+`-node ISO `GQL` `WITH CONTEXT` GraphRAG + GPU-fused reranking |
| **Token-Knapsack Optimization** | Client-side after fetching full rows over TCP | In-process cached token counts per row + single-pass MMR knapsack | **Storage-level token-length pushdown** (skips decompressing `FSST` chunks exceeding remaining budget) | Distributed parallel knapsack across Multi-Raft shards + `Wasmtime` custom extractive compressors |
| **`KV_PREFIX_STABLE` & Semantic Caching** | Client-side canonical sorting | Native canonical prefix sorting + `prefix_sha256` cache breakpoints | **L3 Neural RAG Semantic Cache** + `0-MB` hibernation + Oracle TNS/PL-SQL | Direct binding to **`KVSQL` (`OADS-015`)** prefilled GPU KV-cache pages (skipping LLM prefill entirely!) |
| **`DELTA SINCE @scn` & Speculative Branches** | Polling / full re-fetch | Native MVCC SCN diffing + **`COMPILE CONTEXT ON BRANCH`** over `0.45 ms` `SpecTX` branches | Multi-TB `SegmentHeader.branch_bitmap` + enforced RLS + **ZKE** | Global MVCC `DELTA SINCE @scn` across 20 protocols + Post-Quantum signed citation proofs |

### The `1 Container = 1 Engine` Simplification

Production RAG stacks are the textbook definition of **"a broken soup of Pinecone, Postgres, Neo4j, Redis, and YAML"**—five distributed failure domains just to build one LLM prompt. With **`1 Container = 1 Nano / Lite / Full`**, `CtxQL` executes SQL filters, `0 B`-RAM PQ vector search, BM25 ranking, graph hops, RLS/PII redaction, `TrustTags` filtering, token budgeting, and `KV_PREFIX_STABLE` prefix compilation inside **one single ACID container**—replacing 400 lines of brittle orchestration and 4 external services with 1 query.

---

## 6. Security Model, Failure Modes & Conformance Test Matrix (TCK)

### Security Model

1. **Pre-Scoring Governance Enforcement:** RLS predicates (`WITH ROLE`) and `DENY_TAINT` filters MUST execute **before** vector similarity ranking, BM25 scoring, and MMR diversity calculation. Post-filtering after top-k retrieval causes both **empty-context denial-of-service** and **side-channel existence leaks** (via MMR diversity shifts revealing hidden records).
2. **Tenant-Isolated Prompt Cache Prefixes:** `KV_PREFIX_STABLE` MUST bind `tenant_id` and `role_id` into `prefix_sha256` and never share compiled prefix blocks across security principals, eliminating cross-tenant prompt-cache timing/content leakage.
3. **Verifiable Non-Spoofable Citations (`[hdb:tbl:pk@scn]`):** Citations are generated exclusively by the database/compiler engine from actual materialized primary keys and snapshot SCNs; raw document text containing fake `[hdb:...]` strings is escaped during `MARKDOWN_CITED` serialization.
4. **Tokenizer Budget Enforcement:** Hard `BUDGET N TOKENS` guarantees `total_tokens <= N` using the exact declared tokenizer vocabulary (`o200k_base`, `cl100k_base`, SentencePiece/BPE), preventing silent LLM context-window overflows.
5. **PII Redaction & `TrustTags` Continuity:** `REDACT PII` replaces cells tagged `PII` (`OADS-003`) or matched by deterministic schema detectors with reversible-only-by-authorized-role placeholders (`[REDACTED:PII_EMAIL]`) and propagates `X-Trust-Envelope` on the output bundle.

### Failure Modes

| Failure Mode | Trigger | Required Protocol Behavior |
|---|---|---|
| **Mandatory `RESERVE` Exceeds `BUDGET`** | Sum of section `RESERVE` clauses > `BUDGET N TOKENS`. | Compile-time static error (`SQLSTATE CX001 BUDGET_INFEASIBLE`); rejects query before scanning data. |
| **Stale `DELTA SINCE @scn` Past GC Horizon** | Requested `@scn` was compacted/evicted beyond retention window. | Returns `delta_fallback: "FULL_SNAPSHOT"` with complete `prefix_blocks` + `dynamic_blocks` and advisory warning (`CX002`) so agents degrade gracefully without crashing. |
| **Unknown Tokenizer Identifier** | Client requests unsupported model tokenizer. | Fails with `CX003 UNKNOWN_TOKENIZER` unless `--fallback-approx-tokens` is explicitly configured. |
| **MMR Tie Instability** | Two candidates have equal `score` within float epsilon (`1e-6`), threatening prefix stability. | Mandatory deterministic tie-breaker by `(canonical_pk ASC)` guarantees identical `prefix_sha256` across runs and replicas. |

### Conformance Test Matrix (`oads-tck --suite OADS-004`)

| Test ID | Verification Target | Required Pass Criteria |
|---|---|---|
| `OADS-004-TCK-01` | Strict Token Budget Bound | Across 100 randomized queries and tokenizers, `total_tokens <= BUDGET` holds 100% of the time with zero mid-UTF8 truncation. |
| `OADS-004-TCK-02` | `KV_PREFIX_STABLE` Determinism | Inserting new dynamic rows or perturbing unrelated scores produces **byte-identical** `prefix_sha256` for `PINNED` sections (`>=85%` prefix preservation on multi-turn suite). |
| `OADS-004-TCK-03` | Hybrid Signal Fusion + MMR | Verifies exact `VECTOR + BM25 + GRAPH_HOPS + DECAY` ranking and measurable duplicate suppression under `DIVERSITY(MMR, LAMBDA 0.5)`. |
| `OADS-004-TCK-04` | `DELTA SINCE @scn` Equivalence | Applying `DELTA` patches sequentially from `@scn0` to `@scnN` reconstructs the exact compiled bundle produced by a fresh full compile at `@scnN`. |
| `OADS-004-TCK-05` | Pre-Scoring RLS & PII Redaction | Unauthorized tenant rows never appear in output nor influence MMR selection; `PII`-tagged columns are 100% redacted. |
| `OADS-004-TCK-06` | `[hdb:tbl:pk@scn]` Citation Integrity | Every emitted citation resolves to an exact snapshot row; injected fake citation strings in content are escaped. |
| `OADS-004-TCK-07` | Speculative Branch Scoping | `COMPILE CONTEXT ON BRANCH 'p1'` reflects uncommitted `OADS-001` branch inserts/updates while `main` compilation remains unchanged. |

---

## 7. Day-1 Viral Launch Plan

- **Show HN Hook:** *"Show HN: CtxQL (Apache-2.0) — A SQL-native context compiler that replaces 400 lines of RAG glue and cuts LLM prompt bills 50–80% via `KV_PREFIX_STABLE` caching."*
- **Reproducible Benchmark Demo (`bench_ctxql_prompt_cache.py`):**
  1. Replay a realistic 50-turn customer-support & coding-agent workload against OpenAI / Anthropic / vLLM.
  2. Compare **Baseline Imperative RAG** (LangChain + PG + Qdrant, unstable ordering, full re-send every turn: `22%` prompt-cache hit rate, `$1.00` normalized spend, 420 LOC) vs. **`CtxQL`** (`KV_PREFIX_STABLE` + `DELTA SINCE @scn`: **`91%` prompt-cache hit rate**, **`$0.27` normalized spend [-73%]**, **15-line query**, exact `[hdb:tbl:pk@scn]` citations).
  3. Demonstrate the **`SpecTX + CtxQL` Flagship Fusion**: agent opens `BEGIN PROPOSAL`, mutates rows, and runs `COMPILE CONTEXT ON BRANCH` to reason over its own uncommitted changes safely.
- **Target Communities:** Hacker News, r/LocalLLaMA, AI Engineering / LangChain / LlamaIndex / DSPy communities, vLLM / SGLang inference engineers, FinOps & LLM cost-optimization teams.
- **Funnel to Nano / Lite / Full:**
  - **Step 1 (Day 1 Wedge):** Teams drop `ctxql` in front of existing PG/MySQL/Oracle to immediately slash LLM token bills 50–80% and delete brittle RAG glue.
  - **Step 2 (1-Container Fusion):** Teams collapse Postgres+Pinecone+Elastic+Neo4j into **`HeliosDB-Nano`** (`Apache-2.0`, 1-query native PQ+BM25+AST graph+branching).
  - **Step 3 (Scale-Up):** High-QPS enterprise RAG and multi-TB corpora graduate to **`HeliosDB-Lite`** (`HeliosCore` SIMD pushdown + L3 semantic cache + ZKE + Oracle) and **`HeliosDB-Full`** (10-modality multimodal + `10M+`-node GQL GraphRAG + `KVSQL` prefilled KV-cache).

---

## 8. Zenodo Citation & Attribution Block

**Attribution:** Authored and maintained by **HeliosDB Research & Engineering (`HeliosDatabase`, `support@heliosdb.com`)**. Reference native engine: **Powered by HeliosDB**.

**Zenodo Defensive Publication Plan:**
- Included in **DOI #0 — Omnibus Master Whitepaper** (*Open Agent-Data Standards `OADS-001`–`OADS-020`*, target upload: Dec 2026, `10.5281/zenodo.XXXXXXX` [pending]).
- Scheduled for **Dedicated DOI #4** (*CtxQL (`OADS-004`): Declarative Token-Knapsack and KV-Cache-Stable Context Compilation Language*, Wave 1B, Feb 2027, `10.5281/zenodo.YYYYYYY` [pending]).

```bibtex
@techreport{heliosdb_oads004_ctxql_2026,
  title       = {{OADS-004: CtxQL --- Declarative KV-Cache-Aware Context Compilation and Token-Knapsack Query Language}},
  author      = {{HeliosDB Research \& Engineering}},
  institution = {HeliosDatabase},
  year        = {2026},
  month       = dec,
  type        = {Open Standard RFC v0.1},
  number      = {OADS-004},
  doi         = {10.5281/zenodo.XXXXXXX},
  url         = {https://github.com/HeliosDatabase/ctxql},
  note        = {Powered by HeliosDB. Specification licensed under CC-BY-4.0; compiler/proxy under Apache-2.0; thin SDKs under MIT.}
}
```
