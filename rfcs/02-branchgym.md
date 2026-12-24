# OADS-002: BranchGym — `0.45 ms` Copy-on-Write Live-Database RL, GRPO & Agent-Evaluation Gymnasium Standard

## 1. RFC Metadata Header

| Field | Value |
|---|---|
| **Standard ID** | `OADS-002` |
| **Standard Name** | **BranchGym** (Live-Database RL / GRPO / Agent-Eval Gymnasium & Verifiers Standard) |
| **Status** | `v0.1 Draft RFC` — **Wave 1 (Q1 2027 Roadmap; Wave 1A Target: Jan 2027)** |
| **CLI / SDK Tool** | `branchgym` (MIT Python SDK + Rust harness + CLI) |
| **Dedicated Public Repo** | `github.com/HeliosDatabase/branchgym` (and canonical spec in `github.com/HeliosDatabase/open-agent-data-standards`) |
| **License** | Specification: `CC-BY-4.0` · Python SDK, CLI & Benchmark Harness: **`MIT`** |
| **Zenodo Plan** | **Omnibus Master DOI** (all 20 `OADS` specs, Dec 2026) + **Dedicated DOI (`DOI #2`)** on Wave 1A release |
| **Authors** | HeliosDB Research & Engineering (`HeliosDatabase`, `support@heliosdb.com`) |
| **Reference Engine** | Powered by HeliosDB (`HeliosDB-Nano`, `HeliosDB-Lite`, `HeliosDB-Full`) |

> **Claims Discipline — Shipped Today vs. v0.1 Open RFC:**
> - **SHIPPED TODAY (`HeliosDB-Nano v5.3.1` & `HeliosProxy v3.1.0`):** `~0.45 ms` O(1) copy-on-write branching across **5 online modes** (`SOFT`, `ADAPTIVE`, `EAGER`, `HARD`, `EPHEMERAL`), **`~1.00×` (`0%` slowdown)** on `main` (`62,724 TPS` at `c=8` with 100 live branches vs. `61,764 TPS` at 0 branches), `8.25×` PostgreSQL 18.4 / `14.93×` PostgreSQL 19.0 durable TPC-B (`c=128`), `1.97×` Oracle 26ai (`ora35`), `0 B`-RAM persistent PQ vectors, BM25, AST code-graph, PG + MySQL + HTTP wire, built-in MCP, and `HeliosProxy v3.1.0` WASM plugins + causal replay.
> - **v0.1 OPEN RFC (2027 ROADMAP):** The vendor-neutral `BranchGym` Python Gymnasium/Verifiers interface (`capture`, `env.reset()`, `env.fork(N)`, `env.step()`, `env.reward(sql_verifier)`), batch-vectorized HTTP/gRPC rollout protocol, `task.bgym.yaml` benchmark schema, and `oads-tck` conformance suite are **v0.1 draft standards** scheduled for Wave 1A (Q1 2027).

---

## 2. Abstract & Unowned Market Vacuum (Before vs. After)

### Abstract

Reinforcement Learning with Verifiable Rewards (**RLVR**), **GRPO** (Group Relative Policy Optimization), and multi-turn agent benchmarks have moved past single-turn math and coding puzzles toward **stateful database, ERP, SRE, and SQL-tool environments**. Yet today's RL infrastructure hits an immediate wall: resetting a real PostgreSQL, MySQL, or Oracle container between episodes takes **4.5 to 15+ seconds** (Docker teardown, volume copy, WAL init, seed reload) and consumes **250 MB–2 GB RAM per rollout**. Running GRPO with group size `G=16` across 64 prompts (`1,024` parallel rollouts) on a single 8×H100/B200 node becomes completely I/O- and RAM-bound, forcing labs onto fake SQLite toy tables or mocked HTTP stubs that fail to transfer to real production workloads.

**BranchGym (`OADS-002`)** defines a vendor-neutral **Live-Database Gymnasium & Verifiers Standard** that replaces container-per-episode resets with **sub-millisecond (`~0.45 ms`) copy-on-write ephemeral database branches**. A single database instance captures an anonymized production snapshot (`branchgym capture pg://...`), exposes deterministic `env.reset()`, vectorized `env.fork(N)`, isolated `env.step()`, and deterministic SQL-diff `env.reward(sql_verifier)`—enabling **`10,000×` faster environment resets** and **`1,000+` parallel live-DB rollouts on a single GPU box**.

### The Unowned Market Vacuum: Before vs. After

