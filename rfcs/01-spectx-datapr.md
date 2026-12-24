# OADS-001: SpecTX (`DataPR`) — Speculative Commit, Guarded Proofs & Multi-World `RACE` Protocol

## 1. RFC Metadata Header

| Field | Value |
|---|---|
| **Standard ID** | `OADS-001` |
| **Standard Name** | **SpecTX** (`DataPR` — Data Pull Request & Speculative Commit Protocol) |
| **Status** | `v0.1 Draft RFC` — **Wave 1 (Q1 2027 Roadmap; Wave 1A Target: Jan 2027)** |
| **CLI / Proxy Tool** | `spectx-proxy` (wire proxy) & `spectx` (CLI / approval client) |
| **Dedicated Public Repo** | `github.com/HeliosDatabase/spectx` (and canonical spec in `github.com/HeliosDatabase/open-agent-data-standards`) |
| **License** | Specification: `CC-BY-4.0` · Reference Proxy, CLI & `oads-core` crate: `Apache-2.0` |
| **Zenodo Plan** | **Omnibus Master DOI** (all 20 `OADS` specs, Dec 2026) + **Dedicated DOI (`DOI #1`)** on Wave 1A release |
| **Authors** | HeliosDB Research & Engineering (`HeliosDatabase`, `support@heliosdb.com`) |
| **Reference Engine** | Powered by HeliosDB (`HeliosDB-Nano`, `HeliosDB-Lite`, `HeliosDB-Full`) |

> **Claims Discipline — Shipped Today vs. v0.1 Open RFC:**
> - **SHIPPED TODAY (`HeliosDB-Nano v5.3.1` & `HeliosProxy v3.1.0`):** The underlying storage and wire primitives exist and are verified in production binaries today: `~0.45 ms` O(1) copy-on-write branching across **5 online modes** (`SOFT`, `ADAPTIVE`, `EAGER`, `HARD`, `EPHEMERAL`), **`~1.00×` (`0%` slowdown)** on `main` (`62,724 TPS` at `c=8` with 100 live branches vs. `61,764 TPS` at 0 branches), `8.25×` PostgreSQL 18.4 / `14.93×` PostgreSQL 19.0 durable TPC-B (`c=128`), `1.97×` Oracle 26ai (`ora35`), `hdb_branch_diff`, 3-way `MERGE BRANCH`, `0 B`-RAM persistent PQ vectors, BM25, AST code-graph, PG + MySQL + HTTP wire, built-in MCP, and `HeliosProxy v3.1.0` programmable WASM data-plane + causal replay.
> - **v0.1 OPEN RFC (2027 ROADMAP):** The vendor-neutral `SpecTX` SQL/DDL syntax (`BEGIN PROPOSAL`, `GUARD`, `PROVE PROPOSAL`, `RACE ... PROMOTE TOP 1 WITH REBASE`), `.dpr.json` signed manifest format, `spectx-proxy` standalone adapter over PostgreSQL/MySQL/Oracle, GitHub/Slack Data PR bots, and `oads-tck` conformance suite are **v0.1 draft standards** scheduled for Wave 1A (Q1 2027).

---

## 2. Abstract & Unowned Market Vacuum (Before vs. After)

### Abstract

Autonomous AI coding, SRE, finance, and customer-operations agents routinely require **write access** to live operational databases. Classical ACID SQL transactions (`BEGIN` / `COMMIT` / `ROLLBACK`) were designed for short-lived, deterministic human or application code—never for probabilistic LLM loops that may hallucinate `DELETE FROM orders` without a `WHERE` clause, execute destructive schema migrations, or explore five competing remediation hypotheses in parallel.

**SpecTX (`OADS-001`)** introduces a vendor-neutral **Speculative Commit & Data Pull Request (`DataPR`)** layer above standard SQL, HTTP, and MCP. Instead of granting AI agents raw `COMMIT` authority against `main`, SpecTX forces agent mutations into isolated **proposals** (`BEGIN PROPOSAL`), enforces declarative storage-level **invariants** (`GUARD`), generates cryptographically signed, human- and CI-reviewable **proof manifests** (`PROVE PROPOSAL` -> `.dpr.json`), orchestrates parallel multi-world hypothesis tournaments (`RACE N PROPOSALS ... SCORE BY ... PROMOTE TOP 1 WITH REBASE`), and executes deterministic three-way rebased promotion or instant atomic rollback (`PROMOTE` / `REVERT`).

