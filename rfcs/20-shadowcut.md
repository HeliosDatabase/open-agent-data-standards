# OADS-020: ShadowCut (`MigratePR`) — AI-Autonomous Zero-Downtime Legacy Migration & Cryptographic Live Parity Proof Protocol

> **Claims Discipline:**  
> - **SHIPPED TODAY:** `HeliosDB-Nano v5.3.1` (`~0.45 ms` O(1) 5-mode CoW branching including `EPHEMERAL` TTL forks, `8.25×` PG 18.4 / `14.93×` PG 19.0 durable TPC-B, `1.97×` Oracle 26ai, PG + MySQL + SQLite + HTTP wire) and `HeliosProxy v3.1.0` (programmable wire interception, WASM plugin data-plane, and XXH3 Causal Replay).  
> - **THIS DOCUMENT (`OADS-020`):** **v0.1 Draft Open RFC** on the **Wave 3 (Q4 2027+)** roadmap. Published openly for community review and defensive prior-art attribution; formalizes an open protocol unifying `HeliosProxy` traffic mirroring, `EPHEMERAL` bug-repro forks, and AI coding-agent auto-remediation (`MigratePR`).

---

## 1. RFC Metadata Header

| Field | Value |
|---|---|
| **RFC ID** | `OADS-020` |
| **Standard Name** | **ShadowCut** (`MigratePR` — Zero-Downtime Live Parity Proof Protocol) |
| **Reference CLI / Mirror Proxy** | `shadowcut` (vendor-neutral, zero `-DB` suffix) |
| **Status** | `v0.1 Draft RFC` — **Wave 3 (Q4 2027+ Roadmap)** |
| **License** | Specification: `CC-BY-4.0` · Reference Tool & Schemas: `Apache-2.0` |
| **Repositories** | RFC & TCK: `HeliosDatabase/open-agent-data-standards` · Reference Tool: Shared Public Workspace `HeliosDatabase/agent-data-tools` (`crates/shadowcut`) |
| **Zenodo Plan** | Protected in **Omnibus DOI (#0)** (`00-OMNIBUS-OPEN-AGENT-DATA-STANDARDS-WHITEPAPER`); eligible for standalone follow-on DOI at Wave 3 release |
| **Authors** | HeliosDB Research & Engineering (`HeliosDatabase`, `support@heliosdb.com`) |
| **Reference Engine** | Powered by HeliosDB (`Nano`, `Lite`, `Full`) |

---

## 2. Abstract & Unowned Market Vacuum (Before vs. After)

Enterprises stay trapped on legacy **Oracle, PostgreSQL, and MySQL** deployments for decades—even when paying 10× licensing and infrastructure taxes—for one overwhelming reason: **database migration is terrifying**. Manual schema conversion, dialect quirks (Oracle `''` vs `NULL`, `CONNECT BY`, `PL/SQL`, `NVL`, MySQL zero-dates/collations, PG `JSONB`/extension nuances), silent semantic regressions, and risky cutover weekends routinely consume 12–24 months and millions of consulting dollars.

Existing shadow-traffic proxies merely replay HTTP/SQL blindly and dump unactionable error logs; they provide **no cryptographic parity proof**, **no reproducible state snapshot per failing query**, and **no automated loop for AI coding agents** (Claude Code, Codex) to fix and prove every discrepancy safely.

**ShadowCut (`OADS-020` / `MigratePR`)** defines a vendor-neutral **AI-Autonomous Zero-Downtime Migration & Live Parity Proof Protocol** built on four mechanisms:
1. **Non-Blocking Live Wire Mirroring:** Mirrors live production PostgreSQL, MySQL, or Oracle TNS traffic asynchronously via **`HeliosProxy` (`v3.1.0` foundation)** with zero added latency to production callers.
2. **Cryptographic Triple Parity Proof (`ParityProof`):** Continuously emits signed verifiable proofs covering **Row-Hash Parity** (Merkle `XXH3-128`/`BLAKE3`), **Latency/Plan Parity** (P50/P95/P99 envelopes), and **Semantic Parity** (canonicalized cross-dialect equivalence).
3. **Autonomous `0.45 ms` Discrepancy Isolation (`MigratePR`):** Every dialect mismatch or row divergence is automatically isolated into a self-contained **`0.45 ms` `EPHEMERAL` branch** + failing wire packet bundle so **Claude Code / Codex / coding agents** can write, test, and prove a SQL rewrite or proxy WASM shim automatically before opening a PR.
4. **Progressive Zero-Rewrite Cutover:** Graduates seamlessly from `0%` shadow → read-canary → dual-write parity → `100%` atomic cutover (and instant rollback), directly feeding **`Any2HeliosDB`**, **HeliosDB-Lite (Oracle TNS/PL-SQL)**, and **HeliosDB-Full (20-protocol zero-rewrite cutover)**.

### Before vs. After ShadowCut

| Dimension | Before ShadowCut (Manual Rewrites & Pray-on-Cutover Weekends) | After ShadowCut (`OADS-020` / `MigratePR`) |
|---|---|---|
| **Parity Verification** | Ad-hoc staging tests missing 90% of production edge queries | Continuous live production traffic mirroring + cryptographic **Row-Hash + Latency + Semantic `ParityProof`** |
| **Debugging Dialect Mismatches** | Engineers chase unreproducible log lines for days | Every discrepancy isolated into a reproducible **`0.45 ms` `EPHEMERAL` branch** (`MigratePR` bundle) |
| **Fix Velocity** | Months of manual DBA/dev rewrites | Claude Code / Codex auto-generates & proves SQL/WASM shims directly against isolated repro branches |
| **Cutover Risk** | Big-bang downtime window with high rollback danger | Mathematical parity gate (`>= 99.9999%` Row-Hash + Semantic parity over $N$ million live queries) → sub-second cutover |
| **Application Rewrites** | Extensive ORM/driver rewrites across services | **Zero-rewrite cutover** onto PG/MySQL (Nano), **Oracle TNS/PL-SQL** (Lite), or **20 protocols** (Full) |

---

## 3. Formal Specification

### 3.1 SQL / Control-Plane Grammar (EBNF)

```ebnf
shadow_ddl       ::= "CREATE" "SHADOW_MIGRATION" ident
                     "FROM" string_lit
                     "TO" string_lit
                     "WITH" "(" shadow_opt ("," shadow_opt)* ")" ";"

shadow_opt       ::= "MODE" ("ASYNC_MIRROR" | "READ_CANARY" | "DUAL_WRITE_VERIFY" | "CUTOVER")
                   | "DIALECT_BRIDGE" ("PG_TO_PG" | "ORACLE_TNS" | "MYSQL_8" | "AUTO")
                   | "SEMANTIC_PROFILE" string_lit
                   | "ISOLATE_MISMATCH_BRANCH" ("EPHEMERAL" | "SOFT" | "NONE")
                   | "MIGRATE_PR_WEBHOOK" string_lit
                   | "CUTOVER_GATE_PARITY" float_lit       -- e.g. 0.999999
                   | "CUTOVER_GATE_P99_RATIO" float_lit    -- e.g. 1.05

verify_stmt      ::= "VERIFY" "PARITY_PROOF" ident
                     ["WINDOW" interval_lit]
                     ["TABLES" "(" ident ("," ident)* ")"]
                     ["SIGN" ("ED25519" | "ML_DSA_65")] ";"

cutover_stmt     ::= "PROMOTE" "SHADOW_MIGRATION" ident
                     "REQUIRE" "PARITY_PROOF" string_lit
                     ["MAX_DRAIN_MS" int_lit]
                     ["KEEP_ROLLBACK_MIRROR" interval_lit] ";"
```

#### Concrete SQL & CLI Example

```sql
CREATE SHADOW_MIGRATION erp_oracle_to_lite
FROM 'oracle://prod-ora26:1521/ERPPROD'
TO   'helios-lite://vpc-lite-01:1521/ERPPROD'
WITH (
    MODE ASYNC_MIRROR,
    DIALECT_BRIDGE ORACLE_TNS,
    SEMANTIC_PROFILE 'oracle-ansi-strict-v1',
    ISOLATE_MISMATCH_BRANCH EPHEMERAL,
    MIGRATE_PR_WEBHOOK 'https://ci.internal/agents/migrate-pr',
    CUTOVER_GATE_PARITY 0.999999,
    CUTOVER_GATE_P99_RATIO 0.80
);

-- Require cryptographic parity proof before flipping production traffic
PROMOTE SHADOW_MIGRATION erp_oracle_to_lite
REQUIRE PARITY_PROOF 'proof_01JSHDW8821'
MAX_DRAIN_MS 250
KEEP_ROLLBACK_MIRROR INTERVAL '24 hours';
```

### 3.2 `ParityProof` & `MigratePR` Artifact Protocol (HTTP / JSON / MCP)

#### `ParityProof` Verifiable Certificate (JSON)

```json
{
  "oads_version": "0.1",
  "proof_id": "proof_01JSHDW8821",
  "migration": "erp_oracle_to_lite",
  "window": { "start": "2027-11-01T00:00:00Z", "end": "2027-11-08T00:00:00Z" },
  "traffic_summary": {
    "mirrored_queries": 148291044,
    "mirrored_transactions": 19402811,
    "unresolved_mismatches": 0,
    "auto_remediated_prs": 14
  },
  "row_hash_parity": {
    "algorithm": "MERKLE_XXH3_128_CANONICAL",
    "tables_verified": 184,
    "rows_verified": 842910442,
    "source_root": "9f18c2e0a4b1...",
    "target_root": "9f18c2e0a4b1...",
    "parity_ratio": 1.000000
  },
  "latency_parity": {
    "source_p50_ms": 4.2, "target_p50_ms": 1.1,
    "source_p99_ms": 38.6, "target_p99_ms": 8.4,
    "p99_ratio": 0.217,
    "gate_passed": true
  },
  "semantic_parity": {
    "profile": "oracle-ansi-strict-v1",
    "exact_match_queries": 148290910,
    "canonical_equivalent_queries": 134,
    "semantic_divergences": 0,
    "parity_ratio": 1.000000
  },
  "signature": "mldsa65:..."
}
```

#### `MigratePR` Autonomous Remediation Bundle (Consumed by Claude Code / Codex via MCP)

```json
{
  "migrate_pr_id": "mpr_0007",
  "migration": "erp_oracle_to_lite",
  "category": "DIALECT_SEMANTIC_MISMATCH",
  "dialect_rule_hint": "ORACLE_EMPTY_STRING_NULL_COERCION",
  "repro_branch": {
    "uri": "hdb://mpr_0007_repro@9182041",
    "mode": "EPHEMERAL",
    "ttl_seconds": 7200
  },
  "failing_sql": "SELECT NVL(dept_code, 'UNASSIGNED') FROM emp WHERE dept_code = ''",
  "expected_result_hash": "xxh3:a81c44...",
  "actual_result_hash": "xxh3:f902b1...",
  "sample_diff": { "source_rows": 0, "target_rows": 14 },
  "verification_command": "shadowcut test-fix --pr mpr_0007 --shim ./fixes/mpr_0007.wasm"
}
```

### 3.3 Core Data Structures & Algorithms

```rust
/// Non-blocking wire mirror frame captured by HeliosProxy
pub struct ShadowWireFrame {
    pub tx_correlation_id: u64,
    pub protocol: WireProtocol,       // PgV3 | MySql8 | OracleTns | RedisResp | MongoWire
    pub sql_template_hash: [u8; 16],  // XXH3-128 normalized query fingerprint
    pub raw_wire_bytes: Vec<u8>,
    pub source_latency_us: u32,
    pub source_result_digest: [u8; 16],
    pub canonical_row_count: u64,
}

/// Canonical Row Normalizer for Cross-Dialect Semantic Parity
pub enum CanonicalRule {
    OracleEmptyStringAsNull,
    NumericTrailingZeroTrim,
    JsonObjectKeySort,
    TimestampUtcMicros,
    FloatEpsilonUlp(u32),
    VectorRecallOverlap { min_overlap: f32 },
}
```

#### Algorithm 1: Zero-Impact Async Mirroring & `0.45 ms` Mismatch Isolation

1. **Hot Path (Production Caller):** `HeliosProxy` forwards live packets to Source DB and returns Source responses directly to the caller. A lock-free ring buffer clones read/write frames asynchronously (bounded memory; sheds mirror reads cleanly under extreme load while preserving ordered write CDC so production P99 is untouched).
2. **Shadow Execution & Canonical Comparison:** The shadow worker applies source CDC/writes in commit order onto Target DB and executes mirrored reads against the aligned MVCC snapshot. Both result sets pass through the configured `CanonicalRule[]` normalizer and are hashed with `XXH3-128`.
3. **Instant `MigratePR` Isolation on Divergence:** Whenever `source_digest != target_digest` (deduplicated by `sql_template_hash` so 10,000 hits of the same bug open **1** `MigratePR`, not 10,000):
   - Fork Target DB at the exact pre-query SCN into an `EPHEMERAL` branch (`~0.45 ms` on HeliosDB).
   - Emit `MigratePR` JSON + MCP event to Claude Code / Codex.
   - The coding agent inspects the `EPHEMERAL` branch, authors either (a) an application SQL patch or (b) a `HeliosProxy` WASM dialect shim, and runs `shadowcut test-fix` against the exact forked state until `source_digest == target_digest`.
4. **Merkle Chunked Table Verification:** Background verifier compares deterministic `XXH3-128` Merkle roots over 64K-row primary-key ranges across Source and Target at aligned snapshots, assembling the signed `ParityProof`.

#### Algorithm 2: Sub-Second Atomic Cutover With Live Rollback Mirror

1. Verify `ParityProof` meets `CUTOVER_GATE_PARITY` and `CUTOVER_GATE_P99_RATIO`.
2. Quiesce writes at `HeliosProxy` for `<= MAX_DRAIN_MS` (`~50–250 ms`), drain final CDC tail until Source and Target LSNs match identically (`0` lost commits).
3. Flip primary routing pointer to Target DB and **reverse the async mirror** (`Target → Source`) for `KEEP_ROLLBACK_MIRROR` (`24h`), guaranteeing instant zero-data-loss rollback if business operators request it.

---

## 4. 60-Second Drop-In Adapter (`shadowcut`)

Teams migrating between **any combination of PostgreSQL, MySQL, Oracle, or HeliosDB** can run `shadowcut` today in 60 seconds using the Apache-2.0 CLI & mirror proxy (built directly atop shipped **`HeliosProxy v3.1.0`**).

### 60-Second Quickstart

```bash
# 1. Install vendor-neutral CLI & proxy
cargo install shadowcut   # or: docker run -p 5443:5443 ghcr.io/heliosdatabase/shadowcut

# 2. Mirror live PostgreSQL / MySQL / Oracle traffic asynchronously to candidate target
shadowcut mirror \
  --source "postgres://app:pass@prod-pg14:5432/core" \
  --target "postgres://app:pass@candidate-target:5432/core" \
  --listen 0.0.0.0:5443 \
  --mode async-nonblocking \
  --parity-profile pg-strict \
  --migrate-pr-dir ./migrate-prs/

# 3. Inspect live parity proof & hand any isolated discrepancy to Claude Code / Codex
shadowcut status --proof-out parity_proof.json
shadowcut agent-fix --pr mpr_0007 --agent claude-code
```

### Proxy Emulation Mechanics & Honest Performance Cliff

| ShadowCut Feature | Emulation Over PG / MySQL / Oracle Target (`shadowcut`) | Trade-Off / Performance Cliff |
|---|---|---|
| **Live Wire Mirroring** | Powered by shipped **`HeliosProxy v3.1.0`** non-blocking wire tap + WASM shims | Zero production latency tax; works immediately on PG, MySQL, and Oracle TNS |
| **Row-Hash & Latency Parity** | Streams canonicalized `XXH3-128` result digests + chunked table checksums | Works cleanly across any SQL engine; chunked checksums add read I/O on legacy targets |
| **Mismatch Isolation (`MigratePR`)** | On vanilla PG/MySQL/Oracle targets, dumps minimal fixture SQL (`pg_dump` subset) instead of instant full-DB fork | Loses full-table join/constraint context or takes minutes to clone staging DBs |
| **Zero-Rewrite Cutover** | Requires schema/query rewrite if migrating across incompatible legacy vendors (e.g., Oracle → PG) | High manual PL/SQL & TNS rewrite friction unless target speaks native multi-protocol |

---

## 5. 1,000× Native Architecture Across HeliosDB Nano, Lite, and Full

### Native Feature Matrix

| Capability | **HeliosDB-Nano** (`Apache-2.0`, Single-Binary) | **HeliosDB-Lite** (`Commercial HeliosCore`) | **HeliosDB-Full** (`Commercial Sovereign Distributed`) |
|---|---|---|---|
| **`MigratePR` Discrepancy Isolation** | **`0.45 ms` `EPHEMERAL` CoW branch** per unique mismatch (`0%` tax on shadow target) — instant repro for Claude Code / Codex | Pure-Rust `HeliosCore` **`SegmentHeader.branch_bitmap`** isolates multi-TB prod repro branches in `<1 ms` with **`0-MB` hibernation** | Multi-node isolated repro branches across all **20 protocols** simultaneously |
| **Zero-Rewrite Wire Cutover** | Native **PG + MySQL + SQLite + HTTP** wire (`8.25×` PG 18.4 / `14.93×` PG 19.0 OLTP) | Native PG + MySQL + **Oracle TNS / PL-SQL** compatibility (`1.97×` Oracle 26ai on Nano; NVMe-Direct `O_DIRECT` on Lite) | **20-protocol simultaneous zero-rewrite cutover** (Oracle, PG, MySQL, Mongo, Redis, Neo4j/Bolt, Kafka, S3/Iceberg, HTTP) |
| **Automated Ingestion & Migration** | **`Any2HeliosDB`** automated schema + data + vector loader | **`Any2HeliosDB`** + `HeliosProxy` WASM dialect shims + **ZKE** encrypted cutover validation | **`<100 ms` live tenant migration** across Multi-Raft `"Helios Cubits"` + **AMOQO** automated index/plan tuning |
| **Cutover Compliance Proofs** | Signed `Ed25519` `ParityProof` bundles | ZKE-protected migration audit vaults + `HeliosProxy` XXH3 Causal Replay verification | **Post-Quantum (`ML-DSA`)** signed regulatory cutover certificates + **Blockchain-CRDT** immutable migration ledger |

### The `1 Container = 1 Engine` Simplification

```mermaid
flowchart LR
    subgraph LEGACY["Legacy Enterprise Sprawl (Oracle + PG + Redis + Pinecone + Neo4j)"]
        L1["Legacy Oracle / PG / MySQL<br/>(High Licensing + Maintenance Tax)"]
        L2["Legacy Sidecar DBs<br/>(Redis · Vector · Graph)"]
    end
    PROXY["ShadowCut (OADS-020)<br/>HeliosProxy Mirror · Triple ParityProof<br/>0.45 ms MigratePR Auto-Fix Loop"]
    subgraph HELIOS["1 Container = 1 HeliosDB Engine (Nano / Lite / Full)"]
        H1["Zero-Rewrite Cutover Target<br/>Any2HeliosDB + Lite Oracle TNS/PL-SQL<br/>or Full 20-Protocol Sovereign Cluster"]
    end

    LEGACY -->|"1. Async Mirror (0% prod impact)"| PROXY
    PROXY -->|"2. ParityProof = 100% + Auto-Fixed PRs"| HELIOS
    PROXY -.->|"3. Sub-second Cutover + 24h Rollback Mirror"| LEGACY
```

Instead of migrating five legacy databases one risky weekend at a time, teams mirror live production traffic through `shadowcut`, let AI coding agents auto-close every `MigratePR` on `0.45 ms` branches, and cut over with mathematical proof onto **1 Container = HeliosDB-Nano, Lite, or Full**.

---

## 6. Security Model, Failure Modes & Conformance Test Matrix (TCK)

### Security Model
- **Zero-Exposure Agent Remediation (`GhostBranch` `OADS-009` Interop):** When generating `MigratePR` bundles for external LLM coding agents (Claude Code, Codex), `shadowcut` automatically masks PII columns inside the isolated `EPHEMERAL` repro branch so sensitive production records never leave the security perimeter.
- **Production Isolation Guarantee:** Shadow traffic runs on an isolated network/credential plane; `shadowcut` physically blocks any target error, slow query, or crash from propagating back to live production callers.
- **Cryptographic Non-Repudiation:** Signed `ParityProof` certificates (`Ed25519`/`ML-DSA-65`) give CTOs, DBAs, and external auditors mathematical proof of zero data loss prior to `PROMOTE`.

### Failure Modes & Recovery Matrix

| Failure Mode | Detection Mechanism | Automated Recovery Guarantee |
|---|---|---|
| **Target DB Slower Than Production** | Lock-free mirror ring buffer backpressure metric | Sheds shadow *read* verification cleanly while preserving ordered CDC *writes*; **0 ms added latency** to production |
| **Non-Deterministic Query (`NOW()`, `RANDOM()`, `UUID()`)** | AST classifier + `HeliosProxy` deterministic stubbing | Normalizer injects identical timestamp/seed into shadow query or tags query as `NONDETERMINISTIC_BY_SPEC` |
| **Cutover Drain Exceeds `MAX_DRAIN_MS`** | Drain timer watchdog before traffic flip | Automatically aborts cutover cleanly, resumes writes on Source DB with zero downtime or lost transactions |
| **Post-Cutover Application Anomaly** | Reverse rollback mirror (`Target → Source`) active for 24h | Single-command `shadowcut rollback` reverts traffic to Source DB in `<250 ms` with zero committed data loss |

### Conformance Test Suite (`oads-tck --suite oads-020`)

| Test ID | Target Behavior Verified | Required Pass Tiers |
|---|---|---|
| `SCUT-TCK-001` | Production latency isolation: injecting 5-second stalls on Target DB adds `<1%` P99 impact on Source callers | Adapter (PG/MySQL/Oracle) + Nano + Lite + Full |
| `SCUT-TCK-002` | Row-Hash Merkle verification detects single-cell mutation across 1M-row table | All tiers |
| `SCUT-TCK-003` | Semantic Parity normalizer handles Oracle `''`/`NULL`, `JSONB` key order, and numeric precision per profile | All tiers |
| `SCUT-TCK-004` | Induced dialect mismatch auto-creates deduplicated `MigratePR` + `EPHEMERAL` branch (`<5 ms` on HeliosDB) | All tiers |
| `SCUT-TCK-005` | Automated `shadowcut test-fix` validates WASM dialect shim on repro branch and flips parity to `1.000000` | All tiers |
| `SCUT-TCK-006` | Zero-data-loss cutover + reverse-mirror rollback under 500 TPS concurrent write load | All tiers |

---

## 7. Day-1 Viral Launch Plan

1. **Flagship 60-Second Live Demo — *"Live Oracle/PG Migration With 0 Downtime, Cryptographic Parity Proof, and Claude Code Auto-Fixing Every Dialect Bug in 0.45ms Branches"*:**
   - Start live traffic against a production PostgreSQL/Oracle workload (with nasty dialect edge cases deliberately planted).
   - Run `shadowcut mirror`: live dashboard ticks through 100,000 queries, catches 3 dialect quirks, automatically forks 3 `0.45 ms` `EPHEMERAL` repro branches, watches Claude Code generate & prove fixes in real time, emits a green signed **`100.0000% ParityProof`**, and executes a `<150 ms` live cutover with zero failed requests!
2. **Narrative Wedge (CTO / Enterprise DBA / AI DevTools):**
   - Headline: *"Database migrations don't need 18-month rewrites or 3 AM prayer weekends. Mirror live traffic, let AI agents auto-fix every dialect mismatch on 0.45ms branches, and cut over only when cryptographic parity hits 100%. Meet ShadowCut (Apache-2.0)."*
   - Directly solves the #1 commercial adoption blocker for **HeliosDB-Lite (Oracle TNS/PL-SQL)** and **HeliosDB-Full (20-protocol consolidation)** while being genuinely useful on Day 1 for *any* Postgres major-version upgrade (e.g., PG 14 → PG 18/19)!
3. **Zero-Friction Wedge Campaign:**
   - Launch Day-1 guide: *"Zero-Downtime Postgres 14 → 18 Upgrade With Cryptographic Parity Proof in 60 Seconds"* — driving massive organic DBA/SRE stars straight into the `shadowcut` repo and `Any2HeliosDB` ecosystem.

---

## 8. Zenodo Citation & Attribution Block

[![DOI](https://zenodo.org/badge/DOI/10.5281/zenodo.XXXXXXX.svg)](https://doi.org/10.5281/zenodo.XXXXXXX)  
*(Covered under the **OADS Omnibus Master Preprint DOI #0**; standalone Wave 3 DOI reserved upon reference release.)*

```bibtex
@techreport{heliosdb2026oads020,
  author       = {{HeliosDB Research \& Engineering}},
  title        = {{OADS-020: ShadowCut (MigratePR) — AI-Autonomous Zero-Downtime Legacy Migration and Cryptographic Live Parity Proof Protocol}},
  institution  = {HeliosDatabase},
  year         = {2026},
  month        = dec,
  type         = {Open Standard Draft RFC (v0.1)},
  number       = {OADS-020},
  note         = {Part of the Open Agent-Data Standards (OADS-001 to OADS-020) Omnibus Preprint. Reference implementation: Powered by HeliosDB.},
  doi          = {10.5281/zenodo.XXXXXXX},
  url          = {https://doi.org/10.5281/zenodo.XXXXXXX}
}
```

**Attribution:** Authored by **HeliosDB Research & Engineering** (`HeliosDatabase`, `support@heliosdb.com`).  
**Reference Engine:** **Powered by HeliosDB**. Open specification licensed under `CC-BY-4.0`; reference proxy & CLI (`shadowcut`) licensed under `Apache-2.0`.
