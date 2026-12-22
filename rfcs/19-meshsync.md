# OADS-019: MeshSync — Zero-Knowledge Branch-Aware CRDT + PQ Vector Delta-Sync Protocol for Local-First & Edge AI

> **Claims Discipline:**  
> - **SHIPPED TODAY:** `HeliosDB-Nano v5.3.1` (`~0.45 ms` O(1) 5-mode CoW branching, `hdb_branch_diff`, 3-way `MERGE BRANCH`, `0 B`-RAM persistent PQ-HNSW, BM25, AST code-graph, single ~71 MB binary) and `HeliosProxy v3.1.0` (programmable wire interception & WASM plugin data-plane).  
> - **THIS DOCUMENT (`OADS-019`):** **v0.1 Draft Open RFC** on the **Wave 3 (Q4 2027+)** roadmap. Published openly for community review and defensive prior-art attribution; not yet shipped as a production edge-to-cloud sync protocol.

---

## 1. RFC Metadata Header

| Field | Value |
|---|---|
| **RFC ID** | `OADS-019` |
| **Standard Name** | **MeshSync** (Zero-Knowledge Branch-Aware CRDT + Vector Delta Sync) |
| **Reference CLI / Daemon** | `meshsync` (vendor-neutral, zero `-DB` suffix) |
| **Status** | `v0.1 Draft RFC` — **Wave 3 (Q4 2027+ Roadmap)** |
| **License** | Specification: `CC-BY-4.0` · Reference Daemon & Wire Spec: `Apache-2.0` |
| **Repositories** | RFC & TCK: `HeliosDatabase/open-agent-data-standards` · Reference Tool: Shared Public Workspace `HeliosDatabase/agent-data-tools` (`crates/meshsync`) |
| **Zenodo Plan** | Protected in **Omnibus DOI (#0)** (`00-OMNIBUS-OPEN-AGENT-DATA-STANDARDS-WHITEPAPER`); eligible for standalone follow-on DOI at Wave 3 release |
| **Authors** | HeliosDB Research & Engineering (`HeliosDatabase`, `support@heliosdb.com`) |
| **Reference Engine** | Powered by HeliosDB (`Nano`, `Lite`, `Full`) |

---

## 2. Abstract & Unowned Market Vacuum (Before vs. After)

Local-first AI applications (desktop coding copilots, privacy-first personal agents), disconnected mobile/field devices, and autonomous **edge/robotic fleets** operate offline for minutes to weeks before reconnecting over constrained cellular, Wi-Fi, or satellite links. Today's synchronization tools fail modern AI workloads on four fronts:

1. **No Branch-Aware Relational + CRDT Convergence:** Traditional logical replication breaks on disconnected multi-writer divergence, while pure CRDT libraries (Yjs, Automerge) lack SQL ACID transactions, schemas, and Git-like branching workflows.
2. **Bandwidth-Destroying Vector Sync:** Syncing 100,000 float32 (`1536-dim`) agent memory embeddings transfers **614 MB** per batch—completely unviable over intermittent LTE/Starlink/mesh links.
3. **Cloud Plaintext Privacy Violation:** Existing cloud sync relays (ElectricSQL, PowerSync, Firebase, CloudKit) require the cloud server to inspect plaintext rows to compute deltas and resolve conflicts—making true end-to-end zero-knowledge sync impossible.
4. **Fragmented Edge-to-Cloud Stack:** Teams run SQLite on the edge, a custom sync server in the middle, PostgreSQL + Pinecone in the VPC, and Snowflake/Iceberg in the cloud—maintaining 4 incompatible engines and schema translators.

**MeshSync (`OADS-019`)** defines an open, Git-like **`SYNC BRANCH`** delta-sync protocol uniting:
- **Hybrid MVCC + CRDT Row Convergence:** Local ACID MVCC transactions paired with per-column CRDTs (`LWW-Register`, `PN-Counter`, `OR-Set`, `RGA`) and Hybrid Logical Clocks (`HLC`) for mathematically guaranteed convergence.
- **Compact PQ Vector Delta Sync:** Syncs quantized **Product Quantization (PQ)** code deltas (`64–192 B` per vector — **`32×–96×` smaller** than raw `f32`) plus codebook epoch IDs and incremental HNSW neighbor hints.
- **Blind ZKE Cloud Relay:** Cloud hubs store, deduplicate, route, and deterministically merge **ZKE-encrypted CRDT envelopes** *without ever holding client decryption keys*.
- **Seamless Edge-to-Cloud Topology:** Offline **HeliosDB-Nano** (edge/robot/laptop) → VPC **HeliosDB-Lite** hubs (`0-MB` hibernation for 100k device branches + Blind ZKE Relay) → global **HeliosDB-Full** clusters (Multi-Raft `"Helios Cubits"` + **Blockchain-CRDT**).

### Before vs. After MeshSync

| Dimension | Before MeshSync (SQLite + Custom REST Sync + Plaintext Cloud) | After MeshSync (`OADS-019` Standard) |
|---|---|---|
| **Offline Conflict Resolution** | Fragile manual HTTP merge code or silent data overwrite | Declarative **`SYNC BRANCH ... POLICY CRDT_LWW`** (hybrid MVCC + per-column CRDTs + HLC) |
| **Vector Memory Bandwidth** | Raw `f32` JSON/binary uploads (`~6 KB/vector`) saturate edge links | **PQ Vector Delta Sync (`64–192 B/vector`)** — `32×–96×` bandwidth reduction |
| **Cloud Relay Privacy** | Cloud sync server reads plaintext user/enterprise data | **Blind ZKE Cloud Relay** merges encrypted CRDT envelopes without decryption keys |
| **Isolation & Experimentation** | Single flat sync state; risky offline schema/agent experiments | Git-like branch sync (`SYNC BRANCH 'robot_07/exp' WITH 'hub/fleet'`) |
| **Edge-to-Cloud Architecture** | 3–5 disparate DBs + custom sync glue | One unified protocol spanning **Nano (Edge) → Lite (VPC Hub) → Full (Global Cluster)** |

---

## 3. Formal Specification

### 3.1 SQL / DDL Grammar (EBNF)

```ebnf
crdt_table_opt   ::= "WITH" "(" "SYNC_MODE" "=" ("CRDT_HYBRID" | "MVCC_BRANCH_ONLY")
                     ["," "ZKE_ENVELOPE" "=" ("REQUIRED" | "OPTIONAL" | "NONE")] ")"

col_crdt_attr    ::= "CRDT" ("LWW" | "PN_COUNTER" | "OR_SET" | "RGA_TEXT" | "IMMUTABLE")

sync_stmt        ::= "SYNC" "BRANCH" string_lit
                     "WITH" string_lit
                     ["DIRECTION" ("BIDIRECTIONAL" | "PUSH" | "PULL")]
                     ["POLICY" ("CRDT_LWW" | "CRDT_COLUMN" | "SEMANTIC_MERGE" | "MANUAL_PR")]
                     ["VECTORS" ("DELTA_PQ" | "FULL_F32" | "NONE")]
                     ["ENCRYPTION" ("ZKE_BLIND" | "TLS_PLAINTEXT")]
                     ["BANDWIDTH_CAP" string_lit] ";"

sync_peer_ddl    ::= "CREATE" "SYNC_PEER" ident
                     "URL" string_lit
                     "AUTH" ("MTLS" | "DATALEASE" | "ZKE_CAPABILITY")
                     ["INTERVAL" interval_lit] ";"
```

#### Concrete SQL Example

```sql
CREATE TABLE field_observations (
    obs_id       UUID PRIMARY KEY,
    robot_id     TEXT NOT NULL CRDT IMMUTABLE,
    hazard_score INT  NOT NULL CRDT PN_COUNTER,
    tags         TEXT[]        CRDT OR_SET,
    notes        TEXT          CRDT LWW,
    scene_emb    VECTOR(768)   CRDT LWW
) WITH (SYNC_MODE = CRDT_HYBRID, ZKE_ENVELOPE = REQUIRED);

-- Git-like branch delta sync over constrained uplink using Blind ZKE Relay + PQ vector deltas
SYNC BRANCH 'robot_07/sector_north'
WITH 'https://relay.fleet.internal/mesh/west'
DIRECTION BIDIRECTIONAL
POLICY CRDT_COLUMN
VECTORS DELTA_PQ
ENCRYPTION ZKE_BLIND
BANDWIDTH_CAP '256KB/s';
```

### 3.2 Wire / HTTP/3 / QUIC Sync Protocol (`/meshsync/v1/...`)

MeshSync runs over **HTTP/3 (QUIC)** (resilient to mobile IP roaming and packet loss) or HTTP/2 gRPC streams using a compact 3-round **Causal Set-Reconciliation** handshake:

1. **`POST /meshsync/v1/reconcile` (Version Vector Exchange):** Edge sends compact branch `VersionVector` (`{ node_id -> max_hlc }`) + `pq_codebook_epoch`. Relay responds with missing `(node_id, hlc_range)` intervals and required codebook delta (if any).
2. **`POST /meshsync/v1/delta/push` & `pull` (Encrypted CRDT + PQ Delta Stream):** Nodes exchange framed **`BlindZkeEnvelope`** records compressed with Zstd.
3. **`POST /meshsync/v1/ack` (Causal Watermark Checkpoint):** Both sides persist the updated `VersionVector` atomically inside MVCC metadata so interrupted links resume cleanly from the exact byte/HLC boundary.

### 3.3 Core Data Structures & Algorithms

```rust
/// Hybrid Logical Clock (64-bit physical ms + 16-bit logical counter + 48-bit node_id)
#[repr(C)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
pub struct HlcTimestamp {
    pub wall_ms: u64,                 // Bounded-drift physical clock
    pub logical: u16,                 // Causality tie-breaker
    pub node_id: [u8; 6],             // Deterministic total order across all peers
}

/// Blind ZKE Cloud Relay Envelope:
/// Cloud relay inspects ONLY the Cleartext Routing/CRDT Header and NEVER sees plaintext values.
#[repr(C)]
pub struct BlindZkeEnvelope {
    // --- Cleartext Metadata (Visible to Blind Cloud Relay for deterministic merge & compaction) ---
    pub tenant_id: [u8; 16],
    pub branch_hash: [u8; 16],        // HMAC(tenant_sync_key, branch_name)
    pub table_hash: [u8; 8],          // HMAC(tenant_sync_key, table_name)
    pub row_id_blind: [u8; 16],       // HMAC(tenant_sync_key, primary_key)
    pub col_id: u16,
    pub crdt_kind: u8,                // LWW=1, OR_SET_ADD=2, OR_SET_REM=3, PN_DELTA=4, PQ_DELTA=5
    pub flags: u8,                    // bit0: TOMBSTONE, bit1: PQ_VECTOR_CODE
    pub hlc: HlcTimestamp,            // Total-order tie-breaker for LWW & causal delivery
    pub dot_replica: [u8; 6],         // Causal dot for OR-Set add/remove dominance
    pub dot_seq: u64,
    pub pq_codebook_epoch: u32,       // Identifies shared PQ codebook (if PQ_VECTOR_CODE)

    // --- Ciphertext Payload (Opaque to Cloud Relay) ---
    pub aead_nonce: [u8; 24],         // XChaCha20-Poly1305 (or AES-256-GCM-SIV)
    pub ciphertext_len: u32,
    pub ciphertext_and_tag: Vec<u8>,  // Encrypted column value or 64–192 B PQ code delta
}
```

#### Algorithm 1: Blind ZKE Cloud Relay Merge (Zero Decryption Keys Required)

Because CRDT conflict resolution depends solely on causal metadata (`hlc`, `dot`, `crdt_kind`) rather than inspecting plaintext values, an untrusted cloud relay compacts and merges concurrent offline mutations deterministically:
1. **`LWW` Columns & `PQ_VECTOR_CODE` Deltas:** Compare incoming `env_in.hlc` against stored `env_cur.hlc` for `(tenant_id, branch_hash, table_hash, row_id_blind, col_id)`. Keep the envelope with strictly higher `HlcTimestamp` (guaranteed total order via `(wall_ms, logical, node_id)`). Drop superseded ciphertext immediately—**zero decryption performed**.
2. **`OR-Set` Columns:** Maintain the compact set of active opaque `(dot_replica, dot_seq) -> ciphertext` entries; remove any dot named in an incoming `OR_SET_REM` causal context.
3. **`PN-Counter` Columns:** Relay stores per-replica signed ciphertext deltas keyed by `(dot_replica, dot_seq)`; edge clients decrypt and sum on pull (or use additive homomorphic / Paillier option where enabled, defaulting to fast per-replica delta compaction).
4. **Compact PQ Vector Delta Sync:**
   - Edge nodes share an immutable **PQ Codebook** (`epoch_id`, e.g., $M=64$ subspaces × $K=256$ centroids, ~`256 KB` synced once per epoch).
   - Every new/updated `768–1536`-dim embedding transmits only its **64–192 byte PQ code** inside a `BlindZkeEnvelope` plus optional quantized residual hint (`32×–96×` smaller than raw `f32`).
   - Receiving edge/hub nodes decrypt the PQ code, insert directly into their persistent `0 B`-RAM PQ-HNSW index, and immediately serve semantic search without needing raw `f32` floats on low-bandwidth nodes!

---

## 4. 60-Second Drop-In Adapter (`meshsync`)

Teams running **PostgreSQL, MySQL, or Oracle** in the cloud alongside local edge/desktop apps can enable MeshSync in 60 seconds using the Apache-2.0 `meshsync` daemon.

### 60-Second Quickstart

```bash
# 1. Install vendor-neutral sync daemon
cargo install meshsync   # or: docker run -p 8443:8443 ghcr.io/heliosdatabase/meshsync

# 2. Start Blind ZKE Cloud Relay backed by existing PG, MySQL, or Oracle
meshsync relay \
  --storage "postgres://sync:pass@cloud-pg:5432/mesh_envelopes" \
  --listen 0.0.0.0:8443 \
  --blind-zke-only

# 3. On edge device / robot / laptop, sync local branch against cloud relay
meshsync pull-push \
  --local ./robot_07.db \
  --branch "robot_07/sector_north" \
  --remote https://relay.fleet.internal:8443/mesh/west \
  --zke-key env:FLEET_ZKE_MASTER_KEY \
  --vectors delta-pq
```

### Adapter Emulation Mechanics & Honest Performance Cliff

| MeshSync Feature | Emulation Over PG / MySQL / Oracle (`meshsync`) | Trade-Off / Performance Cliff |
|---|---|---|
| **Blind ZKE Envelope Storage** | Persists `BlindZkeEnvelope` rows in `_meshsync_envelopes` table indexed by `(tenant_id, branch_hash, row_id_blind, col_id)` | Fully functional on day 1; suffers B-tree bloat & VACUUM overhead at millions of IoT/robot deltas |
| **Plaintext CDC Bridge** | Optional non-ZKE adapter tails PG `pgoutput` / MySQL binlog / Oracle LogMiner into CRDT shadow tables | Adds `50–300 ms` CDC lag; cannot natively materialize `0.45 ms` per-device CoW branches |
| **PQ Vector Delta Sync** | Daemon maintains external PQ codebook & encodes/decodes vectors outside the RDBMS | Extra serialization & disk duplication alongside `pgvector` |

---

## 5. 1,000× Native Architecture Across HeliosDB Nano, Lite, and Full

### Native Feature Matrix

| Capability | **HeliosDB-Nano** (`Apache-2.0`, Edge / Device / Robot) | **HeliosDB-Lite** (`Commercial HeliosCore`, VPC Hub) | **HeliosDB-Full** (`Commercial Sovereign Global Cluster`) |
|---|---|---|---|
| **Role in Mesh** | **Offline-First Edge Node** (~71 MB single binary; local `0.45 ms` branches + `0 B`-RAM PQ-HNSW + MCP) | **VPC Hub & Blind ZKE Cloud Relay** (`O_DIRECT` CAS deduplication + **`0-MB` Hibernation** for 100,000+ idle device branches) | **Global Sovereign Mesh Backbone** (Multi-Raft `"Helios Cubits"` + **Blockchain-CRDT** Byzantine/audit convergence) |
| **Hybrid MVCC + CRDT** | Native per-column HLC/CRDT metadata stored alongside LSM rows + `hdb_branch_diff` delta extraction | High-throughput `HeliosCore` NVMe envelope compaction + Oracle/PG/MySQL wire access for enterprise back-office systems | Cross-region **Blockchain-CRDT** state convergence with tamper-evident Merkle lineage across 20 protocols |
| **PQ Vector Delta Sync** | Native persistent **`0 B`-RAM PQ-HNSW** consumes `64–192 B` PQ deltas directly with zero float32 expansion | NVMe-Direct SIMD `16× PQ` indexing across all fleet branches without decrypting ZKE payloads | **10-modality** quantized delta sync + **GPU kernel fusion** for fleet-wide codebook retraining & **Iceberg** archival |
| **Zero-Knowledge Security** | Client-side ZKE key derivation & envelope encryption before leaving robot/laptop | Native **Blind ZKE Relay** (compacts/merges ciphertext envelopes at wire rate with zero access to keys) | **Post-Quantum (`ML-KEM`)** fleet group key exchange + `ML-DSA` signed sync checkpoints + `<100 ms` hub failover |

### The `1 Container = 1 Engine` Simplification

```mermaid
flowchart LR
    EDGE["Edge / Laptop / Robot<br/>1 Container = HeliosDB-Nano (Apache-2.0)<br/>Offline ACID + 0 B-RAM PQ + Local Branches"]
    HUB["VPC / Regional Cloud Hub<br/>1 Container = HeliosDB-Lite (HeliosCore)<br/>Blind ZKE Relay + 100k Branches at 0 MB Idle"]
    GLOBAL["Global Enterprise Sovereign Core<br/>HeliosDB-Full Cluster<br/>Multi-Raft Cubits + Blockchain-CRDT + PQ + 20 Protocols"]

    EDGE <-->|"MeshSync (OADS-019)<br/>Encrypted CRDT + 64B PQ Deltas over QUIC"| HUB
    HUB <-->|"MeshSync + Multi-Raft<br/>Global CRDT Convergence + Iceberg"| GLOBAL
```

Every tier runs **1 container = 1 HeliosDB engine** speaking the exact same SQL, vector, branch, and `MeshSync` protocol—completely eliminating ElectricSQL/PowerSync middleware, separate vector DBs, and brittle ETL glue.

---

## 6. Security Model, Failure Modes & Conformance Test Matrix (TCK)

### Security Model
- **True Blind Relay Guarantee:** Compromise of the cloud relay database, memory, or storage reveals **zero plaintext column values, zero table/column names, zero vector embeddings, and zero primary keys** (all structural identifiers are HMAC-blinded with tenant-held keys).
- **Byzantine & Malicious Peer Protection:** Every `BlindZkeEnvelope` can optionally carry a per-device `Ed25519`/`ML-DSA` signature over `(header || ciphertext_tag)` verifying authorized fleet membership (`DataLease` `OADS-013`) before relay acceptance.
- **Forward Secrecy & Device Revocation:** Rotating a fleet's ZKE key epoch (`ML-KEM` / MLS group rekey) locks out stolen edge devices from decrypting future deltas immediately.

### Failure Modes & Recovery Matrix

| Failure Mode | Detection Mechanism | Automated Recovery Guarantee |
|---|---|---|
| **Weeks-Long Disconnection / Partition** | `VersionVector` gap detection on reconnect | Exact minimal causal delta streamed with bandwidth cap; zero full resync required |
| **Clock Skew on Edge Device** | Bounded-drift **HLC** rejects physical timestamps exceeding `max_clock_offset_ms` | Falls back to logical counter progression; malicious future-clock DoS rejected at relay |
| **Mid-Sync Link Drop (Cellular/Satellite)** | Chunked QUIC checkpoints + idempotent CRDT envelopes | Reconnect resumes from last ACKed `HlcTimestamp`; duplicate envelopes are mathematically idempotent |
| **PQ Codebook Epoch Drift** | `pq_codebook_epoch` header mismatch | Receiver fetches compact `~256 KB` codebook delta before indexing new PQ codes |

### Conformance Test Suite (`oads-tck --suite oads-019`)

| Test ID | Target Behavior Verified | Required Pass Tiers |
|---|---|---|
| `MSYNC-TCK-001` | Strong Eventual Consistency (SEC): 10 offline peers applying randomized `LWW`, `PN_COUNTER`, `OR_SET` ops converge bit-identically under arbitrary message reordering & duplication | Adapter (PG/MySQL/Oracle) + Nano + Lite + Full |
| `MSYNC-TCK-002` | **Blind ZKE Proof:** Cloud relay merges 500 conflicting encrypted envelopes with zero key material present; clients decrypt exact expected converged state | All tiers |
| `MSYNC-TCK-003` | PQ vector delta sync reduces payload bytes $\ge 30\times$ vs `f32` while preserving $\ge 0.94$ top-10 recall | All tiers |
| `MSYNC-TCK-004` | Clock-skew injection (`+10 years` future timestamp) rejected by relay HLC guard | All tiers |
| `MSYNC-TCK-005` | Interrupted sync recovery under 30% synthetic packet drop converges with zero lost rows | All tiers |
| `MSYNC-TCK-006` | Branch-scoped sync isolates `exp` branch deltas from `main` until explicit `MERGE BRANCH` | Nano + Lite + Full |

---

## 7. Day-1 Viral Launch Plan

1. **Flagship 45-Second Demo — *"Blind-Encrypted Offline AI Swarm Sync Over a Throttled 256 KB/s Link"*:**
   - Run 3 offline local AI agents (`HeliosDB-Nano` laptops/containers) editing shared SQL knowledge + 10,000 vector memories while disconnected.
   - Reconnect through a **Blind ZKE Cloud Relay** — open `psql` / hex dump on the cloud server live on camera proving the server sees **only encrypted ciphertext**, yet deterministically merges all 3 agents' conflicting edits and syncs 10,000 vector deltas in **<1.2 MB total** (`50×` smaller than `f32`)!
2. **Narrative Wedge (Local-First + Robotics + Privacy AI):**
   - Headline: *"Sync SQL + Vector Memories across offline AI apps and robots—through a cloud relay that NEVER sees your keys or plaintext. Meet MeshSync (Apache-2.0)."*
   - Captures the passionate local-first community (LocalFirstConf, Linear/ElectricSQL/Automerge builders), privacy-first personal AI builders, and physical AI/robotics teams.
3. **Ecosystem Starters:**
   - Drop-in `meshsync` templates for **Electron/Tauri local-first AI apps**, **ROS2 robotics memory nodes**, and **offline-first mobile agents**.

---

## 8. Zenodo Citation & Attribution Block

[![DOI](https://zenodo.org/badge/DOI/10.5281/zenodo.XXXXXXX.svg)](https://doi.org/10.5281/zenodo.XXXXXXX)  
*(Covered under the **OADS Omnibus Master Preprint DOI #0**; standalone Wave 3 DOI reserved upon reference release.)*

```bibtex
@techreport{heliosdb2026oads019,
  author       = {{HeliosDB Research \& Engineering}},
  title        = {{OADS-019: MeshSync — Zero-Knowledge Branch-Aware CRDT and Product-Quantized Vector Delta-Sync Protocol for Local-First and Edge AI}},
  institution  = {HeliosDatabase},
  year         = {2026},
  month        = dec,
  type         = {Open Standard Draft RFC (v0.1)},
  number       = {OADS-019},
  note         = {Part of the Open Agent-Data Standards (OADS-001 to OADS-020) Omnibus Preprint. Reference implementation: Powered by HeliosDB.},
  doi          = {10.5281/zenodo.XXXXXXX},
  url          = {https://doi.org/10.5281/zenodo.XXXXXXX}
}
```

**Attribution:** Authored by **HeliosDB Research & Engineering** (`HeliosDatabase`, `support@heliosdb.com`).  
**Reference Engine:** **Powered by HeliosDB**. Open specification licensed under `CC-BY-4.0`; reference sync daemon (`meshsync`) licensed under `Apache-2.0`.
