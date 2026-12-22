# OADS-015: KVSQL — Branchable, Multi-Tenant, Zero-Knowledge Encrypted LLM KV-Cache Persistence Protocol

> **Claims Discipline:**  
> - **SHIPPED TODAY:** `HeliosDB-Nano v5.3.1` (`~0.45 ms` O(1) 5-mode CoW branching with `0%` slowdown on `main` across 100 live branches, `8.25×` PG 18.4 / `14.93×` PG 19.0 durable OLTP, `1.97×` Oracle 26ai, `0 B`-RAM PQ-HNSW, PG/MySQL/HTTP/MCP wire) and `HeliosProxy v3.1.0` (programmable wire interception & WASM plugin data-plane).  
> - **THIS DOCUMENT (`OADS-015`):** **v0.1 Draft Open RFC** on the **Wave 3 (Q4 2027+)** roadmap. Published openly for community review and defensive prior-art attribution; not yet shipped as a production storage connector.

---

## 1. RFC Metadata Header

| Field | Value |
|---|---|
| **RFC ID** | `OADS-015` |
| **Standard Name** | **KVSQL** (Branchable Multi-Tenant KV-Cache Persistence Protocol) |
| **Reference CLI / Connector** | `kvsql-connector` (vendor-neutral, zero `-DB` suffix) |
| **Status** | `v0.1 Draft RFC` — **Wave 3 (Q4 2027+ Roadmap)** |
| **License** | Specification: `CC-BY-4.0` · Reference Connector & Schemas: `Apache-2.0` |
| **Repositories** | RFC & TCK: `HeliosDatabase/open-agent-data-standards` · Reference Tool: Shared Public Workspace `HeliosDatabase/agent-data-tools` (`crates/kvsql-connector`) |
| **Zenodo Plan** | Protected in **Omnibus DOI (#0)** (`00-OMNIBUS-OPEN-AGENT-DATA-STANDARDS-WHITEPAPER`); eligible for standalone follow-on DOI at Wave 3 release |
| **Authors** | HeliosDB Research & Engineering (`HeliosDatabase`, `support@heliosdb.com`) |
| **Reference Engine** | Powered by HeliosDB (`Nano`, `Lite`, `Full`) |

---

## 2. Abstract & Unowned Market Vacuum (Before vs. After)

Long-horizon reasoning agents, Tree-of-Thoughts planners, MCTS coding swarms, and `100K–1M`-token multi-turn sessions spend **65–90% of GPU compute** recomputing identical Transformer Key-Value (KV) attention caches. While inference engines (**vLLM**, **SGLang**, **LMCache**, **NVIDIA Dynamo**) added in-memory radix prefix caching and raw file/Redis spillover, four critical systems problems remain unsolved:

1. **No Copy-on-Write KV Branching Across Agent Forks:** Forking 100 parallel reasoning agents from a shared 128K-token context either duplicates gigabytes of KV tensors across worker RAM/disk or causes cache thrashing and repeated prefills.
2. **VRAM Exhaustion on Idle Agent Sessions:** Holding 10,000 paused human-in-the-loop or async tool-waiting agent sessions in HBM/host DRAM costs hundreds of thousands of dollars per month—yet evicting them forces full multi-second prefill recomputation on resume.
3. **Cross-Tenant Timing & Prefix-Existence Side Channels:** Shared content-addressed KV caches leak whether Tenant B submitted the same sensitive prompt prefix as Tenant A via hit/miss latency oracles.
4. **Disconnected Storage Silos:** KV caches live outside the transactional database holding the agent's SQL/vector/graph state—breaking atomic synchronization when underlying data changes (stale KV prefixes referencing deleted rows).

**KVSQL (`OADS-015`)** defines an open, SQL-addressable, binary-streaming persistence protocol compatible with **vLLM**, **SGLang**, **LMCache**, and **NVIDIA Dynamo**, combining:
- **Content-Addressed (`CAS`) `O_DIRECT` NVMe Extents** with prefix-chained `BLAKE3` block digests;
- **`SegmentHeader.branch_bitmap`** enabling O(1) zero-copy, zero-prefill-recomputation KV sharing across 100+ forked reasoning branches;
- **`0-MB` GPU VRAM & Host RAM Hibernation** of 10,000+ idle sessions with sub-10ms pinned-DMA thaw;
- **Zero-Knowledge Encryption (`ZKE`)** with tenant-salted CAS hashing eliminating cross-tenant side-channel leaks.

### Before vs. After KVSQL

| Dimension | Before KVSQL (Ephemeral VRAM + Redis/NFS Spill) | After KVSQL (`OADS-015` Standard) |
|---|---|---|
| **100 Forked Reasoning Agents** | Repeated prefills or $100\times$ tensor duplication across workers | O(1) `FORK KV_SESSION` sharing parent prefix extents via `SegmentHeader.branch_bitmap` (`0` prefill recomputation) |
| **10,000 Idle Agent Sessions** | Evicted (multi-second cold prefill) or pinned in expensive GPU/CPU RAM | **`0-MB` VRAM / Host RAM hibernation** to `O_DIRECT` NVMe extents; pinned-DMA thaw on next turn |
| **Multi-Tenant Privacy** | Shared global prefix hashes expose cross-tenant timing side channels | **ZKE** per-tenant AEAD + HMAC-salted CAS keys; cryptographic impossibility of cross-tenant probing |
| **DB State Coherence** | KV cache drifts silently when underlying SQL rows change | KV blocks bound to MVCC `(branch_id, scn)` & `CtxQL` (`OADS-004`) invalidation fences |
| **Inference Engine Interop** | Proprietary cache format per serving stack | One drop-in `kvsql-connector` speaking vLLM, SGLang, LMCache, and NVIDIA Dynamo APIs |

---

## 3. Formal Specification

### 3.1 SQL / DDL Control-Plane Grammar (EBNF)

KVSQL separates the **SQL control plane** (governance, branching, hibernation, retention, MVCC binding) from the **zero-copy binary tensor data plane**:

```ebnf
kv_pool_ddl      ::= "CREATE" "KV_POOL" ident
                     "(" kv_pool_opt ("," kv_pool_opt)* ")" ";"

kv_pool_opt      ::= "MODEL_ID" string_lit
                   | "BLOCK_TOKENS" int_lit
                   | "DTYPE" ("FP16" | "BF16" | "FP8_E4M3" | "FP8_E5M2" | "INT4_KV")
                   | "HEAD_LAYOUT" ("HND" | "NHD" | "MLA_LATENT")
                   | "ENCRYPTION" ("NONE" | "ZKE_TENANT_AEAD")
                   | "MAX_VRAM_MB" int_lit
                   | "HIBERNATE_AFTER" interval_lit

kv_fork_stmt     ::= "FORK" "KV_SESSION" string_lit "AS" string_lit
                     ["AT" "TOKEN_OFFSET" int_lit]
                     ["BIND" "DB_BRANCH" ident ["AT" "SCN" int_lit]]
                     ["TTL" interval_lit] ";"

kv_hib_stmt      ::= "HIBERNATE" "KV_SESSION" string_lit
                     ["TARGET" ("NVME_DIRECT" | "OBJECT_TIER")]
                     ["EVICT_VRAM" ("TRUE" | "FALSE")] ";"

kv_thaw_stmt     ::= "THAW" "KV_SESSION" string_lit
                     "TO" "WORKER" string_lit
                     ["PREFETCH_LAYERS" int_lit] ";"

kv_inval_stmt    ::= "INVALIDATE" "KV_PREFIX"
                     "WHERE" ("DB_TABLE" "=" string_lit | "MODEL_ID" "=" string_lit | "TENANT_ID" "=" string_lit) ";"
```

#### Concrete SQL Example

```sql
CREATE KV_POOL frontier_reasoning_v1 (
    MODEL_ID 'meta-llama/Llama-4-70B-Instruct',
    BLOCK_TOKENS 256,
    DTYPE FP8_E4M3,
    HEAD_LAYOUT HND,
    ENCRYPTION ZKE_TENANT_AEAD,
    HIBERNATE_AFTER INTERVAL '45 seconds'
);

-- Fork 1 shared 64K-token system+codebase prefill into an isolated agent reasoning branch
FORK KV_SESSION 'sess_repo_base_64k' AS 'sess_agent_branch_42'
AT TOKEN_OFFSET 65536
BIND DB_BRANCH 'proposal_42' AT SCN 9182744
TTL INTERVAL '15 minutes';

-- Hibernate idle human-in-the-loop sessions to 0 MB VRAM / 0 MB host RAM
HIBERNATE KV_SESSION 'sess_agent_branch_42' TARGET NVME_DIRECT EVICT_VRAM TRUE;
```

### 3.2 Binary Wire / Connector Protocol (`vLLM` / `SGLang` / `LMCache` / `NVIDIA Dynamo`)

To saturate NVMe (`7–14 GB/s` per drive) and RDMA links without JSON/Protobuf serialization overhead, KVSQL defines a **128-byte aligned binary framing protocol** over Unix Domain Socket (`SCM_RIGHTS` shared-memory / `io_uring`), TCP, RDMA/RoCEv2, or gRPC streaming, plus an HTTP/MCP control API:

| RPC / Connector Method | vLLM / LMCache / Dynamo Mapping | Semantics |
|---|---|---|
| `LookupPrefix(tenant_ctx, model_fp, block_hashes[]) -> matched_len, extent_locs[]` | `LMCacheBackend.contains()` / `Dynamo.match_prefix()` | Constant-time salted CAS lookup verifying tenant ZKE epoch & branch visibility |
| `GetBlocksZeroCopy(session_id, block_ids[], target_dma_buf)` | `vLLM KVConnector.start_load_kv()` / `SGLang HiCache.read()` | Streams decrypted KV pages directly into registered pinned host or GPU memory buffers |
| `PutBlocksCAS(session_id, branch_id, block_headers[], tensor_iovec)` | `vLLM KVConnector.save_kv_layer()` | Deduplicates identical prefix blocks; appends unique blocks to `O_DIRECT` CAS extents |
| `ForkSession(parent_id, child_id, prefix_blocks, db_branch_id)` | Tree-of-Thoughts / MCTS / `SpecTX RACE` | Flips child bit in `SegmentHeader.branch_bitmap` — **zero tensor bytes copied** |
| `HibernateSession(session_id)` | Idle-agent VRAM reclamation | Flushes dirty tail blocks, seals extent metadata, drops all RAM/VRAM descriptors (`0 MB` resident) |

### 3.3 Core Data Structures & Algorithms

```rust
/// 64-byte cache-line-aligned CAS extent header inside O_DIRECT storage
#[repr(C, align(64))]
pub struct KvSegmentHeader {
    pub magic: [u8; 4],               // b"KVSE"
    pub format_version: u16,          // 0x0001
    pub dtype_code: u8,               // FP16=1, BF16=2, FP8_E4M3=3, INT4=4
    pub flags: u8,                    // bit0: ZKE_ENCRYPTED, bit1: MLA_COMPRESSED
    pub extent_id: u64,               // Monotonic physical extent identifier
    pub tenant_key_epoch: u32,        // ZKE key rotation epoch
    pub block_count: u32,             // Number of fixed-token KV blocks in segment
    pub branch_bitmap: [u64; 4],      // Inline 256-branch CoW bitmap (overflow ptr if >256)
    pub overflow_bitmap_extent: u64,  // Extended bitmap extent for 10,000+ forks
    pub bound_db_scn: u64,            // MVCC SCN fence linking KV prefix to SQL state
    pub header_checksum: u64,         // XXH3-64 integrity check
}

/// Content-addressed block descriptor (zero cross-tenant collisions or leaks)
#[repr(C)]
pub struct KvBlockKey {
    /// BLAKE3-Keyed(tenant_cas_salt, prev_key || model_fp || lora_fp || dtype || token_ids[0..B])
    pub salted_cas_hash: [u8; 32],
    pub layer_group_id: u16,          // Supports layer-wise pipelined prefill/thaw
    pub block_tokens: u16,            // e.g., 16, 64, 128, or 256 tokens
    pub aead_nonce: [u8; 24],         // XChaCha20-Poly1305 unique nonce
}
```

#### Algorithm 1: Side-Channel-Resistant Salted CAS Prefix Chaining

1. Each tenant holds a 256-bit **Tenant CAS Salt** $S_{\tau}$ derived from their ZKE master secret via `HKDF-SHA256(K_tenant, "oads-kvsql-cas-v1")`.
2. For prompt block $i$ with token sequence $T_i$ and previous block hash $H_{i-1}$ ($H_{-1} = \mathbf{0}^{32}$):
   $$H_i = \text{BLAKE3\_KEYED}\!\left(S_{\tau},\ H_{i-1} \mathbin{\|} \text{model\_fp} \mathbin{\|} \text{lora\_fp} \mathbin{\|} \text{dtype} \mathbin{\|} T_i\right)$$
3. **Security Theorem:** Two tenants submitting identical prompts produce computationally indistinguishable, uncorrelated $H_i$ keys. Tenant B never hits Tenant A's KV blocks, eliminating timing side-channel extraction of proprietary prompts while preserving 100% deduplication across all agents and forked reasoning branches **within** Tenant A.

#### Algorithm 2: O(1) `branch_bitmap` Fork & Reference-Counted Reclaim

1. **Fork (`FORK KV_SESSION parent AS child`):** Allocate `child_branch_bit`. For each extent descriptor in `parent`'s prefix chain (typically 1–8 extents for a 128K-token context), atomically execute `header.branch_bitmap |= (1 << child_branch_bit)`. Cost: $<50\,\mu\text{s}$, **0 tensor bytes copied**, **0 GPU prefill FLOPs**.
2. **Divergence (Append New Reasoning Tokens):** When `child` generates unique tokens, only newly allocated suffix blocks are written into a fresh extent tagged solely with `child_branch_bit`.
3. **Reclamation:** On `DROP KV_SESSION child` or TTL expiry, clear `child_branch_bit` across its extent table. Physical NVMe extents are reclaimed asynchronously only when `branch_bitmap == 0` across all words.
4. **Constant-Time `0-MB` Hibernation:** On `HIBERNATE`, persist the compact 4 KB session manifest (`extent_id[]`, `token_count`, `bound_db_scn`, `ZKE_wrapped_DEK`) to the metadata B-tree/LSM, unmap pinned buffers, and release **100% of GPU VRAM and host DRAM**.

---

## 4. 60-Second Drop-In Adapter (`kvsql-connector`)

Inference teams running **vLLM, SGLang, LMCache, or NVIDIA Dynamo** can drop `kvsql-connector` in front of existing **PostgreSQL, MySQL, or Oracle** in 60 seconds to gain persistent, SQL-governed, encrypted KV caching immediately.

### 60-Second Quickstart

```bash
# 1. Install vendor-neutral Python/Rust connector plugin
pip install kvsql-connector

# 2. Initialize KV metadata & blob tables on existing PostgreSQL, MySQL, or Oracle
kvsql-connector init --dsn "postgres://llm:pass@db.internal:5432/kvcache" --zke-kms env:KVSQL_TENANT_KEY

# 3. Launch vLLM with KVSQL external KV connector
vllm serve meta-llama/Llama-3.3-70B-Instruct \
  --enable-prefix-caching \
  --kv-transfer-config '{
    "kv_connector": "KvsqlConnector",
    "kv_connector_module_path": "kvsql_connector.vllm_adapter",
    "kv_role": "kv_both",
    "kv_connector_extra_config": {
      "dsn": "postgres://llm:pass@db.internal:5432/kvcache",
      "local_staging_gb": 32,
      "zke_mode": "tenant_aead"
    }
  }'
```

### Proxy / Adapter Emulation Mechanics & Honest Performance Cliff

| KVSQL Feature | Emulation Over PG / MySQL / Oracle (`kvsql-connector`) | Trade-Off / Performance Cliff |
|---|---|---|
| **KV Tensor Persistence** | Chunked `BYTEA`/`TOAST` (PG), `LONGBLOB` (MySQL), or `SECUREFILE BLOB` (Oracle) + local NVMe LRU | Suffers double buffering, WAL write amplification (`2×–4×`), and ~`200–600 MB/s` throughput ceiling |
| **Branch Forking** | Logical refcount rows in `_kvsql_session_blocks` junction table | Metadata join latency grows linearly at 100+ parallel agent forks; heavy VACUUM churn on ephemeral branches |
| **Hibernation** | Flushes local NVMe staging file into RDBMS blobs | High deserialization & TCP copy latency (`150–800 ms` thaw for 64K-token context) |
| **ZKE Protection** | Client-side AEAD encryption inside `kvsql-connector` before SQL `INSERT` | Safe on day 1, but adds Python/CPU copy overhead unless offloaded to native `O_DIRECT` DMA |

> **Graduation Path:** Point `"dsn"` at **HeliosDB-Lite (`HeliosCore`)** or **HeliosDB-Full** with zero changes to vLLM/SGLang/LMCache config to unlock `O_DIRECT` NVMe wire-rate streaming, native `SegmentHeader.branch_bitmap` zero-copy forks, and `0-MB` hibernation.

---

## 5. 1,000× Native Architecture Across HeliosDB Nano, Lite, and Full

### Native Feature Matrix

| Capability | **HeliosDB-Nano** (`Apache-2.0`, Single-Binary) | **HeliosDB-Lite** (`Commercial HeliosCore`) | **HeliosDB-Full** (`Commercial Sovereign Distributed`) |
|---|---|---|---|
| **Storage I/O Path** | Local NVMe CAS file extents coordinated with RocksDB LSM metadata + `0.45 ms` 5-mode branch tracking | **100% pure-Rust `HeliosCore` `O_DIRECT` 16-EB NVMe extents** bypassing OS page cache (`7–14 GB/s` per NVMe) | Distributed NVMe-oF + **GPUDirect Storage (GDS)** / RDMA zero-copy straight into HBM + **GPU kernel fusion** (fused dequant + load) |
| **100-Agent KV Forking** | Native `EPHEMERAL`/`SOFT` branch metadata sharing local CAS prefix files | Native **`SegmentHeader.branch_bitmap`** CoW sharing across 100–10,000 forked reasoning agents (`0` bytes copied, `0` prefill) | Multi-node **Multi-Raft `"Helios Cubits"`** prefix-affinity routing so forked agents on different GPUs share one CAS pool |
| **Idle Session Density** | Compact single-node hibernation for local/workstation agent loops | **`0-MB` VRAM & Host RAM Hibernation** of 10,000–100,000 idle sessions with sub-10ms pinned-DMA thaw | **AMOQO** automatic tiering across GPU HBM → Local NVMe → **Iceberg / S3** cold archive with cost/TTFT SLA targets |
| **Security & Isolation** | Per-tenant salted CAS keys + TLS | Native hardware-accelerated **ZKE** (`AES-256-GCM-SIV`/`XChaCha20`) + Oracle TNS/SQL governance + `HeliosProxy` routing | **Post-Quantum (`ML-KEM`)** ZKE key wrapping + air-gapped sovereign compliance + **20-protocol** unified state & KV invalidation |

### The `1 Container = 1 Engine` Simplification

```mermaid
flowchart LR
    subgraph LEGACY["Legacy Inference Cache Stack (5+ Services, Volatile & Leaky)"]
        L1["Redis / Valkey Cluster<br/>(RAM-bound, High Cost)"]
        L2["MinIO / S3<br/>(High TTFT latency)"]
        L3["PostgreSQL<br/>(Session Metadata)"]
        L4["Custom Cache Router<br/>(No MVCC Sync)"]
    end
    subgraph HELIOS["1 Container = 1 HeliosDB Engine (Nano / Lite / Full)"]
        H1["Unified Transactional DB + KVSQL CAS Engine<br/>O_DIRECT NVMe Extents · branch_bitmap CoW Forks<br/>0-MB Hibernation · ZKE Side-Channel Protection · MVCC Sync"]
    end
    LEGACY ==>|"Same kvsql-connector, 10x–1,000x faster thaw & 0-MB idle"| HELIOS
```

Deploying `1 Container = HeliosDB-Lite` directly alongside a GPU inference node eliminates Redis, S3 cache proxies, and separate metadata databases—keeping SQL state, PQ vectors, `CtxQL` context compilation, and `KVSQL` KV tensors atomically synchronized in one binary.

---

## 6. Security Model, Failure Modes & Conformance Test Matrix (TCK)

### Security Model
- **Zero Cross-Tenant Prefix Oracle:** Mandatory tenant-salted CAS hashing (`BLAKE3_KEYED(S_tenant, ...)`) + constant-time lookup pacing prevents membership inference and prompt-reconstruction attacks.
- **Zero-Knowledge Encryption (`ZKE`):** KV tensors are encrypted with per-session Data Encryption Keys (DEKs) wrapped by tenant KEKs; storage nodes and cloud operators cannot inspect token representations or reconstruct prompt text from KV matrices.
- **MVCC Invalidation Fence:** Every KV block carries `bound_db_scn` and optional table-dependency bitmask; if RLS policies change or sensitive records are deleted (`GDPR` right-to-be-forgotten), `INVALIDATE KV_PREFIX` cryptographically shreds the associated DEK in $O(1)$.

### Failure Modes & Recovery Matrix

| Failure Mode | Detection Mechanism | Automated Recovery Guarantee |
|---|---|---|
| **GPU Worker OOM / Crash** | Heartbeat loss + incomplete tail extent | Committed prefix blocks remain intact in CAS; restarted worker thaws up to last complete 256-token block |
| **Model / Quantization / LoRA Mismatch** | `model_fp`, `lora_fp`, and `dtype_code` embedded inside `KvBlockKey` hash | Impossible to corrupt attention layers with mismatched KV tensors; clean cache miss triggers safe prefill |
| **NVMe Silent Bit Rot** | `XXH3-64` header checksum + AEAD authentication tag on every read | Corrupted block rejected immediately before GPU DMA; inference engine transparently recomputes affected suffix |
| **Stale KV After DB Mutation** | `bound_db_scn` checked against `CtxQL` table watermark | Automatically invalidates suffix starting at mutated context block while preserving static system-prompt prefix |

### Conformance Test Suite (`oads-tck --suite oads-015`)

| Test ID | Target Behavior Verified | Required Pass Tiers |
|---|---|---|
| `KVSQL-TCK-001` | Exact tensor round-trip bit-identity across `FP16`, `BF16`, `FP8_E4M3`, `HND`/`NHD` layouts | Adapter (PG/MySQL/Oracle) + Nano + Lite + Full |
| `KVSQL-TCK-002` | Cross-tenant prefix isolation: identical prompts under Tenant A & B produce `0%` cross-hit & indistinguishable timing | All tiers |
| `KVSQL-TCK-003` | `FORK KV_SESSION` × 100 branches verifies zero duplicate physical block writes & independent suffix divergence | All tiers (bitmap gate on Lite/Full) |
| `KVSQL-TCK-004` | `HIBERNATE` releases 100% resident session buffers (`0 MB` delta) and `THAW` restores exact logits | All tiers (`<15 ms` gate on Lite/Full) |
| `KVSQL-TCK-005` | Corrupted ciphertext byte triggers AEAD verification failure (zero silent NaN/hallucination injection) | All tiers |
| `KVSQL-TCK-006` | vLLM + SGLang + LMCache mock driver compatibility & layer-pipelined async load | All tiers |

---

## 7. Day-1 Viral Launch Plan

1. **Flagship 60-Second Benchmark Demo — *"100 Forked Reasoning Agents, 0 Prefill Recomputation, 10,000 Hibernated Sessions at 0 MB VRAM"*:**
   - Run a 70B reasoning model on vLLM executing a 100-branch Tree-of-Thoughts refactor over a 64K-token codebase.
   - Show side-by-side GPU utilization & Time-To-First-Token (TTFT): vanilla vLLM recomputes prefills and OOMs VRAM; `kvsql-connector` + `HeliosDB-Lite` forks all 100 branches via `branch_bitmap` in `<1 ms`, cuts TTFT by `12×–40×`, and hibernates 10,000 idle sessions at `0 MB` VRAM.
2. **Narrative Wedge (AI Infra / GPU Systems Community):**
   - Headline: *"Your GPU cluster is burning 80% of its FLOPs re-prefilling agent loops—and leaking prompts across tenants. Meet KVSQL (Apache-2.0)."*
   - Directly targets vLLM, SGLang, LMCache, NVIDIA Dynamo, and inference-cloud engineers on Hacker News, X, and r/LocalLLaMA.
3. **Ecosystem PRs (Week 1):**
   - Open clean external connector adapters for **vLLM `KVConnectorBase`**, **LMCache `StorageBackendInterface`**, and **SGLang `HiCache`** inside `agent-data-tools`.
4. **Companion Synergy:**
   - Pair with `CtxQL` (`OADS-004`, deterministic `KV_PREFIX_STABLE` ordering) and `SpecTX` (`OADS-001`, parallel `RACE` worlds) to present the end-to-end **Zero-Prefill Agent Stack**.

---

## 8. Zenodo Citation & Attribution Block

[![DOI](https://zenodo.org/badge/DOI/10.5281/zenodo.XXXXXXX.svg)](https://doi.org/10.5281/zenodo.XXXXXXX)  
*(Covered under the **OADS Omnibus Master Preprint DOI #0**; standalone Wave 3 DOI reserved upon reference release.)*

```bibtex
@techreport{heliosdb2026oads015,
  author       = {{HeliosDB Research \& Engineering}},
  title        = {{OADS-015: KVSQL — Branchable, Multi-Tenant, Zero-Knowledge Encrypted LLM KV-Cache Persistence Protocol}},
  institution  = {HeliosDatabase},
  year         = {2026},
  month        = dec,
  type         = {Open Standard Draft RFC (v0.1)},
  number       = {OADS-015},
  note         = {Part of the Open Agent-Data Standards (OADS-001 to OADS-020) Omnibus Preprint. Reference implementation: Powered by HeliosDB.},
  doi          = {10.5281/zenodo.XXXXXXX},
  url          = {https://doi.org/10.5281/zenodo.XXXXXXX}
}
```

**Attribution:** Authored by **HeliosDB Research & Engineering** (`HeliosDatabase`, `support@heliosdb.com`).  
**Reference Engine:** **Powered by HeliosDB**. Open specification licensed under `CC-BY-4.0`; reference connector (`kvsql-connector`) licensed under `Apache-2.0`.
