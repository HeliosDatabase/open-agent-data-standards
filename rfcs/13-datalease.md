# OADS-013: DataLease — Zero-Secret Intent-Scoped Capability Token Auth Standard

## 1. RFC Metadata Header

| Field | Value |
|---|---|
| **RFC ID** | `OADS-013` |
| **Standard Name** | **DataLease** (Zero-Secret, Short-Lived, Intent-Scoped Database Capability Token Standard) |
| **Reference Tool** | `datalease` (`Apache-2.0` CLI/proxy · `MIT` thin client SDKs) |
| **Status** | **v0.1 Draft RFC** — Open Agent-Data Standards (`OADS`) |
| **Roadmap Wave** | **Wave 2 — Q2–Q3 2027** |
| **Specification License** | `CC-BY-4.0` (Specification Text) · `Apache-2.0` (Token Spec, Wire Protocol, TCK, `datalease` Proxy/CLI) · `MIT` (Client SDKs) |
| **Shared Public Workspace Repo** | `HeliosDatabase/agent-data-tools` (package: `crates/datalease`) |
| **Zenodo Plan** | **Omnibus DOI (DOI #0 — Christmas 2026 Defensive Publication)**; eligible for standalone DOI upon Wave-2 reference release |
| **Authors** | HeliosDB Research & Engineering (`HeliosDatabase`, `support@heliosdb.com`) |
| **Reference Native Engine** | **Powered by HeliosDB** (Nano · Lite · Full) |

> **Claims Discipline — Shipped Today vs. v0.1 Open RFC:**
> - **SHIPPED TODAY (`HeliosDB-Nano v5.3.1`, `HeliosProxy v3.1.0`):** `Nano v5.3.1` ships `~0.45 ms` O(1) 5-mode online branching (`EPHEMERAL` included) with `0%` main-branch slowdown, built-in `/auth/v1` + PG/MySQL/HTTP wire + MCP; `HeliosProxy v3.1.0` ships programmable WASM wire interception; `HeliosDB-Lite` ships `ZKE` (per-request keys never persisted in server RAM) + kernel `RATE_LIMIT`s; `HeliosDB-Full` ships ABAC and Post-Quantum (`ML-KEM`/`ML-DSA`) cryptography.
> - **v0.1 OPEN RFC (Wave 2 — Q2–Q3 2027 Roadmap):** The `dl1.<claims>.<sig>` capability token format, `CREATE DATA LEASE` / `ATTENUATE DATA LEASE` SQL DDL, zero-driver-change PG/MySQL/Oracle wire carriage, standalone `datalease` proxy adapter, and native Nano/Lite/Full `OADS-013` bindings defined below are Wave-2 (Q2–Q3 2027) open standards.

---

## 2. Abstract & Unowned Market Vacuum (Before vs. After)

### Abstract

**DataLease (`OADS-013`)** replaces static, over-privileged `DATABASE_URL` passwords in MCP configs, agent `.env` files, and CI runners with **zero-secret, short-lived, cryptographically signed, intent-scoped capability tokens (`dl1.<payload>.<signature>`)** transported seamlessly over standard **PostgreSQL, MySQL, Oracle, HTTP, and MCP** wire protocols. Every DataLease cryptographically binds an agent connection to an explicit blast radius—`tables`, `max_rows`, `rls_predicate`, `branch_only`, `ttl`, and `task_hash`—and supports **offline monotonic attenuation** so parent agents can delegate strictly narrower sub-leases to subagents without ever exposing a database password.

### The Unowned Market Vacuum: Before vs. After

In 2026, the single most dangerous security habit in AI engineering is pasting static `postgres://admin:p@ssword@prod:5432/app` credentials into `.cursor/mcp.json`, Claude Desktop configs, or autonomous multi-agent runtimes. One leaked log or indirect prompt injection compromises the entire database forever.

| Security Dimension | **BEFORE (2026 Static `DATABASE_URL` Passwords)** | **AFTER (`OADS-013` DataLease Capability Tokens)** |
|---|---|---|
| **Credential Hygiene** | Long-lived DB passwords copied into MCP JSONs, `.env`, Slack, and agent contexts. | **Zero static passwords.** Short-lived (`ttl: 300s`) signed tokens minted per task; leaking an expired or revoked token yields zero access. |
| **Blast-Radius Bounding** | Ambient role can read 10M rows, query unrelated tables, or mutate `main`. | Token cryptographically caps **`tables` + ops, `max_rows` (per-query & cumulative), `rls_predicate`, and `branch_only`**. |
| **Subagent Delegation** | Parent agent shares its full superuser `DATABASE_URL` with untrusted worker subagents. | **Monotonic Attenuation** (`ATTENUATE DATA LEASE`): parent narrows scope offline (e.g., 1 table, `max_rows: 50`, `ttl: 60s`)—mathematically impossible to escalate! |
| **Driver & Tool Compatibility** | Custom auth schemes break `psql`, `psycopg`, `JDBC`, `SQLAlchemy`, and legacy Oracle apps. | Rides natively inside **standard PG, MySQL, Oracle TNS, HTTP, and MCP auth handshakes** over TLS—**zero client driver changes**. |
| **Cryptographic Task Audit** | DB audit logs only show `user=ai_bot_service` with no link to why a query ran. | Every query binds to **`task_hash`** (ticket/prompt SHA-256), producing tamper-evident audit chains (and PQ `ML-DSA` receipts in Full). |

---

## 3. Formal Specification: Token Structure, SQL DDL & Wire Protocol

### 3.1 Token Wire Format (`dl1`) & Canonical Claims

A DataLease token is a compact URL-safe string:

```text
dl1.<base64url(cbor_or_canonical_json_claims)>.<base64url(signature)>[.<base64url(attenuation_block)>.<base64url(chain_sig)>]*
```

- **Signature Suites:** `Ed25519` (default compact wire token, 64-byte sig), `ES256` (FIPS KMS/HSM interop), and **`ML-DSA-65`** (Post-Quantum NIST FIPS 204 suite for `HeliosDB-Full` and sovereign deployments).
- **Offline Monotonic Attenuation Chain:** Any holder of a DataLease with `delegatable: true` can append an attenuation caveat block signed by the embedded ephemeral public key (Biscuit/Macaroon delegation model). The verifier enforces the **intersection (AND)** of root claims and every appended caveat block: `effective_max_rows = min(...)`, `effective_tables = intersect(...)`, `effective_rls = AND(...)`, `effective_ttl = min(...)`.

```json
{
  "ver": 1,
  "jti": "dl_0193b940-8c1a-7000-9120-aa44bb55cc66",
  "iss": "https://auth.acme.internal",
  "sub": "agent:support-triage-42",
  "aud": "db://prod-billing.acme.internal/billing",
  "iat": 1797931200,
  "exp": 1797931500,
  "task_hash": "sha256:9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08",
  "tables": [
    { "name": "billing.invoices", "ops": ["SELECT"], "deny_cols": ["card_pan_enc"] },
    { "name": "billing.refund_drafts", "ops": ["SELECT", "INSERT"] }
  ],
  "max_rows_per_query": 100,
  "max_rows_total": 500,
  "rls_predicate": "tenant_id = 'acme_eu' AND region = 'EU'",
  "branch_only": {
    "required": true,
    "pattern": "ephemeral/agent-triage-*",
    "auto_create_from": "main"
  },
  "rate_limit_qps": 10,
  "delegatable": true,
  "zke_key_wrap": "optional-hpke-or-mlkem-wrapped-dek-for-lite-full"
}
```

### 3.2 Formal EBNF SQL/DDL Grammar

```ebnf
create_datalease_stmt ::=
    "CREATE" "DATA" "LEASE"
    "FOR" "AGENT" string_literal
    "ON" "TABLES" "(" lease_table_grant_list ")"
    "WITH" "(" lease_option_list ")" ";" ;

lease_table_grant ::=
    qualified_ident "(" lease_op_list ")" [ "DENY" "COLUMNS" "(" ident_list ")" ] ;

lease_op ::= "SELECT" | "INSERT" | "UPDATE" | "DELETE" | "CALL_TOOL" ;

lease_option ::=
    "MAX_ROWS" uint_literal [ "PER_QUERY" uint_literal ]
    | "RLS_PREDICATE" string_literal
    | "BRANCH_ONLY" string_literal [ "AUTO_FROM" string_literal ]
    | "TTL" interval_literal
    | "TASK_HASH" string_literal
    | "RATE_LIMIT" uint_literal "QPS"
    | "DELEGATABLE" ( "TRUE" | "FALSE" )
    | "SIGN_ALG" ( "ED25519" | "ES256" | "ML_DSA_65" ) ;

revoke_datalease_stmt ::=
    "REVOKE" "DATA" "LEASE" string_literal [ "REASON" string_literal ] ";" ;
```

#### Concrete Example: Minting a Zero-Secret Task Lease

```sql
CREATE DATA LEASE FOR AGENT 'claude-code-pr-819'
ON TABLES (
    crm.tickets (SELECT, UPDATE) DENY COLUMNS (ssn, internal_margin),
    crm.ticket_notes (SELECT, INSERT)
)
WITH (
    MAX_ROWS 500 PER_QUERY 50,
    RLS_PREDICATE 'tenant_id = ''tenant_42'' AND archived = FALSE',
    BRANCH_ONLY 'ephemeral/pr-819-*' AUTO_FROM 'main',
    TTL INTERVAL '5 minutes',
    TASK_HASH 'sha256:4e07408562bedb8b60ce05c1decfe3ad16b72230967de01f640b7e4729b49fce',
    RATE_LIMIT 20 QPS,
    DELEGATABLE TRUE
);
```

### 3.3 Standard Wire Protocol Carriage (Zero Driver Modifications)

| Protocol | Wire Transport (TLS 1.3 Mandatory) | Unmodified Client Example |
|---|---|---|
| **PostgreSQL** | `StartupMessage` user=`datalease`, password=`dl1.<token>` (via SASL `OAUTHBEARER` or TLS-protected `PasswordMessage`) | `psql "postgres://datalease:dl1.eyJ...@db:5432/app?sslmode=verify-full"` |
| **MySQL 8+** | `mysql_clear_password` or OAuth plugin over mandatory `ssl-mode=VERIFY_IDENTITY` | `mysql --ssl-mode=VERIFY_IDENTITY -u datalease -p"dl1.eyJ..."` |
| **Oracle TNS** | Oracle 23ai/26ai `TOKEN_AUTH` over `TCPS`, or `datalease` username/token over TLS proxy | `sqlplus datalease/"dl1.eyJ..."@tcps://db:2484/ERP` |
| **HTTP / MCP** | `Authorization: DataLease dl1.<token>` (or MCP `_meta.oads_datalease`) | Standard `fetch` / MCP client headers |

### 3.4 Verification & Enforcement Flow (`oads-core`)

```mermaid
flowchart LR
    CONN["Client / MCP Connects\n(Standard PG/MySQL/Ora/HTTP Wire\nwith dl1.<token>)"] --> VER["1. Verify Crypto Sig\n(Ed25519 / ML-DSA-65)\n+ Attenuation Chain + TTL + CRL"]
    VER --> BRANCH["2. Enforce branch_only\n(Auto-Fork 0.45ms EPHEMERAL\nBranch; Block main!)"]
    BRANCH --> AST["3. SQL AST Policy Gate\n(Check tables, ops, deny_cols)"]
    AST --> RLS["4. Unconditional RLS AST\nPredicate Injection"]
    RLS --> EXEC["5. Execute with Hard\nmax_rows & rate_limit Caps"]
    EXEC --> AUDIT["6. Append task_hash\nAudit Receipt (PQ in Full)"]
```

---

## 4. 60-Second Drop-In Adapter (`datalease` over PostgreSQL, MySQL, and Oracle)

### 60-Second Quickstart

```bash
# 1. Start datalease proxy in front of existing PostgreSQL, MySQL, or Oracle
#    (Upstream DB password lives ONLY in the proxy KMS/vault — agents NEVER see it!)
datalease proxy \
  --upstream-secret-ref "vault://db/prod-pg-dsn" \
  --verify-jwks "https://auth.acme.internal/.well-known/datalease-jwks.json" \
  --listen-pg 0.0.0.0:5440 \
  --tls-cert /etc/datalease/tls.crt \
  --tls-key  /etc/datalease/tls.key

# 2. Mint a 5-minute, 100-row, RLS-locked capability token for an MCP agent task
LEASE=$(datalease issue \
  --signing-key ./keys/issuer.ed25519 \
  --agent "cursor-bugfix" \
  --table "orders:SELECT" \
  --deny-col "orders.credit_card" \
  --rls "tenant_id = 'acme'" \
  --max-rows 100 \
  --ttl 5m \
  --task-hash "$(echo -n 'JIRA-4821' | sha256sum | cut -d' ' -f1)")

# 3. Hand the ephemeral lease to ANY standard PG/MySQL/Oracle client or MCP server!
psql "postgres://datalease:${LEASE}@127.0.0.1:5440/shop?sslmode=verify-full"
```

### Proxy Emulation Mechanics Across Legacy Engines

| Capability | PostgreSQL Adapter | MySQL 8+ Adapter | Oracle 19c/23ai/26ai Adapter | Emulation Trade-off vs. Native HeliosDB |
|---|---|---|---|---|
| **Zero-Secret Credential Isolation** | Proxy holds vault DSN; agents receive only `dl1.<token>` | Same vault-backed upstream pooling | Same vault-backed TCPS pooling | Full password elimination works immediately on Day 1! |
| **Table, Column & `rls_predicate` Enforcement** | `HeliosProxy` WASM SQL parser rewrites `FROM tbl` → `(SELECT <allowed_cols> FROM tbl WHERE (<rls_predicate>))` + rejects DDL/unlisted tables | Same AST subquery rewrite before forwarding to MySQL | Same AST subquery rewrite + Oracle VPD context | Complex dynamic PL/SQL or opaque stored procedures must be allowlisted via `ToolDDL` (`OADS-007`) or blocked. |
| **`max_rows` Enforcement** | Rewrites `LIMIT` + enforces strict proxy cursor counter across cumulative session rows | Same proxy cursor cap | `FETCH FIRST` + OCI row counter cap | Upstream DB may still scan excess rows unless `LIMIT` pushdown succeeds. |
| **`branch_only` Isolation** | Routes writes into rollback-only tx or shadow schema (blocks `COMMIT` on `main`) | Blocks `main` writes; shadow schema only | Blocks `main` writes; shadow schema only | Cannot auto-fork `0.45 ms` persistent `EPHEMERAL` branches for multi-step speculative agent work. |

---

## 5. 1,000× Native Architecture Across HeliosDB Nano, Lite, and Full

### 5.1 Native Edition Comparison Matrix

| Dimension | `datalease` Proxy over PG / MySQL / Oracle | **HeliosDB-Nano** (`Apache-2.0`, Single Binary) | **HeliosDB-Lite** (`Commercial HeliosCore`) | **HeliosDB-Full** (`Commercial Sovereign 20-Protocol`) |
|---|---|---|---|---|
| **Auth & Enforcement Path** | External `HeliosProxy` hop + SQL AST rewrite | **Native wire verification** inside PG/MySQL/HTTP/MCP listeners (`0` proxy hops; `1 Container = 1 Nano`) | **Native `HeliosCore` kernel enforcement** over PG, MySQL, **Oracle TNS/PL-SQL**, HTTP, MCP | **Native 20-protocol verification** (SQL, ISO `GQL`, Mongo, Redis `RESP`, Arrow, MCP) |
| **`branch_only` Binding** | Read-only / rollback emulation only | **Auto-forks `0.45 ms` `EPHEMERAL` branch on connect** & auto-drops on `ttl` expiry; `main` cryptographically unreachable | **Auto-forks `<1 ms` multi-TB NVMe `EPHEMERAL`/`GHOST` branch** + `0-MB` hibernation on idle | Cross-protocol Multi-Raft branch isolation + atomic `SpecTX` promotion |
| **Encryption & Key Hygiene** | Standard TLS 1.3 transport | TLS 1.3 + `Ed25519`/`ES256` token verification + native planner RLS | **Per-request `ZKE` data encryption keys unwrapped from lease envelope and NEVER persisted in server RAM** (zeroized immediately after statement!) + native kernel `RATE_LIMIT`s | **Enterprise ABAC** policy composition + **Post-Quantum (`ML-DSA-65` / `ML-KEM-768`)** lease tokens & TLS |
| **Audit & Revocation** | Proxy JSON logs + local CRL | Local structured audit table bound to `task_hash` | `HeliosProxy` Causal Replay bound to `jti` + `task_hash` + instant revocation | **Tamper-evident Post-Quantum (`ML-DSA`) hash-chained audit ledger** across Multi-Raft regions + sub-millisecond global `jti` revocation |
| **`max_rows` Enforcement** | Proxy cursor cutoff | Storage-scan early termination in query executor | **`O_DIRECT` extent-scan early termination** (zero wasted NVMe I/O) | Distributed scatter-gather top-K / row-budget enforcement across shards |

### 5.2 The `1 Container = 1 Engine` Simplification

```text
LEGACY AGENT AUTH & VAULT SPRAWL (4+ Services, Still Leaks Broad Credentials):
  [HashiCorp Vault Dynamic Creds] + [DB Role Rotation Cron] + [Custom Auth Proxy] + [SIEM Log Correlator] + [Prod DB]

OADS-013 NATIVE (1 Container = 1 Nano / Lite / Full):
  Agent / MCP (dl1.<token>, ZERO Password) ═══ Standard PG/MySQL/Oracle/HTTP Wire ═══► [ 1 Container: Nano | Lite | Full ]
     ├── Nano: Auto-binds RLS + 0.45ms EPHEMERAL branch (Apache-2.0)
     ├── Lite: Per-request ZKE keys (never in RAM) + kernel RATE_LIMITs + Oracle TNS (Commercial)
     └── Full: ABAC + Post-Quantum ML-DSA leases & signed audit chains across 20 protocols (Commercial)
```

---

## 6. Security Model, Failure Modes & Conformance Test Matrix (TCK)

### 6.1 Threat Model & Defensive Controls

| Threat Vector | Attack Mechanism | `OADS-013` Mandatory Defense |
|---|---|---|
| **Token Theft / Replay in Logs** | Agent leaks `dl1.<token>` into stdout or prompt trace. | Short mandatory `ttl` (recommended `<= 300s`), strict `aud` cluster binding, instant `REVOKE DATA LEASE <jti>` broadcast, and optional mTLS/DPoP client-key binding (`cnf.jkt`) so stolen bearer tokens fail outside the bound process. |
| **Privilege Escalation via Subagent Attenuation** | Subagent strips or modifies attenuation block to raise `max_rows` or widen `tables`. | Cryptographic signature chain binds every caveat block monotonically; removing or editing any caveat invalidates the chain signature (`OADS-013-4012`). |
| **RLS Bypass via Subqueries / CTEs / Functions** | Agent runs `SELECT * FROM pg_read_file(...)` or uses a `SECURITY DEFINER` view/UDF to bypass `rls_predicate`. | Strict allowlist mode rejects any catalog/system function, `COPY TO PROGRAM`, `INTO OUTFILE`, or undeclared stored procedure not explicitly listed in `tables` (`CALL_TOOL`). |
| **Cross-Query Row Exfiltration Drip** | Agent runs 1,000 queries of `LIMIT 50` to steal 50,000 rows under a `max_rows_per_query: 50` cap. | Engine tracks **`max_rows_total`** atomically per `jti` across all statements and connections sharing that lease (and across all attenuated child leases!). |
| **Plaintext Token Sniffing** | Client attempts to send `dl1.<token>` over unencrypted TCP. | Conformant servers and `datalease` proxies MUST reject non-TLS (`sslmode=disable`) DataLease handshakes on non-loopback interfaces (`OADS-013-4039`). |

### 6.2 Deterministic Failure Codes

| Code | Condition | Required Engine Behavior |
|---|---|---|
| `OADS-013-4011` | Token expired (`now > exp`) or revoked (`jti` in CRL) | Reject auth handshake or terminate active session immediately. |
| `OADS-013-4012` | Invalid signature, malformed attenuation chain, or audience mismatch | Reject auth; log tamper alert without echoing token bytes. |
| `OADS-013-4031` | Query touches disallowed table, op, denied column, or non-matching `branch_only` | Abort query before execution; return specific capability violation. |
| `OADS-013-4035` | `max_rows_per_query` or cumulative `max_rows_total` exceeded | Cancel scan immediately; return deterministic cap error. |
| `OADS-013-4039` | Plaintext (non-TLS) DataLease connection attempted over network | Hard-close socket during startup negotiation. |
| `OADS-013-4290` | `rate_limit_qps` exceeded | Reject statement with retry delay while preserving session. |

### 6.3 Conformance Test Matrix (`oads-tck --suite oads-013`)

| TCK ID | Test Case | Pass Criteria | Adapter (PG/MySQL/Ora) | Nano | Lite | Full |
|---|---|---|---|---|---|---|
| `TCK-013-01` | Zero-driver wire auth over PG, MySQL, Oracle, HTTP/MCP | Standard unmodified `psql`, `mysql`, `sqlplus`, and MCP clients authenticate via `dl1.<token>` over TLS | Required | PG/MySQL/HTTP/MCP | **+ Oracle TNS** | **+ 20 Protocols** |
| `TCK-013-02` | Hard table, op, and `deny_cols` enforcement | `SELECT` on denied col or `DELETE` on `SELECT`-only lease fails with `4031` | Required | Required | Required | Required |
| `TCK-013-03` | Unconditional `rls_predicate` injection | Query without `WHERE` (or with `OR 1=1`) returns strictly rows matching signed `rls_predicate` | Required | Required | Required | Required |
| `TCK-013-04` | Cumulative `max_rows_total` drip prevention | Repeated small queries halt deterministically with `4035` once cumulative `jti` total is reached | Required | Required | Required | Required |
| `TCK-013-05` | Offline monotonic attenuation & anti-escalation | Attenuated child token narrows scope; widening attempt fails verification (`4012`) | Required | Required | Required | Required |
| `TCK-013-06` | `branch_only` isolation & TTL expiry | Attempt to write `main` fails (`4031`); session auto-terminates at `exp` (`4011`) | Shadow-emulated | Native `0.45ms` | Native NVMe + `ZKE` | Native Multi-Raft |
| `TCK-013-07` | Post-Quantum `ML-DSA-65` lease & PQ audit chain | Verifies FIPS 204 `ML-DSA-65` token signature and signed `task_hash` audit receipt | Optional | Optional | Optional | **Required** |

---

## 7. Day-1 Viral Launch Plan

- **Headline Hook:** *"STOP pasting `DATABASE_URL` passwords into MCP configs! Replace static DB credentials with 5-minute, row-capped, RLS-locked, branch-scoped `DataLease` capability tokens that work with unmodified `psql`, `mysql`, Oracle, and Claude Code."*
- **15-Second Visual Demo:**
  1. Show a horror-story `.cursor/mcp.json` with a hardcoded prod Postgres password—prompt-injected agent runs `SELECT * FROM users` (dumps 100K rows) and `DROP TABLE orders`.
  2. Replace the password with `datalease issue --table orders:SELECT --rls "tenant_id='acme'" --max-rows 50 --branch-only "ephemeral/*" --ttl 5m`.
  3. Re-run the exact same prompt injection: `users` access blocked (`4031`), `DROP TABLE` blocked (`4031`), drip dump blocked at row 50 (`4035`), and 5 minutes later the token cryptographically turns into dust (`4011`).
- **Distribution Beats:**
  1. **Security & AI Engineering Blitz:** Launch `datalease` on Hacker News, `r/cybersecurity`, OWASP GenAI Security Project channels, and MCP community forums alongside `TrustTags` (`OADS-003`).
  2. **Zero-Config MCP Wrapper:** Ship `npx @heliosdb/datalease-mcp` so developers wrap any existing Postgres/MySQL/Oracle MCP server in 60 seconds.
  3. **Enterprise CISO Conversion:** CISOs adopt `datalease` over legacy databases on Day 1 → graduate to **HeliosDB-Lite** for per-request `ZKE` keys never persisted in server RAM + Oracle TNS, and **HeliosDB-Full** for ABAC + Post-Quantum `ML-DSA` leases and audit chains.
- **90-Day Success Metrics:** `4,000+` `datalease` CLI/proxy downloads, adoption in `5+` open-source MCP server security guides, and citation in enterprise AI-agent Zero-Trust reference architectures.

---

## 8. Zenodo Citation & Attribution Block

This specification is published as part of the **Open Agent-Data Standards (`OADS`) v0.1 Omnibus Preprint (Zenodo DOI #0)** to establish timestamped open defensive prior art under `CC-BY-4.0`, `Apache-2.0`, and `MIT`.

```bibtex
@techreport{heliosdb2026_oads013_datalease,
  title       = {OADS-013: DataLease -- Zero-Secret Intent-Scoped Capability Token Authentication Standard for AI Agents (v0.1 Draft RFC)},
  author      = {{HeliosDB Research \& Engineering}},
  institution = {HeliosDatabase},
  year        = {2026},
  month       = dec,
  note        = {Published in Open Agent-Data Standards (OADS-001 through OADS-020) Omnibus Preprint, Zenodo DOI: 10.5281/zenodo.XXXXXXX (pending assignment)},
  url         = {https://heliosdb.com},
  email       = {support@heliosdb.com},
  license     = {CC-BY-4.0 / Apache-2.0 / MIT}
}
```

**Attribution:** Authored by **HeliosDB Research & Engineering** (`HeliosDatabase`, `support@heliosdb.com`). Reference Native Engine: **Powered by HeliosDB**.