### The Unowned Market Vacuum: Before vs. After

| Dimension | Before (`Raw SQL COMMIT` + Ad-Hoc Agent Guardrails) | After (`OADS-001: SpecTX / DataPR`) |
|---|---|---|
| **Agent Write Authority** | Binary choice: read-only (useless) or full `COMMIT` (catastrophic blast radius). | Agents receive `PROPOSE` privilege only; `PROMOTE` requires passing `GUARD` proofs and/or signed approval. |
| **Human / CI Review of Data Changes** | Reviewing raw SQL strings in chat logs without knowing actual row counts, triggers, or cascade impact. | Signed `.dpr.json` Data PR shows exact row-level diff, affected PK hashes, DDL deltas, and guard verdicts before touching `main`. |
| **Multi-Hypothesis Exploration** | Sequential try/fail loops that mutate state or spin up multi-GB database clones taking minutes. | `RACE N PROPOSALS` evaluates `N` competing agent plans in parallel isolated worlds, scores them with SQL verifiers, and rebases the winner. |
| **Post-Incident Recovery** | Point-in-time recovery (PITR) restores the *entire* database, losing legitimate concurrent traffic. | `REVERT PROPOSAL <id>` cleanly reverses a promoted proposal via recorded inverse deltas or MVCC provenance without halting `main`. |
| **Cross-Engine Adoption** | Vendor-specific branching APIs (Neon, Dolt) require full database migration first. | Drop `spectx-proxy` in front of existing **PostgreSQL, MySQL, or Oracle** in 60 seconds; upgrade natively to HeliosDB for `1,000×` speed. |

---

## 3. Formal Specification

### 3.1 SQL / DDL Grammar (EBNF)

SpecTX extends ANSI SQL with six session-level and DDL statements parsed by `oads-core` (and intercepted transparently by `spectx-proxy` or native engines):

```ebnf
spectx_stmt      ::= begin_proposal_stmt
                   | guard_stmt
                   | prove_proposal_stmt
                   | race_proposals_stmt
                   | promote_proposal_stmt
                   | revert_proposal_stmt ;

begin_proposal_stmt ::=
    "BEGIN" "PROPOSAL" ident
    [ "FROM" ( ident | "@" uint64 ) ]
    [ "MODE" ( "SOFT" | "ADAPTIVE" | "EAGER" | "HARD" | "EPHEMERAL" ) ]
    [ "TTL" interval_literal ]
    [ "AUTHOR" string_literal ]
    [ "REASON" string_literal ]
    [ "WITH" "(" guard_clause { "," guard_clause } ")" ] ;

guard_stmt ::=
    "CREATE" [ "OR" "REPLACE" ] "GUARD" ident
    "ON" ( "DATABASE" | "SCHEMA" ident | "TABLE" table_ref )
    guard_clause
    [ "SEVERITY" ( "BLOCK" | "REQUIRE_APPROVAL" | "WARN" ) ] ;

guard_clause ::=
      "CHECK" "(" boolean_sql_expr ")"
    | "MAX_ROWS_AFFECTED" uint64 [ "ON" table_ref ]
    | "MAX_DELETE_RATIO" float_literal "ON" table_ref
    | "NO_DDL_DROP"
    | "NO_TRUNCATE"
    | "TRUST_GATE" "(" taint_policy_expr ")"          /* Hook to OADS-003 TrustTags */
    | "ASSERT_INVARIANT" ident "AS" "(" scalar_sql_query ")" ;

prove_proposal_stmt ::=
    "PROVE" "PROPOSAL" ident
    [ "INCLUDE" "(" ( "ROW_DIFF" | "SCHEMA_DIFF" | "QUERY_PLAN" | "EXEC_LOG" ) { "," ... } ")" ]
    [ "SIGN" "WITH" ( "ED25519" | "ML_DSA_65" | "KEY_ID" string_literal ) ]
    [ "FORMAT" ( "DPR_JSON" | "CBOR" ) ] ;

race_proposals_stmt ::=
    "RACE" uint32 "PROPOSALS" "(" ident { "," ident } ")"
    [ "FROM" ( ident | "@" uint64 ) ]
    [ "TIMEOUT" interval_literal ]
    [ "WITH" "(" guard_clause { "," guard_clause } ")" ]
    "SCORE" "BY" "(" scalar_sql_expr [ "DESC" | "ASC" ] ")"
    [ "TIE_BREAK" "(" scalar_sql_expr [ "DESC" | "ASC" ] ")" ]
    "PROMOTE" "TOP" uint32
    [ "WITH" "REBASE" [ "ON" "CONFLICT" ( "ABORT" | "THREE_WAY_MERGE" | "FALLBACK_NEXT" ) ] ]
    [ "DISCARD" "LOSERS" ] ;

promote_proposal_stmt ::=
    "PROMOTE" "PROPOSAL" ident
    [ "WITH" "REBASE" [ "ON" "CONFLICT" ( "ABORT" | "THREE_WAY_MERGE" ) ] ]
    [ "REQUIRE" "PROOF" string_literal ]              /* SHA-256 of .dpr.json */
    [ "APPROVAL" string_literal ] ;                   /* Detached human/CI signature */

revert_proposal_stmt ::=
    ( "REVERT" | "ABORT" ) "PROPOSAL" ident
    [ "REASON" string_literal ]
    [ "CASCADE" ] ;
```

