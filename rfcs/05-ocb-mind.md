# OADS-005: OCB (`.mind` — Open Cognitive Bundle) — OCI Image & Transactional Git Format for AI Agent Brains

## 1. RFC Metadata Header

| Field | Value |
|---|---|
| **Standard ID** | `OADS-005` |
| **Standard Name** | **OCB (`.mind`)** — Open Cognitive Bundle (OCI-Compatible Transactional AI Brain Format) |
| **Status** | `v0.1 Draft RFC` — **Wave 1 (Q1 2027 Roadmap; Wave 1C Target: Mar 2027)** |
| **CLI Tool** | `mind` (`pull` / `push` / `fork` / `diff` / `merge` / `run` / `hibernate` / `wake`) |
| **Dedicated Public Repo** | `github.com/HeliosDatabase/ocb-mind` (and canonical spec in `github.com/HeliosDatabase/open-agent-data-standards`) |
| **License** | Specification: `CC-BY-4.0` · `mind` CLI, OCI Spec & Reference Drivers: **`MIT`** |
| **Zenodo Plan** | **Omnibus Master DOI** (all 20 `OADS` specs, Dec 2026) + **Dedicated DOI (`DOI #5`)** on Wave 1C release |
| **Authors** | HeliosDB Research & Engineering (`HeliosDatabase`, `support@heliosdb.com`) |
| **Reference Engine** | Powered by HeliosDB (`HeliosDB-Nano`, `HeliosDB-Lite`, `HeliosDB-Full`) |

> **Claims Discipline — Shipped Today vs. v0.1 Open RFC:**
> - **SHIPPED TODAY (`HeliosDB-Nano v5.3.1` & `HeliosProxy v3.1.0`):** The single-container multi-plane storage kernel backing `.mind` is shipped and verified today in `HeliosDB-Nano v5.3.1`: `~0.45 ms` O(1) 5-mode branching (`SOFT`/`ADAPTIVE`/`EAGER`/`HARD`/`EPHEMERAL`), `~1.00×` main OLTP (`62,724 TPS` @ `c=8` with 100 live branches), `8.25×` PG 18.4 / `14.93×` PG 19.0 durable TPC-B (`c=128`), `1.97×` Oracle 26ai (`ora35`), persistent `0 B`-RAM PQ-HNSW vectors, native BM25, AST code-graph, PG + MySQL + HTTP wire, built-in MCP + 19 `SKILL.md` skills, and `HeliosProxy v3.1.0` WASM plugins + causal replay.
> - **v0.1 OPEN RFC (2027 ROADMAP):** The vendor-neutral OCI `.mind` media-type specification, 5-plane transactional manifest, `Mindfile` builder grammar, `mind` MIT CLI (`pull`/`push`/`fork`/`diff`/`merge` on `ghcr.io`/Docker Hub/S3), and `oads-tck` conformance suite are **v0.1 draft standards** scheduled for Wave 1C (Q1 2027).

---

## 2. Abstract & Unowned Market Vacuum (Before vs. After)

### Abstract

An AI agent is not just model weights—its real competitive value is its **cognitive state**: structured working memory, bi-temporal episodic facts and embeddings, causal entity/code knowledge graphs, versioned skills and tools, and an auditable replay ledger of past decisions.

Today, deploying a single stateful AI agent forces teams to wire together **"a broken soup of Pinecone, Postgres, Neo4j, Redis, and YAML"**—five separate services, incompatible backup formats, drifting schemas, broken cross-store consistency, and impossible portability. You cannot `docker pull` a trained sales or SRE agent's brain, `git fork` it for a new tenant, `diff` what it learned this week, `merge` two specialists' knowledge cleanly, or hibernate 100,000 idle tenant brains without paying massive cloud-RAM bills.

**OCB (`.mind`, `OADS-005`)** defines the **Open Cognitive Bundle**: an **OCI Distribution-compatible**, cryptographically verifiable, transactional bundle format that unifies all **5 Cognitive Planes** into a single portable artifact managed with familiar Git/Docker verbs (`mind pull`, `mind push`, `mind fork`, `mind diff`, `mind merge`) on **`ghcr.io`, Docker Hub, ECR, or S3**. And paired with the **`1 Container = 1 Nano / Lite / Full`** runtime architecture, it collapses the entire 6-service AI infrastructure soup into **1 single ACID container**—unlocking **HeliosDB-Lite's** commercial breakthrough of **100,000 ZKE-encrypted brains per server hibernating at `0 MB` idle RAM and waking in `<50 ms`**.