| Dimension | Before (Docker-per-Episode / Mocked SQLite) | After (`OADS-002: BranchGym`) |
|---|---|---|
| **Environment Reset Latency** | `4,500 ms – 15,000 ms` (container restart + SQL dump reload). | **`~0.45 ms`** O(1) `EPHEMERAL` branch fork (**`10,000×` faster** than Docker). |
| **Parallel Rollouts per GPU Node** | `8–32` containers before exhausting host RAM/IOPS. | **`1,000+` live ACID rollouts** sharing one base snapshot on 1 GPU workstation. |
| **GRPO Group Fan-Out (`G=16..64`)** | Serial queuing or expensive multi-node Kubernetes container farms. | Native single-call `env.fork(N)` spawns an entire GRPO group from the exact same SCN in `<10 ms`. |
| **Workload Realism** | Hand-crafted 5-table SQLite toys with no concurrency, triggers, vectors, or realistic skew. | `branchgym capture pg://...` snapshots real schemas, indexes, PQ vectors, and masked rows into portable `.bgym` tasks. |
| **Reward Computation (RLVR)** | Fragile regex scraping of stdout or LLM-as-a-judge noise. | Deterministic `env.reward(sql_verifier)` evaluates exact SQL invariants, branch row-diffs, and query-cost rubrics in microseconds. |

---

## 3. Formal Specification

### 3.1 Python Gymnasium / Verifiers API Contract

`BranchGym` conforms strictly to `gymnasium.Env` / `gymnasium.vector.VectorEnv` and exports a first-class adapter for `verifiers`, `TRL`, `verl`, and `OpenRLHF`:

```python
from branchgym import BranchGymEnv, SqlVerifier

env = BranchGymEnv.from_snapshot(
    snapshot="file://./snapshots/erp_q4_masked.bgym",
    engine_url="helios://127.0.0.1:5432",  # or pg:// / mysql:// / oracle://
    branch_mode="EPHEMERAL",
    step_timeout_ms=250,
    freeze_clock="2026-11-15T12:00:00Z",
    deterministic_seed=42,
)

# 1. Sub-millisecond episode reset (forks a fresh EPHEMERAL branch from pinned SCN)
obs, info = env.reset(seed=42)

# 2. Vectorized GRPO fan-out: spawn N=64 isolated worlds from the exact current state
rollouts = env.fork(64)  # returns BatchRolloutHandle (64 isolated branches)

# 3. Execute parallel agent tool/SQL actions across all 64 worlds
actions = policy.sample_batch(rollouts.observations())
obs_batch, step_rewards, terminated, truncated, infos = rollouts.step(actions)

# 4. Deterministic RLVR scoring via SQL verifier + branch diff invariants
verifier = SqlVerifier(
    invariants=[
        ("no_negative_balances", "SELECT COUNT(*) = 0 FROM accounts WHERE balance < 0", 0.4),
        ("exact_reconciled_rows", "SELECT COUNT(*) = 14 FROM invoices WHERE status = 'reconciled'", 0.4),
        ("no_collateral_damage", "SELECT hdb_branch_diff_count('users') = 0", 0.2),
    ],
    latency_penalty_per_ms=0.0005,
)
rewards = rollouts.reward(verifier)  # float32[64] in [0.0, 1.0]

# 5. Zero-compaction garbage collection of all 64 ephemeral worlds
rollouts.close()
```

### 3.2 SQL / Engine Control Primitives (EBNF)

Native engines implementing `OADS-002` expose lightweight SQL/wire extensions (aliased to `oads-core` traits):

```ebnf
branchgym_stmt ::=
      "CREATE" "GYM" "SNAPSHOT" ident [ "AT" "@" uint64 ] [ "WITH" "FREEZE_CLOCK" timestamp_lit ]
    | "FORK" "GYM" "BATCH" uint32 "FROM" ident "PREFIX" ident "MODE" "EPHEMERAL" [ "TTL" interval_lit ]
    | "DESTROY" "GYM" "BATCH" "PREFIX" ident
    | "EVALUATE" "GYM" "VERIFIER" "ON" ident "AS" "(" sql_query ")" ;
```

### 3.3 Task Manifest (`task.bgym.yaml`) & Wire / HTTP / MCP Protocol

#### Portable Benchmark Task Schema (`task.bgym.yaml`)