#### Canonical Usage Example

```sql
-- 1. Open an isolated speculative proposal with hard invariants
BEGIN PROPOSAL fix_stale_invoices
  FROM main
  MODE ADAPTIVE
  TTL INTERVAL '30 minutes'
  AUTHOR 'agent://billing-reconciler-v2'
  REASON 'Reconcile duplicate Q4 Stripe webhook retries'
  WITH (
    NO_DDL_DROP,
    MAX_ROWS_AFFECTED 500 ON invoices,
    CHECK (NOT EXISTS (SELECT 1 FROM invoices WHERE amount_cents < 0)),
    ASSERT_INVARIANT ledger_balanced AS (
      SELECT COALESCE(SUM(debit_cents - credit_cents), 0) = 0 FROM ledger_entries
    )
  );

-- 2. Agent executes arbitrary DML inside the proposal (zero visibility to main)
UPDATE invoices SET status = 'void_duplicate' WHERE id IN (...);
INSERT INTO ledger_entries (...) VALUES (...);

-- 3. Generate a cryptographically signed .dpr.json proof artifact
PROVE PROPOSAL fix_stale_invoices
  INCLUDE (ROW_DIFF, SCHEMA_DIFF)
  SIGN WITH KEY_ID 'org-spectx-ed25519-01'
  FORMAT DPR_JSON;

-- 4. Multi-world tournament: race 4 candidate optimization plans and promote winner
RACE 4 PROPOSALS (plan_a, plan_b, plan_c, plan_d)
  FROM main
  TIMEOUT INTERVAL '10 seconds'
  WITH (NO_DDL_DROP, MAX_DELETE_RATIO 0.01 ON orders)
  SCORE BY (
    (SELECT avg_margin_bps FROM v_pricing_sim) - 0.1 * (SELECT churn_risk_bps FROM v_pricing_sim)
    DESC
  )
  PROMOTE TOP 1
  WITH REBASE ON CONFLICT THREE_WAY_MERGE
  DISCARD LOSERS;
```

### 3.2 Signed Data Pull Request Manifest (`.dpr.json`) Schema

`PROVE PROPOSAL` returns a canonical RFC 8785 (JCS) JSON document (`.dpr.json`) suitable for GitHub PR comments, Slack interactive cards, CI artifacts, and compliance archiving:

```json
{
  "spec": "oads.spectx.dpr/v0.1",
  "proposal_id": "prop_01JFQ7X9K2M4R8T1W3Y5Z7",
  "name": "fix_stale_invoices",
  "engine": {
    "provider": "heliosdb-nano",
    "mode": "ADAPTIVE",
    "base_branch": "main",
    "base_scn": 18492031,
    "proposal_head_scn": 18492044
  },
  "actor": {
    "principal": "agent://billing-reconciler-v2",
    "session_taint_mask": "0x0001",
    "reason": "Reconcile duplicate Q4 Stripe webhook retries"
  },
  "diff_summary": {
    "ddl_changes": [],
    "tables": [
      {
        "table": "public.invoices",
        "inserts": 0,
        "updates": 14,
        "deletes": 0,
        "affected_pk_merkle_root": "sha256:9f84c1...e20a"
      },
      {
        "table": "public.ledger_entries",
        "inserts": 28,
        "updates": 0,
        "deletes": 0,
        "affected_pk_merkle_root": "sha256:41b09d...77f3"
      }
    ],
    "row_diff_sample": [
      {
        "table": "public.invoices",
        "pk": {"id": "inv_9921"},
        "op": "UPDATE",
        "before": {"status": "open", "amount_cents": 4900},
        "after": {"status": "void_duplicate", "amount_cents": 4900}
      }
    ]
  },
  "guards": [
    {"name": "NO_DDL_DROP", "severity": "BLOCK", "passed": true, "duration_us": 12},
    {"name": "MAX_ROWS_AFFECTED(500)", "severity": "BLOCK", "passed": true, "observed": 14, "duration_us": 41},
    {"name": "ledger_balanced", "severity": "BLOCK", "passed": true, "observed": true, "duration_us": 310}
  ],
  "overall_verdict": "PASS_READY_FOR_APPROVAL",
  "canonical_digest": "sha256:c7a2e4...91d8",
  "signature": {
    "algorithm": "Ed25519",
    "key_id": "org-spectx-ed25519-01",
    "sig_b64": "MEUCIQDx..."
  }
}
```

