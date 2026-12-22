# OADS-014: AWP (Agent World Protocol) — Transactional Blackboard, Semantic Conflict Detection & Cognitive Reactive Triggers

> **Claims Discipline:**  
> - **SHIPPED TODAY:** `HeliosDB-Nano v5.3.1` (`~0.45 ms` O(1) 5-mode CoW branching across `SOFT`/`ADAPTIVE`/`EAGER`/`HARD`/`EPHEMERAL`, `~1.00×` / `0%` slowdown on `main` with 100 live branches, `hdb_branch_diff`, 3-way `MERGE BRANCH`, `0 B`-RAM persistent PQ-HNSW + `f32` HNSW, BM25, built-in MCP + 19 skills) and `HeliosProxy v3.1.0` (programmable wire interception, WASM plugin data-plane, XXH3 Causal Replay).  
> - **THIS DOCUMENT (`OADS-014`):** **v0.1 Draft Open RFC** on the **Wave 3 (Q4 2027+)** roadmap. Published openly for community specification review and defensive prior-art attribution; not yet shipped as a native database extension.

---

## 1. RFC Metadata Header

| Field | Value |
|---|---|
| **RFC ID** | `OADS-014` |
| **Standard Name** | **AWP** (Agent World Protocol) |
| **Reference CLI / Broker** | `awp-broker` (vendor-neutral, zero `-DB` suffix) |
| **Status** | `v0.1 Draft RFC` — **Wave 3 (Q4 2027+ Roadmap)** |
| **License** | Specification: `CC-BY-4.0` · Reference Tool & Schemas: `Apache-2.0` |
| **Repositories** | RFC & TCK: `HeliosDatabase/open-agent-data-standards` · Reference Tool: Shared Public Workspace `HeliosDatabase/agent-data-tools` (`crates/awp-broker`) |
| **Zenodo Plan** | Protected in **Omnibus DOI (#0)** (`00-OMNIBUS-OPEN-AGENT-DATA-STANDARDS-WHITEPAPER`); eligible for standalone follow-on DOI at Wave 3 release |
| **Authors** | HeliosDB Research & Engineering (`HeliosDatabase`, `support@heliosdb.com`) |
| **Reference Engine** | Powered by HeliosDB (`Nano`, `Lite`, `Full`) |

---

## 2. Abstract & Unowned Market Vacuum (Before vs. After)

The agent ecosystem rapidly standardized two communication planes:
- **MCP (Model Context Protocol):** *Agent ↔ Tool* invocation.
- **A2A (Agent-to-Agent Protocol):** *Agent ↔ Agent* peer messaging and task delegation.

What remains completely unstandardized is the **missing third pillar: *Agent ↔ Shared World State***. When 5 to 500 autonomous agents collaborate on an incident response, codebase refactor, financial reconciliation, or robotics mission over A2A message queues alone, they suffer from **split-brain hallucination**:
- Agent A asserts a hypothesis (`BELIEF`) that contradicts Agent B's verified observation (`CLAIM`), yet neither sees the contradiction until corrupted artifacts land in production.
- A worker agent crashes mid-task holding an implicit task ownership; orchestrators either hang waiting on stale timeouts or spawn duplicate workers that race on the same rows.
- Polling loops burn millions of LLM tokens checking whether world state shifted meaningfully, because traditional SQL triggers only match exact lexical equality—not **semantic drift**.

**AWP (`OADS-014`)** defines an open, vendor-neutral **Transactional World Blackboard** protocol providing:
1. Four first-class ACID state objects: `BELIEF`, `CLAIM`, `TASK_LEASE`, and `ARTIFACT`.
2. **Write-time semantic conflict detection (`CONTRADICTS`)** combining vector neighborhood search (HNSW) with deterministic SQL/predicate rules inside `COMMIT`.
3. **Branch-per-worker isolation (`0.45 ms` native CoW forks) + 3-way semantic merge**, so parallel workers explore and mutate world state without locking `main`.
4. **Crash-safe fenced lease handoff**, preserving partial branch checkpoints when a worker dies so a successor resumes immediately.
5. **Cognitive reactive triggers (`CREATE AGENT WATCH ... WHEN SEMANTIC_DRIFT(...) WAKE AGENT ...`)** that wake sleeping agents over MCP/A2A only when world meaning actually diverges.

### Before vs. After AWP

| Dimension | Before AWP (Ad-Hoc Redis + A2A Messages + Custom Orchestrator) | After AWP (`OADS-014` Standard) |
|---|---|---|
| **Multi-Agent Coordination** | Ephemeral chat messages in A2A/Kafka; no durable ACID shared belief graph | Typed transactional blackboard (`BELIEF`, `CLAIM`, `TASK_LEASE`, `ARTIFACT`) with MVCC snapshot isolation |
| **Contradiction Handling** | Silent semantic divergence; two agents publish contradictory conclusions | Atomic `CONTRADICTS` detection at `COMMIT`/`MERGE` via HNSW + SQL invariants; automatic escalation or branch quarantine |
| **Parallel Worker Isolation** | Shared mutable tables (lock contention) or slow multi-second container clones | `0.45 ms` Copy-on-Write branch-per-worker + deterministic 3-way semantic merge |
| **Worker Crash Recovery** | Lost in-flight state or split-brain double execution after lease timeout | Monotonic fencing epochs + preserved worker branch checkpoint handed off cleanly to successor |
| **Agent Wake-Up Semantics** | Tight polling loops or noisy `LISTEN/NOTIFY` firing on trivial byte edits | `CREATE AGENT WATCH ... WHEN SEMANTIC_DRIFT(...)` wakes agents via A2A/MCP only on meaningful state change |
| **Stack Footprint** | Redis + Postgres + Pinecone + Kafka + Temporal + LangGraph glue (6+ services) | 60-sec `awp-broker` over PG/MySQL/Oracle today; **1 container = 1 HeliosDB** natively |

---

## 3. Formal Specification

### 3.1 SQL / DDL Grammar (EBNF)

AWP extends standard SQL with declarative world namespaces, typed blackboard entities, semantic conflict policies, and cognitive watches:

```ebnf
world_ddl        ::= "CREATE" "AGENT" "WORLD" ident
                     "(" world_option ("," world_option)* ")" ";"

world_option     ::= "EMBED_MODEL" string_lit
                   | "DEFAULT_BRANCH_MODE" ("SOFT" | "ADAPTIVE" | "EPHEMERAL")
                   | "CONTRADICTION_THRESHOLD" float_lit
                   | "LEASE_TTL_MS" int_lit

assert_stmt      ::= "ASSERT" ("BELIEF" | "CLAIM") ident
                     "IN" "WORLD" ident
                     "SUBJECT" expr
                     "PREDICATE" expr
                     "OBJECT" expr
                     ["CONFIDENCE" float_lit]
                     ["EVIDENCE" "(" expr ("," expr)* ")"]
                     ["TTL" interval_lit]
                     ["ON" "CONTRADICTION" ("REJECT" | "QUARANTINE" | "BRANCH" | "SUPERSEDE")] ";"

lease_stmt       ::= "ACQUIRE" "TASK_LEASE" ident
                     "IN" "WORLD" ident
                     "FOR" "AGENT" string_lit
                     "TTL" interval_lit
                     ["FORK" "BRANCH" ident ["MODE" branch_mode]]
                     ["ON" "EXPIRE" ("HANDOFF_CHECKPOINT" | "ABORT_BRANCH")] ";"

handoff_stmt     ::= "HANDOFF" "TASK_LEASE" ident
                     "TO" "AGENT" string_lit
                     "MIN_EPOCH" int_lit ";"

merge_world_stmt ::= "MERGE" "WORLD" "BRANCH" ident "INTO" ident
                     "CHECK" "CONTRADICTS" "(" float_lit ")"
                     ["RESOLVE" ("HIGHEST_CONFIDENCE" | "NEWEST_EVIDENCE" | "ESCALATE_AGENT" string_lit | "ABORT")] ";"

watch_ddl        ::= "CREATE" "AGENT" "WATCH" ident
                     "ON" "WORLD" ident
                     "FOR" ("BELIEF" | "CLAIM" | "TASK_LEASE" | "ARTIFACT" | "ANY")
                     "WHEN" watch_condition
                     ["DEBOUNCE" interval_lit]
                     "WAKE" "AGENT" string_lit
                     "VIA" ("A2A" | "MCP" | "WEBHOOK") string_lit
                     ["WITH" "CONTEXT" expr] ";"

watch_condition  ::= "SEMANTIC_DRIFT" "(" ident "," float_lit ")"
                   | "CONTRADICTS" "(" ident "," float_lit ")"
                   | "LEASE_EXPIRED" "(" ident ")"
                   | sql_boolean_expr
```

#### Concrete SQL Example

```sql
CREATE AGENT WORLD incident_2027_09 (
    EMBED_MODEL 'local:bge-small-en-v1.5-int8',
    DEFAULT_BRANCH_MODE SOFT,
    CONTRADICTION_THRESHOLD 0.88,
    LEASE_TTL_MS 15000
);

-- Worker forks an isolated 0.45ms world branch bound to a fenced lease
ACQUIRE TASK_LEASE 'root_cause_db_latency'
IN WORLD incident_2027_09
FOR AGENT 'agent://sre-investigator-04'
TTL INTERVAL '30 seconds'
FORK BRANCH 'w/sre-04-rc' MODE SOFT
ON EXPIRE HANDOFF_CHECKPOINT;

-- Assert a verifiable claim with provenance evidence
ASSERT CLAIM 'pg_wal_saturation'
IN WORLD incident_2027_09
SUBJECT 'cluster:payments-eu-1'
PREDICATE 'primary_bottleneck'
OBJECT 'NVMe WAL fsync queue depth saturated at 98%'
CONFIDENCE 0.94
EVIDENCE ('hdb://main@4829104', 'artifact://prom-snapshot-991')
ON CONTRADICTION QUARANTINE;

-- Cognitive reactive trigger: wake Security Lead only if root-cause narrative drifts semantically
CREATE AGENT WATCH watch_rc_drift
ON WORLD incident_2027_09
FOR CLAIM
WHEN SEMANTIC_DRIFT(object_emb, 0.22) OR CONTRADICTS(object_emb, 0.88)
DEBOUNCE INTERVAL '2 seconds'
WAKE AGENT 'agent://incident-commander'
VIA A2A 'https://agents.internal/a2a/commander'
WITH CONTEXT 'COMPILE CONTEXT ON WORLD incident_2027_09 TOP 20';
```

### 3.2 Wire / HTTP / MCP Protocol Specification

AWP exposes three interoperable bindings sharing identical canonical JSON/Protobuf envelopes:
1. **SQL Wire Extension:** PGv3/MySQL extended protocol statements intercepted by `awp-broker` or executed natively by HeliosDB.
2. **HTTP/2 + SSE Control Plane (`/awp/v1/...`):**
   - `POST /awp/v1/worlds/{world}/leases` — acquire or renew fenced `TASK_LEASE`, returns `{ lease_id, fence_epoch, branch_id, checkpoint_scn, expires_at }`.
   - `POST /awp/v1/worlds/{world}/commit` — atomic batch commit of `BELIEF`/`CLAIM`/`ARTIFACT` mutations + `CONTRADICTS` check.
   - `POST /awp/v1/worlds/{world}/branches/{branch}/merge` — 3-way semantic merge into target branch.
   - `GET /awp/v1/worlds/{world}/watches/{watch}/stream` — Server-Sent Events push stream for A2A/MCP bridge workers.
3. **MCP Tool Manifest (`awp.*`):**
   - `awp.acquire_lease`, `awp.heartbeat_lease`, `awp.assert_belief`, `awp.assert_claim`, `awp.publish_artifact`, `awp.merge_world`, `awp.register_watch`.

#### Canonical Commit Response & Conflict Envelope (JSON)

```json
{
  "awp_version": "0.1",
  "world": "incident_2027_09",
  "branch": "w/sre-04-rc",
  "commit_scn": 4829211,
  "fence_epoch": 7,
  "status": "CONFLICT_QUARANTINED",
  "contradictions": [
    {
      "incoming_id": "clm_01JAWP9X2",
      "existing_id": "clm_01JAWP8M0",
      "existing_agent": "agent://net-diag-02",
      "subject": "cluster:payments-eu-1",
      "predicate": "primary_bottleneck",
      "cosine_similarity": 0.91,
      "polarity_conflict": "MUTUALLY_EXCLUSIVE_SINGLETON",
      "rule_id": "sql_rule:unique_active_bottleneck_per_subject",
      "quarantine_branch": "q/conflict-4829211"
    }
  ],
  "triggered_watches": ["watch_rc_drift"]
}
```

### 3.3 Core Data Structures & Algorithms

```rust
/// Typed blackboard entity stored with MVCC versioning + quantized semantic fingerprint
#[repr(C)]
pub struct AwpEntity {
    pub entity_id: [u8; 16],          // UUIDv7 (time-sortable)
    pub kind: EntityKind,             // Belief = 1, Claim = 2, TaskLease = 3, Artifact = 4
    pub world_id: u64,
    pub branch_id: u64,
    pub created_scn: u64,
    pub expires_at_ms: u64,           // 0 = non-expiring
    pub author_agent_hash: [u8; 32],  // SHA-256 of agent SPIFFE/DID identity
    pub fence_epoch: u64,             // Verified against active TASK_LEASE epoch
    pub confidence_q16: u16,          // Fixed-point [0.0000 .. 1.0000]
    pub polarity: i8,                 // -1 (negation), 0 (neutral), +1 (affirmation)
    pub subject_hash: [u8; 16],       // XXH3-128 canonical subject key
    pub predicate_hash: [u8; 16],     // XXH3-128 canonical predicate key
    pub pq_code: [u8; 64],            // 64-byte Product Quantization semantic vector
    pub content_digest: [u8; 32],     // BLAKE3 of canonical JSON/artifact payload
}

/// Crash-safe fenced task lease with branch checkpoint pointer
pub struct TaskLease {
    pub lease_id: [u8; 16],
    pub owner_agent: String,
    pub fence_epoch: u64,             // Strictly monotonic; rejects zombie worker commits
    pub worker_branch_id: u64,        // Isolated CoW branch
    pub last_checkpoint_scn: u64,     // Last verified safe state inside worker_branch_id
    pub heartbeat_deadline_ms: u64,
    pub state: LeaseState,            // Active | HandingOff | Reclaimed | Committed | Aborted
}
```

#### Algorithm 1: Two-Stage Write-Time `CONTRADICTS` Detection (Zero LLM Calls on Hot Path)

Executed synchronously inside the commit critical section before WAL durability acknowledgment:
1. **Fence Verification:** Assert `tx.fence_epoch == lease_table[tx.lease_id].fence_epoch`. If stale, abort immediately with `ERR_STALE_FENCE_EPOCH` (zombie worker rejected in $O(1)$).
2. **Stage A — Exact Structural & SQL Predicate Filter ($<50\,\mu\text{s}$):** Index lookup on `(world_id, branch_visibility, subject_hash, predicate_hash)` evaluating registered uniqueness/cardinality rules (e.g., singleton `CLAIM` per `(subject, predicate)` or polarity inversion `a.polarity == -b.polarity`).
3. **Stage B — Semantic Neighborhood Probe ($<400\,\mu\text{s}$):** Execute top-$k$ (`k=16`) ANN lookup over the persistent PQ-HNSW index filtered by `subject_hash` (or global world scope for untyped beliefs). For candidates with $\cos(\mathbf{v}_{\text{new}}, \mathbf{v}_{\text{old}}) \ge \tau_{\text{sim}}$:
   - If `polarity` differs, or `object_hash` differs while predicate is marked `FUNCTIONAL_SINGLETON`, or deterministic NLI/contradiction score (optional local quantized cross-encoder `<2 ms`) exceeds $\tau_{\text{contra}}$, emit a `ContradictionRecord`.
4. **Resolution Dispatch:** Per `ON CONTRADICTION` policy:
   - `REJECT`: rollback transaction atomically.
   - `QUARANTINE`: commit onto an isolated `q/conflict-<scn>` CoW branch and emit a watch event.
   - `SUPERSEDE`: mark lower-confidence/older `BELIEF` superseded via MVCC end-SCN while retaining lineage.

#### Algorithm 2: 3-Way Semantic World Merge

Given base snapshot $B$, target branch $T$, and worker branch $W$:
1. Compute compact branch deltas $\Delta_T = \text{diff}(B, T)$ and $\Delta_W = \text{diff}(B, W)$ in $O(|\Delta_T| + |\Delta_W|)$ using native branch bitmaps / LSM delta iterators.
2. Non-overlapping `ARTIFACT` and `BELIEF` inserts merge cleanly.
3. Overlapping `(subject, predicate)` updates or semantically proximate `CLAIM`s ($\cos \ge \tau$) run `CONTRADICTS` resolution (`HIGHEST_CONFIDENCE`, `NEWEST_EVIDENCE`, or `ESCALATE_AGENT`).
4. Commit merged delta atomically onto $T$ with a single MVCC SCN, advancing the world centroid vector $\boldsymbol{\mu}_w$ for `SEMANTIC_DRIFT` watches:
   $$\text{drift}(w, t) = 1 - \cos\!\left(\boldsymbol{\mu}_w^{(t)},\ \boldsymbol{\mu}_w^{(t_{\text{ack}})}\right)$$
   If $\text{drift}(w, t) \ge \theta_{\text{watch}}$ and debounce elapsed, enqueue idempotent A2A/MCP wake-up delivery with at-least-once outbox guarantees.

---

## 4. 60-Second Drop-In Adapter (`awp-broker`)

Teams using **PostgreSQL, MySQL, or Oracle** today can adopt AWP in 60 seconds with zero database migration using the Apache-2.0 `awp-broker` standalone daemon (built on `HeliosProxy` + an embedded local ONNX/HNSW sidecar index).

### 60-Second Quickstart

```bash
# 1. Install vendor-neutral CLI & broker
cargo install awp-broker   # or: docker run -p 5439:5439 -p 8090:8090 ghcr.io/heliosdatabase/awp-broker

# 2. Point awp-broker at existing PostgreSQL, MySQL, or Oracle
awp-broker init --upstream "postgres://app:pass@prod-pg:5432/agents" --schema awp_sys
awp-broker serve \
  --upstream "postgres://app:pass@prod-pg:5432/agents" \
  --pg-listen 127.0.0.1:5439 \
  --http-listen 127.0.0.1:8090 \
  --mcp-enable \
  --embed-model local:bge-small-en-v1.5-int8

# 3. Connect agents via standard SQL (port 5439), HTTP/SSE (8090), or MCP
awp-broker watch list --world incident_2027_09
```

### Proxy Emulation Mechanics & Honest Performance Cliff

| AWP Primitive | Emulation Over PG / MySQL / Oracle (`awp-broker`) | Trade-Off / Performance Cliff |
|---|---|---|
| **Blackboard Tables** | Creates `_awp_entities`, `_awp_leases`, `_awp_watches`, `_awp_outbox` in target RDBMS | Fully ACID; works on PG 14+, MySQL 8+, Oracle 19c/23ai/26ai |
| **Worker Branches** | Emulated via `branch_id` column predicate rewriting + copy-on-read shadow rows | High write amplification; cannot isolate arbitrary user schema DDL/tables at `0.45 ms` |
| **`CONTRADICTS` Search** | Sidecar HNSW synced via WAL/binlog/trigger tail (or `pgvector` query in extra RTT) | Extra `3–15 ms` network RTT + eventual sync lag unless serialized via heavy table locks |
| **`SEMANTIC_DRIFT` Watch** | Broker polls outbox / PG `LISTEN` and recomputes centroid externally | Scaling past ~20 concurrent agent worlds saturates connection pool & broker RAM |

> **Graduation Path:** Swap `--upstream` to a single **HeliosDB-Nano**, **Lite**, or **Full** endpoint (`--native-awp`) to bypass shadow-table emulation completely and execute AWP inside the storage kernel at `1,000×` throughput.

---

## 5. 1,000× Native Architecture Across HeliosDB Nano, Lite, and Full

### Native Feature Matrix

| Capability | **HeliosDB-Nano** (`Apache-2.0`, Single-Binary) | **HeliosDB-Lite** (`Commercial HeliosCore`) | **HeliosDB-Full** (`Commercial Sovereign Distributed`) |
|---|---|---|---|
| **Branch-per-Worker** | Native `0.45 ms` 5-mode CoW branching (`SOFT`/`EPHEMERAL`), `~1.00×` (`0%` slowdown on `main` at 100 live branches) | Pure-Rust `HeliosCore` `O_DIRECT` CAS extents + `SegmentHeader.branch_bitmap` — `<1 ms` forks over multi-TB worlds | Cross-node Multi-Raft `"Helios Cubits"` global world forks + `<100 ms` live agent-world migration |
| **Semantic `CONTRADICTS`** | Persistent `0 B`-RAM PQ-HNSW + `f32` HNSW + BM25 in-process inside ACID commit | NVMe-Direct SIMD pushdown (`16× PQ`) + `HeliosProxy` L3 semantic cache + Oracle TNS/PL-SQL access | 10-modality contradiction checks (text, image, code-AST, graph) + GPU kernel fusion + ISO `GQL` belief graphs |
| **Idle Swarm Memory** | Compact RocksDB LSM footprint (~71 MB binary) | **`0-MB` Hibernation** of 100,000 idle agent worlds on NVMe + per-world **ZKE** encryption | Tiered Iceberg lakehouse archive + **AMOQO** automatic hot/warm/cold world placement |
| **Cognitive Watches** | Native in-engine centroid tracker + built-in MCP / `/realtime/v1` push | ZKE-scoped multi-tenant event fan-out + `HeliosProxy` Causal Replay audit | `62K-LOC Wasmtime` custom watch evaluators + **Blockchain-CRDT** cross-region worlds + Post-Quantum `ML-DSA` signed handoffs |
| **Protocol Reach** | PG + MySQL + SQLite + HTTP + MCP | PG + MySQL + **Oracle TNS/PL-SQL** + HTTP + MCP | **20 simultaneous protocols** (SQL, GQL/Bolt, Redis RESP, Kafka/NATS-style streams, S3/Iceberg, MCP, A2A) |

### The `1 Container = 1 Engine` Simplification

```mermaid
flowchart LR
    subgraph LEGACY["Legacy Multi-Agent World Stack (6–8 Containers, ~12 GB RAM)"]
        L1["PostgreSQL<br/>Task State"]
        L2["Pinecone/Qdrant<br/>Belief Vectors"]
        L3["Redis<br/>Leases & PubSub"]
        L4["Temporal/Kafka<br/>Lease Handoff & Events"]
        L5["Neo4j<br/>Entity/Belief Graph"]
    end
    subgraph HELIOS["1 Container = 1 HeliosDB Engine (Nano ~71 MB / Lite ~60 MB / Full ~31 MB+)"]
        H1["Single ACID Storage Kernel<br/>0.45 ms Worker Branches · PQ-HNSW CONTRADICTS<br/>Fenced Leases · SEMANTIC_DRIFT Watches · MCP/A2A"]
    end
    LEGACY ==>|"Zero-rewrite OADS-014 upgrade"| HELIOS
```

An AWP multi-agent system developed locally against `1 Container = HeliosDB-Nano` promotes untouched to `1 Container = HeliosDB-Lite` (VPC `0-MB` ZKE + Oracle compatibility) or `1 Container = HeliosDB-Full` (global 20-protocol sovereign swarm) with **zero application code changes**.

---

## 6. Security Model, Failure Modes & Conformance Test Matrix (TCK)

### Security Model
- **Agent Identity & Least Privilege:** Every `TASK_LEASE` and `ASSERT` binds to an authenticated agent principal (OIDC/SPIFFE JWT or `DataLease` `OADS-013` scoped capability token).
- **Fencing Against Zombie Agents:** Stale workers holding expired leases cannot mutate `main` or forge `CLAIM`s; every write verifies `fence_epoch` atomically under row/branch lock.
- **Taint Propagation (`OADS-003` Interop):** `BELIEF`s derived from untrusted external web/tool outputs inherit `TrustTags` taint labels; worlds can enforce `REQUIRE TRUST_LEVEL >= VERIFIED` before promoting a `CLAIM` or firing an external `WAKE AGENT` action.
- **Zero-Knowledge Tenant Isolation (Lite/Full):** Per-world ZKE keys isolate tenant belief graphs and vector indexes against cross-tenant inspection.

### Failure Modes & Recovery Matrix

| Failure Mode | Detection Mechanism | Automated Recovery Guarantee |
|---|---|---|
| **Worker Process Crash Mid-Task** | `heartbeat_deadline_ms` expiry on `TASK_LEASE` | Lease transitions to `HandingOff`; worker CoW branch + `last_checkpoint_scn` preserved intact; successor attaches with `fence_epoch + 1` |
| **Network Partition / Zombie Worker** | Monotonic `fence_epoch` check at commit & merge | Partitioned worker writes rejected with `ERR_STALE_FENCE_EPOCH`; zero split-brain corruption |
| **Semantic Contradiction Storm** | `CONTRADICTS` rate limiter & quarantine cap | Conflicting claims routed to `q/conflict-*` branches; `incident-commander` watch fired with debounced summary |
| **Watch Delivery Target Down** | Transactional outbox retry queue with exponential backoff | At-least-once delivery with idempotency key `(watch_id, trigger_scn)` |
| **Broker Crash (Drop-In Mode)** | Durable state stored in upstream RDBMS; HNSW rebuilt from `_awp_entities` | Zero committed belief/lease loss; cold rebuild finishes in seconds |

### Conformance Test Suite (`oads-tck --suite oads-014`)

| Test ID | Target Behavior Verified | Required Pass Tiers |
|---|---|---|
| `AWP-TCK-001` | ACID durability & MVCC visibility across `BELIEF`, `CLAIM`, `TASK_LEASE`, `ARTIFACT` | Adapter (PG/MySQL/Oracle) + Nano + Lite + Full |
| `AWP-TCK-002` | Zombie worker rejection via strictly monotonic `fence_epoch` under concurrent partition | All tiers |
| `AWP-TCK-003` | Crash-safe `HANDOFF_CHECKPOINT` preserves partial branch writes to successor agent | All tiers |
| `AWP-TCK-004` | Write-time `CONTRADICTS` detects cosine $\ge 0.88$ + singleton conflict within commit | All tiers |
| `AWP-TCK-005` | 3-way semantic merge (`HIGHEST_CONFIDENCE` & `QUARANTINE`) across 20 concurrent worker branches | All tiers (native `<10 ms` gate on Nano/Lite/Full) |
| `AWP-TCK-006` | `CREATE AGENT WATCH ... WHEN SEMANTIC_DRIFT(...)` fires on semantic shift and suppresses lexical-only no-ops | All tiers |
| `AWP-TCK-007` | End-to-end A2A + MCP tool manifest parity & idempotent delivery under webhook retry | All tiers |

---

## 7. Day-1 Viral Launch Plan

1. **Flagship 45-Second Live Demo — *"50 Agents, 1 Shared Brain, Zero Split-Brain"*:**
   - Spin up 50 parallel incident-response agents (using Claude Code / LangGraph / CrewAI via MCP + A2A) against a simulated production outage.
   - Deliberately inject a **rogue hallucinating agent** asserting a false root cause AND `kill -9` 10 mid-flight workers.
   - Terminal split-screen shows: (a) `CONTRADICTS` catching and quarantining the hallucinated claim in `<1 ms`, (b) `HANDOFF_CHECKPOINT` seamlessly transferring all 10 dead workers' `0.45 ms` branches with zero lost work, and (c) `SEMANTIC_DRIFT` waking the Commander agent automatically.
2. **Narrative Wedge (Show HN / X / DevRel):**
   - Headline: *"MCP gave agents tools. A2A gave agents chat. Nobody gave agents a shared transactional world. Meet AWP (Apache-2.0)."*
   - Directly targets the #1 frustration of multi-agent builders in 2026–2027 (LangGraph, AutoGen, CrewAI, OpenAI Swarm/Agents SDK): fragile ad-hoc blackboard state.
3. **Ecosystem Drop-In Integrations (Week 1):**
   - Ready-made `awp-broker` plugins for **LangGraph**, **CrewAI**, **Google ADK (A2A)**, and **MCP** — all working against existing Postgres in 60 seconds, with a 1-flag `--engine helios-nano` benchmark toggle showing `1,000×` faster worker branching.
4. **Standardization Outreach:**
   - Submit `OADS-014` as an informational companion RFC to the **Linux Foundation Agentic AI Foundation (AAIF)** working groups alongside MCP and A2A.

---

## 8. Zenodo Citation & Attribution Block

[![DOI](https://zenodo.org/badge/DOI/10.5281/zenodo.XXXXXXX.svg)](https://doi.org/10.5281/zenodo.XXXXXXX)  
*(Covered under the **OADS Omnibus Master Preprint DOI #0**; standalone Wave 3 DOI reserved upon reference release.)*

```bibtex
@techreport{heliosdb2026oads014,
  author       = {{HeliosDB Research \& Engineering}},
  title        = {{OADS-014: AWP (Agent World Protocol) — Transactional Blackboard, Semantic Conflict Detection, and Cognitive Reactive Triggers}},
  institution  = {HeliosDatabase},
  year         = {2026},
  month        = dec,
  type         = {Open Standard Draft RFC (v0.1)},
  number       = {OADS-014},
  note         = {Part of the Open Agent-Data Standards (OADS-001 to OADS-020) Omnibus Preprint. Reference implementation: Powered by HeliosDB.},
  doi          = {10.5281/zenodo.XXXXXXX},
  url          = {https://doi.org/10.5281/zenodo.XXXXXXX}
}
```

**Attribution:** Authored by **HeliosDB Research & Engineering** (`HeliosDatabase`, `support@heliosdb.com`).  
**Reference Engine:** **Powered by HeliosDB**. Open specification licensed under `CC-BY-4.0`; reference broker (`awp-broker`) licensed under `Apache-2.0`.