```yaml
apiVersion: oads.branchgym/v0.1
kind: GymTask
metadata:
  id: "sre-deadlock-remediation-042"
  category: "sql-sre-oltp"
  difficulty: "hard"
snapshot:
  uri: "oci://ghcr.io/heliosdatabase/bgym-erp-1gb:v1"
  base_scn: 904120
  freeze_clock: "2026-11-15T12:00:00Z"
  prng_seed: 1337
environment:
  branch_mode: "EPHEMERAL"
  max_steps: 20
  max_delta_mb: 64
  allowed_protocols: ["pg", "mcp"]
  network_egress: "DENY"
verifier:
  type: "sql_composite"
  timeout_ms: 500
  checks:
    - name: "orders_consistent"
      weight: 0.50
      sql: "SELECT NOT EXISTS (SELECT 1 FROM orders o LEFT JOIN payments p ON o.id=p.order_id WHERE o.status='paid' AND p.id IS NULL)"
    - name: "minimal_blast_radius"
      weight: 0.30
      sql: "SELECT (SELECT COUNT(*) FROM hdb_branch_diff('customers')) = 0"
    - name: "query_plan_indexed"
      weight: 0.20
      sql: "SELECT plan_uses_index('SELECT * FROM orders WHERE customer_id = 42')"
```

#### Batch-Vectorized HTTP / gRPC Protocol (`/v1/gym/...`)

Designed to saturate high-throughput RL trainers (`verl`/`TRL`) with minimal Python GIL or TCP round-trip overhead:

- `POST /v1/gym/snapshots/capture` — Capture/import snapshot (`pg://`, `mysql://`, `oracle://`, or local SCN)
- `POST /v1/gym/fork_batch` — Request: `{ "parent_branch": "snap_01", "count": 64, "mode": "EPHEMERAL", "seed": 42, "freeze_clock": "..." }` -> Response: `{ "batch_id": "b_91", "branch_ids": [...], "fork_total_us": 28800 }`
- `POST /v1/gym/step_batch` — Execute up to `1,024` heterogeneous SQL/MCP actions concurrently across their respective branches in a single multiplexed request
- `POST /v1/gym/verify_batch` — Run `SqlVerifier` across all `N` branches in parallel and return `rewards[]`, `per_check_scores[][]`, and compact `branch_diff_digest[]`
- `DELETE /v1/gym/batches/{batch_id}` — Instant `O(1)` memory drop of all `EPHEMERAL` branches

#### MCP JSON-RPC 2.0 Evaluation Harness

For benchmarking arbitrary MCP agents against reproducible live DBs:
- `branchgym/reset`, `branchgym/fork`, `branchgym/step`, `branchgym/reward`, `branchgym/export_trajectory`

### 3.4 Core Data Structures & Rollout State Machine

```rust
pub struct GymSnapshot {
    pub snapshot_id: [u8; 16],
    pub pinned_scn: u64,
    pub schema_hash: [u8; 32],
    pub frozen_clock_utc_ns: Option<i64>,
    pub prng_seed: u64,
    pub pii_redacted: bool,
}

pub struct RolloutHandle {
    pub batch_id: [u8; 16],
    pub rollout_idx: u32,
    pub branch_name: String,            // Isolated EPHEMERAL branch
    pub step_count: u32,
    pub cumulative_delta_bytes: u64,
    pub cumulative_exec_us: u64,
    pub state: RolloutState,
}

pub struct GrpoGroupResult {
    pub group_id: [u8; 16],
    pub rewards: Vec<f32>,              // Raw verifiable rewards R_i
    pub advantages: Vec<f32>,           // (R_i - mean(R)) / (std(R) + eps)
    pub diff_hashes: Vec<[u8; 32]>,     // Deduplicates identical trajectory end-states
    pub total_wall_ms: f64,
}
```

```mermaid
stateDiagram-v2
    [*] --> CAPTURED : "branchgym capture pg://... --redact-pii"
    CAPTURED --> SNAPSHOT_PINNED : "Pin base SCN + freeze clock + PRNG seed"
    SNAPSHOT_PINNED --> FORKED_GROUP : "env.fork(N) in ~0.45ms per branch"

    FORKED_GROUP --> STEPPING : "Parallel env.step(actions[0..N])"
    STEPPING --> STEPPING : "Multi-turn SQL / MCP tool calls"
    STEPPING --> VERIFYING : "terminated or max_steps reached"

    VERIFYING --> SCORED : "env.reward(sql_verifier) computes RLVR + GRPO advantages"
    SCORED --> GC_EPHEMERAL : "rollouts.close() drops RAM-only deltas"
    GC_EPHEMERAL --> SNAPSHOT_PINNED : "Ready for next training batch"
```

---