### 3.3 Wire, HTTP & MCP JSON-RPC Protocol Bindings

1. **PostgreSQL Wire Protocol (`v3.0`) Extensions:**
   - Session state is advertised via standard `ParameterStatus` messages: `spectx.proposal_id`, `spectx.base_scn`, `spectx.mode`, and `spectx.guard_state`.
   - Standard `COMMIT` issued inside an active proposal **commits only to the proposal branch**, returning a `CommandComplete` tag `PROPOSAL COMMIT` and emitting a `NoticeResponse` (`SQLSTATE 01S01`) reminding clients that `main` remains unmodified until `PROMOTE PROPOSAL`.
   - Attempting a guard-violating write or unauthorized `PROMOTE` returns structured SQLSTATE codes: `SX001` (`GUARD_VIOLATION`), `SX002` (`APPROVAL_REQUIRED`), `SX003` (`REBASE_CONFLICT`), `SX004` (`PROPOSAL_EXPIRED`).
2. **HTTP REST Control Plane (`/v1/spectx/...`):**
   - `POST /v1/spectx/proposals` — Create proposal (`BEGIN PROPOSAL`)
   - `GET /v1/spectx/proposals/{id}/diff` — Paginated row/DDL diff (`hdb_branch_diff`)
   - `POST /v1/spectx/proposals/{id}/prove` — Evaluate guards and emit signed `.dpr.json`
   - `POST /v1/spectx/races` — Submit parallel multi-world `RACE` specification
   - `POST /v1/spectx/proposals/{id}/promote` — Promote with rebase & optional detached approval signature
   - `POST /v1/spectx/proposals/{id}/revert` — Abort open proposal or generate compensating revert of a promoted proposal
3. **MCP JSON-RPC 2.0 Tool Definitions:**

```json
{
  "jsonrpc": "2.0",
  "id": 42,
  "method": "tools/call",
  "params": {
    "name": "spectx/race_proposals",
    "arguments": {
      "base_branch": "main",
      "candidates": ["plan_a", "plan_b", "plan_c", "plan_d"],
      "score_sql": "SELECT score FROM v_eval LIMIT 1",
      "guards": ["NO_DDL_DROP", "MAX_ROWS_AFFECTED:1000"],
      "promote_top": 1,
      "conflict_policy": "THREE_WAY_MERGE"
    }
  }
}
```

Standard MCP tool surface: `spectx/begin_proposal`, `spectx/exec_in_proposal`, `spectx/diff_proposal`, `spectx/prove_proposal`, `spectx/race_proposals`, `spectx/promote_proposal`, `spectx/revert_proposal`.

### 3.4 Core Data Structures & State Machine

In `oads-core` (`Apache-2.0`), all providers implement the `OadsBranchProvider` + `SpecTxEngine` traits over canonical structs:

