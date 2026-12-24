# OADS-008: LiveBind — Zero-Backend Incremental `SQL-to-AG-UI` Reactive Protocol

## 1. RFC Metadata Header

| Field | Value |
|---|---|
| **RFC ID** | `OADS-008` |
| **Standard Name** | **LiveBind** (Multiplexed Incremental `SQL + Vector + RLS` to `RFC-6902 / AG-UI` Reactive Protocol) |
| **Reference Tool** | `livebind` (`MIT` client SDKs: `@heliosdb/livebind`, `livebind-py` · `Apache-2.0` server/proxy) |
| **Status** | **v0.1 Draft RFC** — Open Agent-Data Standards (`OADS`) |
| **Roadmap Wave** | **Wave 2 — Q2–Q3 2027** |
| **Specification License** | `CC-BY-4.0` (Specification Text) · `MIT` (Client SDKs) · `Apache-2.0` (Server/Proxy, Schemas, Conformance TCK) |
| **Shared Public Workspace Repo** | `HeliosDatabase/agent-data-tools` (packages: `crates/livebind`, `sdks/livebind-js`) |
| **Zenodo Plan** | **Omnibus DOI (DOI #0 — Christmas 2026 Defensive Publication)**; eligible for standalone DOI upon Wave-2 reference release |
| **Authors** | HeliosDB Research & Engineering (`HeliosDatabase`, `support@heliosdb.com`) |
| **Reference Native Engine** | **Powered by HeliosDB** (Nano · Lite · Full) |

> **Claims Discipline — Shipped Today vs. v0.1 Open RFC:**
> - **SHIPPED TODAY (`HeliosDB-Nano v5.3.1`, `HeliosProxy v3.1.0`):** `~0.45 ms` O(1) 5-mode online branching (`SOFT`, `ADAPTIVE`, `EAGER`, `HARD`, `EPHEMERAL`) with `0%` main-branch slowdown, persistent `0 B`-RAM PQ vectors, BM25, built-in `/auth/v1`, `/rest/v1`, `/realtime/v1` HTTP endpoints, PG + MySQL wire, MCP + 19 `SKILL.md`, and `HeliosProxy` programmable WASM data-plane.
> - **v0.1 OPEN RFC (Wave 2 — Q2–Q3 2027 Roadmap):** The `SUBSCRIBE SELECT` reactive SQL grammar, multiplexed WebSocket/HTTP3 `LiveBind v1` framing, RFC-6902 JSON-Patch and AG-UI incremental delta encoders, `ON BRANCH EPHEMERAL` UI-preview protocol, standalone `livebind` CDC proxy, and Lite's `0-MB` hibernating 10,000-app hosting bindings specified here are proposed Wave-2 (Q2–Q3 2027) open standards.

---

## 2. Abstract & Unowned Market Vacuum (Before vs. After)

### Abstract

**LiveBind (`OADS-008`)** defines a vendor-neutral reactive query protocol (`SUBSCRIBE SELECT ...`) over multiplexed **WebSocket (`wss://`)** and **HTTP/3 WebTransport (`h3://`)** that streams minimal **RFC 6902 JSON-Patch** and **AG-UI (Agent-User Interaction)** incremental state deltas directly from live **SQL + Vector + BM25 + RLS** queries to browser, mobile, and agent UIs. By combining declarative query subscriptions with `0.45 ms` `EPHEMERAL` branch-per-UI-preview isolation, LiveBind eliminates custom REST/GraphQL/WebSocket API backends for AI app builders ("vibe coding") and interactive agent cockpits—and unlocks `0-MB` hibernating multi-tenant hosting for 10,000+ live apps on a single server in `HeliosDB-Lite`.

### The Unowned Market Vacuum: Before vs. After

AI app builders (Lovable, v0, Bolt, Replit Agent, Cursor) generate beautiful React/Next.js frontends in 30 seconds—then spend 90% of their tokens debugging a chaotic backend stack (REST routes, WebSocket brokers, Redis pub/sub, Pinecone sync, Supabase Edge Functions, and broken CORS/auth rules).

| Dimension | **BEFORE (2026 Full-Stack Glue Soup)** | **AFTER (`OADS-008` LiveBind)** |
|---|---|---|
| **Backend Plumbing** | Build Express/FastAPI APIs + GraphQL subscriptions + Redis Pub/Sub + Pinecone sync + polling hooks. | **Zero custom backend.** Frontend sends `SUBSCRIBE SELECT ...` over 1 multiplexed WS/HTTP3 connection with RLS enforced in the DB. |
| **Network Bandwidth & UI Jank** | Re-fetch entire 50 KB JSON payloads on every poll or invalidate full React Query caches. | Streams **sub-kilobyte RFC-6902 JSON-Patch / AG-UI deltas** keyed by primary key and monotonic MVCC `scn`. |
| **Hybrid Vector + SQL UI** | Query Pinecone separately, then join IDs against Postgres in Node.js; zero realtime updates when vectors or rows change. | Single reactive `SUBSCRIBE SELECT` joining relational tables, `VECTOR_SEARCH` / `<=>`, BM25, and RLS policies. |
| **Vibe-Coding Live Previews** | Every AI prompt iteration shares one dirty staging DB or waits 15–45 seconds to spin up a preview Docker DB. | **`0.45 ms` `EPHEMERAL` branch-per-UI-preview** (`ON BRANCH EPHEMERAL('ui_pr_42')`) gives every prompt/tab an isolated live full-stack database. |
| **Idle Hosting Economics** | 10,000 vibe-coded apps burn 10,000 idle Postgres/Redis instances (`$15,000–$100,000/mo` RAM waste). | `HeliosDB-Lite` **`0-MB` hibernating hosting**: idle apps consume **0 MB RAM** on NVMe and wake on the next `SUBSCRIBE` frame. |

---

## 3. Formal Specification: SQL Grammar, Multiplexed Wire Protocol & Core Data Structures

### 3.1 Formal EBNF Reactive Subscription Grammar

```ebnf
subscribe_stmt ::=
    "SUBSCRIBE"
    [ "AS" ident ]
    [ "ON" "BRANCH" branch_target ]
    [ "FORMAT" ( "RFC6902" | "AGUI" ) ]
    [ "KEY" "(" ident_list ")" ]
    [ "THROTTLE" uint_literal "MS" ]
    [ "RESUME" "FROM" uint_literal ]
    select_query ";" ;

branch_target ::=
    string_literal
    | "EPHEMERAL" "(" string_literal [ "," "FROM" string_literal ] [ "," "TTL" interval_literal ] ")" ;

unsubscribe_stmt ::=
    "UNSUBSCRIBE" ident ";" ;
```

#### Concrete Example: Reactive Hybrid SQL + Vector + RLS Agent Inbox

```sql
SUBSCRIBE AS ticket_board
ON BRANCH EPHEMERAL('preview_vibe_tab_9', FROM 'main', TTL INTERVAL '30 minutes')
FORMAT AGUI
KEY (ticket_id)
THROTTLE 50 MS
SELECT
    t.ticket_id,
    t.customer_name,
    t.priority,
    t.status,
    1.0 - (t.embedding <=> $query_vec) AS semantic_score
FROM support.tickets t
WHERE t.status IN ('OPEN', 'ESCALATED')
ORDER BY semantic_score DESC, t.priority DESC
LIMIT 25;
```

*Note:* Row-Level Security (`RLS`) policies bound to the caller's JWT or `DataLease` (`OADS-013`) token are injected unconditionally into the compiled reactive plan before any row is projected or diffed.

### 3.2 Multiplexed WebSocket (`wss://`) & HTTP/3 WebTransport (`h3://`) Wire Protocol

LiveBind multiplexes up to `4,096` concurrent query subscriptions over a single TLS 1.3 WebSocket (`Sec-WebSocket-Protocol: oads.livebind.v1`) or HTTP/3 WebTransport session (`ALPN: h3`, path `/livebind/v1`). Messages use JSON text frames (default for browser debugging) or CBOR binary frames (`oads.livebind.v1+cbor`) for high-frequency streams.

#### Client → Server Control Frames

```json
{
  "op": "SUB",
  "sub_id": "ticket_board",
  "branch": { "mode": "EPHEMERAL", "name": "preview_vibe_tab_9", "from": "main", "ttl_secs": 1800 },
  "format": "AGUI",
  "key_cols": ["ticket_id"],
  "throttle_ms": 50,
  "resume_scn": 0,
  "sql": "SELECT ticket_id, customer_name, priority, status, 1.0 - (embedding <=> $1) AS semantic_score FROM support.tickets WHERE status IN ('OPEN','ESCALATED') ORDER BY semantic_score DESC LIMIT 25",
  "params": [[0.012, -0.044, 0.219]],
  "credit_initial": 64
}
```

Other client ops:
- `UNSUB`: `{ "op": "UNSUB", "sub_id": "ticket_board" }`
- `CREDIT`: `{ "op": "CREDIT", "sub_id": "ticket_board", "grant": 32 }` (backpressure credit window so slow browsers never OOM the server)
- `MUTATE`: `{ "op": "MUTATE", "tx_id": "m_11", "branch": "preview_vibe_tab_9", "tool": "support.assign_ticket", "args": { ... } }` (optimistic write-through routed via `ToolDDL` `OADS-007` or parameterized SQL)
- `PING`: `{ "op": "PING", "ts": 1797931200123 }`

#### Server → Client Snapshot & Incremental Delta Frames

**1. RFC-6902 JSON-Patch Delta Frame (`FORMAT RFC6902`):**

```json
{
  "op": "DELTA",
  "sub_id": "ticket_board",
  "branch": "preview_vibe_tab_9",
  "prev_scn": 104412,
  "scn": 104419,
  "format": "RFC6902",
  "patch": [
    { "op": "replace", "path": "/byKey/T-884/status", "value": "ESCALATED" },
    { "op": "replace", "path": "/byKey/T-884/semantic_score", "value": 0.9412 },
    { "op": "remove",  "path": "/byKey/T-210" },
    { "op": "add",     "path": "/byKey/T-901", "value": { "ticket_id": "T-901", "customer_name": "Acme", "priority": 1, "status": "OPEN", "semantic_score": 0.9104 } },
    { "op": "replace", "path": "/order", "value": ["T-884", "T-901", "T-412"] }
  ]
}
```

**2. AG-UI Incremental State Delta Frame (`FORMAT AGUI`):**

Directly conforms to the open **AG-UI (`Agent-User Interaction`)** event schema (`STATE_SNAPSHOT` on initial subscribe, `STATE_DELTA` on subsequent commits), enabling drop-in mounting inside CopilotKit, LangGraph UI, and vibe-coded React state stores:

```json
{
  "type": "STATE_DELTA",
  "timestamp": 1797931200412,
  "metadata": {
    "oads_sub_id": "ticket_board",
    "oads_branch": "preview_vibe_tab_9",
    "oads_scn": 104419
  },
  "delta": [
    { "op": "replace", "path": "/ticket_board/byKey/T-884/status", "value": "ESCALATED" },
    { "op": "add",     "path": "/ticket_board/byKey/T-901", "value": { "ticket_id": "T-901", "customer_name": "Acme", "priority": 1, "status": "OPEN", "semantic_score": 0.9104 } }
  ]
}
```

### 3.3 Core Data Structures & Differential Pipeline (`oads-core`)

```rust
pub struct LiveSubscription {
    pub sub_id: String,
    pub tenant_rls_hash: [u8; 32],   // Enforces strict RLS isolation between shared query plans
    pub branch_id: String,           // "main" or "ephemeral/preview_vibe_tab_9"
    pub compiled_plan_id: u64,       // Shared reactive dependency graph node
    pub key_columns: Vec<String>,
    pub format: DeltaFormat,         // Rfc6902 | AgUi
    pub last_acked_scn: u64,
    pub throttle_ms: u32,
    pub credits_remaining: u32,      // Backpressure window; pauses diff emission at 0
    pub materialized_keys: Vec<RowFingerprint>, // Key -> BLAKE3(projected row) for minimal diffing
}

pub enum DeltaTrigger {
    RowCommit { branch_id: String, table_id: u32, pk: Vec<u8>, scn: u64 },
    VectorIndexCommit { branch_id: String, index_id: u32, scn: u64 },
    RlsPolicyChange { tenant_id: String, scn: u64 },
}
```

```mermaid
sequenceDiagram
    participant UI as "Browser / Vibe-Coded App (MIT SDK)"
    participant LB as "LiveBind Gateway / Native Engine"
    participant DB as "Storage + MVCC + PQ Vector + Branch"

    UI->>LB: "SUB ticket_board (ON BRANCH EPHEMERAL, FORMAT AGUI)"
    LB->>DB: "Fork 0.45ms EPHEMERAL branch + Evaluate RLS Plan @ scn=100"
    DB-->>LB: "Initial Snapshot (25 rows)"
    LB-->>UI: "STATE_SNAPSHOT (scn=100)"
    Note over UI,DB: "Agent or User Mutates Ticket T-884 on Branch"
    DB-->>LB: "Commit Notification (table=tickets, branch=preview_9, scn=101)"
    LB->>LB: "Incremental View Diff (only changed keys + rank delta)"
    LB-->>UI: "STATE_DELTA (RFC-6902 patch, 184 bytes, scn=101)"
    Note over UI,DB: "Client Closes Preview Tab"
    UI->>LB: "UNSUB / Disconnect"
    LB->>DB: "Drop EPHEMERAL branch (or Hibernate to 0 MB RAM in Lite)"
```

---

## 4. 60-Second Drop-In Adapter (`livebind` over PostgreSQL, MySQL, and Oracle)

Teams using **PostgreSQL, MySQL, or Oracle** can stream live RFC-6902 / AG-UI updates to their frontend in 60 seconds with zero custom API code by placing `livebind` in front of their database.

### 60-Second Quickstart

```bash
# 1. Run the Apache-2.0 LiveBind server against PostgreSQL (Logical Replication / LISTEN), MySQL (Binlog), or Oracle (CQN); no public release yet
livebind serve \
  --dsn "postgres://livebind_ro@db.internal:5432/app" \
  --cdc pgoutput \
  --jwt-jwks "https://auth.example.com/.well-known/jwks.json" \
  --listen 0.0.0.0:8090
```

```typescript
// 2. React / Next.js client (MIT SDK — zero backend routes required)
import { useLiveBind } from "@heliosdb/livebind/react";

export function LiveTickets({ queryVec }: { queryVec: number[] }) {
  const { rows, status, scn } = useLiveBind({
    url: "wss://live.example.com/livebind/v1",
    branch: { mode: "EPHEMERAL", name: "preview-pr-42", ttl: "30m" },
    format: "AGUI",
    sql: `SELECT ticket_id, customer_name, status FROM support.tickets WHERE status = 'OPEN' ORDER BY priority DESC LIMIT 25`,
    key: ["ticket_id"],
  });
  return <TicketGrid items={rows} syncedAtScn={scn} connection={status} />;
}
```

### Proxy Emulation Mechanics Across Legacy Engines

| Capability | PostgreSQL Adapter | MySQL 8+ Adapter | Oracle 19c/23ai/26ai Adapter | Emulation Trade-off vs. Native HeliosDB |
|---|---|---|---|---|
| **Change Detection** | Logical replication slot (`pgoutput`) + `LISTEN/NOTIFY` fallback | Row-based Binlog replication client (`mysql_binlog`) | Continuous Query Notification (`DBMS_CHANGE_NOTIFICATION`) / LogMiner | Adds `15–120 ms` CDC pipeline lag + extra replication slot/WAL retention pressure. |
| **RLS Enforcement** | Executes `SET LOCAL jwt.claims` + `SET LOCAL ROLE` inside read-only tx per tenant group | View/predicate injection rewritten by `livebind` SQL AST layer | VPD (`DBMS_RLS`) session context (`SYS_CONTEXT`) | Requires re-querying upstream DB per distinct RLS tenant when shared tables mutate. |
| **Vector Reactivity** | Re-evaluates `pgvector` HNSW query on table CDC event | External vector sidecar or full table re-scan | Oracle AI Vector Search re-query on table CQN | High upstream CPU burn under high write frequency. |
| **`EPHEMERAL` UI Previews** | Creates isolated schema clone or `TEMPLATE` DB copy (`200 ms–15 s` cold start!) | Clones logical schema (`seconds–minutes`) | Pluggable Database (PDB) snapshot clone (`seconds–minutes`, heavy RAM) | **Cannot do `0.45 ms` per-tab previews** or hibernate 10,000 idle apps to `0 MB` RAM. |

---

## 5. 1,000× Native Architecture Across HeliosDB Nano, Lite, and Full

### 5.1 Native Edition Comparison Matrix

| Dimension | `livebind` Proxy over PG / MySQL / Oracle | **HeliosDB-Nano** (`Apache-2.0`, Single Binary) | **HeliosDB-Lite** (`Commercial HeliosCore`) | **HeliosDB-Full** (`Commercial Sovereign 20-Protocol`) |
|---|---|---|---|---|
| **Deployment Footprint** | DB + CDC connector + `livebind` proxy + Redis + Vector DB (5+ services) | **`1 Container = 1 Nano` (~71 MB)** — native `/realtime/v1`, `/auth/v1`, `0 B`-RAM PQ vectors, `0.45 ms` branches | **`1 Container = 1 Lite` (~60 MB)** — `O_DIRECT` NVMe + `0-MB` hibernation + `ZKE` + Oracle | **`1 Container = 1 Full` (~31 MB+)** — 20-protocol Multi-Raft global edge fan-out + `Wasmtime` |
| **Commit-to-Delta Latency** | `20–150 ms` (WAL/Binlog CDC + proxy diff) | **`<1 ms`** direct in-process MVCC commit hook → RFC-6902 / AG-UI frame | **`<2 ms` P99** direct from `HeliosCore` extent commit + NVMe SIMD vector scan | **`<5 ms` regional / global** Multi-Raft reactive fan-out |
| **Vibe-Coding Branch-per-UI-Preview** | `0.5–30 s` template DB / PDB copy | **`0.45 ms` native `EPHEMERAL` branch** per prompt/tab with `0%` main tax | **`<1 ms` multi-TB NVMe `branch_bitmap` preview** + auto-GC on tab close | **Cross-protocol preview** (SQL + Graph + Mongo + Vectors on one branch) |
| **Multi-Tenant Hosting Density** | ~20–100 idle DBs per 64 GB server | Ideal for laptop, CI, edge, and single-app micro-VPS (`~71 MB`) | **`10,000 vibe-coded apps on 1 single server` via `0-MB` hibernation** (idle tenants drop to `0 MB` RAM on NVMe, wake on WS/HTTP3 `SUB`, isolated with `ZKE`) | Enterprise multi-region SaaS with `<100 ms` live tenant migration & ABAC |
| **Hybrid Query Reactivity** | SQL only (expensive `pgvector` re-polls) | SQL + `0 B`-RAM PQ-HNSW + BM25 + AST code-graph | SQL + `16× PQ` NVMe SIMD + BM25 + **Oracle TNS/PL-SQL** mutations stream live to AG-UI | SQL + **ISO `GQL` GraphRAG** + Mongo + Redis `RESP` + 10-modality vectors + `Wasmtime` reactive reducers |

### 5.2 The `1 Container = 1 Engine` Simplification

```text
LEGACY VIBE-CODING STACK (6 Containers, Broken Auth & Sync):
  [Postgres] + [Pinecone] + [Redis Pub/Sub] + [Hasura/Express API] + [CDC Worker] + [Auth Proxy]

OADS-008 NATIVE (1 Container = 1 Nano / Lite / Full):
  Browser (MIT livebind-js / AG-UI) ═══ WSS / HTTP3 ═══► [ 1 Container: Nano | Lite | Full ]
     ├── Local dev / single app:   HeliosDB-Nano (Apache-2.0, 0.45 ms ephemeral UI previews)
     ├── 10,000 vibe-coded apps:   HeliosDB-Lite (Commercial, 0-MB RAM hibernation + ZKE on 1 server)
     └── Global multi-protocol:    HeliosDB-Full (Commercial, 20 protocols + Wasmtime + PQ TLS)
```

---

## 6. Security Model, Failure Modes & Conformance Test Matrix (TCK)

### 6.1 Threat Model & Defensive Controls

| Threat Vector | Attack Mechanism | `OADS-008` Mandatory Defense |
|---|---|---|
| **Cross-Tenant Subscription Leakage** | Shared materialized view leaks Tenant A's updated row into Tenant B's delta stream. | Subscription plan keys include `tenant_rls_hash = BLAKE3(role || rls_predicate_ast || claims_digest)`. Subscribers NEVER share materialized diff state across distinct RLS contexts; every `DELTA` frame is re-checked against active RLS before serialization. |
| **Unauthorized Arbitrary SQL in Browser** | Malicious browser sends `SUBSCRIBE SELECT * FROM secrets` or `CROSS JOIN` DoS query. | Production deployments enforce **Signed Query Allowlists** (build-time SHA-256 query hashes or `ToolDDL` view bindings), mandatory `LIMIT` ceilings, and `BudgetSQL` (`OADS-017`) per-subscription compute caps. |
| **Slow-Client Memory Exhaustion (OOM)** | Attacker opens 5,000 WebSockets and stops reading frames to bloat server send buffers. | Strict credit-based flow control (`CREDIT` frames). When `credits_remaining == 0`, server coalesces pending changes into a single `RESYNC_REQUIRED(scn)` marker using `O(1)` memory—never unbounded queues. |
| **Prompt Injection via Live AG-UI State** | Untrusted DB cell mutates AG-UI state fed back into a frontend copilot agent. | Cells flagged untrusted by `TrustTags` (`OADS-003`) emit optional `_trust` metadata side-channels in `STATE_DELTA` frames so AG-UI agent loops quarantine them as data, never instructions. |
| **Revoked Token Lingering Stream** | User's JWT or `DataLease` (`OADS-013`) expires mid-WebSocket session. | Server tracks `exp` / revocation epoch per connection and forcibly terminates affected subscriptions with `OADS-008-4011` (`SESSION_EXPIRED`) within `<1 s` of revocation. |

### 6.2 Deterministic Failure Codes

| Code | Condition | Required Engine Behavior |
|---|---|---|
| `OADS-008-4011` | Auth JWT or `DataLease` expired/revoked | Emit error frame, drop affected `sub_id`s immediately, stop emitting deltas. |
| `OADS-008-4032` | Query not in allowlist or violates RLS/read-only rule | Reject `SUB` frame before planning; log security audit event. |
| `OADS-008-4090` | `RESUME FROM <scn>` older than engine delta retention window | Emit `RESYNC_REQUIRED` + fresh `STATE_SNAPSHOT` at current `scn`. |
| `OADS-008-4290` | Max concurrent subscriptions or throttle floor violated | Reject new `SUB` with `retry_after_ms`; preserve existing streams. |
| `OADS-008-5031` | Backpressure credit window exhausted (`credits == 0` > timeout) | Coalesce updates; send `STATE_SNAPSHOT` upon next `CREDIT` grant. |

### 6.3 Conformance Test Matrix (`oads-tck --suite oads-008`)

| TCK ID | Test Case | Pass Criteria | Adapter (PG/MySQL/Ora) | Nano | Lite | Full |
|---|---|---|---|---|---|---|
| `TCK-008-01` | RFC-6902 patch algebraic equivalence | Applying emitted `DELTA` patches to client snapshot equals fresh SQL query byte-for-byte across 1,000 random inserts/updates/deletes | Required | Required | Required | Required |
| `TCK-008-02` | AG-UI `STATE_SNAPSHOT` + `STATE_DELTA` compliance | Passes AG-UI schema validator and CopilotKit/React state reducer | Required | Required | Required | Required |
| `TCK-008-03` | Strict RLS tenant isolation under concurrent writes | Zero cross-tenant rows or patches across 50 interleaved tenants | Required | Required | Required | Required |
| `TCK-008-04` | Multiplexing + backpressure credit starvation | 100 subs on 1 WS/H3 socket; stalled sub consumes bounded O(1) memory without blocking 99 healthy subs | Required | Required | Required | Required |
| `TCK-008-05` | `RESUME FROM <scn>` reconnect durability | Disconnecting mid-burst and resuming yields gapless state without duplicate patches | Required | Required | Required | Required |
| `TCK-008-06` | `EPHEMERAL` branch-per-UI-preview isolation | Writes on `preview_a` stream ONLY to `preview_a` subscribers; `main` and `preview_b` unaffected | Schema-emulated | Native `0.45ms` | Native NVMe | Native Multi-Proto |
| `TCK-008-07` | Hibernation wake-on-`SUBSCRIBE` | Idle tenant hibernated to `0 MB` RAM wakes cleanly and returns `STATE_SNAPSHOT` | N/A | Optional | **Required (`0-MB`)** | **Required** |

---

## 7. Day-1 Viral Launch Plan

- **Headline Hook:** *"Build realtime AI apps with ZERO backend code: `SUBSCRIBE SELECT ...` streams live SQL + Vector + RLS queries straight to React & AG-UI as tiny JSON-Patches — with `0.45 ms` ephemeral preview branches and `0-MB` hibernation for 10,000 vibe-coded apps on 1 server."*
- **15-Second Visual Demo:**
  1. Open a blank Next.js file, drop in 6 lines of `useLiveBind({ sql: "SELECT ... <=> $vec", branch: "EPHEMERAL" })`.
  2. Two browser tabs open on separate ephemeral preview branches—editing rows in Tab 1 updates Tab 1 in `<1 ms` via 140-byte AG-UI patches while Tab 2 and `main` remain untouched.
  3. Live counter shows **10,000 idle app databases on 1 HeliosDB-Lite box consuming `0 MB` active tenant RAM**, waking instantaneously when clicked.
- **Distribution Beats:**
  1. **Vibe-Coding & Frontend Ecosystems:** Launch MIT `@heliosdb/livebind` starter templates for Next.js, Vite/React, Svelte 5, and AG-UI / CopilotKit on GitHub, Show HN, and Product Hunt.
  2. **PaaS / AI App-Builder Founders Outreach:** Publish the unit-economics teardown (*"How to Host 10,000 Vibe-Coded Databases on One \$120/mo NVMe Box Without Going Bankrupt"*) showcasing `HeliosDB-Lite`'s `0-MB` hibernation + `ZKE`.
  3. **Postgres Community Wedge:** Ship `livebind serve --dsn postgres://...` so existing Postgres developers get instant AG-UI + RFC-6902 streaming today, then graduate naturally to `1 Container = 1 Nano/Lite`.
- **90-Day Success Metrics:** `25,000+` npm installs of `@heliosdb/livebind`, `50+` vibe-coding showcase apps built with zero custom API server, and design partnerships with 3+ AI app-builder platforms evaluating `HeliosDB-Lite`.

---

## 8. Zenodo Citation & Attribution Block

This specification is published as part of the **Open Agent-Data Standards (`OADS`) v0.1 Omnibus Preprint (Zenodo DOI #0)** to establish timestamped open defensive prior art under `CC-BY-4.0`, `MIT`, and `Apache-2.0`.

```bibtex
@techreport{heliosdb2026_oads008_livebind,
  title       = {OADS-008: LiveBind -- Zero-Backend Incremental SQL-to-AG-UI Reactive Protocol (v0.1 Draft RFC)},
  author      = {{HeliosDB Research \& Engineering}},
  institution = {HeliosDatabase},
  year        = {2026},
  month       = dec,
  note        = {Published in Open Agent-Data Standards (OADS-001 through OADS-020) Omnibus Preprint, Zenodo DOI: 10.5281/zenodo.XXXXXXX (pending assignment)},
  url         = {https://heliosdb.com},
  email       = {support@heliosdb.com},
  license     = {CC-BY-4.0 / MIT / Apache-2.0}
}
```

**Attribution:** Authored by **HeliosDB Research & Engineering** (`HeliosDatabase`, `support@heliosdb.com`). Reference Native Engine: **Powered by HeliosDB**.