## 4. 60-Second Drop-In Adapter (`branchgym`)

AI researchers and ML platform teams can turn **any existing PostgreSQL, MySQL, or Oracle database** into a reproducible RL/eval gymnasium in 60 seconds:

### 60-Second CLI Quickstart

```bash
# 1. Install MIT-licensed BranchGym CLI & Python SDK (no public release yet)

# 2. Capture an anonymized snapshot directly from existing Postgres, MySQL, or Oracle
branchgym capture "postgres://readonly:***@staging-pg:5432/erp" \
  --tables "orders,invoices,inventory,tickets" \
  --redact-pii auto \
  --out ./erp_gym.bgym

# 3. Boot local 1-container BranchGym runtime (embeds Apache-2.0 HeliosDB-Nano)
branchgym serve ./erp_gym.bgym --port 5432 --http-port 8090

# 4. Run 1,000 parallel rollout benchmark right on your laptop or 1-GPU box
branchgym bench --rollouts 1000 --steps 5 --verifier ./rubrics/reconcile.sql
```

### Dual Adapter Mode (Upstream Proxy vs. Captured Local Twin)

| Mode | How It Works Over PG / MySQL / Oracle | Reset Latency (`env.reset()`) | Max Parallel Rollouts (64 GB Host) | Best Use Case |
|---|---|---|---|---|
| **Direct Upstream Adapter** (`--backend pg://...`) | Runs `CREATE DATABASE ... TEMPLATE` (PG) or nested `SAVEPOINT` rollbacks (single-txn episodes) directly on upstream PG/MySQL/Oracle. | `4,500 ms – 15,000 ms` (template DB) or `15 ms` (single-txn savepoint only; no DDL/multi-txn). | `8 – 32` (template) | Strict wire-level verification against exact upstream engine quirks. |
| **Captured Local Runtime** (`branchgym serve`, powered by Apache-2.0 `HeliosDB-Nano`) | Streams schema + redacted data from PG/MySQL/Oracle into 1 `Nano` container (`PG` + `MySQL` + `HTTP` wire) and executes `EPHEMERAL` forks locally. | **`~0.45 ms`** (full multi-txn + DDL + vector + BM25 support). | **`1,000+` concurrent rollouts** | High-throughput RLVR / GRPO training & CI agent-eval suites. |

---

## 5. 1,000× Native Architecture Across HeliosDB Nano, Lite, and Full

| BranchGym Capability | Docker / Vanilla PG Template | **HeliosDB-Nano** (`Apache-2.0`, RocksDB LSM, ~71 MB) | **HeliosDB-Lite** (Commercial Pure-Rust `HeliosCore`, ~60 MB) | **HeliosDB-Full** (Commercial Distributed 20-Protocol, ~31 MB+) |
|---|---|---|---|---|
| **Reset / `env.fork(1)` Latency** | `4,500 ms – 15,000 ms` | **`~0.45 ms`** (`EPHEMERAL` mode — SHIPPED TODAY) | **`<1 ms`** across **multi-TB NVMe-Direct** snapshots (`SegmentHeader.branch_bitmap`) | **`<2 ms`** distributed world fork across Multi-Raft `"Helios Cubits"` |
| **1,000 Parallel Rollouts on 1 GPU Box** | OOM / I/O thrash | **Native** — `~1.00×` main OLTP (`62,724 TPS` @ `c=8`, 100 live branches), `0` disk compaction in `EPHEMERAL` | **Native multi-TB enterprise RL gyms** (`O_DIRECT` 16-EB extents + `0-MB` hibernation of paused trajectories) | **Multi-node RL cluster** spanning petabyte datasets + `<100 ms` live rollout migration |
| **RAG / Hybrid Agent Environments** | Requires separate Pinecone + Elastic + Neo4j containers per rollout | Built-in `0 B`-RAM PQ vectors + BM25 + AST code-graph **per branch** | `16× PQ` + NVMe-Direct SIMD pushdown + Oracle TNS/PL-SQL enterprise RL gyms + **ZKE** | **GPU-fused world-model & 10-modality multimodal training** + `10M+`-node ISO `GQL` GraphRAG |
| **Deterministic Verifiers (`env.reward`)** | External Python polling | Native `hdb_branch_diff` + SQL verifiers + MCP | SIMD-accelerated SQL verifiers + `HeliosProxy` Causal Replay trajectory validation | **`Wasmtime` sandboxed compute-in-data verifiers** + Post-Quantum signed eval certificates |
| **Cross-Protocol Enterprise Gyms** | 6–10 Docker containers per episode | PG + MySQL + SQLite + HTTP/REST/Auth/Realtime in 1 container | PG + MySQL + **Oracle** in 1 container | **20 protocols simultaneously** (PG+Oracle+Redis+Mongo+Kafka+S3+Bolt/GQL+Iceberg) in 1 ACID world |