```rust
#[repr(u8)]
pub enum ProposalState {
    Open = 0,
    Proving = 1,
    GuardFailed = 2,
    Proved = 3,
    AwaitingApproval = 4,
    Racing = 5,
    Rebasing = 6,
    Conflicted = 7,
    Promoted = 8,
    Reverted = 9,
    Expired = 10,
}

pub struct ProposalRecord {
    pub proposal_id: [u8; 16],          // ULID / UUIDv7
    pub name: String,
    pub parent_branch: String,
    pub base_scn: u64,                  // Snapshot SCN at fork
    pub head_scn: u64,                  // Latest write SCN on proposal
    pub branch_mode: BranchMode,        // SOFT | ADAPTIVE | EAGER | HARD | EPHEMERAL
    pub ttl_ms: Option<u64>,
    pub state: ProposalState,
    pub dpr_digest: Option<[u8; 32]>,   // SHA-256 of canonical .dpr.json
    pub promoted_commit_scn: Option<u64>,
}

pub struct RebasePlan {
    pub proposal_id: [u8; 16],
    pub base_scn: u64,
    pub target_head_scn: u64,
    pub conflict_policy: ConflictPolicy, // Abort | ThreeWayMerge | FallbackNext
    pub disjoint_tables: Vec<String>,
    pub row_conflicts: Vec<RowConflict>, // PK + base/ours/theirs column values
}
```

```mermaid
stateDiagram-v2
    [*] --> OPEN : "BEGIN PROPOSAL"
    OPEN --> PROVING : "PROVE PROPOSAL"
    OPEN --> RACING : "RACE N PROPOSALS"
    OPEN --> EXPIRED : "TTL elapsed"
    OPEN --> REVERTED : "ABORT PROPOSAL"

    PROVING --> GUARD_FAILED : "BLOCK guard failed"
    PROVING --> PROVED : "All guards passed"
    GUARD_FAILED --> OPEN : "Agent patches proposal"
    GUARD_FAILED --> REVERTED : "ABORT PROPOSAL"

    PROVED --> AWAITING_APPROVAL : "Approval policy active"
    PROVED --> REBASING : "Auto-promote permitted"
    AWAITING_APPROVAL --> REBASING : "Signed approval received"
    AWAITING_APPROVAL --> REVERTED : "Reviewer rejected"

    RACING --> REBASING : "Top-K winner selected"
    RACING --> REVERTED : "Losers discarded or timeout"

    REBASING --> PROMOTED : "Atomic 3-way merge succeeded"
    REBASING --> CONFLICTED : "Non-mergeable write-write conflict"
    CONFLICTED --> OPEN : "Manual or agent rebase"
    CONFLICTED --> REVERTED : "ABORT PROPOSAL"

    PROMOTED --> REVERTED : "REVERT PROPOSAL (inverse delta)"
```

---

## 4. 60-Second Drop-In Adapter (`spectx-proxy`)

Developers and enterprises do **not** need to migrate off PostgreSQL, MySQL, or Oracle on Day 1. **`spectx-proxy`** (built atop shipped **`HeliosProxy v3.1.0`** + embedded **`HeliosDB-Nano`** metadata ledger) sits on the database wire in 60 seconds:

### 60-Second CLI Quickstart

```bash
# 1. Install vendor-neutral Apache-2.0 proxy & CLI (no packaged release yet; source: https://github.com/HeliosDatabase/spectx)

# 2. Wrap an existing PostgreSQL, MySQL, or Oracle database
spectx-proxy \
  --upstream "postgres://app:***@prod-pg.internal:5432/orders" \
  --listen "0.0.0.0:15432" \
  --mode "proposal-by-default" \
  --guards "./policies/prod-guards.sql" \
  --slack-webhook "$SLACK_DATAPR_WEBHOOK" \
  --github-repo "acme/prod-data-prs"

# 3. Point any AI agent (Claude Code, Codex, Cursor, LangGraph, MCP) at :15432
export DATABASE_URL="postgres://agent_ro:***@localhost:15432/orders"
spectx mcp serve --proxy http://localhost:15433
```

### How Proxy Emulation Works Over Legacy Engines (and Where the Native Cliff Appears)

| Upstream Engine | `spectx-proxy` Emulation Mechanism Today | Slack / GitHub Data PR Workflow | Structural Limitation of Legacy Emulation |
|---|---|---|---|
| **PostgreSQL 14–19** | Captures agent writes in per-proposal shadow schemas (`_spx_<id>`) + overlay views (`COALESCE` delta projection) or `CREATE DATABASE ... TEMPLATE` for DDL proposals; stores `.dpr.json` & replay ledger in embedded Nano. | Bot posts rich diff card to Slack / GitHub PR with affected row counts, guard checkmarks, and cryptographic `/approve <dpr_sha256>` button; webhook triggers atomic replay onto upstream PG. | Multi-GB tables require overlay view query rewrites (3×–15× read overhead) or slow `TEMPLATE` copies (seconds to minutes); concurrent 50-world `RACE` saturates upstream PG connections and WAL. |
| **MySQL 8.x / 9.x** | Intercepts MySQL wire (`HeliosProxy`), routes proposal DML into isolated shadow schemas + binlog position pinning; verifies guards against overlay before replaying single transaction on `PROMOTE`. | Identical `.dpr.json` + Slack/GitHub bot workflow. | No transactional DDL in many storage paths; shadow overlay cannot support zero-copy multi-TB branches. |
| **Oracle 19c / 23ai / 26ai** | Maps proposals onto Edition-Based Redefinition (EBR) or isolated shadow schemas + Flashback SCN (`AS OF SCN`) pinning via proxy rewrite. | Identical `.dpr.json` + enterprise ServiceNow/Jira/GitHub approval webhook. | Heavy SGA/PGA memory footprint per parallel session; high license cost for parallel `RACE` worlds. |

