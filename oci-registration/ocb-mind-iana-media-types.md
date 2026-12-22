# OCB (`.mind`) — RFC 6838 IANA Media-Type Registration Templates & OCI v1.1 Artifact Profile

**Specification:** `OADS-005` ([rfcs/05-ocb-mind.md](../rfcs/05-ocb-mind.md))  
**Rust Reference Definition:** [crates/oads-core/src/ocb.rs](../crates/oads-core/src/ocb.rs)  
**Target Submission Portal:** `https://www.iana.org/form/media-types` (**RFC 6838** Vendor Tree)  
**Change Controller (Incubation):** `HeliosDatabase` (`HeliosDB Research & Engineering`, `support@heliosdb.com`) — *transferable to the Linux Foundation / AAIF upon formal project acceptance*

---

## 1. Registered Media Types Overview

An **Open Cognitive Bundle (`OCB` / `.mind`)** is packaged as an **OCI Image Manifest v1.1** (`application/vnd.oci.image.manifest.v1+json`) with `artifactType: "application/vnd.ocb.mind.config.v1+json"` and five snapshot-consistent cognitive plane layers:

| Role | Canonical Media Type (`oads-core` v0.1) | IANA Expert-Review Fallback *(if required per RFC 6838 §4.2.8)* |
|---|---|---|
| **Bundle Config** | `application/vnd.ocb.mind.config.v1+json` | *(Exact — `+json` is registered)* |
| **Plane 1: Working SQL** | `application/vnd.ocb.plane.sql.v1+tar+zstd` | `application/vnd.ocb.plane.sql.v1.tar+zstd` |
| **Plane 2: PQ Vectors & Memory** | `application/vnd.ocb.plane.vectors.v1+pq` | `application/vnd.ocb.plane.vectors.v1.pq` |
| **Plane 3: Causal & Code Graph** | `application/vnd.ocb.plane.graph.v1+jsonl` | `application/vnd.ocb.plane.graph.v1.jsonl` *(or `+json-seq`)* |
| **Plane 4: `SKILL.md` & WASM Tools** | `application/vnd.ocb.plane.skills.v1+tar` | `application/vnd.ocb.plane.skills.v1.tar` |
| **Plane 5: Merkle Replay Ledger** | `application/vnd.ocb.plane.merkle.v1+json` | *(Exact — `+json` is registered)* |

---

## 2. RFC 6838 Registration Forms (Ready for `iana.org/form/media-types`)

### 2.1 `application/vnd.ocb.mind.config.v1+json`

```text
Type name: application
Subtype name: vnd.ocb.mind.config.v1+json
Required parameters: N/A
Optional parameters: N/A
Encoding considerations: binary (UTF-8 JSON per RFC 8259; canonicalized per RFC 8785 JCS for content hashing).
Security considerations:
  Carries OCI artifact configuration metadata for an Open Cognitive Bundle
  (.mind), including schemaVersion, engineProfile, bundle_scn, and encryption
  indicators. RFC 8259 Section 12 security considerations apply. Parsers MUST
  enforce bounded payload size (recommended <= 1 MiB) and nesting depth, MUST
  NOT execute embedded string fields, and MUST verify the SHA-256 content
  digest plus detached OCI v1.1 Referrers signatures (Ed25519, Sigstore, or
  ML-DSA-65) prior to mounting bundle layers.
Interoperability considerations:
  Conforms to RFC 8259 and RFC 8785 (JCS). Unknown fields MUST be ignored
  unless declared in criticalExtensions.
Published specification:
  OADS-005 (OCB / .mind), https://github.com/HeliosDatabase/open-agent-data-standards/blob/main/rfcs/05-ocb-mind.md
Applications which use this media type:
  OCI v1.1 registries (ghcr.io, Docker Hub, ECR, Harbor), `mind` CLI,
  `oads-core`, `oads-tck`, and conformant agentic database runtimes.
Fragment identifier considerations: JSON Pointer (RFC 6901) MAY be used.
Restrictions on usage: None.
Additional information:
  Deprecated alias names for this type: application/vnd.oads.mind.config.v1+json
  Magic number(s): N/A (UTF-8 JSON starting with 0x7B)
  File extension(s): .mind.config.json
  Macintosh file type code(s): N/A
  Object Identifiers: N/A
Person & email address to contact for further information:
  HeliosDB Research & Engineering <support@heliosdb.com>
Intended usage: COMMON
Author: HeliosDB Research & Engineering <support@heliosdb.com>
Change controller: HeliosDatabase (HeliosDB Research & Engineering) <support@heliosdb.com>
```

