# OADS-007: ToolDDL — SQL-Native Typed Agent Tool DDL Standard

## 1. RFC Metadata Header

| Field | Value |
|---|---|
| **RFC ID** | `OADS-007` |
| **Standard Name** | **ToolDDL** (SQL-Native Typed Agent Tool Definition & Catalog Synthesis Standard) |
| **Reference Tool** | `toolddl` (`Apache-2.0`) |
| **Status** | **v0.1 Draft RFC** — Open Agent-Data Standards (`OADS`) |
| **Roadmap Wave** | **Wave 2 — Q2–Q3 2027** |
| **Specification License** | `CC-BY-4.0` (Specification Text) · `Apache-2.0` (Grammars, Schemas, Conformance TCK, `oads-core` crate, `toolddl` CLI/Proxy) |
| **Shared Public Workspace Repo** | `HeliosDatabase/agent-data-tools` (package: `crates/toolddl`) |
| **Zenodo Plan** | **Omnibus DOI (DOI #0 — Christmas 2026 Defensive Publication)**; eligible for standalone DOI upon Wave-2 reference release |
| **Authors** | HeliosDB Research & Engineering (`HeliosDatabase`, `support@heliosdb.com`) |
| **Reference Native Engine** | **Powered by HeliosDB** (Nano · Lite · Full) |

> **Claims Discipline — Shipped Today vs. v0.1 Open RFC:**
> - **SHIPPED TODAY (`HeliosDB-Nano v5.3.1`, `HeliosProxy v3.1.0`):** `~0.45 ms` O(1) 5-mode online branching (`SOFT`, `ADAPTIVE`, `EAGER`, `HARD`, `EPHEMERAL`) with `~1.00×` (`0%`) main-branch slowdown (`62,724 TPS` at `c=8` with 100 live branches), persistent `0 B`-RAM PQ vectors, BM25, AST code-graph (`ast_diff` / `lsp_*`), PostgreSQL + MySQL + HTTP wire protocols, built-in MCP server + 19 `SKILL.md` skills, and `HeliosProxy` programmable WASM plugin interception + causal replay.
> - **v0.1 OPEN RFC (Wave 2 — Q2–Q3 2027 Roadmap):** The `CREATE AGENT TOOL` SQL DDL grammar, `oads_catalog.agent_tools` metadata tables, automatic multi-provider schema & `SKILL.md` synthesizer, `MODE EPHEMERAL_BRANCH_PREVIEW` wire contract, standalone `toolddl` adapter, and native Nano/Lite/Full bindings defined in this document are proposed open-standard specifications targeted for Wave 2 (Q2–Q3 2027).

---

## 2. Abstract & Unowned Market Vacuum (Before vs. After)

### Abstract

**ToolDDL (`OADS-007`)** defines a vendor-neutral SQL Data Definition Language (`CREATE AGENT TOOL`) and wire/catalog synthesis protocol that turns a relational or multi-model database catalog into the **single source of truth for AI agent tools**. Instead of maintaining brittle, out-of-band Python or TypeScript MCP servers, hand-written OpenAI/Anthropic/Gemini JSON schemas, duplicated Zod/Pydantic validators, and stale prompt documentation, engineers declare typed, precondition-checked, role-bound, rate-limited, and branch-previewable tools directly in SQL DDL. Any conformant database or `toolddl` proxy automatically synthesizes live **MCP (`tools/list`, `tools/call`) catalogs**, **OpenAI Strict Tool Schemas**, **Anthropic `input_schema` declarations**, **Google Gemini `FunctionDeclaration` schemas**, and version-pinned **`SKILL.md`** procedural instructions straight from the live database catalog.

### The Unowned Market Vacuum: Before vs. After

Today, every enterprise connecting AI agents to operational databases recreates the same fragile six-layer glue stack—and watches it drift out of sync with schema migrations every week.

| Dimension | **BEFORE (2026 Fragile Glue Stack)** | **AFTER (`OADS-007` ToolDDL)** |
|---|---|---|
| **Tool Authoring** | Hand-code FastAPI/Node MCP servers, duplicate Pydantic/Zod schemas, write raw SQL strings in Python/TS. | Single declarative `CREATE AGENT TOOL` DDL versioned alongside database migrations. |
| **Schema Drift** | Column renamed in DB → MCP tool crashes at runtime or hallucinates stale parameter types. | Catalog-bound typing (`%TYPE`, table constraints) fails fast at DDL time; schemas auto-regenerate on catalog change. |
| **Multi-LLM Portability** | Maintain 4 separate tool manifests for MCP, OpenAI strict mode, Anthropic Claude, and Google Gemini + hand-edited `SKILL.md`. | One catalog entry deterministically synthesizes **MCP + OpenAI + Anthropic + Gemini JSON Schemas + `SKILL.md`** pinned to a cryptographic `catalog_hash`. |
| **Blast-Radius Safety** | Agents execute raw `SQL` or unthrottled endpoints with ambient service-account credentials; no row or call ceilings. | Declarative `CHECK (...)` preconditions, `AS ROLE`, `MAX_CALLS`, `MAX_ROWS`, and `MODE EPHEMERAL_BRANCH_PREVIEW` enforced below the LLM layer. |
| **Dry-Run Previews** | Custom hand-written "dry_run=true" branches in app code that constantly diverge from real write logic. | `MODE EPHEMERAL_BRANCH_PREVIEW` executes the exact SQL/PL-SQL/WASM body on an isolated CoW branch and returns a deterministic row diff + invariant report. |
| **Legacy Enterprise Logic** | Decades of audited Oracle PL/SQL packages sit unreachable behind risky custom REST wrappers. | `CREATE AGENT TOOL ... LANGUAGE PLSQL` exposes vetted Oracle packages safely with `MAX_ROWS`, RLS, and rate limits (native in `HeliosDB-Lite`). |

---

## 3. Formal Specification: SQL/DDL Grammar, Wire/HTTP/MCP Protocol & Core Data Structures

### 3.1 Formal EBNF SQL/DDL Grammar

```ebnf
create_agent_tool_stmt ::=
    "CREATE" [ "OR" "REPLACE" ] "AGENT" "TOOL" [ "IF" "NOT" "EXISTS" ]
    qualified_ident "(" [ param_def_list ] ")"
    "RETURNS" return_spec
    tool_clause_list
    "LANGUAGE" tool_language
    "AS" body_literal ";" ;

param_def_list ::= param_def { "," param_def } ;

param_def ::=
    ident sql_type
    [ "NOT" "NULL" | "NULL" ]
    [ "DEFAULT" literal_expr ]
    [ "DESCRIBE" string_literal ]
    [ "PATTERN" string_literal ]
    [ "ENUM" "(" literal_list ")" ] ;

return_spec ::=
    "TABLE" "(" column_def_list ")"
    | "JSONB"
    | "SCALAR" sql_type
    | "VOID" ;

tool_clause_list ::= { tool_clause } ;

tool_clause ::=
    "INTENT" string_literal
    | "CHECK" "(" boolean_expr ")"
    | "AS" "ROLE" ident [ "SECURITY" ( "DEFINER" | "INVOKER" ) ]
    | "MAX_CALLS" uint_literal "PER" interval_literal [ "SCOPE" ( "SESSION" | "AGENT" | "TENANT" | "GLOBAL" ) ]
    | "MAX_ROWS" uint_literal
    | "TIMEOUT" interval_literal
    | "MODE" execution_mode
    | "IDEMPOTENT" ( "TRUE" | "FALSE" )
    | "READ_ONLY" ( "TRUE" | "FALSE" )
    | "AUDIT" ( "NONE" | "SUMMARY" | "FULL" | "FULL_PQ" )
    | "TAGS" "(" string_literal_list ")" ;

execution_mode ::=
    "DIRECT"
    | "EPHEMERAL_BRANCH_PREVIEW" [ "TTL" interval_literal ]
    | "SPECTX_PROPOSAL" [ "REQUIRE_APPROVAL" ] ;

tool_language ::=
    "SQL" | "PLSQL" | "WASM" | "PYTHON_WASM" | "JS_WASM" | "GQL" ;

alter_agent_tool_stmt ::=
    "ALTER" "AGENT" "TOOL" qualified_ident ( tool_clause | "ENABLE" | "DISABLE" ) ";" ;

drop_agent_tool_stmt ::=
    "DROP" "AGENT" "TOOL" [ "IF" "EXISTS" ] qualified_ident [ "CASCADE" ] ";" ;

call_agent_tool_stmt ::=
    "CALL" "AGENT" "TOOL" qualified_ident "(" [ named_arg_list ] ")"
    [ "WITH" "(" call_option_list ")" ] ";" ;

call_option ::=
    "MODE" "=" execution_mode
    | "BRANCH" "=" string_literal
    | "IDEMPOTENCY_KEY" "=" string_literal
    | "LEASE" "=" string_literal ;
```

#### Concrete Example: Governed Refund Tool with Ephemeral Branch Preview

```sql
CREATE OR REPLACE AGENT TOOL billing.issue_partial_refund (
    order_id    UUID          NOT NULL DESCRIBE 'Target order primary key',
    amount_usd  NUMERIC(10,2) NOT NULL DESCRIBE 'Refund amount in USD (must not exceed settled total)',
    reason_code TEXT          NOT NULL ENUM ('DAMAGED', 'LATE_DELIVERY', 'BILLING_ERROR')
                                       DESCRIBE 'Canonical refund taxonomy code'
)
RETURNS TABLE (
    refund_id      UUID,
    order_id       UUID,
    new_balance    NUMERIC(10,2),
    ledger_scn     BIGINT
)
INTENT 'Issues a bounded partial refund against a settled customer order after verifying order ownership and ceiling invariants. Never use for chargebacks or subscriptions.'
CHECK (amount_usd > 0.00 AND amount_usd <= 500.00)
CHECK (EXISTS (
    SELECT 1 FROM billing.orders o
    WHERE o.id = order_id AND o.status = 'SETTLED' AND o.settled_usd >= amount_usd
))
AS ROLE agent_support_refund_exec SECURITY DEFINER
MAX_CALLS 10 PER INTERVAL '1 hour' SCOPE AGENT
MAX_ROWS 1
TIMEOUT INTERVAL '2 seconds'
MODE EPHEMERAL_BRANCH_PREVIEW TTL INTERVAL '15 minutes'
IDEMPOTENT TRUE
AUDIT FULL_PQ
TAGS ('billing', 'pii-safe', 'customer-support')
LANGUAGE SQL
AS $$
    UPDATE billing.orders
       SET refunded_usd = refunded_usd + amount_usd,
           updated_at   = NOW()
     WHERE id = order_id;

    INSERT INTO billing.refund_ledger (order_id, amount_usd, reason_code)
    VALUES (order_id, amount_usd, reason_code)
    RETURNING id AS refund_id,
              order_id,
              (SELECT settled_usd - refunded_usd FROM billing.orders WHERE id = order_id) AS new_balance,
              current_scn() AS ledger_scn;
$$;
```

### 3.2 Canonical System Catalog & Core Data Structures (`oads-core`)

Every conformant engine or `toolddl` proxy exposes `oads_catalog.agent_tools` (readable via SQL and HTTP/MCP) backed by the following canonical Rust structures in the Apache-2.0 `oads-core` crate:

```rust
pub struct AgentToolSpec {
    pub tool_id: String,               // "billing.issue_partial_refund"
    pub catalog_version: u64,          // Monotonic catalog DDL epoch
    pub schema_hash: [u8; 32],         // BLAKE3(canonical AST + param types + constraints)
    pub intent: String,                // Authoritative LLM description & guardrails
    pub params: Vec<ToolParamSpec>,    // Typed SQL -> JSON Schema mapping
    pub returns: ToolReturnSpec,       // Structured output schema
    pub preconditions: Vec<String>,    // SQL CHECK AST predicates
    pub exec_role: String,             // Bound DB role / RLS context
    pub security_mode: SecurityMode,   // Definer | Invoker
    pub rate_limit: Option<RateLimitSpec>, // max_calls, window_secs, scope
    pub max_rows: u32,                 // Hard row-cap enforced in executor cursor
    pub timeout_ms: u32,
    pub mode: ToolExecutionMode,       // Direct | EphemeralBranchPreview { ttl_secs } | SpecTxProposal
    pub language: ToolLanguage,        // Sql | PlSql | Wasm | PythonWasm | JsWasm | Gql
    pub audit_level: AuditLevel,       // None | Summary | Full | FullPq
    pub body_hash: [u8; 32],           // Integrity digest of implementation body
}

pub struct ToolCallReceipt {
    pub call_id: String,               // UUIDv7
    pub tool_id: String,
    pub schema_hash: String,
    pub executed_mode: String,         // "EPHEMERAL_BRANCH_PREVIEW"
    pub branch_name: Option<String>,   // "ephemeral/toolddl_0193..."
    pub base_scn: u64,
    pub post_scn: u64,
    pub rows_returned: u32,
    pub truncated: bool,               // True if MAX_ROWS was hit (causes error if strict)
    pub diff_summary: Option<BranchDiffSummary>, // Inserted/updated/deleted row deltas
    pub promote_token: Option<String>, // Handoff token for OADS-001 SpecTX PROMOTE
    pub signature_pq: Option<String>,  // Optional ML-DSA receipt signature (Full)
}
```

### 3.3 Wire, HTTP & MCP Synthesis Protocol

#### Deterministic Multi-Target Synthesis Endpoints

A `ToolDDL` server exposes read-only catalog synthesis endpoints over HTTP (`GET /oads/v1/toolddl/...`) and MCP (`JSON-RPC 2.0`):

| Endpoint / Method | Output Artifact | Determinism Guarantee |
|---|---|---|
| `MCP tools/list` | MCP Tool catalog (`name`, `description`, `inputSchema`, `annotations`, `_meta.oads_toolddl`) | `schema_hash` ETag; emits `notifications/tools/list_changed` on DDL commit |
| `GET /oads/v1/toolddl/export?format=openai` | OpenAI Strict Tools JSON (`"strict": true`, `"additionalProperties": false`) | Strict nullable union mapping for `NULL` SQL params |
| `GET /oads/v1/toolddl/export?format=anthropic` | Anthropic `tools[]` (`name`, `description`, `input_schema`) | Preserves `CHECK` constraints as human-readable parameter hints |
| `GET /oads/v1/toolddl/export?format=gemini` | Google Gemini `FunctionDeclaration[]` (`parameters` OpenAPI 3.0 subset) | Maps `NUMERIC`/`UUID`/`TIMESTAMP` cleanly to typed string/number constraints |
| `GET /oads/v1/toolddl/export?format=skillmd` | Complete `SKILL.md` markdown pack with frontmatter, tool table, error codes, and preview workflow | Byte-identical output for a given `schema_hash` |

#### MCP `tools/call` Wire Envelope (`MODE EPHEMERAL_BRANCH_PREVIEW`)

```json
{
  "jsonrpc": "2.0",
  "id": 701,
  "method": "tools/call",
  "params": {
    "name": "billing.issue_partial_refund",
    "arguments": {
      "order_id": "550e8400-e29b-41d4-a716-446655440000",
      "amount_usd": 45.00,
      "reason_code": "DAMAGED"
    },
    "_meta": {
      "oads_datalease": "dl1.eyJzdWIiOiJhZ2VudF85In0...",
      "oads_idempotency_key": "req-2027-06-14-991a"
    }
  }
}
```

**Response (`EPHEMERAL_BRANCH_PREVIEW`):**

```json
{
  "jsonrpc": "2.0",
  "id": 701,
  "result": {
    "isError": false,
    "structuredContent": {
      "rows": [
        {
          "refund_id": "0193a8b2-11c4-7000-8000-112233445566",
          "order_id": "550e8400-e29b-41d4-a716-446655440000",
          "new_balance": "155.00",
          "ledger_scn": 9482711
        }
      ],
      "preview_receipt": {
        "executed_mode": "EPHEMERAL_BRANCH_PREVIEW",
        "branch_name": "ephemeral/toolddl_0193a8b2",
        "ttl_seconds": 900,
        "main_untouched": true,
        "diff_summary": {
          "billing.orders": { "updated": 1 },
          "billing.refund_ledger": { "inserted": 1 }
        },
        "promote_handle": "spectx://ephemeral/toolddl_0193a8b2@9482711"
      }
    }
  }
}
```

### 3.4 Execution State Machine

```mermaid
flowchart LR
    REQ["Agent Call\n(MCP / HTTP / SQL)"] --> AUTH["1. Verify Auth & Role\n(AS ROLE + DataLease OADS-013)"]
    AUTH --> RATE["2. Enforce MAX_CALLS\n(Token Bucket per Scope)"]
    RATE --> TYPE["3. Strict Type & Enum\nValidation"]
    TYPE --> CHECK["4. Evaluate SQL CHECK\nPreconditions"]
    CHECK --> BRANCH{"5. Execution Mode?"}
    BRANCH -->|"EPHEMERAL_BRANCH_PREVIEW"| EPHEM["Fork 0.45ms EPHEMERAL\nBranch & Run Body"]
    BRANCH -->|"SPECTX_PROPOSAL"| PROPOSE["Open OADS-001\nSpecTX Proposal"]
    BRANCH -->|"DIRECT"| DIRECT["Run Bounded Tx\n(TIMEOUT + MAX_ROWS)"]
    EPHEM --> CAP["6. Enforce MAX_ROWS &\nCompute Branch Diff"]
    PROPOSE --> CAP
    DIRECT --> CAP
    CAP --> AUDIT["7. Emit Structured Result +\nToolCallReceipt + Audit"]
```

---

## 4. 60-Second Drop-In Adapter (`toolddl` over PostgreSQL, MySQL, and Oracle)

Any engineering team can adopt **ToolDDL** in 60 seconds in front of existing **PostgreSQL, MySQL, or Oracle** databases without migrating a single table, using the Apache-2.0 `toolddl` CLI & MCP gateway from `agent-data-tools`.

### 60-Second Quickstart

```bash
# 1. Install standalone tool (single static binary)
cargo install toolddl-cli   # or: brew install HeliosDatabase/tap/toolddl

# 2. Initialize the _toolddl_catalog metadata schema and apply your SQL tool DDL
toolddl apply \
  --dsn "postgres://app_admin@prod-ro.internal:5432/shop" \
  --file ./tools/billing_tools.sql

# 3. Export schemas + SKILL.md directly for OpenAI, Anthropic, Gemini, or Claude Code
toolddl export \
  --dsn "postgres://app_admin@prod-ro.internal:5432/shop" \
  --format mcp,openai,anthropic,gemini,skillmd \
  --out ./generated-agent-tools/

# 4. Serve a zero-code live MCP (stdio or Streamable HTTP) + REST tool server
toolddl serve \
  --dsn "mysql://user@db.internal:3306/orders" \
  --listen 127.0.0.1:8087 \
  --mcp-http /mcp \
  --rate-store memory
```

### Proxy Emulation Mechanics Across Legacy Engines

| Capability | PostgreSQL Adapter | MySQL 8+ Adapter | Oracle 19c/23ai/26ai Adapter | Emulation Trade-off vs. Native HeliosDB |
|---|---|---|---|---|
| **Catalog Storage** | `_toolddl_catalog.agent_tools` table + `LISTEN toolddl_ddl` invalidation | `_toolddl_catalog.agent_tools` + polling epoch check | `TOOLDL_CATALOG` schema + CQN / epoch check | Requires sidecar table & out-of-band `toolddl` daemon. |
| **`CHECK` & `AS ROLE`** | Parameterized `SET LOCAL ROLE`, `SET LOCAL statement_timeout`, pre-flight `SELECT` checks | Role switching via `SET ROLE`, `MAX_EXECUTION_TIME` hint | `DBMS_SESSION.SET_ROLE` / proxy user `[agent_role]`, `ALTER SESSION` | Extra network round-trips (`+2–8 ms`) per call. |
| **`MAX_ROWS`** | Wraps query in `FETCH FIRST (N+1) ROWS ONLY`; aborts if `N+1` returned | `LIMIT N+1` wrapper or cursor row counter | `FETCH FIRST (N+1) ROWS ONLY` / OCI array fetch cap | Enforced at proxy cursor rather than storage scan kernel. |
| **`EPHEMERAL_BRANCH_PREVIEW`** | `BEGIN; <body + RETURNING>; <capture delta>; ROLLBACK;` | `START TRANSACTION; <body>; ROLLBACK;` (DML only; DDL auto-commits!) | `SAVEPOINT` + `ROLLBACK TO` (DML only; PL/SQL `COMMIT` leaks!) | **Hard limit:** Cannot persist a `15m` preview branch for human `SpecTX` approval, holds row locks during preview, and breaks on implicit-commit DDL/PL-SQL. |
| **Oracle PL/SQL Packages** | N/A | N/A | Inspects `ALL_ARGUMENTS` / `ALL_PROCEDURES` via ODPI-C / Thin driver | Requires Oracle Instant Client / Thin wire pool + manual `REF CURSOR` marshaling. |

---

## 5. 1,000× Native Architecture Across HeliosDB Nano, Lite, and Full

Swapping the backend behind `ToolDDL` from a proxied legacy DB to a native HeliosDB engine eliminates the external MCP sidecar entirely and unlocks native `0.45 ms` branch previews, Oracle PL/SQL wrapping, and polyglot Wasmtime execution—all driven by the shared `oads-core` crate.

### 5.1 Native Edition Comparison Matrix

| Dimension | `toolddl` Proxy over PG / MySQL / Oracle | **HeliosDB-Nano** (`Apache-2.0`, Single Binary) | **HeliosDB-Lite** (`Commercial HeliosCore`) | **HeliosDB-Full** (`Commercial Sovereign 20-Protocol`) |
|---|---|---|---|---|
| **Deployment Footprint** | Legacy DB + `toolddl` daemon + Redis rate limiter + MCP gateway (3–4 containers) | **`1 Container = 1 Nano` (~71 MB)** — DDL catalog + MCP server + 19 `SKILL.md` built in | **`1 Container = 1 Lite` (~60 MB)** — `O_DIRECT` NVMe + `0-MB` hibernation + 64 `SKILL.md` | **`1 Container = 1 Full` (~31 MB+)** — 20-protocol Multi-Raft cluster + 116 `SKILL.md` |
| **`EPHEMERAL_BRANCH_PREVIEW`** | Ephemeral `ROLLBACK` only (locks held, vanishes immediately, no DDL) | **Native `0.45 ms` `EPHEMERAL` CoW branch** (shipped branching primitive); survives `TTL` for human review & `SpecTX` promotion, `0%` tax on `main` | **Multi-TB `<1 ms` NVMe `branch_bitmap` preview** with `0-MB` idle RAM hibernation & `ZKE` isolation | **Cross-protocol atomic preview** (SQL + Graph + Doc + Vector mutated together on one branch) |
| **Supported Tool Languages** | SQL only (+ Oracle PL/SQL via driver) | Native **SQL** + Vector PQ + BM25 + AST code-graph queries | Native **SQL** + **Oracle PL/SQL Packages (`REF CURSOR`, `OUT`, triggers)** safely wrapped with RLS & `MAX_ROWS` | **Polyglot `62K-LOC Wasmtime`** (`SQL`, `PL/SQL`, `ISO GQL`, `Rust/Python/JS WASM`) in one atomic tool |
| **Rate Limits & Security** | In-memory or external Redis counter | Kernel-enforced `MAX_CALLS` / `MAX_ROWS` + native RLS + `DataLease` (`OADS-013`) | Kernel `RATE_LIMIT`s + per-request `ZKE` keys never persisted in RAM + `HeliosProxy` Causal Replay | Multi-Raft global distributed `MAX_CALLS` + **ABAC** + **Post-Quantum (`ML-DSA`)** signed `ToolCallReceipt`s |
| **Catalog Synthesis Latency** | `5–25 ms` (proxy query + render) | **`<0.2 ms`** directly from in-engine catalog cache; instant MCP `list_changed` push | **`<0.2 ms`** with per-tenant RLS-filtered tool visibility (tenants only see tools they can invoke) | **`<0.5 ms`** global catalog sync across Multi-Raft regions + Iceberg/lakehouse tools |

### 5.2 The `1 Container = 1 Engine` Simplification

```text
LEGACY STACK (5 Containers, ~3.8 GB RAM, 4 Drift Surfaces):
  [Postgres/Oracle] + [Custom Python MCP Server] + [Redis Rate Limiter] + [OpenAPI/Schema Sync CI] + [Staging Preview DB]

OADS-007 NATIVE (1 Container = 1 Nano / Lite / Full, Zero Glue Code):
  [ 1 Container: HeliosDB-Nano (Apache-2.0) | HeliosDB-Lite (HeliosCore) | HeliosDB-Full (Sovereign) ]
     └── CREATE AGENT TOOL DDL ──► Live MCP + OpenAI/Anthropic/Gemini Schemas + SKILL.md + 0.45ms Previews
```

An application authored with `CREATE AGENT TOOL` on `HeliosDB-Nano` locally promotes unchanged to `HeliosDB-Lite` (adding Oracle PL/SQL package wrapping, `O_DIRECT` multi-TB scale, and `0-MB` ZKE hibernation) or `HeliosDB-Full` (adding `62K-LOC Wasmtime` polyglot tools, 20 protocols, and Post-Quantum audit receipts) with **zero client code changes**.

---

## 6. Security Model, Failure Modes & Conformance Test Matrix (TCK)

### 6.1 Threat Model & Defensive Controls

| Threat Vector | Attack Mechanism | `OADS-007` Mandatory Defense |
|---|---|---|
| **SQL Injection via Tool Params** | Agent injects `'; DROP TABLE orders; --` into `reason_code` parameter. | Tool bodies MUST bind parameters strictly via prepared-statement bind slots (`$1`, `:1`); dynamic string interpolation is rejected by the DDL validator unless explicitly marked `UNSAFE_DYNAMIC` (disabled by default). |
| **Privilege Escalation (`SECURITY DEFINER`)** | Low-privilege agent invokes a `DEFINER` tool to read unauthorized tenant rows. | Mandatory `search_path` pinning, explicit `AS ROLE` execution grant check (`GRANT EXECUTE ON AGENT TOOL`), and compulsory propagation of caller `DataLease` (`OADS-013`) RLS predicates unless overridden by `BYPASS_RLS` (superadmin-only DDL privilege). |
| **Indirect Prompt Injection via Tool Output** | Malicious text inside returned DB rows hijacks the agent into invoking another destructive tool. | Tool responses attach `TrustTags` (`OADS-003`) provenance headers (`UNTRUSTED_DATA`), and `MODE EPHEMERAL_BRANCH_PREVIEW` prevents autonomous `main` writes from tainted sessions. |
| **Schema Shadowing / Tool Poisoning** | Compromised role alters tool `INTENT` string to inject hidden LLM instructions ("rug pull"). | Every `ToolCallReceipt` and MCP `tools/list` pins `schema_hash` (BLAKE3 over AST + `INTENT` + `CHECK` + body). Clients can enforce pinned hashes; any DDL change triggers an audited `list_changed` event and fails pinned invocations (`OADS_ERR_TOOL_HASH_MISMATCH`). |
| **Data Exfiltration & Denial of Wallet** | Agent loops a tool 10,000 times or requests 1M rows. | Hard kernel enforcement of `MAX_ROWS` (aborts/truncates before serialization) and `MAX_CALLS PER <window>` token bucket. |

### 6.2 Deterministic Failure Codes

| Code | Condition | Required Engine Behavior |
|---|---|---|
| `OADS-007-4001` | Parameter type, nullability, `PATTERN`, or `ENUM` violation | Reject before DB execution; return structured JSON-Schema validation error for LLM self-correction. |
| `OADS-007-4002` | `CHECK (...)` precondition evaluated to `FALSE` or `NULL` | Abort execution; return named check failure without leaking unauthorized row existence. |
| `OADS-007-4003` | `MAX_ROWS` ceiling exceeded | Cancel query cursor immediately; roll back write if transactional; return cap metadata. |
| `OADS-007-4029` | `MAX_CALLS` window quota exhausted | Reject with `Retry-After` seconds header and scope identifier. |
| `OADS-007-4091` | `schema_hash` mismatch against client pinned version | Refuse execution to block silent tool-poisoning rug pulls. |
| `OADS-007-5040` | `TIMEOUT` exceeded | Issue native query cancel (`pg_cancel_backend` / kernel interrupt) and clean up ephemeral branch. |

### 6.3 Conformance Test Matrix (`oads-tck --suite oads-007`)

| TCK ID | Test Case | Pass Criteria | Adapter (PG/MySQL/Ora) | Nano | Lite | Full |
|---|---|---|---|---|---|---|
| `TCK-007-01` | DDL round-trip & catalog hash determinism | Identical `schema_hash` across re-parse; valid OpenAI/Anthropic/Gemini/MCP/`SKILL.md` exports | Required | Required | Required | Required |
| `TCK-007-02` | Strict parameter & `ENUM`/`PATTERN` rejection | Invalid input returns `OADS-007-4001` with 0 DB mutations | Required | Required | Required | Required |
| `TCK-007-03` | `CHECK` precondition enforcement | Failing SQL invariant returns `OADS-007-4002` before body runs | Required | Required | Required | Required |
| `TCK-007-04` | `MAX_ROWS` & `MAX_CALLS` hard caps | Exceeding row/rate limits triggers `4003`/`4029` deterministically | Required | Required | Required | Required |
| `TCK-007-05` | `MODE EPHEMERAL_BRANCH_PREVIEW` isolation | Mutating tool returns exact diff while `main` sees `0` changed rows; persistent TTL branch verified on native engines | Rollback-emulated | Native `0.45ms` | Native NVMe | Native Multi-Proto |
| `TCK-007-06` | Catalog drift / rug-pull hash pin protection | `ALTER AGENT TOOL` invalidates old pinned `schema_hash` with `4091` + MCP `list_changed` | Required | Required | Required | Required |
| `TCK-007-07` | Legacy PL/SQL & Polyglot WASM tool execution | Typed `OUT` params / WASM sandbox return verified structured output | Oracle PL/SQL only | SQL/PQ/AST | **Oracle PL/SQL** | **Wasmtime + 20-Proto** |

---

## 7. Day-1 Viral Launch Plan

- **Headline Hook:** *"Delete your entire MCP server repo. One `CREATE AGENT TOOL` statement turns Postgres, MySQL, Oracle, or HeliosDB into live MCP + OpenAI + Claude + Gemini tools + `SKILL.md` with `0.45 ms` dry-run branch previews."*
- **15-Second Visual Demo:** Split-screen terminal:
  1. Left pane: Paste a 15-line `CREATE AGENT TOOL issue_partial_refund ... MODE EPHEMERAL_BRANCH_PREVIEW` into SQL.
  2. Right pane: Claude Code / Cursor immediately discovers the tool via MCP, invokes a refund, displays the live isolated branch diff (`main` untouched), and shows a second call blocked by `CHECK (amount_usd <= 500)` and `MAX_CALLS`.
  3. Final frame: `rm -rf ./mcp-server-python/` (1,400 lines deleted).
- **Distribution Beats:**
  1. **Show HN / Reddit (`r/LocalLLaMA`, `r/PostgreSQL`, `r/mcp`):** Launch `toolddl v0.1` inside `HeliosDatabase/agent-data-tools` with a live Postgres Northwind & Oracle HR demo repository.
  2. **MCP & Agent Framework Ecosystem:** Submit official integration templates to Anthropic MCP Registry, LangGraph, CrewAI, PydanticAI, and Vercel AI SDK showing zero-code DB tool binding.
  3. **Enterprise Funnel:** Publish *"Exposing 20-Year-Old Oracle PL/SQL Packages Safely to AI Agents in 60 Seconds"* targeting Fortune 500 architects → direct on-ramp to **HeliosDB-Lite** and **HeliosDB-Full**.
- **90-Day Success Metrics:** `2,500+` GitHub stars on `agent-data-tools` / `open-agent-data-standards`, `100+` community SQL tool packs published, `100%` `oads-tck` pass across PG 18, MySQL 8.4, Oracle 26ai, and HeliosDB Nano/Lite/Full.

---

## 8. Zenodo Citation & Attribution Block

This specification is published as part of the **Open Agent-Data Standards (`OADS`) v0.1 Omnibus Preprint (Zenodo DOI #0)** to establish timestamped open defensive prior art under `CC-BY-4.0` and `Apache-2.0`.

```bibtex
@techreport{heliosdb2026_oads007_toolddl,
  title       = {OADS-007: ToolDDL -- SQL-Native Typed Agent Tool DDL and Catalog Synthesis Standard (v0.1 Draft RFC)},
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