---

## 5. 1,000× Native Architecture Across HeliosDB Nano, Lite, and Full

Swapping `--upstream` from legacy PG/MySQL/Oracle to **HeliosDB** eliminates shadow-schema emulation entirely and unlocks **native storage-kernel SpecTX**:

| SpecTX Capability | Proxy over Legacy PG/MySQL/Oracle | **HeliosDB-Nano** (`Apache-2.0`, RocksDB LSM, ~71 MB) | **HeliosDB-Lite** (Commercial Pure-Rust `HeliosCore`, ~60 MB) | **HeliosDB-Full** (Commercial Distributed 20-Protocol, ~31 MB+) |
|---|---|---|---|---|
| **Proposal Fork Latency (`BEGIN PROPOSAL`)** | `80 ms – 45,000 ms` (shadow schema / template copy) | **`~0.45 ms` O(1)** (SHIPPED TODAY across 5 modes: `SOFT`/`ADAPTIVE`/`EAGER`/`HARD`/`EPHEMERAL`) | **`<1 ms` O(1)** on multi-TB NVMe via `SegmentHeader.branch_bitmap` (`O_DIRECT` 16-EB extents) | **`<2 ms` global metadata fork** across Multi-Raft `"Helios Cubits"` |
| **Main OLTP Tax @ 100 Live Proposals** | `20% – 85%` slowdown / lock contention | **`~1.00×` (`0%` slowdown)** — verified `62,724 TPS` @ `c=8` with 100 live branches (SHIPPED TODAY) | **`~1.00×` zero-copy** extent sharing + **`0-MB` idle RAM hibernation** for waiting proposals | Horizontal scale-out with zero cross-shard stall + `<100 ms` tenant migration |
| **Parallel `RACE N PROPOSALS`** | Practical cap: `2–8` worlds | **`100–1,000` parallel worlds** on 1 workstation (`EPHEMERAL` mode) | **Multi-TB enterprise `RACE`** with SIMD `QueryHints`/`PushdownOps` scoring & Oracle TNS/PL-SQL | **Cross-protocol `RACE`** (SQL + Mongo + Redis + Graph + Iceberg simultaneously) |
| **3-Way Rebase & Diff (`PROMOTE` / `.dpr.json`)** | Overlay scan + replay | Native `hdb_branch_diff` + 3-way `MERGE BRANCH` (SHIPPED TODAY) | Native extent-level delta diff + `HeliosProxy` Causal Replay + **ZKE** encrypted proposals | Atomic cross-protocol Multi-Raft rebase + **`Wasmtime`** custom guard evaluators |
| **Cryptographic Proof Signing** | Proxy-level Ed25519 | Native Ed25519 `.dpr.json` signing + built-in MCP | Hardware KMS / ZKE tenant-key signed `.dpr.json` + enforced RLS | **Post-Quantum (`ML-DSA`)** signed `.dpr.json` + immutable Blockchain-CRDT audit ledger |

### The `1 Container = 1 Engine` Simplification

Teams adopting SpecTX today often glue together a database, a separate branching proxy, Redis for proposal state, Pinecone for agent retrieval over pending diffs, Neo4j for impact-graph traversal, and YAML approval pipelines—**"a broken soup of Pinecone, Postgres, Neo4j, Redis, and YAML."**

With HeliosDB, **1 container = 1 Nano, Lite, or Full** natively executes:
- OLTP state + 5-mode CoW `SpecTX` proposals (`PG` + `MySQL` + `HTTP` wire; `+Oracle` in Lite; `20 protocols` in Full),
- Vector (`0 B`-RAM PQ) + BM25 + AST/Knowledge Graph queries **scoped directly to any open proposal branch**,
- Built-in MCP server, auth/RLS, realtime diff streams, and signed `.dpr.json` generation—**zero external glue containers**.

