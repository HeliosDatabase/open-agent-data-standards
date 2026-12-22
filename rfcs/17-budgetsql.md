# OADS-017: BudgetSQL (`FinSQL` + HTTP `402` / AP2) — Gas-Limited Queries, Bounded Approximate Fallback & Autonomous Pay-Per-Query Agent Commerce

> **Claims Discipline:**  
> - **SHIPPED TODAY:** `HeliosDB-Nano v5.3.1` (SMFI ZoneMaps, `0 B`-RAM PQ-HNSW, BM25, `0.45 ms` 5-mode branching, `8.25×` PG 18.4 / `14.93×` PG 19.0 durable OLTP, PG/MySQL/HTTP/MCP wire) and `HeliosProxy v3.1.0` (programmable wire interception & WASM plugin data-plane).  
> - **THIS DOCUMENT (`OADS-017`):** **v0.1 Draft Open RFC** on the **Wave 3 (Q4 2027+)** roadmap. Published openly for community review and defensive prior-art attribution; not yet shipped as a native SQL dialect or payment gateway.

---

## 1. RFC Metadata Header

| Field | Value |
|---|---|
| **RFC ID** | `OADS-017` |
| **Standard Name** | **BudgetSQL** (`FinSQL` + HTTP `402` / Google AP2 Commerce) |
| **Reference CLI / Proxy** | `budgetsql-proxy` (vendor-neutral, zero `-DB` suffix) |
| **Status** | `v0.1 Draft RFC` — **Wave 3 (Q4 2027+ Roadmap)** |
| **License** | Specification: `CC-BY-4.0` · Reference Proxy & Schemas: `Apache-2.0` |
| **Repositories** | RFC & TCK: `HeliosDatabase/open-agent-data-standards` · Reference Tool: Shared Public Workspace `HeliosDatabase/agent-data-tools` (`crates/budgetsql-proxy`) |
| **Zenodo Plan** | Protected in **Omnibus DOI (#0)** (`00-OMNIBUS-OPEN-AGENT-DATA-STANDARDS-WHITEPAPER`); eligible for standalone follow-on DOI at Wave 3 release |
| **Authors** | HeliosDB Research & Engineering (`HeliosDatabase`, `support@heliosdb.com`) |
| **Reference Engine** | Powered by HeliosDB (`Nano`, `Lite`, `Full`) |

---

## 2. Abstract & Unowned Market Vacuum (Before vs. After)

Autonomous AI agents write unpredictable, high-fanout analytical and hybrid-vector SQL queries at machine speed. Two compounding crises have emerged across enterprise cloud warehouses and agentic data marketplaces:

1. **Runaway Compute & Token Bills ("Agentic Cloud Shock"):** A single poorly filtered SQL join or vector scan triggered inside an agent retry loop can burn \$2,000 in warehouse scan credits, stall production OLTP latency, and flood an LLM's context window with 400,000 useless tokens. Existing databases only offer blunt `statement_timeout`—they cannot express dollar cost, output tokens, energy ceilings, or gracefully degrade to statistically bounded approximate answers.
2. **Broken Machine-to-Machine Data Commerce:** When an autonomous agent wants to query a third-party financial, geospatial, or proprietary market dataset, it hits human sales forms, API-key provisioning walls, and monthly \$5,000 SaaS subscriptions instead of paying \$0.004 per verified query via cryptographic payment mandates.

**BudgetSQL (`OADS-017`)** defines a vendor-neutral **Gas-Limited SQL & Autonomous Pay-Per-Query** standard combining:
1. **`WITH BUDGET (...)` SQL Clauses:** Hard execution ceilings across `MAX_COST`, `MAX_TOKENS`, `MAX_LATENCY`, `MAX_ENERGY`, and `MAX_IO_MB`, paired with deterministic `ON_EXCEED` policies (`ABORT`, `APPROXIMATE`, `TRUNCATE`, `DOWNGRADE_TIER`).
2. **Pre-Flight `EXPLAIN BUDGET` Gas Quotes:** Cryptographically signed pre-execution cost, latency, token, and energy quotes with guaranteed ceilings (analogous to EVM gas estimation—without running the query).
3. **Bounded Approximate Fallback (`±%` Confidence Intervals):** When exact execution exceeds budget, `ON_EXCEED 'APPROXIMATE'` seamlessly computes bounded answers with exact error margins (`ci_low`, `ci_high`, `confidence_level`) using **SMFI ZoneMaps**, **Count-Min Sketches / HLL**, **PQ codebooks**, and **stratified sampled `ColumnSegments`**.
4. **Native HTTP `402 Payment Required` + Google AP2 Mandate Verification:** Enables zero-signup autonomous pay-per-query commerce where an agent attaches a signed **AP2 (Agent Payments Protocol)** payment mandate and receives exact-gas metering + instant unused-gas refund receipts.

### Before vs. After BudgetSQL

| Dimension | Before BudgetSQL (Unbounded SQL + Monthly SaaS APIs) | After BudgetSQL (`OADS-017` Standard) |
|---|---|---|
| **Cost Control** | Post-mortem cloud bill shock; crude `statement_timeout` aborts | Hard per-query `WITH BUDGET (MAX_COST '$0.02', MAX_TOKENS 4000, MAX_LATENCY '50ms', MAX_ENERGY '0.5Wh')` |
| **Over-Budget Behavior** | Binary failure (timeout error) forcing costly agent retries | `ON_EXCEED 'APPROXIMATE'` returns bounded result + exact `±%` confidence interval in budget |
| **Pre-Flight Cost Visibility** | Abstract unitless planner costs (`cost=0.00..94821.12`) | Signed `EXPLAIN BUDGET` Gas Quote in USD, ms, tokens, and mWh |
| **Agent Data Commerce** | Manual enterprise procurement, static API keys, flat subscriptions | Native **HTTP `402` + Google AP2** cryptographic mandate settlement per query |
| **Green / Carbon Governance** | No per-query energy accounting | First-class `MAX_ENERGY` budget with hardware/AMOQO power-profile enforcement |

---

## 3. Formal Specification

### 3.1 SQL / DDL Grammar (EBNF)

```ebnf
budgeted_query   ::= query_expr "WITH" "BUDGET" "(" budget_opt ("," budget_opt)* ")" ";"

budget_opt       ::= "MAX_COST" string_lit              -- ISO-4217 or USD, e.g. '$0.02'
                   | "MAX_TOKENS" int_lit               -- Max serialized LLM output tokens
                   | "MAX_ROWS" int_lit
                   | "MAX_LATENCY" string_lit           -- e.g. '50ms', '2s'
                   | "MAX_ENERGY" string_lit            -- e.g. '0.5Wh', '120mJ'
                   | "MAX_IO_MB" int_lit
                   | "CONFIDENCE" float_lit             -- e.g. 0.95 or 0.99 for APPROXIMATE
                   | "MAX_REL_ERROR" float_lit          -- e.g. 0.03 (±3%)
                   | "ON_EXCEED" ("ABORT" | "APPROXIMATE" | "TRUNCATE" | "DOWNGRADE_TIER")

explain_budget   ::= "EXPLAIN" "BUDGET" ["SIGN"] query_expr ";"

pricing_ddl      ::= "CREATE" "BUDGET_TARIFF" ident
                     "ON" ("TABLE" ident | "VIEW" ident | "SCHEMA" ident)
                     "(" tariff_opt ("," tariff_opt)* ")" ";"

tariff_opt       ::= "PER_MB_SCANNED" string_lit
                   | "PER_CPU_SEC" string_lit
                   | "PER_1K_TOKENS" string_lit
                   | "PER_ROW_RETURNED" string_lit
                   | "PAYMENT_RAILS" "(" string_lit ("," string_lit)* ")"
```

#### Concrete SQL Example

```sql
-- 1. Pre-flight signed gas quote
EXPLAIN BUDGET SIGN
SELECT region, SUM(revenue_usd) AS total_rev, COUNT(DISTINCT account_id) AS buyers
FROM global_orders
WHERE order_ts >= NOW() - INTERVAL '90 days'
GROUP BY region;

-- 2. Gas-limited execution with guaranteed bounded approximate fallback
SELECT region, SUM(revenue_usd) AS total_rev, COUNT(DISTINCT account_id) AS buyers
FROM global_orders
WHERE order_ts >= NOW() - INTERVAL '90 days'
GROUP BY region
WITH BUDGET (
    MAX_COST '$0.02',
    MAX_TOKENS 2048,
    MAX_LATENCY '50ms',
    MAX_ENERGY '0.5Wh',
    CONFIDENCE 0.95,
    MAX_REL_ERROR 0.025,
    ON_EXCEED 'APPROXIMATE'
);
```

### 3.2 HTTP `402 Payment Required` + Google AP2 Wire Protocol

BudgetSQL standardizes a 3-step stateless payment handshake compatible with HTTP `402`, MCP tool calls, and **Google AP2 (Agent Payments Protocol)** cryptographic mandates:

```mermaid
sequenceDiagram
    participant A as Autonomous Agent
    participant G as BudgetSQL Endpoint / Proxy
    participant V as AP2 Mandate Verifier & Settlement
    A->>G: POST /budgetsql/v1/query (SQL + WITH BUDGET)
    G-->>A: HTTP 402 Payment Required + Signed GasQuote (quote_id, max_usd=$0.014, ap2_merchant_id)
    A->>G: POST /budgetsql/v1/query (Header: X-AP2-Mandate + X-Budget-Quote-Id)
    G->>V: Verify AP2 cryptographic mandate (user intent cap + expiry + signature)
    V-->>G: Mandate Valid (escrow authorized up to $0.014)
    G-->>A: HTTP 200 OK (Rows + Confidence Intervals + X-Budget-Receipt actual_usd=$0.008, refunded=$0.006)
```

#### Signed `EXPLAIN BUDGET` / HTTP `402` Payload (JSON)

```json
{
  "oads_version": "0.1",
  "quote_id": "bq_01JBSQL7749A",
  "expires_at": "2027-11-15T14:22:30Z",
  "exact_plan": {
    "estimated_usd": "0.0480",
    "estimated_latency_ms": 210,
    "estimated_io_mb": 4200,
    "estimated_tokens": 1150,
    "estimated_energy_mwh": 1.42
  },
  "approximate_plan": {
    "estimated_usd": "0.0065",
    "estimated_latency_ms": 18,
    "estimated_io_mb": 96,
    "guaranteed_rel_error_pct": 1.8,
    "confidence_level": 0.95,
    "method": "SMFI_ZONEMAP_PLUS_STRATIFIED_COLUMN_SAMPLE"
  },
  "payment_challenge": {
    "protocol": "AP2-v1",
    "merchant_id": "did:web:data.example.com",
    "max_charge_usd": "0.0200",
    "accepted_rails": ["ap2:card_token", "ap2:usdc_l2", "ap2:enterprise_credit"]
  },
  "quote_signature": "mldsa65:..."
}
```

### 3.3 Core Data Structures & Algorithms

```rust
/// Real-time execution gas ledger updated inside the vectorized operator loop
#[repr(C)]
pub struct QueryGasMeter {
    pub limit_micro_usd: u64,         // $0.02 == 20_000 micro-USD
    pub spent_micro_usd: u64,
    pub limit_latency_us: u64,        // 50 ms == 50_000 us
    pub start_monotonic_us: u64,
    pub limit_tokens: u32,
    pub emitted_tokens: u32,
    pub limit_energy_uj: u64,         // Microjoules (0.5 Wh == 1.8e9 uJ)
    pub spent_energy_uj: u64,
    pub on_exceed: ExceedPolicy,      // Abort | Approximate | Truncate | DowngradeTier
    pub state: MeterState,            // Exact | SwitchedToApprox | Halted
}

/// Attached per aggregate cell or query result when Approximate mode activates
pub struct ApproxConfidenceBound {
    pub point_estimate: f64,
    pub half_width: f64,              // ± error margin at confidence_level
    pub rel_error_pct: f64,           // (half_width / |point_estimate|) * 100
    pub confidence_level: f32,        // e.g. 0.95
    pub sample_fraction: f32,         // e.g. 0.024 (2.4% of segments scanned)
    pub method: ApproxMethod,         // ZoneMapBounds | CountMin | HLL | PQApprox | StratifiedSample
}
```

#### Algorithm 1: Pre-Flight Gas Accounting & Mid-Flight Approximate Fallback

1. **Pre-Flight Cost Synthesis:** Planner inspects **SMFI ZoneMaps** (min/max/count/sum per 64K-row segment) and cardinality sketches to bound exact I/O pages $P_{\text{exact}}$, CPU cycles $C_{\text{exact}}$, and energy $E_{\text{exact}} = \alpha_{\text{cpu}} C + \alpha_{\text{nvme}} P$.
2. **Proactive Plan Selection:** If $Cost(P_{\text{exact}}, C_{\text{exact}}) > B_{\text{max}}$ and `ON_EXCEED = 'APPROXIMATE'`, rewrite the physical plan *before* scanning cold data:
   - **`SUM`/`AVG`/`MIN`/`MAX` over filtered ranges:** Resolve full-match segments directly from **SMFI ZoneMaps** in $O(1)$ per segment (zero row scan); sample only boundary segments using Horvitz–Thompson / stratified estimation with Hoeffding/CLT confidence half-width:
     $$\epsilon = z_{1-\alpha/2} \cdot \sqrt{\frac{1 - f}{n}}\,\hat{s}$$
   - **`COUNT(DISTINCT x)`:** Evaluate via per-segment **HyperLogLog++** registers merged in microseconds (guaranteed $\pm 1.04/\sqrt{m}$ relative standard error).
   - **Heavy-Hitter `GROUP BY` / Top-$K$:** Merge **Count-Min Sketches** with conservative-update upper bounds.
   - **Vector Top-$K$:** Stay in **PQ codebook space** (asymmetric distance computation) without full `f32` NVMe reranking when latency/cost budget is tight, reporting recall confidence bounds.
3. **Hard Mid-Flight Circuit Breaker:** Every 1,024-row vectorized batch updates `QueryGasMeter`. If actual runtime spend hits $85\%$ of budget under `APPROXIMATE`, the executor freezes scanning, scales partial unbiased sample accumulators, emits exact `ApproxConfidenceBound` metadata, and settles only **actual micro-USD consumed** against the AP2 mandate.

---

## 4. 60-Second Drop-In Adapter (`budgetsql-proxy`)

Teams running **PostgreSQL, MySQL, or Oracle** can enforce gas budgets and monetize data endpoints via HTTP `402`/AP2 in 60 seconds using the Apache-2.0 `budgetsql-proxy` (built atop shipped **`HeliosProxy v3.1.0`**).

### 60-Second Quickstart

```bash
# 1. Install vendor-neutral proxy
cargo install budgetsql-proxy   # or: docker run -p 5441:5441 -p 8402:8402 ghcr.io/heliosdatabase/budgetsql-proxy

# 2. Launch in front of existing PG, MySQL, or Oracle with tariffs + HTTP 402/AP2
budgetsql-proxy serve \
  --upstream "postgres://readonly:pass@analytics-pg:5432/marketdata" \
  --pg-listen 127.0.0.1:5441 \
  --http-402-listen 0.0.0.0:8402 \
  --tariff ./tariff.toml \
  --ap2-verifier https://ap2.payments.example/v1/verify

# 3. Test pre-flight EXPLAIN BUDGET and pay-per-query via CLI
budgetsql-proxy quote --url http://127.0.0.1:8402 --sql "SELECT count(*) FROM ticks WITH BUDGET (MAX_COST '$0.01', ON_EXCEED 'APPROXIMATE')"
```

### Proxy Emulation Mechanics & Honest Performance Cliff

| BudgetSQL Feature | Emulation Over PG / MySQL / Oracle (`budgetsql-proxy`) | Trade-Off / Performance Cliff |
|---|---|---|
| **Pre-Flight Quote** | Runs upstream `EXPLAIN (FORMAT JSON)` and maps abstract cost units via calibrated linear regression | Inaccurate on skewed joins/stale stats; cannot guarantee tight latency/energy bounds |
| **`MAX_LATENCY` / `MAX_TOKENS`** | Injects `SET LOCAL statement_timeout`, counts tokens in wire result stream, cancels cursor on exceed | Hard abort loses partial work unless `TABLESAMPLE` rewrite succeeds |
| **`APPROXIMATE` Fallback** | Rewrites SQL to `TABLESAMPLE BERNOULLI(p)` (PG/Oracle) and computes post-hoc CLT error bars | Still performs random heap page I/O (high I/O amplification); no ZoneMap/Count-Min/PQ sketch acceleration |
| **HTTP `402` + AP2 Gateway** | Full spec-compliant AP2 mandate validation + escrow accounting in proxy | Works identically on day 1; settlement precision improves 100× with native engine page/CPU metering |

---

## 5. 1,000× Native Architecture Across HeliosDB Nano, Lite, and Full

### Native Feature Matrix

| Capability | **HeliosDB-Nano** (`Apache-2.0`, Single-Binary) | **HeliosDB-Lite** (`Commercial HeliosCore`) | **HeliosDB-Full** (`Commercial Sovereign Distributed`) |
|---|---|---|---|
| **Exact Gas Metering** | In-executor page, CPU-time, row, and serialized-token counters | Pure-Rust `HeliosCore` **`O_DIRECT` NVMe physical-page** + CPU + ZKE crypto cycle accounting | **AMOQO** (Adaptive Multi-Objective Query Optimizer) optimizing `(Cost, Latency, Energy, Accuracy)` jointly across Multi-Raft Cubits |
| **Bounded Approximate Engine** | **SMFI ZoneMaps** + persistent **`0 B`-RAM PQ** codebooks + reservoir sampling | NVMe-Direct SIMD ZoneMap/Count-Min/HLL scans + **stratified `ColumnSegment`** reads (`<10 ms` over billions of rows) | Distributed sketch merging across Cubits + **GPU kernel fusion** for sub-millisecond Monte Carlo / PQ error-bounded analytics |
| **Multi-Tier Downgrade** | Exact vs. PQ/ZoneMap switch | L3 Neural Semantic Cache (`HeliosProxy`) + NVMe hot vs. compressed cold extents + Oracle TNS/SQL support | Seamless `DOWNGRADE_TIER` across HBM/GPU → NVMe → **Apache Iceberg** lakehouse with continuous cost-vs-freshness SLA |
| **Autonomous Commerce (402/AP2)** | Built-in HTTP `402` + AP2 verifier middleware | Per-tenant **ZKE** metered data rooms + `0-MB` hibernated paid datasets | **Post-Quantum (`ML-DSA`)** signed AP2 settlement & usage receipts + **Blockchain-CRDT** multi-party revenue-share ledger + **20 protocols** |

### The `1 Container = 1 Engine` Simplification

```mermaid
flowchart LR
    subgraph LEGACY["Legacy Data Monetization & FinOps Stack (6+ Services)"]
        L1["Snowflake/PG<br/>(Unbounded Bills)"]
        L2["API Gateway<br/>(Rate Limits Only)"]
        L3["Stripe/Billing Glue<br/>(Monthly Invoices)"]
        L4["Tinybird/ClickHouse<br/>(Manual Rollups)"]
    end
    subgraph HELIOS["1 Container = 1 HeliosDB Engine (Nano / Lite / Full)"]
        H1["Gas-Metered SQL + Approximate Engine + HTTP 402/AP2<br/>SMFI ZoneMaps · Count-Min/HLL · PQ Sketches<br/>AMOQO Cost/Latency/Energy Optimizer · Signed Receipts"]
    end
    LEGACY ==>|"Zero-rewrite OADS-017 upgrade"| HELIOS
```

---

## 6. Security Model, Failure Modes & Conformance Test Matrix (TCK)

### Security Model
- **AP2 Mandate Cryptographic Binding:** Every paid query verifies an AP2 mandate signed by the human principal's trusted wallet/issuer constraining `(max_amount, merchant_allowlist, expiry, nonce)`. Agents cannot exceed user-authorized spending caps even under prompt injection.
- **Replay & Double-Charge Prevention:** Monotonic `quote_id` + AP2 `mandate_nonce` deduplication guarantees idempotent settlement on network retries.
- **Query-Bomb DoS Immunity:** Pre-flight gas enforcement blocks algorithmic complexity attacks (Cartesian joins, regex ReDoS, adversarial high-ef vector scans) before allocating execution memory.

### Failure Modes & Recovery Matrix

| Failure Mode | Detection Mechanism | Automated Recovery Guarantee |
|---|---|---|
| **Under-Estimated Quote (Exact Exceeds Ceiling)** | Real-time `QueryGasMeter` trips at ceiling | Engine guarantees **never charging above signed `quote_id` ceiling**; transitions to `APPROXIMATE` or aborts with zero overcharge |
| **AP2 Settlement Network Timeout** | Two-phase authorize-then-capture ledger | Query rejected fail-closed if authorization fails; capture retried idempotently from durable receipt log |
| **Requested `MAX_REL_ERROR` Unachievable Within Budget** | Sample variance check exceeds `MAX_REL_ERROR` before `MAX_COST` | Returns structured `ERR_BUDGET_INSUFFICIENT_FOR_ACCURACY` with minimum required USD quote |
| **Token Overflow Mid-Stream** | Incremental BPE/byte token counter on output framing | Enforces `ON_EXCEED` (`TRUNCATE` with `truncated=true, total_estimate=...` or `ABORT`) |

### Conformance Test Suite (`oads-tck --suite oads-017`)

| Test ID | Target Behavior Verified | Required Pass Tiers |
|---|---|---|
| `BGT-TCK-001` | `EXPLAIN BUDGET SIGN` emits valid schema, non-negative bounds, and verifiable signature | Adapter (PG/MySQL/Oracle) + Nano + Lite + Full |
| `BGT-TCK-002` | Hard `MAX_LATENCY` & `MAX_TOKENS` enforcement terminates runaway cross-join within tolerance | All tiers |
| `BGT-TCK-003` | `ON_EXCEED 'APPROXIMATE'` empirical coverage test: true exact answer lies within `[ci_low, ci_high]` in $\ge 95\%$ of 200 trials | All tiers |
| `BGT-TCK-004` | HTTP `402` challenge → AP2 mandate verification → `200 OK` + exact unused-gas refund receipt | All tiers |
| `BGT-TCK-005` | Tampered or expired AP2 mandate rejected fail-closed (`402`/`403`) with zero rows leaked | All tiers |
| `BGT-TCK-006` | `MAX_ENERGY` budget routes plan to ZoneMap/PQ approximate path on native HeliosDB tiers | Nano + Lite + Full |

---

## 7. Day-1 Viral Launch Plan

1. **Flagship 45-Second Demo — *"Autonomous Agent Buys 10M-Row Market Analytics for \$0.004 via HTTP `402` + AP2"*:**
   - Show an agent hitting an unfamiliar proprietary dataset endpoint with zero API key, receiving `HTTP 402` + signed `EXPLAIN BUDGET` quote, attaching an AP2 mandate capped at `$0.02`, receiving an 18 ms SMFI+sampled answer (`±1.4%` at 95% confidence) for `$0.004`, and getting `$0.016` automatically refunded.
2. **Narrative Wedge (FinOps + Agent Commerce):**
   - Headline: *"Give AI agents gas-limited SQL (`WITH BUDGET MAX_COST '$0.02' ON_EXCEED 'APPROXIMATE'`) — and turn any database table into a pay-per-query HTTP `402`/AP2 endpoint in 60 seconds."*
   - Hits two massive viral nerves at once: **killing runaway AI cloud bills** and **enabling the agent economy (HTTP `402` + Google AP2)**.
3. **Ecosystem Drop-Ins:**
   - Publish `budgetsql-proxy` starter templates for **Cloudflare/Stripe/AP2 sandboxes**, **MCP paid data servers**, and **FinOps guardrails** on top of Postgres/Snowflake-compatible clients.

---

## 8. Zenodo Citation & Attribution Block

[![DOI](https://zenodo.org/badge/DOI/10.5281/zenodo.XXXXXXX.svg)](https://doi.org/10.5281/zenodo.XXXXXXX)  
*(Covered under the **OADS Omnibus Master Preprint DOI #0**; standalone Wave 3 DOI reserved upon reference release.)*

```bibtex
@techreport{heliosdb2026oads017,
  author       = {{HeliosDB Research \& Engineering}},
  title        = {{OADS-017: BudgetSQL (FinSQL + HTTP 402/AP2) — Gas-Limited Queries, Bounded Approximate Fallback, and Autonomous Pay-Per-Query Agent Commerce}},
  institution  = {HeliosDatabase},
  year         = {2026},
  month        = dec,
  type         = {Open Standard Draft RFC (v0.1)},
  number       = {OADS-017},
  note         = {Part of the Open Agent-Data Standards (OADS-001 to OADS-020) Omnibus Preprint. Reference implementation: Powered by HeliosDB.},
  doi          = {10.5281/zenodo.XXXXXXX},
  url          = {https://doi.org/10.5281/zenodo.XXXXXXX}
}
```

**Attribution:** Authored by **HeliosDB Research & Engineering** (`HeliosDatabase`, `support@heliosdb.com`).  
**Reference Engine:** **Powered by HeliosDB**. Open specification licensed under `CC-BY-4.0`; reference proxy (`budgetsql-proxy`) licensed under `Apache-2.0`.