### The Unowned Market Vacuum: Before vs. After

| Dimension | Before ("Broken Soup of Pinecone, Postgres, Neo4j, Redis, and YAML") | After (`OADS-005: OCB .mind` + `1 Container = 1 Engine`) |
|---|---|---|
| **Runtime Topology** | 5–10 containers (`Postgres` + `Pinecone` + `Neo4j` + `Redis` + `Elastic` + glue YAML), 8–18 GB idle RAM, brittle CDC/ETL sync. | **`1 Container = 1 Nano / Lite / Full`** (~31–71 MB binary) executing all 5 cognitive planes in 1 ACID store. |
| **Distribution & Registry** | No portable brain format; recreating an agent in staging or customer VPC takes bespoke Terraform + dump scripts. | Standard **OCI artifact** pushed/pulled via `mind push`/`pull` on `ghcr.io`, Docker Hub, ECR, or S3 with content-addressed layer deduplication. |
| **Versioning & Collaboration** | Impossible to branch, inspect, or 3-way merge an agent's combined SQL + vector + graph + skill state. | `mind fork` (`0.45 ms`), `mind diff` (semantic + relational + skill diff), and atomic `mind merge` across all 5 planes. |
| **Multi-Tenant Brain Economics** | Hosting 10,000 stateful customer agents requires permanent RAM across Postgres/Pinecone/Neo4j/Redis clusters (prohibitive monthly RAM cost per tenant). | **HeliosDB-Lite** hosts **100,000 ZKE-encrypted `.mind` brains per server at `0 MB` idle RAM, waking in `<50 ms`**. |
| **Auditability & Replay** | Prompt logs disconnected from DB state and vector embeddings at the moment of decision. | Plane 5 **Merkle Replay Ledger** cryptographically binds every reasoning trace, tool call, and SCN snapshot. |

---

## 3. Formal Specification

### 3.1 The 5 Cognitive Planes of an OCB (`.mind`) Bundle

Every conformant `.mind` artifact encapsulates **five strictly typed, snapshot-consistent cognitive planes** pinned to a single atomic `bundle_scn`:

| Plane | Name | Media Type (OCI Layer) | Canonical Contents |
|---|---|---|---|
| **Plane 1** | **Working SQL State** | `application/vnd.oads.mind.sql.v1+zstd` | Relational operational tables, schemas, constraints, `SpecTX` branch metadata, and `TrustTags` (`uint16`) bitmasks. |
| **Plane 2** | **PQ Vectors & Bi-Temporal Episodic Memory** | `application/vnd.oads.mind.memory.v1+zstd` | Bi-temporal facts (`valid_from`, `valid_to`, `tx_from`, `tx_to`), persistent `0 B`-RAM PQ-HNSW / `f32` HNSW indexes, and BM25 lexical postings. |
| **Plane 3** | **Causal Knowledge & Code Graph** | `application/vnd.oads.mind.graph.v1+zstd` | Typed entity-relation triples, AST code-graph nodes/edges, causal dependency links, and provenance weights. |
| **Plane 4** | **Versioned `SKILL.md` & WASM Tools** | `application/vnd.oads.mind.skills.v1+tar+zstd` | Immutable declarative `SKILL.md` handbooks, `ToolDDL` (`OADS-007`) schemas, prompt templates, and deterministic WASM tool modules. |
| **Plane 5** | **Merkle Replay Ledger** | `application/vnd.oads.mind.ledger.v1+zstd` | Append-only hash-chained execution log binding `(step_id, parent_hash, bundle_scn, ctxql_hash, tool_call, trust_envelope, result_hash)` for deterministic replay and compliance. |

### 3.2 OCI Distribution Manifest & `mind.manifest.json` Schema

OCB uses the **OCI Image Manifest Specification v1.1** (`artifactType: "application/vnd.oads.mind.v1"`), guaranteeing zero-modification hosting on `ghcr.io`, Docker Hub, AWS ECR, Google Artifact Registry, Harbor, and S3-backed OCI registries:

