# OADS-012: ContractSQL — Code-AST + Schema Anti-Drift & Multi-Version Lens Standard

## 1. RFC Metadata Header

| Field | Value |
|---|---|
| **RFC ID** | `OADS-012` |
| **Standard Name** | **ContractSQL** (Anti-Drift Code-AST + DDL Verification & Zero-Downtime Multi-Version Schema Lens Standard) |
| **Reference Tool** | `contractsql` (`Apache-2.0`) |
| **Status** | **v0.1 Draft RFC** — Open Agent-Data Standards (`OADS`) |
| **Roadmap Wave** | **Wave 2 — Q2–Q3 2027** |
| **Specification License** | `CC-BY-4.0` (Specification Text) · `Apache-2.0` (Grammars, Lens Schemas, Conformance TCK, `contractsql` CLI/Proxy) |
| **Shared Public Workspace Repo** | `HeliosDatabase/agent-data-tools` (package: `crates/contractsql`) |
| **Zenodo Plan** | **Omnibus DOI (DOI #0 — Christmas 2026 Defensive Publication)**; eligible for standalone DOI upon Wave-2 reference release |
| **Authors** | HeliosDB Research & Engineering (`HeliosDatabase`, `support@heliosdb.com`) |
| **Reference Native Engine** | **Powered by HeliosDB** (Nano · Lite · Full) |

> **Claims Discipline — Shipped Today vs. v0.1 Open RFC:**
> - **SHIPPED TODAY (`HeliosDB-Nano v5.3.1`, `HeliosProxy v3.1.0`):** `Nano v5.3.1` ships `~0.45 ms` O(1) 5-mode online branching (`EPHEMERAL` included) with `0%` main-branch slowdown, a **built-in Git codebase AST code-graph (`ast_diff` / `lsp_*` tools)** right inside the database engine, PG + MySQL + HTTP wire, and MCP; `HeliosProxy v3.1.0` ships programmable WASM query rewriting and causal replay.
> - **v0.1 OPEN RFC (Wave 2 — Q2–Q3 2027 Roadmap):** The `CREATE SCHEMA CONTRACT`, `CREATE SCHEMA LENS`, and `VERIFY MIGRATION ... AGAINST CODEBASE` SQL grammar, concurrent `v1`/`v2` rolling-pod lens routing protocol, standalone `contractsql` Tree-sitter CI/proxy tool, and native Nano/Lite/Full AST-coupled DDL verification gates defined in this document are Wave-2 (Q2–Q3 2027) open standards.

---

## 2. Abstract & Unowned Market Vacuum (Before vs. After)

### Abstract

**ContractSQL (`OADS-012`)** defines a vendor-neutral **anti-drift DDL verification and zero-downtime multi-version schema lens standard**. It eliminates the two highest-severity outages caused by autonomous AI coding agents and rapid CI/CD migrations: **(1) Code↔Database schema drift**, by cross-checking proposed DDL changes against the live application codebase's AST/LSP symbol graph and rehearsing migrations on `0.45 ms` `EPHEMERAL` branches before `main` is ever touched; and **(2) rolling-deploy schema breakage**, by introducing declarative bidirectional **`SCHEMA LENS` (`v1`/`v2`)** contracts that let old (`v1`) and new (`v2`) application pods read and write the exact same physical rows simultaneously without downtime.

### The Unowned Market Vacuum: Before vs. After

AI coding agents (`Claude Code`, `Codex`, `Devin`, `Cursor`) routinely generate database migrations (`ALTER TABLE users DROP COLUMN full_name;`) that pass SQL syntax checks—yet silently break 12 ORM models, 4 raw SQL queries in background workers, and every Kubernetes pod currently serving `v1` traffic during a rolling deployment.

| Failure Mode | **BEFORE (2026 Blind Migrations & Rolling Outages)** | **AFTER (`OADS-012` ContractSQL)** |
|---|---|---|
| **Code↔DB Schema Drift** | DB engine knows zero about application source code; dropping or renaming a referenced column compiles cleanly in SQL and crashes prod. | **`VERIFY MIGRATION ... AGAINST CODEBASE`** cross-checks DDL against the Git AST/LSP graph (`ast_diff`/`lsp_*` natively in Nano)—**an agent literally cannot drop a column still referenced in code**. |
| **Untested Agent Migrations** | Migrations tested against empty dev schemas fail on real production nulls, skew, or `ACCESS EXCLUSIVE` locks. | Every migration rehearses automatically on a **`0.45 ms` `EPHEMERAL` branch** with real production data distributions, lock timers, and query-plan checks. |
| **Rolling-Deploy Crashes (`v1` vs `v2`)** | Deploying `v2` breaks running `v1` pods mid-rollout unless devs manually engineer 4-phase expand-and-contract migrations over 3 weeks. | Single **`CREATE SCHEMA LENS`** serves concurrent `v1` and `v2` bidirectional views over one physical table; `v1` retires automatically when active `v1` sessions hit `0`. |
| **Unsafe Type Narrowing & Locks** | `ALTER COLUMN ... TYPE` rewrites multi-TB tables under exclusive locks, freezing checkout APIs. | Contract validator enforces `ZERO_DOWNTIME` / `MAX_LOCK_MS` gates and rejects table-rewriting locks automatically. |

---

## 3. Formal Specification: SQL/DDL Grammar, Lens Protocol & Core Data Structures

### 3.1 Formal EBNF SQL/DDL Grammar

```ebnf
create_contract_stmt ::=
    "CREATE" [ "OR" "REPLACE" ] "SCHEMA" "CONTRACT" qualified_ident
    "VERSION" string_literal
    "POLICY" "(" policy_flag_list ")"
    "COVERS" "(" ident_list ")" ";" ;

policy_flag ::=
    "BACKWARD_COMPATIBLE"
    | "EXPAND_CONTRACT_ONLY"
    | "ZERO_DOWNTIME"
    | "MAX_LOCK_MS" uint_literal
    | "REQUIRE_ZERO_CODE_BREAKAGE" ;

create_lens_stmt ::=
    "CREATE" [ "OR" "REPLACE" ] "SCHEMA" "LENS" ident
    "ON" "TABLE" qualified_ident
    "FROM" "VERSION" string_literal
    "TO" "VERSION" string_literal
    "AS" "(" lens_mapping_list ")"
    [ "BACKFILL" ( "ONLINE_LAZY" | "ONLINE_BATCH" uint_literal ) ] ";" ;

lens_mapping ::=
    "RENAME" ident "TO" ident
    | "SPLIT" ident "INTO" "(" ident_list ")" "USING" expr "REVERSE" expr
    | "MERGE" "(" ident_list ")" "INTO" ident "USING" expr "REVERSE" expr
    | "CAST" ident "FROM" sql_type "TO" sql_type "USING" expr "REVERSE" expr
    | "DEFAULT_NEW" ident sql_type "VALUE" expr ;

verify_migration_stmt ::=
    "VERIFY" "MIGRATION" string_literal
    [ "ON" "EPHEMERAL" "BRANCH" [ string_literal ] ]
    [ "AGAINST" "CODEBASE" string_literal [ "DIFF" string_literal ] ]
    [ "WITH" "(" verify_opt_list ")" ]
    "AS" sql_script_literal ";" ;

verify_opt ::=
    "REQUIRE_ZERO_CODE_BREAKAGE" "=" ( "TRUE" | "FALSE" )
    | "MAX_LOCK_MS" "=" uint_literal
    | "MAX_PLAN_REGRESSION_RATIO" "=" float_literal
    | "CHECK_LENS_ROUNDTRIP" "=" ( "TRUE" | "FALSE" ) ;

retire_version_stmt ::=
    "RETIRE" "SCHEMA" "VERSION" string_literal
    [ "WHEN" "ACTIVE_SESSIONS" "=" "0" ] ";" ;
```

#### Concrete Example: Splitting `full_name` into `first_name` + `last_name` with Zero Downtime & AST Verification

```sql
-- 1. Define a bidirectional v1 <-> v2 lens so rolling pods running v1 and v2 coexist safely
CREATE SCHEMA LENS users_name_split_v1_v2
ON TABLE app.users
FROM VERSION '1.0.0'
TO   VERSION '2.0.0'
AS (
    SPLIT full_name INTO (first_name, last_name)
    USING (
        first_name = split_part(full_name, ' ', 1),
        last_name  = NULLIF(substr(full_name, strpos(full_name, ' ') + 1), '')
    )
    REVERSE (
        full_name = trim(concat_ws(' ', first_name, last_name))
    )
)
BACKFILL ONLINE_LAZY;

-- 2. Rehearse & prove migration against BOTH an EPHEMERAL branch AND the live Git AST code-graph!
VERIFY MIGRATION '20270620_split_user_name'
ON EPHEMERAL BRANCH 'rehearse_mig_042'
AGAINST CODEBASE 'git://HEAD' DIFF 'working_tree'
WITH (
    REQUIRE_ZERO_CODE_BREAKAGE = TRUE,
    MAX_LOCK_MS = 50,
    CHECK_LENS_ROUNDTRIP = TRUE
)
AS $$
    ALTER TABLE app.users ADD COLUMN first_name TEXT;
    ALTER TABLE app.users ADD COLUMN last_name  TEXT;
    -- Attempting `ALTER TABLE app.users DROP COLUMN full_name;` right here
    -- FAILS IMMEDIATELY if ANY file in the Git AST / LSP graph still reads `users.full_name`
    -- without an active v1 lens or matching ast_diff code update!
$$;
```

### 3.2 Rolling-Pod Version Negotiation Wire Protocol

Pods declare their expected schema contract version on connection startup (zero SQL changes required in application code!):
- **PostgreSQL Wire:** Startup parameter `options=-c oads.schema_version=1.0.0` or `application_name=checkout-svc@v1.0.0`
- **MySQL Wire:** Connection attribute `_oads_schema_version=1.0.0`
- **Oracle Wire:** TNS `CLIENT_INFO` / `EDITION=OADS_V1_0_0`
- **HTTP / MCP:** Header `X-OADS-Schema-Version: 1.0.0`

When a `v1.0.0` pod executes `INSERT INTO app.users (id, full_name) VALUES (9, 'Ada Lovelace')`, the `users_name_split_v1_v2` lens transparently populates `(first_name='Ada', last_name='Lovelace')` in physical storage—so a `v2.0.0` pod reading `SELECT first_name, last_name FROM app.users WHERE id = 9` sees the exact write immediately in the same ACID transaction!

### 3.3 Core Data Structures & Cross-Graph Verification (`oads-core`)

```rust
pub struct MigrationVerificationReport {
    pub migration_id: String,
    pub rehearsal_branch: String,
    pub passed: bool,
    pub ddl_ops_analyzed: Vec<DdlOperation>,
    pub ast_code_conflicts: Vec<CodeReferenceConflict>, // Empty iff 0 broken code references!
    pub max_observed_lock_ms: u64,
    pub constraint_violations: u64,
    pub lens_roundtrip_verified: bool,                  // Proves reverse(forward(row)) == row
    pub plan_regressions: Vec<PlanRegressionWarning>,
    pub active_legacy_sessions: HashMap<String, u32>,   // Connected pods per schema version
}

pub struct CodeReferenceConflict {
    pub file_path: String,        // "src/services/billing.ts"
    pub line: u32,
    pub symbol_kind: String,      // "ORM_FIELD" | "SQL_LITERAL" | "GRAPHQL_FIELD" | "LSP_REF"
    pub referenced_object: String,// "app.users.full_name"
    pub breaking_ddl: String,     // "DROP COLUMN full_name"
    pub mitigated_by_lens: Option<String>,
    pub mitigated_by_ast_diff: bool,
}
```

```mermaid
flowchart TD
    MIG["Agent Proposes DDL\n(+ Optional Code Patch)"] --> FORK["1. Fork 0.45ms EPHEMERAL\nRehearsal Branch"]
    MIG --> AST["2. Query Codebase AST/LSP\nGraph (ast_diff / lsp_*)"]
    FORK --> RUN["3. Apply DDL + Backfill Test +\nLock & Plan Profiler"]
    RUN --> JOIN["4. Cross-Join Dropped/Altered\nCatalog Columns vs. Live Code AST"]
    AST --> JOIN
    JOIN --> CHECK{"Any Unmitigated\nCode Reference?"}
    CHECK -->|"YES (No Lens & No ast_diff Fix)"| BLOCK["HARD BLOCK\nOADS-012-4091\nExact file:line Citations"]
    CHECK -->|"NO (Clean or Covered by v1/v2 Lens)"| PASS["PASS VERIFICATION\nPromote via SpecTX (OADS-001)\nRoute Rolling Pods via v1/v2 Lens"]
```

---

## 4. 60-Second Drop-In Adapter (`contractsql` over PostgreSQL, MySQL, and Oracle)

### 60-Second Quickstart

```bash
# 1. Verify an AI coding agent's migration against BOTH live Postgres schema AND your Git repo AST!
contractsql verify \
  --dsn "postgres://ci@staging.internal:5432/app" \
  --repo ./my-app-repo \
  --migration ./migrations/20270620_drop_legacy_col.sql \
  --require-zero-code-breakage \
  --max-lock-ms 50

# Example Failure Output:
# [BLOCKED OADS-012-4091] DROP COLUMN app.users.full_name breaks 3 live code references:
#   - src/models/user.py:44         (SQLAlchemy Column)
#   - src/workers/invoice.ts:118    (Raw SQL SELECT)
#   - api/schema.graphql:29         (GraphQL Resolver)
# Hint: Create a v1<->v2 SCHEMA LENS or include matching AST edits before applying DDL.

# 2. Run the zero-downtime v1/v2 Lens Proxy in front of PostgreSQL, MySQL, or Oracle
contractsql proxy \
  --upstream "postgres://app@prod.internal:5432/app" \
  --lenses ./contracts/lenses.sql \
  --listen 0.0.0.0:5438
```

### Proxy & CLI Emulation Mechanics Across Legacy Engines

| Capability | PostgreSQL Adapter | MySQL 8+ Adapter | Oracle 19c/23ai/26ai Adapter | Emulation Trade-off vs. Native HeliosDB |
|---|---|---|---|---|
| **Codebase AST Scan** | Local Tree-sitter parser scanning TS/JS/Python/Rust/Go/Java + Prisma/SQLAlchemy/SQLx/raw SQL | Same local Tree-sitter scanner | Same local Tree-sitter scanner | Requires scanning local repo from CI/CLI; cannot enforce server-side at `ALTER TABLE` commit time without proxy. |
| **Migration Rehearsal** | Creates `TEMPLATE` DB copy or rollbackable DDL tx (`BEGIN; ALTER ...; ROLLBACK;`) | Shadow schema clone (MySQL DDL implicitly commits!) | Shadow PDB / schema clone | Slow on large DBs (`seconds–minutes`); MySQL/Oracle cannot rollback DDL inside a tx. |
| **Multi-Version `v1`/`v2` Lenses** | `contractsql` proxy rewrites AST per `oads.schema_version` OR generates PG views + `INSTEAD OF` triggers | Proxy SQL AST rewriting + dual-write triggers | Maps natively to Oracle **Edition-Based Redefinition (`EBR`)** + proxy routing | Trigger overhead on hot OLTP tables; extra proxy hop. |

---

## 5. 1,000× Native Architecture Across HeliosDB Nano, Lite, and Full

### 5.1 Native Edition Comparison Matrix

| Dimension | `contractsql` CLI / Proxy over PG / MySQL / Oracle | **HeliosDB-Nano** (`Apache-2.0`, Single Binary) | **HeliosDB-Lite** (`Commercial HeliosCore`) | **HeliosDB-Full** (`Commercial Sovereign 20-Protocol`) |
|---|---|---|---|---|
| **Code↔DB Cross-Check** | External CI Tree-sitter regex/AST scan | **UNIQUE NATIVE CAPABILITY:** Directly joins DB DDL catalog against Nano's shipped **built-in Git AST code-graph (`ast_diff` / `lsp_*`)** in one atomic check! | Synced repo AST metadata catalog + `HeliosProxy` live query-telemetry contract verification (detects undocumented legacy SQL callers!) | Enterprise multi-repo AST + runtime query-corpus graph across all 20 protocols |
| **Migration Rehearsal Speed** | `5 s–15 min` (template/shadow DB clone) | **`0.45 ms` native `EPHEMERAL` branch** rehearsal with real data & `0%` main tax | **`<1 ms` multi-TB NVMe `branch_bitmap`** rehearsal + `0-MB` hibernating staging twins | Cross-shard Multi-Raft rehearsal + Iceberg schema evolution proof |
| **Multi-Version `v1`/`v2` Lenses** | Proxy rewrite or `INSTEAD OF` trigger overhead | Native planner-level lens projection directly in single binary (`1 Container = 1 Nano`) | **Zero-table-rewrite extent metadata versioning** on `O_DIRECT` NVMe + **Oracle `EDITION`-compatible lenses** + `HeliosProxy` live traffic splitting & causal replay | **Online rolling DDL across Multi-Raft shards** with `62K-LOC Wasmtime` bidirectional `v1 <-> v2` row transformers |
| **Audit & Compliance** | CI stdout / JSON artifact | Local `MigrationVerificationReport` + MCP integration | `HeliosProxy` causal replay proof that `v1` and `v2` traffic stayed `100%` error-free | **Post-Quantum (`ML-DSA`) signed migration safety proofs** & cross-protocol (SQL/JSON/Graph/Iceberg) schema governance |

### 5.2 The `1 Container = 1 Engine` Simplification

```text
LEGACY ANTI-DRIFT & MIGRATION TOOLCHAIN (6 Tools, Still Breaks Rolling Pods):
  [Prod DB] + [Staging Clone] + [Flyway/Prisma] + [SQLFluff/Atlas Linter] + [Manual 3-Week Expand/Contract] + [Custom Proxy]

OADS-012 NATIVE (1 Container = 1 Nano / Lite / Full):
  [ 1 Container: HeliosDB-Nano (Built-in Git AST ast_diff/lsp_* + 0.45ms EPHEMERAL Rehearsal + v1/v2 Lenses) ]
     └── Upgrade seamlessly to Lite (Multi-TB NVMe zero-lock lenses + Oracle) & Full (20-Protocol + Wasmtime + PQ)
```

---

## 6. Security Model, Failure Modes & Conformance Test Matrix (TCK)

### 6.1 Threat Model & Defensive Controls

| Threat Vector | Attack Mechanism | `OADS-012` Mandatory Defense |
|---|---|---|
| **Rogue Agent Destructive DDL** | Coding agent runs `DROP COLUMN` / `ALTER TYPE` breaking live microservices or background workers. | `REQUIRE_ZERO_CODE_BREAKAGE = TRUE` intercepts DDL before commit, cross-checks both static AST (`ast_diff`/`lsp_*`) AND active query-plan cache / active `v1` connections, hard-blocking with exact `file:line` citations. |
| **Non-Invertible Lens Silent Data Loss** | Faulty `REVERSE` expression silently corrupts rows written by `v1` pods before `v2` pods read them. | `CHECK_LENS_ROUNDTRIP = TRUE` runs property-based and sampled real-row round-trip verification (`v2 -> v1 -> v2` and `v1 -> v2 -> v1`) on the `EPHEMERAL` rehearsal branch before activating the lens. |
| **Lock-Queue Pileup Outage** | DDL takes an `ACCESS EXCLUSIVE` lock behind a long analytics query, queueing all web requests until outage. | Mandatory `MAX_LOCK_MS` guard enforces lock timeouts and rejects table-rewriting DDL under `ZERO_DOWNTIME` contracts. |
| **Premature `v1` Lens Retirement** | Automation retires `v1` while canary rollback or cron job still runs `v1`. | `RETIRE SCHEMA VERSION '1.0.0' WHEN ACTIVE_SESSIONS = 0` checks active session table and configurable grace-period window (`last_seen_v1_ago > 24h`) before dropping legacy storage columns. |

### 6.2 Deterministic Failure Codes

| Code | Condition | Required Engine Behavior |
|---|---|---|
| `OADS-012-4091` | Breaking DDL impacts unmitigated AST/LSP code references | Abort DDL; return full `CodeReferenceConflict[]` with `file:line` so the coding agent fixes code or defines a lens. |
| `OADS-012-4092` | `CHECK_LENS_ROUNDTRIP` failed on sampled real rows | Reject lens creation; return counterexample masked key + divergent output. |
| `OADS-012-4093` | `RETIRE SCHEMA VERSION` attempted while `v1` sessions still active | Reject retirement; report count and `application_name` of remaining `v1` pods. |
| `OADS-012-4221` | `MAX_LOCK_MS` or `ZERO_DOWNTIME` rewrite policy violated | Reject migration on rehearsal branch with safe expand-contract suggestion. |

### 6.3 Conformance Test Matrix (`oads-tck --suite oads-012`)

| TCK ID | Test Case | Pass Criteria | Adapter (PG/MySQL/Ora) | Nano | Lite | Full |
|---|---|---|---|---|---|---|
| `TCK-012-01` | Code↔DB breaking-column block | `DROP COLUMN` referenced in sample TS/Python repo fails deterministically with `4091` + exact `file:line` | Tree-sitter CLI | **Native `ast_diff`/`lsp_*`** | Native + Telemetry | Native Multi-Repo |
| `TCK-012-02` | Atomic code+DDL co-evolution pass | Same `DROP COLUMN` paired with matching `ast_diff` removing all code refs passes cleanly | Required | Required | Required | Required |
| `TCK-012-03` | Concurrent `v1`/`v2` rolling-pod bidirectional lens | `v1` writes visible to `v2` and `v2` writes visible to `v1` in same ACID view with `0` errors | Proxy/Trigger | Native Planner | Native NVMe | Native `Wasmtime` |
| `TCK-012-04` | Round-trip lens property verification | Lossy `REVERSE` mapping rejected deterministically with `OADS-012-4092` | Required | Required | Required | Required |
| `TCK-012-05` | `EPHEMERAL` branch rehearsal isolation | Failing migration leaves `main` completely untouched with `0` locks held on `main` | Shadow-emulated | Native `0.45ms` | Native NVMe | Native Multi-Raft |
| `TCK-012-06` | Active-session retirement guard | `RETIRE` blocked (`4093`) while 1 `v1` pod connected; succeeds immediately after disconnect | Required | Required | Required | Required |

---

## 7. Day-1 Viral Launch Plan

- **Headline Hook:** *"The database that reads your codebase: `ContractSQL` joins your SQL schema with your live Git AST (`ast_diff`/`lsp_*`) so an AI coding agent literally CANNOT drop a column still referenced in code — and gives rolling pods zero-downtime `v1`/`v2` schema lenses."*
- **15-Second Visual Demo:**
  1. Tell Claude Code / Cursor: *"Clean up unused columns in `users`."*
  2. Agent tries `ALTER TABLE users DROP COLUMN full_name;` → `ContractSQL` rehearses it on a `0.45 ms` `EPHEMERAL` branch, queries Nano's built-in AST code-graph, and immediately rejects with `BLOCKED: referenced in billing.ts:118 & user.py:44`.
  3. Agent emits a `CREATE SCHEMA LENS` (`v1` ↔ `v2`) — live `v1` and `v2` Docker pods run side-by-side hammering the same table with `0` failed requests!
- **Distribution Beats:**
  1. **Show HN / DevOps / Prisma & Drizzle Communities:** Release `contractsql` CLI + GitHub Action (`uses: HeliosDatabase/contractsql-action@v0.1`) that blocks schema-drifting PRs on Postgres/MySQL/Oracle in 60 seconds.
  2. **AI Coding-Agent Showcase:** Highlight **HeliosDB-Nano's unique shipped advantage**—being the *only* Apache-2.0 database with an embedded Git AST code-graph (`ast_diff` / `lsp_*`) + `0.45 ms` branching in one 71 MB binary.
  3. **Enterprise Upgrade:** Zero-downtime multi-TB rolling migrations without table locks pull platform teams directly into **HeliosDB-Lite** and **HeliosDB-Full**.
- **90-Day Success Metrics:** `5,000+` GitHub Action CI runs, `2,000+` stars/downloads across `agent-data-tools`, and `ContractSQL` adopted as a default safety gate in 3+ AI coding-agent workflows.

---

## 8. Zenodo Citation & Attribution Block

This specification is published as part of the **Open Agent-Data Standards (`OADS`) v0.1 Omnibus Preprint (Zenodo DOI #0)** to establish timestamped open defensive prior art under `CC-BY-4.0` and `Apache-2.0`.

```bibtex
@techreport{heliosdb2026_oads012_contractsql,
  title       = {OADS-012: ContractSQL -- Code-AST Coupled Anti-Drift DDL Verification and Multi-Version Schema Lens Standard (v0.1 Draft RFC)},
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
