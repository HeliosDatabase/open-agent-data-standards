# OADS-009: GhostBranch — Instant Privacy-Preserving PII-Masked Production Twins

## 1. RFC Metadata Header

| Field | Value |
|---|---|
| **RFC ID** | `OADS-009` |
| **Standard Name** | **GhostBranch** (Deterministic Format-Preserving PII/PHI Masking Branch Mode & Portable `.ghost` Slice Standard) |
| **Reference Tool** | `ghostbranch` (`Apache-2.0`) |
| **Status** | **v0.1 Draft RFC** — Open Agent-Data Standards (`OADS`) |
| **Roadmap Wave** | **Wave 2 — Q2–Q3 2027** |
| **Specification License** | `CC-BY-4.0` (Specification Text) · `Apache-2.0` (Grammars, Schemas, `.ghost` Container Spec, TCK, `ghostbranch` CLI/Proxy) |
| **Shared Public Workspace Repo** | `HeliosDatabase/agent-data-tools` (package: `crates/ghostbranch`) |
| **Zenodo Plan** | **Omnibus DOI (DOI #0 — Christmas 2026 Defensive Publication)**; eligible for standalone DOI upon Wave-2 reference release |
| **Authors** | HeliosDB Research & Engineering (`HeliosDatabase`, `support@heliosdb.com`) |
| **Reference Native Engine** | **Powered by HeliosDB** (Nano · Lite · Full) |

> **Claims Discipline — Shipped Today vs. v0.1 Open RFC:**
> - **SHIPPED TODAY (`HeliosDB-Nano v5.3.1`, `HeliosProxy v3.1.0`):** `~0.45 ms` O(1) **5-mode** online branching (`SOFT`, `ADAPTIVE`, `EAGER`, `HARD`, `EPHEMERAL`) with `~1.00×` (`0%`) main-branch slowdown (`62,724 TPS` at `c=8` with 100 live branches), persistent `0 B`-RAM PQ vectors, BM25, AST code-graph, PG + MySQL + HTTP wire, MCP, and `HeliosProxy` programmable WASM interception.
> - **v0.1 OPEN RFC (Wave 2 — Q2–Q3 2027 Roadmap):** The **6th branching mode (`CREATE GHOST BRANCH`)**, `CREATE MASKING POLICY` SQL DDL, read-time format-preserving pseudonymization + $(\epsilon, \delta)$-differential privacy masking preserving FK joins and optimizer histograms, the portable `.ghost` archive format (`ghostbranch export`), and native Nano/Lite/Full integrations defined in this RFC are Wave-2 (Q2–Q3 2027) open-standard specifications.

---

## 2. Abstract & Unowned Market Vacuum (Before vs. After)

### Abstract

**GhostBranch (`OADS-009`)** introduces a **6th branching mode (`GHOST`)** extending copy-on-write database branching with **deterministic, format-preserving PII/PHI pseudonymization and $(\epsilon, \delta)$-differential privacy masking applied transparently on read**. Unlike nightly ETL anonymization scripts that duplicate terabytes of storage, break foreign-key joins, destroy column statistics, and lag production by 24 hours, a GhostBranch materializes instantaneously over live production state while preserving **100% referential integrity, join cardinalities, equi-depth histograms, NDV, and query optimizer plans (`EXPLAIN` parity)**. For offline AI coding agents and air-gapped debugging, `OADS-009` also standardizes the portable **`.ghost`** referentially-closed sampled slice format (`ghostbranch export --sample 5% --epsilon 1.0`).

### The Unowned Market Vacuum: Before vs. After

Coding agents (`Claude Code`, `Codex`, `Cursor`), SRE root-cause agents, and developers desperately need realistic production data shapes and query plans to fix subtle bugs—yet CISOs rightly forbid giving agents or laptops access to regulated PII/PHI (GDPR, HIPAA, PCI-DSS).

| Dimension | **BEFORE (2026 Anonymization & Staging Pain)** | **AFTER (`OADS-009` GhostBranch)** |
|---|---|---|
| **Time to Safe Prod Twin** | Nightly/weekly ETL masking pipelines taking hours and duplicating TBs of disk. | **`CREATE GHOST BRANCH`** materializes a zero-copy masked twin in **`<1 ms`** (native Nano/Lite/Full). |
| **FK Joins & Query Plans** | Naive random redaction (`'REDACTED'`) collapses cardinality to 1, breaks joins, and produces fake `EXPLAIN` plans that hide prod slow queries. | Keyed **Format-Preserving Encryption (`FF1`/`FF3-1`)** + deterministic domain bijections preserve **100% FK joins, MCVs, histograms, and exact prod query plans**. |
| **Metric & Vector Privacy** | Numeric balances/ages or text embeddings leak identity via linkage/inversion attacks. | Configurable $(\epsilon, \delta)$-**Differential Privacy** noise on numeric aggregates and vector projections with formal privacy budget accounting. |
| **Offline Agent Debugging** | Devs hand-craft 10 fake seed rows that miss every production edge case—or illegally dump prod CSVs to laptops. | `ghostbranch export --sample 5% --epsilon 1.0` creates a **referentially-closed `.ghost` slice** with production `ANALYZE` stats ready for offline `HeliosDB-Nano`. |
| **Staleness vs. Live Prod** | Staging drifts days behind live production incidents. | `HeliosDB-Lite` / `Full` support **live NVMe CDC Ghost Twins** continuously tracking production while masking every PII byte on read. |

---

## 3. Formal Specification: SQL/DDL Grammar, `.ghost` Format & Core Data Structures

### 3.1 Formal EBNF SQL/DDL Grammar

```ebnf
create_masking_policy_stmt ::=
    "CREATE" [ "OR" "REPLACE" ] "MASKING" "POLICY" qualified_ident
    "(" masking_rule_list ")"
    [ "DEFAULT_UNCLASSIFIED" ( "PASS" | "NULLIFY" | "HASH_FPE" ) ]
    [ "PRIVACY_BUDGET" "EPSILON" float_literal [ "DELTA" float_literal ] ] ";" ;

masking_rule_list ::= masking_rule { "," masking_rule } ;

masking_rule ::=
    ( "COLUMN" qualified_col | "CLASS" pii_class )
    "USING" masking_transform
    [ "PRESERVE" "(" preserve_flag_list ")" ] ;

pii_class ::=
    "EMAIL" | "SSN" | "IBAN" | "CREDIT_CARD" | "PHONE" | "PERSON_NAME"
    | "ADDRESS" | "IP_ADDR" | "GEO_COORD" | "FREE_TEXT_NER" | "VECTOR_EMBEDDING" ;

masking_transform ::=
    "FPE_FF1" [ "(" string_literal ")" ]
    | "HMAC_SYNTHETIC" "(" synth_domain ")"
    | "DP_LAPLACE" "(" "SENSITIVITY" float_literal "," "EPSILON" float_literal ")"
    | "DP_GAUSSIAN" "(" "SENSITIVITY" float_literal "," "EPSILON" float_literal "," "DELTA" float_literal ")"
    | "K_ANON_BUCKET" "(" uint_literal ")"
    | "REDACT_NER" "(" string_literal ")"
    | "NULLIFY" ;

preserve_flag ::= "FORMAT" | "FK_REFERENTIAL" | "DISTRIBUTION" | "PREFIX_LEN" uint_literal | "LOCALE" ;

create_ghost_branch_stmt ::=
    "CREATE" "GHOST" "BRANCH" ident
    "FROM" ident
    "USING" "POLICY" qualified_ident
    [ "WITH" "(" ghost_option_list ")" ] ";" ;

ghost_option ::=
    "SEED" "=" ( "AUTO_CSPRNG" | string_literal )
    | "EPSILON" "=" float_literal
    | "DELTA" "=" float_literal
    | "SAMPLE" "=" float_literal "PERCENT"
    | "PRESERVE_STATS" "=" ( "TRUE" | "FALSE" )
    | "LIVE_CDC" "=" ( "TRUE" | "FALSE" )
    | "TTL" "=" interval_literal ;
```

#### Concrete Example: HIPAA + PCI-Safe Production Ghost Twin

```sql
CREATE OR REPLACE MASKING POLICY compliance.hipaa_pci_v1 (
    CLASS EMAIL         USING HMAC_SYNTHETIC('email_rfc5322') PRESERVE (FORMAT, FK_REFERENTIAL),
    CLASS SSN           USING FPE_FF1('0123456789')           PRESERVE (FORMAT, FK_REFERENTIAL),
    CLASS CREDIT_CARD   USING FPE_FF1('0123456789')           PRESERVE (FORMAT, PREFIX_LEN 6),
    CLASS PERSON_NAME   USING HMAC_SYNTHETIC('en_us_name')    PRESERVE (DISTRIBUTION, LOCALE),
    COLUMN clinical.visits.notes_text USING REDACT_NER('hipaa_18_identifiers'),
    COLUMN clinical.visits.copay_usd  USING DP_LAPLACE(SENSITIVITY 50.0, EPSILON 1.0) PRESERVE (DISTRIBUTION),
    CLASS VECTOR_EMBEDDING USING DP_GAUSSIAN(SENSITIVITY 1.0, EPSILON 2.0, DELTA 1e-6)
)
PRIVACY_BUDGET EPSILON 4.0 DELTA 1e-5;

-- Instant 6th branching mode: zero data duplication, FK & EXPLAIN plan parity!
CREATE GHOST BRANCH debug_incident_4821
FROM main
USING POLICY compliance.hipaa_pci_v1
WITH (
    SEED = AUTO_CSPRNG,
    EPSILON = 1.0,
    PRESERVE_STATS = TRUE,
    LIVE_CDC = FALSE,
    TTL = INTERVAL '4 hours'
);
```

### 3.2 Cryptographic & Algorithmic Invariants (FK + Histogram + Plan Parity)

1. **Per-Branch Unlinkable Key Derivation:**
   For each GhostBranch $b$, the engine derives an isolated masking master key:
   $$K_b = \text{HKDF-SHA256}(\text{IKM}=K_{\text{engine}}, \text{salt}=\text{seed}_b, \text{info}=\text{"OADS-009-GHOST:"} \parallel b)$$
   Sub-keys per equivalence domain $d$ (e.g., all columns participating in the same FK equivalence class $E_k$) use $K_{b, E_k} = \text{HKDF}(K_b, \text{info}=E_k)$.
   - **Invariant 1 (100% FK Join Parity):** Because parent column `users.email` and child column `audit_events.actor_email` belong to the same FK equivalence class $E_k$ and use a deterministic bijective PRF / NIST SP 800-38G `FF1` cipher keyed by $K_{b, E_k}$, identical plaintext values map to identical masked values across every table in branch $b$, while distinct plaintext values map to distinct masked values (`injectivity` → zero false join collisions!).
   - **Invariant 2 (Cross-Branch Unlinkability):** Two GhostBranches $b_1 \neq b_2$ with distinct CSPRNG seeds produce completely unrelated pseudonyms, preventing linkage across exported slices.
   - **Invariant 3 (Optimizer Plan Parity):** When `PRESERVE_STATS = TRUE`, the engine exports anonymized catalog statistics (`reltuples`, `n_distinct`, `null_frac`, bucket boundaries transformed through order-preserving DP histograms or rank-preserving synthetic quantiles) while redacting raw `most_common_vals` literals into their masked equivalents. Consequently, `EXPLAIN` selects identical join orders, index scans, and hash/merge operators as production!
   - **Invariant 4 (Write-Through Masking Consistency):** When an agent writes a new synthetic row on a GhostBranch, writes land strictly in the branch's CoW delta overlay marked `ALREADY_MASKED` so subsequent reads do not double-mask agent writes while still masking underlying base-branch pages on read.

### 3.3 Portable `.ghost` Archive Binary Format (`OADS-009` Wire/File Spec)

The `.ghost` file is a single Zstandard-compressed, content-addressed archive (`magic: "OADSGHST\x01"`, optionally OCI-embeddable inside `OADS-005` `.mind` bundles):

```rust
pub struct GhostArchiveHeader {
    pub magic: [u8; 8],                  // b"OADSGHST"
    pub format_version: u16,             // 1
    pub source_engine: String,           // "postgresql-18.4" | "mysql-8.4" | "oracle-26ai" | "heliosdb-lite"
    pub source_scn: u64,
    pub policy_hash: [u8; 32],           // BLAKE3 of MaskingPolicy AST
    pub sample_ratio: f32,               // e.g. 0.05 (5%)
    pub privacy_epsilon: f64,            // Total consumed DP epsilon
    pub privacy_delta: f64,
    pub fk_closure_verified: bool,       // Must be true: 0 dangling foreign keys
    pub stats_snapshot_included: bool,   // Preserves prod planner histograms & NDV
    pub attestation_sig: Option<Vec<u8>>,// Ed25519 or Post-Quantum ML-DSA compliance proof
}
```

**Referentially-Closed Stratified Sampling Algorithm (`--sample p`):**
1. Build directed FK dependency graph $G = (T, E)$ across selected schemas.
2. Sample root/fact tables using deterministic hash-stratified sampling at rate $p$ (preserving rare-class strata & tail distributions).
3. Perform bounded bidirectional FK-closure traversal: pull every referenced parent row (100% mandatory for FK integrity) and sampled child hierarchies, masking every column **in-flight before disk serialization** so zero raw PII ever touches temporary scratch storage.
4. Bundle masked Parquet/Arrow column chunks + DDL + anonymized `ANALYZE` statistics + cryptographic attestation manifest into `<name>.ghost`.

```mermaid
flowchart LR
    PROD["Production Storage\n(PG / MySQL / Oracle / HeliosCore)"] -->|"Read-Time Masked Scan\n(Zero Raw PII Written)"| MASK["GhostMask Pipeline\nFF1 Bijection + FK Class Key\n+ DP Noise + NER Redact"]
    MASK -->|"6th Branch Mode\n(Nano/Lite/Full)"| LIVE["Live GHOST Branch\n(0.45ms / <1ms NVMe)\n100% FK & EXPLAIN Parity"]
    MASK -->|"FK-Closed Stratified\nSampler (--sample 5%)"| FILE["Portable .ghost Slice\n(Zstd Arrow + Prod Stats +\nAttestation Receipt)"]
    FILE -->|"Offline Coding Agent"| NANO["Local HeliosDB-Nano\n(1 Container, Laptop/CI)"]
```

---

## 4. 60-Second Drop-In Adapter (`ghostbranch` over PostgreSQL, MySQL, and Oracle)

### 60-Second Quickstart

```bash
# 1. Auto-detect PII/PHI columns and generate a reviewable policy YAML/SQL
ghostbranch scan \
  --dsn "postgres://auditor@prod-replica.internal:5432/clinic" \
  --out ./hipaa_policy.sql

# 2A. Export a portable 5% referentially-intact .ghost slice for offline coding agents
ghostbranch export \
  --dsn "postgres://auditor@prod-replica.internal:5432/clinic" \
  --policy ./hipaa_policy.sql \
  --sample 5% \
  --epsilon 1.0 \
  --preserve-stats \
  --out ./prod-bug-4821.ghost

# 2B. Load the .ghost slice locally in 1 second into HeliosDB-Nano (or local PG)
ghostbranch load ./prod-bug-4821.ghost --target nano://127.0.0.1:5432/debug_4821

# 3. OR run live masking wire proxy in front of MySQL / Oracle / PostgreSQL
ghostbranch proxy \
  --upstream "oracle://ro_user@prod-ora:1521/ERP" \
  --policy ./hipaa_policy.sql \
  --listen 127.0.0.1:1522
```

### Proxy Emulation Mechanics Across Legacy Engines

| Capability | PostgreSQL Adapter | MySQL 8+ Adapter | Oracle 19c/23ai/26ai Adapter | Emulation Trade-off vs. Native HeliosDB |
|---|---|---|---|---|
| **Live Wire Masking Proxy** | Intercepts `DataRow` packets via `HeliosProxy` WASM plugin; masks columns by OID/column metadata + rewrites `WHERE email = '<masked>'` predicates via inverse `FF1` bijection! | Intercepts MySQL `COM_QUERY` / `ResultsetRow` packets; applies `FF1` forward/inverse rewrites | Intercepts Oracle TNS result rows + bind variables | Predicate pushdown fails on range/LIKE queries over masked columns; cannot isolate agent writes cleanly. |
| **`.ghost` Slice Export** | Parallel `COPY ... TO STDOUT` with FK-closure SQL CTEs + `pg_stats` capture | Parallel chunked `SELECT` via `INFORMATION_SCHEMA.KEY_COLUMN_USAGE` + histogram capture | Parallel OCI/Thin extraction + `DBA_TAB_COL_STATISTICS` capture | Read-snapshot export takes seconds-to-minutes on multi-TB tables; point-in-time static rather than instant live branch. |
| **Write Isolation on Twin** | Must restore `.ghost` into a separate Postgres container (`gb` disk copy) | Must restore into separate MySQL instance | Separate PDB / container import | Loses zero-copy `0.45 ms` branching and continuous live CDC synchronization. |

---

## 5. 1,000× Native Architecture Across HeliosDB Nano, Lite, and Full

### 5.1 Native Edition Comparison Matrix

| Dimension | `ghostbranch` Proxy / Export over PG / MySQL / Oracle | **HeliosDB-Nano** (`Apache-2.0`, Single Binary) | **HeliosDB-Lite** (`Commercial HeliosCore`) | **HeliosDB-Full** (`Commercial Sovereign 20-Protocol`) |
|---|---|---|---|---|
| **Branch Creation Latency** | Minutes (ETL copy) or static `.ghost` export | **`~0.45 ms`** native 6th branch mode (`CREATE GHOST BRANCH`) overlaying shipped 5-mode CoW branching | **`<1 ms`** over multi-TB `O_DIRECT` NVMe extents via `SegmentHeader.branch_bitmap` | **`<2 ms`** cross-shard Multi-Raft GhostBranch across 20 protocols |
| **Storage Overhead** | `100%` copy for full twin (or `5%` for `.ghost` slice) | **`0%` base duplication** — masking runs zero-copy on read; CoW stores only agent edits | **`0%` base duplication** + **`0-MB` RAM hibernation** when developer/agent session pauses | Zero-copy snapshot extents + Iceberg lakehouse masked views |
| **Live Production Sync** | Static snapshot (re-export required) | Instant point-in-time branch or `.ghost` offline runner for coding agents | **Live NVMe CDC Production Twins** — continuously mirrors live prod (including **Oracle TNS/PL-SQL** workloads) with real-time SIMD read-masking | Multi-region continuous CDC twins with cross-protocol consistency |
| **Masking Throughput & Crypto** | Proxy CPU serialization overhead | Native Rust `FF1`/HMAC/DP pipeline directly in scan operator | **SIMD-accelerated `O_DIRECT` page-scan masking** + per-branch **`ZKE` keys** never stored in plaintext | Hardware AES-NI/SIMD + **Post-Quantum (`ML-DSA`) HIPAA/GDPR compliance attestation receipts** + DP-protected 10-modality vector/graph masking |
| **Offline Agent Workflow** | Export `.ghost` → import into separate DB | **`1 Container = 1 Nano`** opens `.ghost` files directly (`helios-nano --mount prod-bug.ghost`) alongside built-in AST code-graph & MCP | Exports attested `.ghost` slices directly from multi-TB `HeliosCore` without disturbing prod P99 (`<2 ms`) | Policy-governed `.ghost` export with global DP privacy-budget ledger across all enterprise agents |

### 5.2 The `1 Container = 1 Engine` Simplification

```text
LEGACY ANONYMIZATION PIPELINE (5+ Tools, High Breach Surface):
  [Prod DB] ──► [Airflow/Spark ETL] ──► [Tonic/Custom Masker] ──► [Staging DB Copy ($$$)] ──► [Dev Docker Clone]

OADS-009 NATIVE (1 Container = 1 Nano / Lite / Full):
  • Production VPC:  HeliosDB-Lite / Full ──► CREATE GHOST BRANCH (<1 ms live NVMe CDC twin, 0% disk copy, ZKE)
  • Offline Laptop:  ghostbranch export --sample 5% --epsilon 1.0 ──► 1 Container = HeliosDB-Nano (mounts .ghost directly)
```

---

## 6. Security Model, Failure Modes & Conformance Test Matrix (TCK)

### 6.1 Threat Model & Defensive Controls

| Threat Vector | Attack Mechanism | `OADS-009` Mandatory Defense |
|---|---|---|
| **Key Recovery / Seed Reuse** | Attacker compares two GhostBranches or guesses static masking salt to invert `FF1`. | Default `SEED = AUTO_CSPRNG` generates 256-bit cryptographically random entropy per branch; `K_b` never leaves server memory (and is zeroized on branch drop / `ZKE` teardown). |
| **Differential Privacy Budget Exhaustion (Averaging Attack)** | Agent spawns 1,000 GhostBranches and averages noisy DP answers to recover exact PII values. | Engine maintains a persistent **Privacy Budget Ledger** (`privacy_budget_consumed`) per policy/principal. Once cumulative $\epsilon$ reaches `PRIVACY_BUDGET EPSILON`, further GhostBranch creation or `.ghost` exports hard-fail with `OADS-009-4038`. |
| **Unclassified PII Column Leak** | Developer adds `patients.personal_mobile` without tagging it in the masking policy. | Policies support `DEFAULT_UNCLASSIFIED NULLIFY | HASH_FPE` plus automated DDL classifier checks that block GhostBranch reads on untagged new columns until classified. |
| **Side-Channel via Error Messages / Timing** | Agent runs `WHERE ssn = '123-45-6789' AND 1/0 = 1` to probe unmasked plaintext via division-by-zero errors. | **Mask-Before-Predicate Evaluation Rule:** On any GhostBranch, non-bijective predicates (`LIKE`, regex, arithmetic, UDFs) MUST evaluate strictly AFTER masking—never against raw plaintext bytes. Only exact-equality `=` over `FF1` columns may push down via deterministic forward-encryption of the literal. |
| **Free-Text & Embedding Inversion** | Unstructured notes or dense vectors encode patient names/SSNs. | Mandatory `REDACT_NER` pass on `FREE_TEXT_NER` columns and $(\epsilon, \delta)$-Gaussian noise + norm clipping on `VECTOR_EMBEDDING` columns. |

### 6.2 Deterministic Failure Codes

| Code | Condition | Required Engine Behavior |
|---|---|---|
| `OADS-009-4031` | Unclassified column encountered under strict policy | Refuse read/export; report column identifier (never cell value). |
| `OADS-009-4038` | Cumulative Differential Privacy `EPSILON` budget exhausted | Block GhostBranch creation / `.ghost` export; log compliance alert. |
| `OADS-009-4092` | `MERGE` / `PROMOTE` attempted from a `GHOST` branch back to `main` | Hard reject: GhostBranches are strictly **one-way sinks** for data (schema migrations may be extracted via `ContractSQL`, never masked rows!). |
| `OADS-009-4220` | FK closure incomplete during `.ghost` export | Abort export; zero-delete partial output file so broken/unmasked artifacts never persist. |

### 6.3 Conformance Test Matrix (`oads-tck --suite oads-009`)

| TCK ID | Test Case | Pass Criteria | Adapter (PG/MySQL/Ora) | Nano | Lite | Full |
|---|---|---|---|---|---|---|
| `TCK-009-01` | Zero raw PII leakage scan | Automated canary scanner verifies `0` raw canary PII strings across all tables, indexes, `EXPLAIN`, and error messages | Required | Required | Required | Required |
| `TCK-009-02` | 100% FK referential & join cardinality parity | `SELECT COUNT(*)` across 5-table FK joins on GhostBranch equals `main` identically | Required | Required | Required | Required |
| `TCK-009-03` | Query optimizer plan (`EXPLAIN`) parity | Top-10 benchmark queries produce identical join order & scan operator class (`PRESERVE_STATS = TRUE`) | `.ghost` stats | Required | Required | Required |
| `TCK-009-04` | Cross-branch unlinkability | Two GhostBranches from same `main` with `AUTO_CSPRNG` share `0%` masked value overlap | Required | Required | Required | Required |
| `TCK-009-05` | Differential Privacy budget ledger enforcement | Exceeding `PRIVACY_BUDGET EPSILON` fails deterministically with `OADS-009-4038` | Required | Required | Required | Required |
| `TCK-009-06` | One-way merge barrier | `MERGE BRANCH ghost_b INTO main` fails deterministically with `OADS-009-4092` | Required | Required | Required | Required |
| `TCK-009-07` | Portable `.ghost` round-trip (`--sample 5% --epsilon 1.0`) | Exported `.ghost` loads into fresh Nano instance with `0` FK errors and valid attestation signature | Required | Required | Required | Required |

---

## 7. Day-1 Viral Launch Plan

- **Headline Hook:** *"Give your AI coding agent a 100% realistic production database with ZERO real customer PII — in `0.45 ms` (`CREATE GHOST BRANCH`) or one `prod-bug.ghost` file."*
- **15-Second Visual Demo:**
  1. Show a live healthcare/fintech database with real SSNs, emails, and a slow 4-way join bug.
  2. Run `CREATE GHOST BRANCH fix_4821 FROM main USING POLICY hipaa_pci_v1;` (completes in `<1 ms`) — every email/SSN turns into realistic format-preserving pseudonyms, **every FK join count and `EXPLAIN` plan stays identical**, and an AI coding agent reproduces and fixes the slow query immediately.
  3. Run `ghostbranch export --sample 5% --epsilon 1.0 -o bug.ghost` and drop the 12 MB file straight onto an air-gapped laptop running `HeliosDB-Nano`.
- **Distribution Beats:**
  1. **CISO / Security & DevOps Wave:** Launch on Hacker News, `r/netsec`, `r/devops`, and LinkedIn with the pitch *"Stop banning AI coding agents from debugging prod bugs — hand them a GhostBranch."*
  2. **Compliance Blueprints:** Ship ready-to-use `OADS-009` masking policy packs for **HIPAA Safe Harbor**, **GDPR Art. 25**, and **PCI-DSS v4.0** in `HeliosDatabase/agent-data-tools`.
  3. **Commercial Upsell Path:** Healthcare, FinTech, and Enterprise Oracle/PG teams start with `ghostbranch export` → adopt `HeliosDB-Nano` locally → upgrade to `HeliosDB-Lite` for **live multi-TB NVMe CDC Ghost Twins** and `HeliosDB-Full` for PQ-attested multi-protocol compliance.
- **90-Day Success Metrics:** `3,000+` CLI downloads, `3` open-source compliance policy packs (HIPAA/GDPR/PCI), and enterprise PoCs replacing legacy ETL anonymization suites.

---

## 8. Zenodo Citation & Attribution Block

This specification is published as part of the **Open Agent-Data Standards (`OADS`) v0.1 Omnibus Preprint (Zenodo DOI #0)** to establish timestamped open defensive prior art under `CC-BY-4.0` and `Apache-2.0`.

```bibtex
@techreport{heliosdb2026_oads009_ghostbranch,
  title       = {OADS-009: GhostBranch -- Instant Privacy-Preserving PII-Masked Production Twins and Portable .ghost Slices (v0.1 Draft RFC)},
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