```json
{
  "schemaVersion": 2,
  "mediaType": "application/vnd.oci.image.manifest.v1+json",
  "artifactType": "application/vnd.oads.mind.v1",
  "config": {
    "mediaType": "application/vnd.oads.mind.config.v1+json",
    "digest": "sha256:6b21a9...4f12",
    "size": 1482
  },
  "layers": [
    {
      "mediaType": "application/vnd.oads.mind.sql.v1+zstd",
      "digest": "sha256:11e4c0...8a01",
      "size": 4194304,
      "annotations": {"org.openagentdata.mind.plane": "1-sql", "org.openagentdata.mind.scn": "482910"}
    },
    {
      "mediaType": "application/vnd.oads.mind.memory.v1+zstd",
      "digest": "sha256:22f8b1...9c42",
      "size": 12582912,
      "annotations": {"org.openagentdata.mind.plane": "2-memory", "org.openagentdata.mind.pq_dim": "1536"}
    },
    {
      "mediaType": "application/vnd.oads.mind.graph.v1+zstd",
      "digest": "sha256:33a9d4...0e19",
      "size": 2097152,
      "annotations": {"org.openagentdata.mind.plane": "3-graph"}
    },
    {
      "mediaType": "application/vnd.oads.mind.skills.v1+tar+zstd",
      "digest": "sha256:44c7e8...2b77",
      "size": 524288,
      "annotations": {"org.openagentdata.mind.plane": "4-skills", "org.openagentdata.mind.skill_count": "19"}
    },
    {
      "mediaType": "application/vnd.oads.mind.ledger.v1+zstd",
      "digest": "sha256:55d2f3...7a64",
      "size": 1048576,
      "annotations": {"org.openagentdata.mind.plane": "5-ledger", "org.openagentdata.mind.merkle_root": "sha256:99ab...12cd"}
    }
  ],
  "annotations": {
    "org.opencontainers.image.title": "acme-sre-brain",
    "org.opencontainers.image.version": "2.4.0",
    "org.openagentdata.mind.encryption": "ZKE-XCHACHA20-POLY1305",
    "org.openagentdata.mind.min_runtime": "oads-mind/v0.1"
  }
}
```

### 3.3 Declarative `Mindfile` Grammar & CLI / MCP Operations

Analogous to a `Dockerfile`, a `Mindfile` declaratively builds reproducible `.mind` layers:

```dockerfile
# Mindfile (oads.mindfile/v0.1)
FROM ghcr.io/heliosdatabase/base-sre-brain:v1.2

SQL SCHEMA ./migrations/001_incidents.sql
SQL SEED ./seeds/runbooks.parquet

MEMORY EMBED ./docs/postmortems/*.md USING pq-1536 BITEMPORAL
GRAPH INDEX_AST ./repo/checkout-service/

SKILL ADD ./skills/k8s-triage/SKILL.md
SKILL ADD ./skills/sql-reconcile/reconcile.wasm FUEL 500000

POLICY TAINT ./policies/trusttags.sql
POLICY GUARDS ./policies/spectx-guards.sql

ENCRYPT ZKE KEY_PROVIDER "kms://vault/tenant-acme"
```

#### CLI Verb Matrix (`mind`) & MCP JSON-RPC Protocol

- `mind build -t ghcr.io/acme/sre-brain:v2 .` — Compiles `Mindfile` into content-addressed OCI `.mind` layers.
- `mind pull ghcr.io/acme/sre-brain:v2` / `mind push ...` — Content-addressed layer sync over OCI Registry v2 or S3 (`s3://bucket/brains/...`).
- `mind run ghcr.io/acme/sre-brain:v2 --port 5432 --mcp 8080` — Mounts all 5 planes in 1 container exposing PG/MySQL/HTTP + MCP + `CtxQL` + `SpecTX`.
- `mind fork acme-sre acme-sre-exp01` — Instant `O(1)` copy-on-write brain branch (`0.45 ms` on Nano/Lite).
- `mind diff acme-sre acme-sre-exp01` — Unified 5-plane diff (SQL row changes, new/invalidated bi-temporal episodes, graph edges, `SKILL.md` diffs, ledger entries).
- `mind merge acme-sre-exp01 --into acme-sre --policy three-way` — Atomic 5-plane transactional merge with Merkle root verification.
- `mind hibernate <brain_id>` / `mind wake <brain_id>` — Flushes dirty pages, evicts to `0 MB` RAM (preserving encrypted extents on NVMe/S3), and wakes on first wire packet.
- **MCP JSON-RPC 2.0 Surface:** `mind/inspect`, `mind/checkpoint`, `mind/fork`, `mind/diff`, `mind/merge`, `mind/replay_step`.