### 2.2 `application/vnd.ocb.plane.sql.v1+tar+zstd`

```text
Type name: application
Subtype name: vnd.ocb.plane.sql.v1+tar+zstd
Required parameters: N/A
Optional parameters: N/A
Encoding considerations: binary (RFC 8878 Zstandard frame wrapping a POSIX PAX tar archive).
Security considerations:
  Encapsulates Plane 1 (Working SQL State), including operational schemas,
  row snapshots, SpecTX metadata, and 2-byte TrustTags (OADS-003) provenance
  bitmasks. Decompressors MUST enforce decompression ratio and byte ceilings
  against zip-bomb DoS. Archive extractors MUST reject absolute paths, `..`
  traversal ("Tar Slip"), device files, and escaping symlinks. Importers MUST
  preserve TrustTags bitmasks and execute hydration under least-privilege roles.
  Sensitive layers SHOULD use registry access controls or ZKE encryption.
Interoperability considerations:
  RFC 8878 Zstandard over deterministic POSIX.1-2001 PAX tar (sorted entries,
  normalized timestamps and uid/gid). Note: If IANA Expert Review requires a
  single registered structured syntax suffix per RFC 6838 §4.2.8, register as
  `application/vnd.ocb.plane.sql.v1.tar+zstd`.
Published specification:
  OADS-005 (OCB / .mind), https://github.com/HeliosDatabase/open-agent-data-standards/blob/main/rfcs/05-ocb-mind.md
Applications which use this media type:
  OCI v1.1 registries, `mind` CLI, `oads-core`, `oads-tck`, and OADS-005 runtimes.
Fragment identifier considerations: N/A
Restrictions on usage: None.
Additional information:
  Deprecated alias names for this type: application/vnd.oads.mind.sql.v1+zstd
  Magic number(s): 0x28 0xB5 0x2F 0xFD (RFC 8878 Zstandard magic)
  File extension(s): .sql.tar.zst
  Macintosh file type code(s): N/A
  Object Identifiers: N/A
Person & email address to contact for further information:
  HeliosDB Research & Engineering <support@heliosdb.com>
Intended usage: COMMON
Author: HeliosDB Research & Engineering <support@heliosdb.com>
Change controller: HeliosDatabase (HeliosDB Research & Engineering) <support@heliosdb.com>
```

### 2.3 `application/vnd.ocb.plane.vectors.v1+pq`

```text
Type name: application
Subtype name: vnd.ocb.plane.vectors.v1+pq
Required parameters: N/A
Optional parameters: dim (positive integer), metric ("cosine" | "l2" | "dot").
Encoding considerations: binary (little-endian Product-Quantized codebook, HNSW index, bi-temporal metadata, and per-chunk TrustTags bitmasks).
Security considerations:
  Carries Plane 2 (Semantic Vectors & Bi-Temporal Episodic Memory). Parsers
  MUST validate header lengths, codebook dimensions, offsets, and frame
  checksums prior to indexing or mmap to prevent out-of-bounds reads, integer
  overflows, or cyclic HNSW DoS. Because embeddings may be vulnerable to
  inversion attacks exposing PII or confidential text, sensitive layers MUST
  be protected via TLS 1.3 and access control or ZKE encryption, and per-chunk
  TrustTags bitmasks MUST be preserved to prevent RAG prompt injection.
Interoperability considerations:
  Little-endian binary framing with versioned 8-byte header. Note: If IANA
  Expert Review requires avoiding unregistered `+` suffixes, register as
  `application/vnd.ocb.plane.vectors.v1.pq`.
Published specification:
  OADS-005 (OCB / .mind), https://github.com/HeliosDatabase/open-agent-data-standards/blob/main/rfcs/05-ocb-mind.md
Applications which use this media type:
  OCI v1.1 registries, `mind` CLI, vector/hybrid storage engines, and OADS-005 runtimes.
Fragment identifier considerations: N/A
Restrictions on usage: None.
Additional information:
  Deprecated alias names for this type: application/vnd.oads.mind.memory.v1+zstd
  Magic number(s): 0x4F 0x43 0x42 0x50 0x51 0x00 0x01 0x00 ("OCBPQ\0\x01\0")
  File extension(s): .vec.pq
  Macintosh file type code(s): N/A
  Object Identifiers: N/A
Person & email address to contact for further information:
  HeliosDB Research & Engineering <support@heliosdb.com>
Intended usage: COMMON
Author: HeliosDB Research & Engineering <support@heliosdb.com>
Change controller: HeliosDatabase (HeliosDB Research & Engineering) <support@heliosdb.com>
```