---

## 6. Security Model, Failure Modes & Conformance Test Matrix (TCK)

### Security Model & Threat Mitigations

1. **Privilege Separation (`PROPOSE` vs. `PROMOTE`):** Agent credentials MUST be restricted to `GRANT PROPOSE ON DATABASE` and explicitly denied direct `COMMIT` on `main`. Even if an agent suffers complete prompt injection, it can only mutate an isolated proposal branch that fails `GUARD` or awaits external cryptographic approval.
2. **Defense Against Guard TOCTOU (Time-of-Check to Time-of-Use):** `PROMOTE PROPOSAL ... REQUIRE PROOF <sha256>` atomically re-verifies every `BLOCK` guard *after* rebasing onto the current `main` head SCN inside the final commit critical section. If concurrent writes on `main` invalidate an invariant (e.g., `ledger_balanced`), promotion atomically aborts with `SQLSTATE SX001`.
3. **Cross-Standard Taint Enforcement (`OADS-003` Hook):** If a session's `TrustTags` watermark carries `NO_WRITE_TRIGGER` or `UNTRUSTED_WEB`, `TRUST_GATE` guards automatically elevate `PROMOTE` from auto-approve to `REQUIRE_APPROVAL` (or hard `BLOCK`).
4. **Anti-Branch-Bombing & Resource Quotas:** Engines MUST enforce per-role `max_open_proposals`, `max_proposal_delta_bytes`, and mandatory `TTL` eviction (reclaiming `EPHEMERAL`/`SOFT` proposals deterministically without stalling `main` compaction).
5. **Replay & Forgery Resistance:** Every `.dpr.json` binds `(cluster_id, proposal_id, base_scn, head_scn, affected_pk_merkle_root)` into an RFC 8785 canonical digest signed by Ed25519 or `ML-DSA-65`. Detached human approvals sign the exact `canonical_digest`, preventing swap attacks where an agent modifies a proposal after review.

### Failure Modes

| Failure Mode | Trigger | Required Protocol Behavior |
|---|---|---|
| **Stale Rebase Write Skew** | Two proposals modify disjoint rows that jointly violate a table-level `ASSERT_INVARIANT`. | Mandatory post-rebase guard re-evaluation inside `REBASING -> PROMOTED` atomic commit; aborts second promoter with `SX001`. |
| **Proxy Crash Mid-`PROMOTE`** | `spectx-proxy` restarts while replaying onto legacy PG/MySQL/Oracle. | Upstream replay executes inside a single idempotent transaction keyed by `proposal_id` in `_spectx_applied_log`; retries are strictly at-most-once. |
| **`RACE` Timeout / Partial Failure** | 2 of 4 racing candidates exceed `TIMEOUT` or violate `GUARD`. | Failed/timed-out candidates are marked `GUARD_FAILED`/`EXPIRED` and excluded from `SCORE BY`; if `0` valid candidates remain, `RACE` aborts with zero changes to `main`. |
| **Post-Promotion `REVERT` Conflict** | Later transactions on `main` overwrote a row previously touched by the promoted proposal. | `REVERT PROPOSAL` detects head-SCN divergence per row and aborts with `SX003` unless `CASCADE` or explicit conflict resolution is provided. |

### Conformance Test Matrix (`oads-tck --suite OADS-001`)

| Test ID | Verification Target | Required Pass Criteria |
|---|---|---|
| `OADS-001-TCK-01` | Proposal Isolation | Writes inside `BEGIN PROPOSAL` are 100% invisible to concurrent `main` readers (`READ COMMITTED` & `REPEATABLE READ`). |
| `OADS-001-TCK-02` | `GUARD` Enforcement (`NO_DDL_DROP`, `MAX_ROWS_AFFECTED`, `CHECK`) | Violating statements or `PROVE` fail deterministically with `SQLSTATE SX001` and leave `main` untouched. |
| `OADS-001-TCK-03` | Canonical `.dpr.json` Verification | RFC 8785 digest + Ed25519 signature verify independently; tampering any diff row invalidates `PROMOTE ... REQUIRE PROOF`. |
| `OADS-001-TCK-04` | Post-Rebase Guard TOCTOU | Concurrent `main` mutation breaking a `CHECK` invariant aborts `PROMOTE WITH REBASE` atomically (`SX001`). |
| `OADS-001-TCK-05` | `RACE N PROPOSALS` Determinism | 10-way parallel `RACE` picks highest valid `SCORE BY` candidate, discards 9 losers, reclaims memory, and rebases winner cleanly. |
| `OADS-001-TCK-06` | `PROMOTE` + `REVERT` Round-Trip | Promoted proposal followed by `REVERT PROPOSAL` restores byte-identical table state when no conflicting writes intervened. |
| `OADS-001-TCK-07` | MCP & PG Wire Parity | Identical lifecycle executed via MCP JSON-RPC and PG wire produces identical `.dpr.json` digests. |