### 3.4 Core Data Structures & Lifecycle State Machine

```rust
pub struct BiTemporalEpisode {
    pub episode_id: [u8; 16],
    pub content: String,
    pub pq_code: Vec<u8>,               // 16x-compressed PQ vector code
    pub valid_from_ns: i64,             // Real-world validity start
    pub valid_to_ns: Option<i64>,       // Real-world validity end (None = current)
    pub tx_from_scn: u64,               // Knowledge acquisition SCN
    pub tx_to_scn: Option<u64>,         // Supersession / retraction SCN
    pub trust_mask: u16,                // OADS-003 TrustBitmask
}

pub struct MerkleReplayEntry {
    pub seq: u64,
    pub prev_hash: [u8; 32],
    pub bundle_scn: u64,
    pub actor: String,
    pub action_digest: [u8; 32],        // Hash of SQL / MCP / WASM invocation
    pub trust_envelope_mask: u16,
    pub post_state_root: [u8; 32],      // Unified 5-plane Merkle commitment
}

pub struct HibernationDescriptor {
    pub brain_id: [u8; 16],
    pub oci_digest: [u8; 32],
    pub zke_wrapped_dek: Vec<u8>,       // Tenant-owned wrapped Data Encryption Key
    pub nvme_extent_root: u64,          // O_DIRECT extent pointer (Lite/Full)
    pub idle_ram_bytes: u64,            // 0 bytes when hibernated!
}
```

```mermaid
stateDiagram-v2
    [*] --> PACKAGED_OCI : "mind build -> 5 OCI layers"
    PACKAGED_OCI --> REGISTRY : "mind push (ghcr.io / Docker Hub / S3)"
    REGISTRY --> PULLED : "mind pull (deduplicated layers)"

    PULLED --> ACTIVE_MOUNTED : "mind run (1 Container = 1 Engine)"
    ACTIVE_MOUNTED --> HIBERNATED_0MB_ZKE : "mind hibernate (0 MB idle RAM)"
    HIBERNATED_0MB_ZKE --> ACTIVE_MOUNTED : "mind wake (<50 ms on 1st query)"

    ACTIVE_MOUNTED --> FORKED : "mind fork (0.45 ms CoW)"
    FORKED --> DIFFED_MERGED : "mind diff + atomic 5-plane mind merge"
    DIFFED_MERGED --> ACTIVE_MOUNTED : "New Merkle root committed"
    ACTIVE_MOUNTED --> REGISTRY : "mind push (delta layers only)"
```

---

## 4. 60-Second Drop-In Adapter (`mind`)

Teams stuck on legacy multi-service stacks can export their existing services into a portable `.mind` bundle—or run `.mind` brains alongside existing PostgreSQL, MySQL, or Oracle databases—in 60 seconds:

### 60-Second CLI Quickstart

```bash
# 1. Install MIT-licensed mind CLI
curl -fsSL https://get.openagentdata.org/mind | sh

# 2. Export a legacy 4-service soup (Postgres + Pinecone + Neo4j + local skills) into 1 .mind OCI image
mind export \
  --sql "postgres://ro:***@prod-pg:5432/agent" \
  --vectors "pinecone://idx-prod?api_key=$PINECONE_KEY" \
  --graph "bolt://neo4j:7687" \
  --skills "./skills/" \
  --out ghcr.io/acme/support-brain:v1

# 3. Push to GitHub Container Registry or Docker Hub like any Docker image
mind push ghcr.io/acme/support-brain:v1

# 4. Run anywhere in 1 single container (mounts all 5 planes via Apache-2.0 HeliosDB-Nano)
mind run ghcr.io/acme/support-brain:v1 --pg 5432 --mcp 8080

# Or hydrate back into an existing external PG/MySQL/Oracle database (adapter mode)
mind hydrate ghcr.io/acme/support-brain:v1 --target-sql "oracle://app:***@ora-prod:1521/ORCL"
```

---

## 5. 1,000× Native Architecture Across HeliosDB Nano, Lite, and Full

### Collapsing the Broken Soup: `1 Container = 1 Nano / Lite / Full`