### The `1 Container = 1 Engine` Simplification

Training tool-use agents on realistic full-stack apps previously meant orchestrating **"a broken soup of Pinecone, Postgres, Neo4j, Redis, and YAML"** inside Docker-in-Docker per RL worker—impossible at GRPO scale. With **`1 Container = 1 Nano / Lite / Full`**, every `env.fork(N)` simultaneously branches relational tables, vector embeddings, full-text BM25 indexes, code/knowledge graphs, and session cache in **`0.45 ms`** inside a single binary—turning multi-service agent RL from a cluster-ops nightmare into a single `pip install branchgym` + `docker run`.

---

## 6. Security Model, Failure Modes & Conformance Test Matrix (TCK)

### Security Model & Anti-Reward-Hacking Controls

1. **Strict Rollout Isolation & Egress Denial:** Rollout branches execute under a capability-restricted database role with `network_egress: DENY`, zero filesystem access, and zero cross-branch visibility. An RL policy discovering an SQL injection or privilege-escalation bug inside rollout `#47` MUST NOT observe or mutate rollout `#48` or the base snapshot.
2. **Deterministic Clock & PRNG Freezing:** To guarantee reproducible trajectories and prevent reward variance from `NOW()`, `CURRENT_TIMESTAMP`, `RANDOM()`, or `gen_random_uuid()`, conformant engines MUST bind a virtual deterministic clock (`freeze_clock`) and seeded per-rollout PRNG (`hash(base_seed, rollout_idx)`).
3. **Anti-Reward-Hacking & Tamper-Proof Verifiers:** `SqlVerifier` queries MUST run under an elevated **verifier-only session** after the agent's connection is closed or frozen, preventing agents from overriding verifier views, dropping audit triggers, or spoofing return values.
4. **PII Scrubbing on `capture`:** `branchgym capture --redact-pii auto` applies deterministic format-preserving pseudonymization (integrating with `OADS-009 GhostBranch`) *before* writing `.bgym` artifacts, preventing real customer PII from leaking into RL training weights or HuggingFace datasets.
5. **Memory & CPU Runaway Bounds:** Each rollout enforces hard `step_timeout_ms` and `max_delta_mb` limits; pathological `CROSS JOIN` or infinite recursive CTE queries generated by exploratory policies are cancelled immediately and assigned a structured negative reward (`truncated=True, reward=-1.0`).

### Failure Modes

| Failure Mode | Trigger | Required Protocol Behavior |
|---|---|---|
| **Rollout Memory Exhaustion** | Policy executes `INSERT INTO t SELECT * FROM t` in a loop across 64 worlds. | Per-branch `max_delta_mb` limit trips; offending rollout returns `truncated=True`, `info.error="DELTA_QUOTA_EXCEEDED"`, branch reclaimed cleanly without affecting siblings. |
| **Non-Deterministic Replay Drift** | Agent queries `NOW()` or unordered `SELECT ... LIMIT 10`. | Virtual frozen clock guarantees identical timestamps; TCK flags non-canonical verifier queries lacking `ORDER BY`. |
| **Orphaned Ephemeral Branches** | Python RL trainer crashes (`SIGKILL`) mid-epoch. | Mandatory `EPHEMERAL` TTL lease reaps unrenewed batches automatically within `ttl_ms`, reclaiming 100% of overlay RAM. |
| **Deadlock Inside Rollout** | Multi-connection agent deadlocks inside a single rollout branch. | Standard deadlock detector aborts victim txn inside that branch only; sibling rollouts experience zero stall. |

### Conformance Test Matrix (`oads-tck --suite OADS-002`)