### 2.4 `application/vnd.ocb.plane.graph.v1+jsonl`

```text
Type name: application
Subtype name: vnd.ocb.plane.graph.v1+jsonl
Required parameters: N/A
Optional parameters: N/A
Encoding considerations: binary (UTF-8 text; one RFC 8259 JSON object per 0x0A LF-delimited line).
Security considerations:
  Carries Plane 3 (Causal Knowledge & AST Code Graph). RFC 8259 security
  considerations apply to each JSON record. Consumers MUST enforce bounded
  line sizes, node/edge counts, and traversal depth against DoS and cyclic
  graph exhaustion, and MUST retain TrustTags bitmasks on untrusted graph
  nodes during GraphRAG retrieval.
Interoperability considerations:
  UTF-8 without BOM; deterministic canonical ID ordering for reproducible OCI
  digests. Note: If IANA Expert Review requires avoiding unregistered `+`
  suffixes, register as `application/vnd.ocb.plane.graph.v1.jsonl` (or
  `+json-seq` per RFC 7464).
Published specification:
  OADS-005 (OCB / .mind), https://github.com/HeliosDatabase/open-agent-data-standards/blob/main/rfcs/05-ocb-mind.md
Applications which use this media type:
  OCI v1.1 registries, `mind` CLI, graph/AST engines, and OADS-005 runtimes.
Fragment identifier considerations: N/A
Restrictions on usage: None.
Additional information:
  Deprecated alias names for this type: application/vnd.oads.mind.graph.v1+zstd
  Magic number(s): N/A (UTF-8 JSON lines starting with 0x7B)
  File extension(s): .graph.jsonl
  Macintosh file type code(s): N/A
  Object Identifiers: N/A
Person & email address to contact for further information:
  HeliosDB Research & Engineering <support@heliosdb.com>
Intended usage: COMMON
Author: HeliosDB Research & Engineering <support@heliosdb.com>
Change controller: HeliosDatabase (HeliosDB Research & Engineering) <support@heliosdb.com>
```

### 2.5 `application/vnd.ocb.plane.skills.v1+tar`

```text
Type name: application
Subtype name: vnd.ocb.plane.skills.v1+tar
Required parameters: N/A
Optional parameters: N/A
Encoding considerations: binary (POSIX.1-2001 ustar/PAX tar archive).
Security considerations:
  Carries Plane 4 (Procedural Skills & WASM Tools), including declarative
  `SKILL.md` handbooks (compatible with Agent Skills), ToolDDL schemas, and
  optional WebAssembly (`.wasm`) tool modules. Runtimes MUST verify detached
  OCI v1.1 Referrers signatures before loading skills or WASM bytecode, MUST
  reject path traversal ("Tar Slip") and escaping symlinks, MUST execute WASM
  inside capability-denied, fuel-metered sandboxes (OADS-010 AgentWASM), and
  MUST tag third-party `SKILL.md` instructions with origin TrustTags.
Interoperability considerations:
  Deterministic POSIX.1-2001 PAX tar (sorted paths, zeroed uid/gid/mtime).
  Note: If IANA Expert Review requires avoiding unregistered `+` suffixes,
  register as `application/vnd.ocb.plane.skills.v1.tar`.
Published specification:
  OADS-005 (OCB / .mind), https://github.com/HeliosDatabase/open-agent-data-standards/blob/main/rfcs/05-ocb-mind.md
Applications which use this media type:
  OCI v1.1 registries, `mind` CLI, Agent Skills loaders, WASM runtimes, and OADS-005 engines.
Fragment identifier considerations: N/A
Restrictions on usage: None.
Additional information:
  Deprecated alias names for this type: application/vnd.oads.mind.skills.v1+tar+zstd
  Magic number(s): "ustar" (0x75 0x73 0x74 0x61 0x72) at byte offset 257
  File extension(s): .skills.tar
  Macintosh file type code(s): N/A
  Object Identifiers: N/A
Person & email address to contact for further information:
  HeliosDB Research & Engineering <support@heliosdb.com>
Intended usage: COMMON
Author: HeliosDB Research & Engineering <support@heliosdb.com>
Change controller: HeliosDatabase (HeliosDB Research & Engineering) <support@heliosdb.com>
```