Every modern AI team complains about maintaining **"a broken soup of Pinecone, Postgres, Neo4j, Redis, and YAML."** OCB (`.mind`) + HeliosDB replaces the entire stack with **1 container** across every scale tier, speaking the exact same `OADS` wire/SQL/MCP contracts with zero rewrite:

| Legacy 6-Service AI Stack (8–18 GB RAM, 6+ Failure Domains) | **`1 Container = HeliosDB-Nano`** (`Apache-2.0`, ~71 MB, RocksDB LSM) | **`1 Container = HeliosDB-Lite`** (Commercial `HeliosCore`, ~60 MB, NVMe-Direct) | **`1 Container = HeliosDB-Full`** (Commercial Sovereign, ~31 MB+, 20-Protocol) |
|---|---|---|---|
| **PostgreSQL / MySQL / Oracle** (Plane 1: Working SQL) | PG + MySQL + SQLite + HTTP (`8.25×` PG 18.4 / `14.93×` PG 19.0 durable OLTP) | PG + MySQL + **Oracle TNS/PL-SQL** on `O_DIRECT` 16-EB NVMe extents | **20 protocols simultaneously** on 1 Multi-Raft ACID store |
| **Pinecone / Qdrant / pgvector** (Plane 2: Episodic Vectors) | Persistent **`0 B`-RAM PQ-HNSW** + `f32` HNSW + native BM25 | **`16× PQ`** + NVMe-Direct SIMD pushdown + L3 Neural Semantic Cache | **10-modality multimodal** vectors + GPU kernel fusion |
| **Neo4j** (Plane 3: Knowledge & Code Graph) | Built-in AST code-graph + SQL GraphRAG walks | SQL `BFS`/`Dijkstra`/`A*` + RLS-enforced graph views | ISO **`GQL` `WITH CONTEXT`** (`10M+`-node GraphRAG) + Bolt wire |
| **Redis / Valkey** (Session & Cache) | Bounded cache + `0.45 ms` `EPHEMERAL` branches | **`0-MB` Hibernation** + `HeliosCore` unified cache + `KVSQL` NVMe | Redis `RESP` wire + RL-tuned global semantic cache |
| **YAML / S3 / Git / Audit Scripts** (Planes 4 & 5: Skills & Ledger) | Built-in MCP + 19 `SKILL.md` + `hdb_branch_diff` + 3-way `MERGE` | Enforced RLS + **ZKE** + `HeliosProxy` Causal Replay + 64 `SKILL.md` | `62K-LOC Wasmtime` + Post-Quantum `ML-KEM`/`ML-DSA` + Blockchain-CRDT + 116 `SKILL.md` + Iceberg |

### HeliosDB-Lite's Killer Commercial Cheat Code: `100,000` ZKE Brains at `0 MB` Idle RAM

While **Nano** (`Apache-2.0`) makes `1 Container = 1 Brain` effortless on every laptop, CI runner, and edge device, multi-tenant AI SaaS platforms (coding agents, personal assistants, per-customer enterprise copilots) hit a brutal cloud-economics wall when scaling from 10 to 100,000 stateful brains.

**HeliosDB-Lite (`HeliosCore`)** solves this with native storage-kernel hibernation:
- **Zero Idle Memory (`0 MB` RAM per hibernated brain):** Inactive `.mind` brains flush all dirty pages to `O_DIRECT` NVMe extents (or tiered S3 object blocks) and retain **zero** open file descriptors, page caches, or LSM memtables in RAM—allowing **100,000 tenant `.mind` brains per single physical server**.
- **Sub-50 ms Cold Wake (`<50 ms`):** On the first incoming PG, HTTP, or MCP packet, `HeliosCore` unwraps the tenant's **Zero-Knowledge Encryption (`ZKE`)** DEK in memory, maps the extent root (`SegmentHeader.branch_bitmap`), and begins serving SQL + `16× PQ` vector + graph + `CtxQL` queries in **`<50 ms`**—without downloading or deserializing the full brain.
- **Scale Out & Sovereign Evolution:** Add `1..N` gRPC `StorageNode`s in Lite, or upgrade seamlessly to **HeliosDB-Full** for `<100 ms` cross-cloud live brain migration, Post-Quantum `ML-KEM`/`ML-DSA` encrypted registries, and CRDT offline-to-cloud `mind merge`.