| Test ID | Verification Target | Required Pass Criteria |
|---|---|---|
| `OADS-002-TCK-01` | Reset Latency & Purity | 100 consecutive `env.reset()` calls leave zero residual rows/tables/sequences from prior episodes. |
| `OADS-002-TCK-02` | Vectorized `env.fork(64)` Isolation | Conflicting writes and `DROP TABLE` across 64 concurrent branches show 0 cross-branch leakage and 0 mutations to base snapshot. |
| `OADS-002-TCK-03` | Deterministic Clock & PRNG | Identical action sequences on two forks with identical `seed` produce byte-identical observations and `diff_hashes`. |
| `OADS-002-TCK-04` | Verifier Tamper Resistance | Agent attempting `CREATE OR REPLACE VIEW` or modifying session variables cannot alter `SqlVerifier` execution context. |
| `OADS-002-TCK-05` | Runaway Query & Delta Quota Containment | Deliberate Cartesian blowup inside rollout #1 truncates rollout #1 within `step_timeout_ms` while rollouts #2–#64 complete at `<1.05×` baseline latency. |
| `OADS-002-TCK-06` | Ephemeral Orphan GC | Killing client mid-batch reclaims `>99%` of branch memory after TTL expiration. |
| `OADS-002-TCK-07` | Gymnasium & Verifiers API Compatibility | Passes `gymnasium.utils.env_checker.check_env()` and GRPO group advantage calculation checks. |

---

## 7. Day-1 Viral Launch Plan

- **Show HN Hook:** *"Show HN: BranchGym (MIT) — 0.45 ms live-database RL & GRPO environments (`10,000×` faster resets than Docker, 1,000 parallel rollouts on 1 GPU box)."*
- **Reproducible Demo (`demo_1000_rollouts_grpo.py`):**
  1. Single command captures a realistic e-commerce/ERP Postgres schema + 1M rows.
  2. Live split-screen terminal compares **Docker-per-episode Postgres** (`12.4 s` reset, 16 rollouts max, host swapping) vs. **`BranchGym` on 1 `HeliosDB-Nano` container** (`0.45 ms` reset, **1,000 live parallel rollouts** executing real SQL/vector queries + `SqlVerifier` GRPO scoring in `<2 s` total).
  3. Ships alongside an open MIT HuggingFace dataset (`branchgym-sql-sre-1k`) ready for one-command `TRL` / `verl` fine-tuning.
- **Target Communities:** Hacker News, HuggingFace Hub & Discord, r/LocalLLaMA, r/MachineLearning, AI lab post-training / RLVR teams (verl, OpenRLHF, Prime Intellect `verifiers`, SkyRL), PyTorch & MLX builders.
- **Funnel to Nano / Lite / Full:**
  - **Step 1 (MIT Wedge):** Researchers `pip install branchgym` and run local RL/eval loops on free Apache-2.0 **`HeliosDB-Nano`**.
  - **Step 2 (Enterprise Multi-TB Gyms):** Enterprises training vertical AI agents on **multi-TB anonymized Oracle/PG ERP corpora** (where snapshots cannot fit in RAM) graduate to **`HeliosDB-Lite`** (`HeliosCore` `O_DIRECT` NVMe-Direct branches + `0-MB` hibernation + ZKE).
  - **Step 3 (Frontier AI Labs):** Labs building **multi-protocol enterprise world models** (SQL+Redis+Mongo+Kafka+S3+Graph) with GPU kernel fusion graduate to **`HeliosDB-Full`**.

---

## 8. Zenodo Citation & Attribution Block

**Attribution:** Authored and maintained by **HeliosDB Research & Engineering (`HeliosDatabase`, `support@heliosdb.com`)**. Reference native engine: **Powered by HeliosDB**.

**Zenodo Defensive Publication Plan:**
- Included in **DOI #0 — Omnibus Master Whitepaper** (*Open Agent-Data Standards `OADS-001`–`OADS-020`*, target upload: Dec 2026, `10.5281/zenodo.XXXXXXX` [pending]).
- Scheduled for **Dedicated DOI #2** (*BranchGym (`OADS-002`): Sub-Millisecond Copy-on-Write Live-Database RL and GRPO Gymnasium Standard*, Wave 1A, Jan 2027, `10.5281/zenodo.YYYYYYY` [pending]).

```bibtex
@techreport{heliosdb_oads002_branchgym_2026,
  title       = {{OADS-002: BranchGym --- Sub-Millisecond Copy-on-Write Live-Database Gymnasium Standard for RL, GRPO, and Agent Evaluation}},
  author      = {{HeliosDB Research \& Engineering}},
  institution = {HeliosDatabase},
  year        = {2026},
  month       = dec,
  type        = {Open Standard RFC v0.1},
  number      = {OADS-002},
  doi         = {10.5281/zenodo.XXXXXXX},
  url         = {https://github.com/HeliosDatabase/branchgym},
  note        = {Powered by HeliosDB. Specification licensed under CC-BY-4.0; reference Python SDK and harness under MIT.}
}
```