---

## 7. Day-1 Viral Launch Plan

- **Show HN Hook:** *"Show HN: SpecTX — Stop giving AI agents SQL `COMMIT`. Give them Git Pull Requests (`PROPOSE`/`PROVE`) and parallel speculative `RACE` worlds in front of Postgres, MySQL, and Oracle (Apache-2.0)."*
- **60-Second Reproducible Demo (`demo_spectx_rogue_agent.sh`):**
  1. Launch `spectx-proxy` in front of a live Postgres (or 1-container `HeliosDB-Nano`) billing DB.
  2. Unleash an AI agent given a subtle prompt injection that attempts `DROP TABLE invoices` + silent bulk refund; `SpecTX` catches it in a proposal, trips `GUARD (NO_DDL_DROP, MAX_ROWS_AFFECTED 50)`, and blocks `main` with **0 rows harmed**.
  3. Launch `RACE 5 PROPOSALS` where 5 agent workers try competing SQL query/pricing fixes in parallel (`45 ms` total fork time on Nano), auto-score them, post the winning `.dpr.json` to a GitHub/Slack preview, and `PROMOTE TOP 1 WITH REBASE` on click.
- **Target Communities:** Hacker News (`Show HN`), r/PostgreSQL, r/LocalLLaMA, Claude Code / Cursor / Codex / LangGraph Discords, DevOps & SRE Slack communities, Fintech/Enterprise AI platform engineering groups.
- **Funnel to Nano / Lite / Full:**
  - **Step 1 (Minute 1):** `spectx-proxy` drops onto existing Postgres/MySQL/Oracle for instant safety & Slack Data PRs.
  - **Step 2 (Day 2):** Teams hit the shadow-overlay latency & `RACE` concurrency wall on legacy engines -> swap backend to free Apache-2.0 **`HeliosDB-Nano`** (`1 container = 1 engine`, `0.45 ms` native forks, `0%` main tax).
  - **Step 3 (Scale-Up):** Multi-TB production databases, Oracle TNS/PL-SQL estates, and ZKE VPC compliance graduate seamlessly to **`HeliosDB-Lite`**; cross-protocol sovereign & Post-Quantum enterprises graduate to **`HeliosDB-Full`**.

---

## 8. Zenodo Citation & Attribution Block

**Attribution:** Authored and maintained by **HeliosDB Research & Engineering (`HeliosDatabase`, `support@heliosdb.com`)**. Reference native engine: **Powered by HeliosDB**.

**Zenodo Defensive Publication Plan:**
- Included in **DOI #0 — Omnibus Master Whitepaper** (*Open Agent-Data Standards `OADS-001`–`OADS-020`*, target upload: Dec 2026, `10.5281/zenodo.XXXXXXX` [pending]).
- Scheduled for **Dedicated DOI #1** (*SpecTX (`OADS-001`): Speculative Commit, Guarded Proofs & Multi-World `RACE` for Live Databases*, Wave 1A, Jan 2027, `10.5281/zenodo.YYYYYYY` [pending]).

```bibtex
@techreport{heliosdb_oads001_spectx_2026,
  title       = {{OADS-001: SpecTX (DataPR) --- Speculative Commit, Guarded Proofs, and Multi-World RACE Protocol for Autonomous Agents}},
  author      = {{HeliosDB Research \& Engineering}},
  institution = {HeliosDatabase},
  year        = {2026},
  month       = dec,
  type        = {Open Standard RFC v0.1},
  number      = {OADS-001},
  doi         = {10.5281/zenodo.XXXXXXX},
  url         = {https://github.com/HeliosDatabase/spectx},
  note        = {Powered by HeliosDB. Specification licensed under CC-BY-4.0; reference proxy and CLI under Apache-2.0.}
}
```