### 2.6 `application/vnd.ocb.plane.merkle.v1+json`

```text
Type name: application
Subtype name: vnd.ocb.plane.merkle.v1+json
Required parameters: N/A
Optional parameters: N/A
Encoding considerations: binary (UTF-8 JSON per RFC 8259; canonicalized per RFC 8785 JCS).
Security considerations:
  Carries Plane 5 (Merkle Replay Ledger), an append-only hash-chained execution
  log binding reasoning steps, parent hashes, bundle_scn snapshots, tool calls,
  Trust-Envelope masks, and output digests. RFC 8259 security considerations
  apply. Verifiers MUST validate the full hash chain from genesis to Merkle
  root and reject tampered or SCN-mismatched bundles. Sensitive trace fields
  SHOULD be salted commitments or protected via ZKE layer encryption.
Interoperability considerations:
  Conforms to RFC 8259 and RFC 8785 (JCS); uses lowercase `sha256:<64-hex>`
  digests compatible with OCI digests and OADS-016 CausalTrace receipts.
Published specification:
  OADS-005 (OCB / .mind), https://github.com/HeliosDatabase/open-agent-data-standards/blob/main/rfcs/05-ocb-mind.md
Applications which use this media type:
  OCI v1.1 registries, `mind` CLI, audit verifiers, CausalTrace (OADS-016)
  replay engines, and OADS-005 runtimes.
Fragment identifier considerations: JSON Pointer (RFC 6901) MAY be used.
Restrictions on usage: None.
Additional information:
  Deprecated alias names for this type: application/vnd.oads.mind.ledger.v1+zstd
  Magic number(s): N/A (UTF-8 JSON starting with 0x7B)
  File extension(s): .merkle.json
  Macintosh file type code(s): N/A
  Object Identifiers: N/A
Person & email address to contact for further information:
  HeliosDB Research & Engineering <support@heliosdb.com>
Intended usage: COMMON
Author: HeliosDB Research & Engineering <support@heliosdb.com>
Change controller: HeliosDatabase (HeliosDB Research & Engineering) <support@heliosdb.com>
```

---

## 3. OCI Image Spec v1.1 Artifact & Referrer Signatures

- **Artifact Manifest:** Uses `schemaVersion: 2`, `mediaType: "application/vnd.oci.image.manifest.v1+json"`, `artifactType: "application/vnd.ocb.mind.config.v1+json"`, and all 5 cognitive plane layers in `layers[]`.
- **Detached Signatures (`subject` Referrers):** Attach Ed25519, Sigstore/Cosign (`application/vnd.dev.sigstore.bundle.v0.3+json`), or Post-Quantum `ML-DSA-65` / Hybrid DSSE envelopes via the OCI v1.1 `subject` field so `.mind` content digests remain immutable.
- **`1 Container = 1 Engine` Runtime Binding:** `.mind` bundles are pure data/skills/ledger artifacts mountable directly by `ghcr.io/heliosdatabase/heliosdb-nano`, `ghcr.io/heliosdatabase/heliosdb-lite`, `ghcr.io/heliosdatabase/heliosdb-full`, or any third-party `oads-tck`-conformant driver.
