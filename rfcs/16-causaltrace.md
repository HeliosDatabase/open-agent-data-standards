# OADS-016: CausalTrace (`AFRP`) — State-Bound OpenTelemetry Temporal Replay & Post-Quantum Decision Receipts

> **Claims Discipline:**  
> - **SHIPPED TODAY:** `HeliosDB-Nano v5.3.1` (`~0.45 ms` O(1) 5-mode CoW branching across `SOFT`/`ADAPTIVE`/`EAGER`/`HARD`/`EPHEMERAL`, `0%` slowdown on `main`, PG/MySQL/HTTP/MCP wire) and `HeliosProxy v3.1.0` (programmable wire interception, WASM plugin data-plane, and **XXH3 Causal Replay** foundation).  
> - **THIS DOCUMENT (`OADS-016`):** **v0.1 Draft Open RFC** on the **Wave 3 (Q4 2027+)** roadmap. Published openly for community review and defensive prior-art attribution; extends shipped `HeliosProxy` Causal Replay into a vendor-neutral OTel + PQ compliance standard.

---

## 1. RFC Metadata Header

| Field | Value |
|---|---|
| **RFC ID** | `OADS-016` |
| **Standard Name** | **CausalTrace** (`AFRP` — Agent Flight Recorder Protocol) |
| **Reference CLI / Collector** | `causaltrace` (vendor-neutral, zero `-DB` suffix) |
| **Status** | `v0.1 Draft RFC` — **Wave 3 (Q4 2027+ Roadmap)** |
| **License** | Specification: `CC-BY-4.0` · Reference CLI & OTel Extension: `Apache-2.0` |
| **Repositories** | RFC & TCK: `HeliosDatabase/open-agent-data-standards` · Reference Tool: Shared Public Workspace `HeliosDatabase/agent-data-tools` (`crates/causaltrace`) |
| **Zenodo Plan** | Protected in **Omnibus DOI (#0)** (`00-OMNIBUS-OPEN-AGENT-DATA-STANDARDS-WHITEPAPER`); eligible for standalone follow-on DOI at Wave 3 release |
| **Authors** | HeliosDB Research & Engineering (`HeliosDatabase`, `support@heliosdb.com`) |
| **Reference Engine** | Powered by HeliosDB (`Nano`, `Lite`, `Full`) |

---

## 2. Abstract & Unowned Market Vacuum (Before vs. After)

Current AI observability tools (LangSmith, Langfuse, Arize, vanilla OpenTelemetry) log *what an agent said*—prompts, token counts, and tool JSON payloads—while completely omitting **the exact mutable database state the agent saw at each reasoning step**. When an autonomous trading, healthcare, or SRE agent makes a catastrophic decision at step 14:
1. **Unreproducible Failures:** Re-running the trace 10 minutes later hits a mutated production database; engineers cannot tell whether the bug came from model drift, prompt wording, or a transient row state.
2. **No Counterfactual What-If Testing:** Teams cannot fork step 14's exact historical database state and test *"What would `model-B` or `prompt-v2` have done against the exact same rows?"* without restoring multi-terabyte backups.
3. **Unverifiable Regulatory & Commercial Evidence:** Under the **EU AI Act** (Articles 12 & 14 record-keeping and auditability), **FinTech / SEC / MiFID II** rules, and **Agent-to-Agent paid data commerce**, plain JSON trace logs are trivial to tamper with and offer zero cryptographic proof that a query actually returned the claimed rows at a given snapshot.

**CausalTrace (`OADS-016` / `AFRP`)** defines an open OpenTelemetry extension and cryptographic flight-recorder protocol featuring:
- A **32-byte immutable temporal coordinate (`CausalCoord`)** attached to every OTel span (`hdb://branch@scn` / canonical `oads://<engine>/<branch>@<scn>#<digest>`), binding every LLM call, tool invocation, and SQL query to exact database state.
- **Deterministic Time-Travel Replay** (`causaltrace replay --trace tr_9921 --from-step 14 --model ...`) over `0.45 ms` Copy-on-Write historical forks, building directly on shipped **`HeliosProxy` XXH3 Causal Replay**.
- **Verifiable Merkle + Post-Quantum (`ML-DSA`, FIPS 204) Query & Decision Receipts** proving end-to-end causality from database rows → context → model decision.

### Before vs. After CausalTrace

| Dimension | Before CausalTrace (Text-Only OTel / LangSmith Traces) | After CausalTrace (`OADS-016` / `AFRP`) |
|---|---|---|
| **Database State Binding** | None; logs capture query strings, not exact snapshot state | Every OTel span carries a 32-byte immutable `CausalCoord` (`branch_id` + `scn` + state digest) |
| **Debugging Production Bugs** | Manual guesswork or 45-minute PITR snapshot restores | `causaltrace replay --trace tr_9921 --from-step 14` forks historical state in **`0.45 ms`** |
| **Counterfactual Model Eval** | Static synthetic datasets disconnected from live DB state | Re-run any historical production step with a new model/prompt against an isolated `EPHEMERAL` fork |
| **Compliance & A2A Proofs** | Mutable JSON logs rejected in disputes & high-stakes audits | Verifiable **Merkle + Post-Quantum (`ML-DSA`) Decision Receipts** (`EU AI Act` / FinTech / A2A commerce) |
| **Replay Determinism** | Non-deterministic network/clock/SQL side effects | Extends shipped `HeliosProxy` **XXH3 Causal Replay** wire-frame capture + deterministic stubbing |

---

## 3. Formal Specification

### 3.1 SQL / DDL Grammar (EBNF)

```ebnf
trace_ddl        ::= "ENABLE" "CAUSAL_TRACE"
                     "ON" ("DATABASE" | "SCHEMA" ident | "BRANCH" ident)
                     "WITH" "(" trace_opt ("," trace_opt)* ")" ";"

trace_opt        ::= "SIGNER" ("NONE" | "ED25519" | "ML_DSA_65" | "HYBRID_ED25519_ML_DSA_65")
                   | "RETENTION" interval_lit
                   | "CAPTURE_MODE" ("COORD_ONLY" | "XXH3_WIRE_REPLAY" | "FULL_MERKLE_RECEIPT")

receipt_stmt     ::= "EXPORT" "CAUSAL_RECEIPT"
                     "FOR" ("TRACE" string_lit | "TX" int_lit)
                     ["FORMAT" ("JSON_LD" | "COSE_CBOR")]
                     ["VERIFY_KEY" string_lit] ";"

replay_ddl       ::= "FORK" "REPLAY" "BRANCH" ident
                     "FROM" "CAUSAL_COORD" string_lit
                     ["MODE" ("EPHEMERAL" | "SOFT")]
                     ["TTL" interval_lit] ";"
```

#### Concrete SQL & CLI Example

```sql
ENABLE CAUSAL_TRACE ON DATABASE
WITH (
    SIGNER HYBRID_ED25519_ML_DSA_65,
    RETENTION INTERVAL '7 years',
    CAPTURE_MODE FULL_MERKLE_RECEIPT
);

-- Materialize exact historical DB state from OTel span step 14 in 0.45 ms
FORK REPLAY BRANCH 'debug_tr_9921_step14'
FROM CAUSAL_COORD 'hdb://main@49102883#9f3a1c7e'
MODE EPHEMERAL
TTL INTERVAL '30 minutes';
```

### 3.2 OpenTelemetry Semantic Conventions & Wire Protocol

CausalTrace registers a strict **OTel `oads.causal.*` attribute namespace** plus W3C `tracestate` propagation so every downstream database query, MCP tool call, and LLM span automatically inherits and advances causal coordinates:

#### W3C TraceContext `tracestate` Extension
```text
tracestate: oads=v1;coord=hdb://main@49102883#9f3a1c7e;step=14;mode=record
```

#### OTel Span Attributes (`oads.causal.*`)
| Attribute Key | Type | Description |
|---|---|---|
| `oads.causal.coord_hex` | `string` (64 hex chars) | Canonical 32-byte binary `CausalCoord` |
| `oads.causal.coord_uri` | `string` | Human-readable coordinate, e.g. `hdb://main@49102883#9f3a1c7e` |
| `oads.causal.pre_scn` | `int64` | Database SCN before step execution |
| `oads.causal.post_scn` | `int64` | Database SCN after step commit (equal to `pre_scn` for reads) |
| `oads.causal.wire_xxh3` | `string` | XXH3-128 digest of captured wire SQL request + result frames |
| `oads.causal.receipt_id` | `string` | Pointer to signed `CausalReceipt` (`COSE_Sign1` / JSON-LD) |
| `oads.causal.parent_step_hash` | `string` | Hash chain linking step $k$ to step $k-1$ |

### 3.3 Core Data Structures & Algorithms

```rust
/// 32-byte immutable temporal state coordinate embedded in every OTel span
#[repr(C)]
pub struct CausalCoord {
    pub version_and_engine: u16,      // v1 | EngineKind (Nano=1, Lite=2, Full=3, PG=4, MySQL=5, Oracle=6)
    pub flags: u16,                   // bit0: EPHEMERAL_BRANCH, bit1: PQ_SIGNED, bit2: ZKE_SCOPE
    pub cluster_fp: [u8; 4],          // 32-bit cluster/database fingerprint
    pub branch_id: u64,               // Immutable branch ID
    pub scn: u64,                     // Monotonic MVCC System Change Number / LSN
    pub state_digest_prefix: [u8; 8], // 64-bit Merkle state-root prefix at (branch_id, scn)
} // Total: exactly 32 bytes

/// Verifiable Merkle + Post-Quantum (ML-DSA / FIPS 204) Decision Receipt
pub struct CausalReceipt {
    pub receipt_version: u16,         // 0x0001
    pub trace_id: [u8; 16],           // OTel 128-bit TraceID
    pub span_id: [u8; 8],             // OTel 64-bit SpanID
    pub step_index: u32,
    pub pre_coord: CausalCoord,
    pub post_coord: CausalCoord,
    pub prev_receipt_hash: [u8; 32],  // Hash chain across all steps of the trace
    pub query_ast_hash: [u8; 32],     // BLAKE3 of canonicalized SQL/CtxQL/tool input
    pub result_merkle_root: [u8; 32], // Binary Merkle root over returned row hashes (XXH3-128 leaves)
    pub policy_digest: [u8; 32],      // Hash of active RLS / TrustTags / BudgetSQL policy
    pub model_attestation: [u8; 32],  // Model ID + weights digest / inference provider attestation
    pub timestamp_utc_ns: u64,
    pub sig_alg: SignatureAlg,        // Ed25519 | ML_DSA_65 | Hybrid_Ed25519_ML_DSA_65
    pub signature: Vec<u8>,           // 64 B (Ed25519) or 3,309 B (ML-DSA-65) or 3,373 B (Hybrid)
}
```

#### Algorithm 1: Deterministic Time-Travel Replay (`causaltrace replay`)

Given `--trace tr_9921 --from-step k --model M' --prompt P'`:
1. **Locate Pre-Step Coordinate:** Fetch step $k$'s `CausalReceipt` and verify its hash chain $H_0 \to \dots \to H_k$ and `ML-DSA` signature against the cluster's published verification key.
2. **Zero-Copy Historical Fork:** Invoke `FORK REPLAY BRANCH 'replay_<uuid>' FROM CAUSAL_COORD pre_coord MODE EPHEMERAL` (`~0.45 ms` on HeliosDB).
3. **Wire Frame & Nondeterminism Seeding:** Load captured `HeliosProxy` XXH3 causal frames for external non-DB tools (HTTP APIs, clocks, RNG seeds) up to step $k$ into the local replay harness. For steps $\ge k$, route DB reads/writes to the isolated `EPHEMERAL` replay branch while substituting `--model M'` or `--prompt P'`.
4. **Causal Diff Report:** Compute:
   - **State Diff:** `hdb_branch_diff(orig_post_coord, replay_post_coord)` showing exact row-level divergence between the original agent run and the counterfactual model/prompt.
   - **Invariant Score:** Pass/fail evaluation against production SQL guards (`SpecTX` `OADS-001` compatible).

---

## 4. 60-Second Drop-In Adapter (`causaltrace`)

Teams running **PostgreSQL, MySQL, or Oracle** with OpenTelemetry today can deploy `causaltrace` in 60 seconds as a combined **OTel Span Processor + `HeliosProxy` Wire Tap**.

### 60-Second Quickstart

```bash
# 1. Install vendor-neutral CLI & proxy tap
cargo install causaltrace   # or: docker run ghcr.io/heliosdatabase/causaltrace

# 2. Wrap existing PG/MySQL/Oracle connection + OTel collector
causaltrace tap \
  --upstream "postgres://app:pass@prod-pg:5432/ledger" \
  --listen 127.0.0.1:5440 \
  --otlp-endpoint http://otel-collector:4317 \
  --receipt-store ./receipts.sqlite \
  --sign-key hybrid-ml-dsa-65:./audit.key

# 3. Replay any trace deterministically from step 14 with a candidate model
causaltrace replay \
  --trace tr_9921 \
  --from-step 14 \
  --model claude-sonnet-4 \
  --verify-receipts
```

### Proxy Emulation Mechanics & Honest Performance Cliff

| CausalTrace Feature | Emulation Over PG / MySQL / Oracle (`causaltrace`) | Trade-Off / Performance Cliff |
|---|---|---|
| **32-Byte `CausalCoord`** | Queries `pg_current_wal_lsn()` / `@@gtid_executed` / `V$DATABASE.CURRENT_SCN` per tx | Adds 1 extra round-trip per transaction unless pipelined; no cryptographic DB state-root proof |
| **Wire Capture** | Uses shipped **`HeliosProxy` XXH3** frame recorder on wire port | Works immediately with `<0.3 ms` proxy latency overhead |
| **Time-Travel Replay** | Requires PostgreSQL PITR backup restore (`pgBackRest`) or replaying logical WAL into a staging clone | **`5–45 minutes`** cold restore time; impossible for interactive dev debugging or CI counterfactual sweeps |
| **PQ Decision Receipts** | Signed at proxy boundary (`ML-DSA-65`) over observed result sets | Proxy-attested (trusts proxy↔DB link) rather than storage-kernel-attested |

> **Graduation Path:** Switch `--upstream` to **HeliosDB-Nano**, **Lite**, or **Full** to replace 30-minute PITR restores with **`0.45 ms` historical CoW branch forks** and storage-kernel-signed Merkle roots.

---

## 5. 1,000× Native Architecture Across HeliosDB Nano, Lite, and Full

### Native Feature Matrix

| Capability | **HeliosDB-Nano** (`Apache-2.0`, Single-Binary) | **HeliosDB-Lite** (`Commercial HeliosCore`) | **HeliosDB-Full** (`Commercial Sovereign Distributed`) |
|---|---|---|---|
| **Historical Branch Replay** | Native `0.45 ms` `EPHEMERAL` CoW fork at historical SCN (`0%` slowdown on `main`) + built-in MCP replay tool | Pure-Rust `HeliosCore` **CAS immutable extents** retain point-in-time history across multi-TB datasets with `<1 ms` fork | Distributed **Multi-Raft `"Helios Cubits"`** globally consistent historical snapshots across **20 protocols** simultaneously |
| **Wire Causal Capture** | Integrated with shipped `HeliosProxy` XXH3 Causal Replay | Native **`HeliosProxy` XXH3 Causal Replay** + **Oracle TNS/PL-SQL** SCN binding + `0-MB` archived trace hibernation | Cross-protocol causal capture (SQL + GQL + Redis + HTTP + MCP) with `Wasmtime` deterministic UDF replay |
| **Cryptographic Receipts** | Fast `XXH3-128` result Merkle roots + `Ed25519` receipts | **ZKE-encrypted** tamper-evident compliance vaults + `Ed25519` / optional `ML-DSA` signing | Hardware/HSM-backed **Post-Quantum (`ML-DSA` + `ML-KEM`)** kernel receipts + **Blockchain-CRDT** immutable audit ledger |
| **Long-Term Retention** | Local retention window | NVMe CAS deduplicated retention | Automatic **AMOQO** archival of receipts + cold snapshots to **Apache Iceberg** lakehouse (7–10 yr EU AI Act / FinTech retention) |

### The `1 Container = 1 Engine` Simplification

```mermaid
flowchart LR
    subgraph LEGACY["Legacy AI Audit & Replay Stack (6+ Services)"]
        L1["LangSmith / Jaeger<br/>(Text Logs Only)"]
        L2["PostgreSQL + pgBackRest<br/>(30-min PITR)"]
        L3["S3 WORM Bucket<br/>(Unstructured Logs)"]
        L4["External KMS / Notary<br/>(Separate Signing)"]
    end
    subgraph HELIOS["1 Container = 1 HeliosDB Engine (Nano / Lite / Full)"]
        H1["State-Bound Flight Recorder Inside Storage Kernel<br/>32-Byte CausalCoord · 0.45 ms Historical Fork Replay<br/>XXH3 Wire Capture · Merkle + PQ ML-DSA Receipts"]
    end
    LEGACY ==>|"Zero-rewrite OTel + SQL upgrade"| HELIOS
```

---

## 6. Security Model, Failure Modes & Conformance Test Matrix (TCK)

### Security Model
- **Quantum-Resistant Non-Repudiation:** Supporting NIST FIPS 204 **`ML-DSA-65`** (and `Hybrid_Ed25519_ML_DSA_65`) protects multi-decade regulated financial, healthcare, and government AI audit trails against *"harvest now, forge later"* adversaries.
- **Zero-Exposure Replay (`GhostBranch` `OADS-009` Interop):** Developers replaying production traces can invoke `FORK REPLAY BRANCH ... MASK PII` to reproduce bugs without viewing raw customer PII.
- **Anti-Equivocation:** Receipt hash chaining (`prev_receipt_hash`) plus optional Merkle-root anchoring into Full's Blockchain-CRDT prevents silent omission or selective deletion of embarrassing agent steps.

### Failure Modes & Recovery Matrix

| Failure Mode | Detection Mechanism | Automated Recovery Guarantee |
|---|---|---|
| **Receipt Tampering or Step Deletion** | `causaltrace verify` checks hash-chain continuity + `ML-DSA` signature + Merkle root | Immediate cryptographic verification failure identifying exact tampered `step_index` |
| **Historical SCN Pruned / Compacted** | Engine checks CAS/snapshot retention horizon before fork | Returns deterministic `ERR_SCN_EXPIRED_ARCHIVE_REQUIRED` with cold Iceberg/archive pointer |
| **OTel Collector Outage** | Local WAL ring buffer inside `causaltrace` / HeliosDB | Zero dropped receipts; OTel spans flushed asynchronously when collector recovers |
| **Non-Deterministic External API During Replay** | XXH3 request hash mismatch against recorded stub | Replay harness flags `DIVERGED_EXTERNAL_CALL` and offers policy choice (`MOCK_NEAREST`, `LIVE_SANDBOX`, `ABORT`) |

### Conformance Test Suite (`oads-tck --suite oads-016`)

| Test ID | Target Behavior Verified | Required Pass Tiers |
|---|---|---|
| `CTRACE-TCK-001` | Valid 32-byte `CausalCoord` binary encoding & W3C `tracestate` round-trip propagation | Adapter (PG/MySQL/Oracle) + Nano + Lite + Full |
| `CTRACE-TCK-002` | Deterministic replay from step $k$ produces bit-identical SQL results against mutated `main` | All tiers (`<5 ms` fork gate on Nano/Lite/Full) |
| `CTRACE-TCK-003` | `causaltrace replay --model M'` isolates counterfactual writes inside `EPHEMERAL` branch (`0` writes to `main`) | All tiers |
| `CTRACE-TCK-004` | Result Merkle root verification detects single-byte row modification | All tiers |
| `CTRACE-TCK-005` | Hybrid `Ed25519 + ML-DSA-65` receipt generation & offline verification (`COSE_CBOR` & `JSON_LD`) | All tiers |
| `CTRACE-TCK-006` | Tampered/deleted middle step breaks `prev_receipt_hash` chain verification | All tiers |

---

## 7. Day-1 Viral Launch Plan

1. **Flagship 30-Second CLI Demo — *"git bisect + Time-Travel Replay for Production AI Agents"*:**
   - An AI support agent mistakenly issues a \$4,200 refund at step 14 in production.
   - Engineer runs ONE command:
     `causaltrace replay --trace tr_9921 --from-step 14 --prompt v2.md --diff`
   - In **0.45 ms**, the exact historical database state forks into an `EPHEMERAL` world, re-runs step 14 with `v2.md`, shows the exact SQL row diff proving the refund bug is fixed, and exports a PQ-signed EU AI Act compliance receipt (`receipt_tr_9921.cose`).
2. **Narrative Wedge (Observability + AI Compliance):**
   - Headline: *"OpenTelemetry tells you what your agent said, not what your database looked like. Meet CausalTrace — 0.45ms time-travel replay + Post-Quantum decision receipts (Apache-2.0)."*
   - Resonates simultaneously with SRE/Platform engineers (instant bug repro) and CISOs/General Counsel (EU AI Act & FinTech audit proof).
3. **OpenTelemetry & Ecosystem Integrations:**
   - Publish drop-in OTel SDK middleware for Python/TypeScript/Rust + native export plugins for **Grafana Tempo**, **Jaeger**, **Langfuse**, and **Arize Phoenix** (adding a *"Fork & Replay Step"* deep-link button to every trace span!).

---

## 8. Zenodo Citation & Attribution Block

[![DOI](https://zenodo.org/badge/DOI/10.5281/zenodo.XXXXXXX.svg)](https://doi.org/10.5281/zenodo.XXXXXXX)  
*(Covered under the **OADS Omnibus Master Preprint DOI #0**; standalone Wave 3 DOI reserved upon reference release.)*

```bibtex
@techreport{heliosdb2026oads016,
  author       = {{HeliosDB Research \& Engineering}},
  title        = {{OADS-016: CausalTrace (AFRP) — State-Bound OpenTelemetry Temporal Replay and Post-Quantum Decision Receipts}},
  institution  = {HeliosDatabase},
  year         = {2026},
  month        = dec,
  type         = {Open Standard Draft RFC (v0.1)},
  number       = {OADS-016},
  note         = {Part of the Open Agent-Data Standards (OADS-001 to OADS-020) Omnibus Preprint. Reference implementation: Powered by HeliosDB.},
  doi          = {10.5281/zenodo.XXXXXXX},
  url          = {https://doi.org/10.5281/zenodo.XXXXXXX}
}
```

**Attribution:** Authored by **HeliosDB Research & Engineering** (`HeliosDatabase`, `support@heliosdb.com`).  
**Reference Engine:** **Powered by HeliosDB**. Open specification licensed under `CC-BY-4.0`; reference CLI & OTel extension (`causaltrace`) licensed under `Apache-2.0`.