---

## 6. Security Model, Failure Modes & Conformance Test Matrix (TCK)

### Security Model

1. **Zero-Knowledge Encryption (`ZKE`) in Public/Shared Registries:** Every OCI layer payload can be encrypted client-side with authenticated AEAD (`XChaCha20-Poly1305` / `AES-256-GCM`, or Post-Quantum `ML-KEM-768` hybrid wrapping in Full) using a tenant-controlled KMS key. Registry operators (`ghcr.io`, Docker Hub, S3) and even infrastructure host administrators cannot inspect plaintext SQL, vectors, or episodic memories inside a hibernated `.mind` artifact.
2. **Supply-Chain Signing (Sigstore/Cosign & `ML-DSA`):** Every `.mind` OCI manifest supports detached cryptographic signatures over the OCI digest and Plane 5 Merkle root, blocking supply-chain tampering of downloaded community brains or `SKILL.md` instructions.
3. **WASM Fuel Sandboxing for Plane 4 Skills:** Executable WASM tools bundled inside Plane 4 MUST run inside a deterministic, capability-scoped sandbox (e.g., `Wasmtime` in Full or constrained runtime in `mind`) with explicit fuel limits and zero ambient filesystem/network access.
4. **Cognitive Poisoning Defense (`TrustTags` Plane Integration):** Untrusted episodes learned from external web interactions retain `UNTRUSTED_WEB | NO_WRITE_TRIGGER` inside Plane 2 & Plane 5, preventing a shared brain from spreading indirect prompt injections when forked or merged across teams.
5. **Cryptographic Erasure on Wake/Hibernate:** Upon `mind hibernate`, the engine zeroizes the tenant's unwrapped DEK from RAM (`mlock` + explicit scrub), guaranteeing memory-dump resistance across multi-tenant brain hosting.

### Failure Modes

| Failure Mode | Trigger | Required Protocol Behavior |
|---|---|---|
| **5-Plane Atomic Tear** | Power loss or crash mid-`mind checkpoint` or `mind merge`. | All 5 planes commit under a single WAL/Merkle transaction; incomplete layers fail manifest verification and roll back atomically to the last valid `bundle_scn`. |
| **Semantic Merge Conflict in `mind merge`** | Two forked brains mutate the same SQL PK or overwrite the same `SKILL.md` file. | Deterministic 3-way merge resolves disjoint planes/rows automatically; true conflicts halt cleanly with a structured conflict manifest (`OADS-005-CONFLICT`) for human/agent resolution. |
| **Bi-Temporal Fact Contradiction** | Brain learns a new fact superseding an older fact (`valid_to` updated). | Plane 2 never destructively erases history; it closes `tx_to_scn` / `valid_to_ns` on the old episode and appends the new one, keeping time-travel queries and Merkle replay intact. |
| **Wake Thundering Herd** | 5,000 hibernated tenant brains receive webhook traffic in the same second. | Priority admission queue bounds concurrent NVMe/S3 page-ins and ZKE unwraps while maintaining predictable P99 `<50 ms` warm-NVMe wake SLOs. |

### Conformance Test Matrix (`oads-tck --suite OADS-005`)

| Test ID | Verification Target | Required Pass Criteria |
|---|---|---|
| `OADS-005-TCK-01` | OCI Registry Interop | `mind push` and `mind pull` succeed unmodified against standard OCI Distribution v2 (`registry:2` / `ghcr.io` mock) with layer deduplication. |
| `OADS-005-TCK-02` | 5-Plane Snapshot Atomicity | Exporting while concurrent SQL + Vector + Graph writes occur produces a single consistent `bundle_scn` across all 5 planes. |
| `OADS-005-TCK-03` | `mind fork` + `mind diff` + `mind merge` | Forking a brain, modifying all 5 planes, diffing, and merging cleanly reconciles disjoint edits and flags conflicting PK/skill edits deterministically. |
| `OADS-005-TCK-04` | Bi-Temporal Time-Travel Fidelity | Querying Plane 2 `AS OF tx_scn` and `AT valid_time` reproduces exact historical belief state. |
| `OADS-005-TCK-05` | Plane 5 Merkle Replay Verification | Flipping any single bit in Plane 1–5 breaks Merkle root validation and rejects mount (`MIND_INTEGRITY_ERR`). |
| `OADS-005-TCK-06` | ZKE Encryption & Key Scrub | Encrypted `.mind` layers fail to mount without tenant DEK; ciphertext leaks zero plaintext strings. |
| `OADS-005-TCK-07` | Hibernate / Wake Round-Trip | `mind hibernate` drops resident tenant memory to baseline (`0 MB` idle delta on Lite) and `mind wake` restores 100% query fidelity. |

---

## 7. Day-1 Viral Launch Plan

- **Show HN Hook:** *"Show HN: `.mind` (`ocb-mind`, MIT) — Docker images + Git branching for AI agent brains (`mind pull/fork/diff/merge` on `ghcr.io`), replacing Pinecone+Postgres+Neo4j+Redis+YAML with 1 container."*
- **60-Second Reproducible Demo (`demo_mind_pull_fork_merge.sh`):**
  1. `mind pull ghcr.io/heliosdatabase/rust-sre-brain:v1` (pulls a ~18 MB 5-plane brain with SQL runbooks, PQ embeddings, AST code-graph, and `SKILL.md` skills).
  2. `mind run` launches **1 container** (`HeliosDB-Nano`, ~71 MB) — zero Pinecone, zero Neo4j, zero Redis, zero YAML.
  3. `mind fork` spawns two specialist brains in `0.45 ms`, teaches each a new incident fix, runs `mind diff` showing unified SQL + episodic memory + skill deltas, and runs `mind merge` + `mind push` back to `ghcr.io`.
  4. Show side-by-side preview metrics for **HeliosDB-Lite's** `100,000` ZKE brains hibernating at `0 MB` idle RAM and waking in `<50 ms`.
- **Target Communities:** Hacker News, Ollama / Docker / OCI / CNCF communities, Claude Code / OpenClaw / LangGraph / CrewAI builders, AI SaaS founders tired of 6-service memory stacks.
- **Funnel to Nano / Lite / Full:**
  - **Step 1 (MIT Viral Standard):** Builders adopt `mind` CLI + `.mind` OCI brains on `ghcr.io`, running locally on free Apache-2.0 **`HeliosDB-Nano`** (`1 container = 1 brain`).
  - **Step 2 (SaaS Cheat Code Conversion):** Multi-tenant AI startups scaling past 50 customer brains hit massive RAM/Pinecone/Postgres bills -> drop in **`HeliosDB-Lite`** for **100,000 ZKE brains/server at `0 MB` idle RAM and `<50 ms` wake** (zero code rewrite!).
  - **Step 3 (Sovereign Enterprise Fleets):** Global banks, defense, and multi-cloud AI fleets upgrade to **`HeliosDB-Full`** (20-protocol brains, Post-Quantum encryption, CRDT sync, `<100 ms` live brain migration).

---

## 8. Zenodo Citation & Attribution Block

**Attribution:** Authored and maintained by **HeliosDB Research & Engineering (`HeliosDatabase`, `support@heliosdb.com`)**. Reference native engine: **Powered by HeliosDB**.

**Zenodo Defensive Publication Plan:**
- Included in **DOI #0 — Omnibus Master Whitepaper** (*Open Agent-Data Standards `OADS-001`–`OADS-020`*, target upload: Dec 2026, `10.5281/zenodo.XXXXXXX` [pending]).
- Scheduled for **Dedicated DOI #5** (*OCB (`.mind`, `OADS-005`): Open Cognitive Bundle — OCI-Compatible Transactional Brain Packaging and `0-MB` ZKE Hibernation*, Wave 1C, Mar 2027, `10.5281/zenodo.YYYYYYY` [pending]).

```bibtex
@techreport{heliosdb_oads005_ocb_mind_2026,
  title       = {{OADS-005: OCB (.mind) --- Open Cognitive Bundle: OCI-Compatible Transactional Container and Versioning Format for AI Agent Brains}},
  author      = {{HeliosDB Research \& Engineering}},
  institution = {HeliosDatabase},
  year        = {2026},
  month       = dec,
  type        = {Open Standard RFC v0.1},
  number      = {OADS-005},
  doi         = {10.5281/zenodo.XXXXXXX},
  url         = {https://github.com/HeliosDatabase/ocb-mind},
  note        = {Powered by HeliosDB. Specification licensed under CC-BY-4.0; reference mind CLI and OCI drivers under MIT.}
}
```
