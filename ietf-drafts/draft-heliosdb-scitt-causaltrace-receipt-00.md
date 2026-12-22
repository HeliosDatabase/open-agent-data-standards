---
v: 3
title: "State-Bound Temporal Coordinates and Post-Quantum Decision Receipts for SCITT"
abbrev: "SCITT CausalTrace Receipts"
docname: draft-heliosdb-scitt-causaltrace-receipt-00
category: std
ipr: trust200902
area: Security
workgroup: SCITT
submissiontype: IETF
stand_alone: true
date: 2026-12-22
pi: [toc, sortrefs, symrefs]
keyword:
  - SCITT
  - COSE
  - CBOR
  - CDDL
  - Post-Quantum
  - ML-DSA
  - Ed25519
  - Decision Receipt
  - Auditability
author:
  - name: HeliosDB Research & Engineering
    org: HeliosDatabase
    email: support@heliosdb.com

normative:
  FIPS204:
    title: "Module-Lattice-Based Digital Signature Standard"
    author:
      - org: National Institute of Standards and Technology (NIST)
    seriesinfo:
      FIPS: "204"
    date: 2024-08
    target: https://doi.org/10.6028/NIST.FIPS.204

informative:
  OADS-016:
    title: "OADS-016: CausalTrace (AFRP) -- State-Bound OpenTelemetry Temporal Replay & Post-Quantum Decision Receipts"
    author:
      - org: HeliosDB Research & Engineering
    date: 2026-12
    target: https://github.com/HeliosDatabase/open-agent-data-standards/blob/main/rfcs/16-causaltrace.md
  I-D.ietf-scitt-architecture:
    title: "An Architecture for Trustworthy and Transparent Digital Supply Chains"
    author:
      - name: Henk Birkholz
      - name: Antoine Delignat-Lavaud
      - name: Cedric Fournet
      - name: Jon Geater
      - name: Orie Steele
    date: 2025
    target: https://datatracker.ietf.org/doc/draft-ietf-scitt-architecture/
  I-D.ietf-cose-dilithium:
    title: "ML-DSA for JOSE and COSE"
    author:
      - name: Michael Prorock
      - name: Orie Steele
      - name: Rafael Misoczki
      - name: Michael Osborne
      - name: Christine Cloostermans
    date: 2025
    target: https://datatracker.ietf.org/doc/draft-ietf-cose-dilithium/

--- abstract

This document specifies a COSE/CBOR Signed Statement and Receipt
envelope format (`application/causaltrace-receipt+cbor`) that
cryptographically binds a compact 32-byte immutable database temporal
coordinate (`branch`, `scn`, `state_root`), a query result Merkle
root, and an active Row-Level Security (RLS) policy digest to an
`ML-DSA` or `Ed25519` (or hybrid dual-algorithm) digital signature.
The envelope is designed for direct registration in IETF Supply Chain
Integrity, Transparency, and Trust (SCITT) Transparency Services,
enabling long-lived, quantum-resistant non-repudiation and
deterministic audit verification of AI-agent and automated system
decisions.

--- middle

# Introduction

Modern observability and telemetry pipelines record the textual
inputs and outputs of autonomous software agents, but omit a
cryptographically verifiable binding to the exact mutable database
state and authorization policy under which each decision occurred.
In regulated financial, healthcare, and public-sector deployments --
where audit records must remain verifiable for seven to ten years --
unsigned JSON logs fail both non-repudiation requirements and
long-horizon post-quantum threat models ("harvest now, forge later").

The IETF Supply Chain Integrity, Transparency, and Trust (SCITT)
architecture ({{?I-D.ietf-scitt-architecture}}) defines an
interoperable framework for registering COSE Signed Statements
({{!RFC9052}}) in append-only Transparency Services and issuing
independently verifiable Receipts. This document defines a compact,
deterministic CBOR ({{!RFC8949}}) and CDDL ({{!RFC8610}}) envelope
tailored for state-bound decision receipts:

1. A fixed-length **32-byte `CausalCoord`** binary encoding
   identifying `(branch, scn, state_root)` with cluster fingerprint
   and metadata flags.
2. A **COSE Signed Statement** (`COSE_Sign1` for single-algorithm
   `Ed25519` or `ML-DSA-65`; `COSE_Sign` for hybrid
   `Ed25519 + ML-DSA-65`) binding pre/post `CausalCoord` values,
   step hash-chain links, result Merkle roots, and the active
   `rls_policy_hash`.
3. **COSE Header Parameters** (`causal-coord` and `rls-policy-hash`)
   and **Media Type** (`application/causaltrace-receipt+cbor`)
   enabling SCITT Transparency Services and verifiers to index,
   anchor, and verify decision receipts offline.

## Conventions and Definitions

The key words "MUST", "MUST NOT", "REQUIRED", "SHALL", "SHALL NOT",
"SHOULD", "SHOULD NOT", "RECOMMENDED", "NOT RECOMMENDED", "MAY", and
"OPTIONAL" in this document are to be interpreted as described in
BCP 14 {{!RFC2119}} {{!RFC8174}} when, and only when, they appear in
all capitals, as shown here.

Binary structures are described in big-endian (network) byte order.
CBOR data models are specified in CDDL ({{!RFC8610}}) and MUST follow
the Core Deterministic Encoding Requirements of {{!RFC8949}},
Section 4.2.

## Change Control and Scope Boundary

This document specifies ONLY the COSE/CBOR/CDDL receipt envelope,
the 32-byte `CausalCoord` binary format, SCITT Transparency Service
integration, and IANA Media Type and COSE Header Parameter
registrations.

The broader `CausalTrace` (`OADS-016`) specification -- including
OpenTelemetry span semantic conventions (`oads.causal.*`), W3C
`tracestate` propagation, SQL time-travel replay DDL
(`FORK REPLAY BRANCH`), wire-frame capture harnesses, and conformance
test suites -- remains maintained at
`https://github.com/HeliosDatabase/open-agent-data-standards`
({{?OADS-016}}), avoiding dual-normative authority conflicts with
open-source or foundation governance (such as LF/AAIF).

# The 32-Byte Immutable Storage Coordinate (`CausalCoord`)

A `CausalCoord` is an exact 32-byte (256-bit) big-endian binary value
uniquely identifying an immutable database state snapshot.

~~~
 0                   1                   2                   3
 0 1 2 3 4 5 6 7 8 9 0 1 2 3 4 5 6 7 8 9 0 1 2 3 4 5 6 7 8 9 0 1
+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
| Ver |       Engine Kind       |             Flags             |
+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
|                      Cluster Fingerprint                      |
+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
|                                                               |
+                        Branch ID (64b)                        +
|                                                               |
+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
|                                                               |
+                   System Change Number (64b)                  +
|                                                               |
+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
|                                                               |
+                   State Root Prefix (64b)                     +
|                                                               |
+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
~~~
{: #fig-coord-layout title="32-Byte CausalCoord Binary Wire Layout"}

The fields of `CausalCoord` are defined as follows:

`Ver` (4 bits, offset 0..3):
: Format version. MUST be `0x1` (`0001b`) for this specification.

`Engine Kind` (12 bits, offset 4..15):
: Identifies the originating storage or proxy coordinate family
  (`0x000` unspecified/generic, `0x001`..`0x006` reserved for
  OADS-016 engine profiles {{?OADS-016}}).

`Flags` (16 bits, bytes 2..3):
: Bitmask of coordinate attributes:
  - Bit 0 (`0x0001`): `EPHEMERAL_BRANCH` (state on an isolated
    non-main speculative or replay branch).
  - Bit 1 (`0x0002`): `PQ_SIGNED` (receipt carries a NIST FIPS 204
    `ML-DSA` signature).
  - Bit 2 (`0x0004`): `ZKE_SCOPE` (underlying records protected by
    zero-knowledge / tenant-held encryption keys).
  - Bits 3-15: Reserved; MUST be set to zero by emitters and ignored
    by verifiers.

`Cluster Fingerprint` (32 bits, bytes 4..7):
: Truncated 4-byte SHA-256 fingerprint of the originating logical
  cluster or database authority identifier.

`Branch ID` (`branch`, 64-bit unsigned integer, bytes 8..15):
: Immutable 64-bit branch identifier within the cluster.

`System Change Number` (`scn`, 64-bit unsigned integer, bytes 16..23):
: Monotonic MVCC System Change Number, transaction sequence number,
  or Log Sequence Number (LSN) representing the exact snapshot point.

`State Root Prefix` (`state_root`, 64 bits, bytes 24..31):
: First 8 bytes of the 32-byte cryptographic Merkle state root of
  `(branch, scn)`. When the full 32-byte `state_root_full` is
  present in the CBOR receipt payload, its first 8 bytes MUST match
  this field bit-for-bit.

# COSE Envelope and CBOR Receipt Specification

## COSE Structure and Signature Algorithms

A CausalTrace Decision Receipt is encoded as either:

- **`COSE_Sign1`** (CBOR Tag `18`, {{!RFC9052}}) when signed by a
  single algorithm: `EdDSA` (`Ed25519`, COSE alg `-8` per
  {{!RFC8032}} and {{!RFC9053}}) OR `ML-DSA-65` ({{!FIPS204}},
  COSE algorithm registered via {{?I-D.ietf-cose-dilithium}}).
- **`COSE_Sign`** (CBOR Tag `98`, {{!RFC9052}}) when signed using a
  **hybrid transition profile** carrying two `COSE_Signature`
  structures over the identical detached/embedded payload: one
  `Ed25519` signature and one `ML-DSA-65` signature.

When the `PQ_SIGNED` flag (`0x0002`) is set in `post_coord`, the
envelope MUST include a valid `ML-DSA-65` signature (either via
`COSE_Sign1` or inside `COSE_Sign`).

## Protected and Unprotected Header Parameters

The COSE protected header map MUST include:

- `1` (`alg`): Signature algorithm identifier (on `COSE_Sign1`, or
  inside each `COSE_Signature` protected header on `COSE_Sign`).
- `3` (`content type`): `"application/causaltrace-receipt+cbor"`.
- `4` (`kid`): Verification key identifier (`bstr`).
- `TBD1` (`causal-coord`): The 32-byte `CausalCoord` (`post_coord`)
  enabling SCITT Transparency Services and verifiers to index and
  validate coordinate bindings directly from the protected header.
- `TBD2` (`rls-policy-hash`): The 32-byte cryptographic hash of the
  active RLS / authorization policy in effect during the decision.

The COSE unprotected header map MAY carry SCITT Transparency Service
receipts (inclusion proofs anchored in an append-only Merkle tree
per {{?I-D.ietf-scitt-architecture}} and {{?RFC9162}}).

## Formal CDDL Definition

The following CDDL ({{!RFC8610}}) specifies the complete
`CausalTrace` COSE envelope and CBOR receipt payload:

~~~ cddl
causaltrace-envelope =
  #6.18(causaltrace-sign1) / #6.98(causaltrace-hybrid-sign)

causaltrace-sign1 = [
  protected: bstr .cbor causaltrace-protected-hdr,
  unprotected: causaltrace-unprotected-hdr,
  payload: bstr .cbor causaltrace-payload,
  signature: bstr
]

causaltrace-hybrid-sign = [
  protected: bstr .cbor causaltrace-body-protected-hdr,
  unprotected: causaltrace-unprotected-hdr,
  payload: bstr .cbor causaltrace-payload,
  signatures: [2* cose-signature]
]

cose-signature = [
  protected: bstr .cbor {
    1 => int,                 ; EdDSA (-8) or ML-DSA-65
    4 => bstr                 ; kid
  },
  unprotected: { * label => any },
  signature: bstr
]

causaltrace-protected-hdr = {
  1 => int,                   ; alg: EdDSA (-8) or ML-DSA-65
  3 => "application/causaltrace-receipt+cbor",
  4 => bstr,                  ; kid
  TBD1 => causal-coord,       ; post_coord (32 bytes)
  TBD2 => bytes32,            ; rls_policy_hash (32 bytes)
  ? 395 => cwt-claims-map,    ; CWT Issuer/Subject (SCITT)
  * label => any
}

causaltrace-body-protected-hdr = {
  3 => "application/causaltrace-receipt+cbor",
  TBD1 => causal-coord,
  TBD2 => bytes32,
  ? 395 => cwt-claims-map,
  * label => any
}

causaltrace-unprotected-hdr = {
  ? 394 => [+ bstr],          ; SCITT Transparency Receipts
  * label => any
}

cwt-claims-map = {
  1 => tstr,                  ; iss (Issuer URI)
  ? 2 => tstr,                ; sub (Agent / Workload ID)
  * int => any
}

causaltrace-payload = {
  1 => uint .eq 1,            ; receipt_version = 1
  2 => bstr .size 16,         ; trace_id (128-bit OTel TraceID)
  3 => bstr .size 8,          ; span_id (64-bit OTel SpanID)
  4 => uint,                  ; step_index (0-based monotonic)
  5 => causal-coord,          ; pre_coord (32 bytes)
  6 => causal-coord,          ; post_coord (32 bytes)
  7 => bytes32,               ; prev_receipt_hash (0^32 at step 0)
  8 => bytes32,               ; query_ast_hash (SHA-256 / BLAKE3)
  9 => bytes32,               ; result_merkle_root
  10 => bytes32,              ; rls_policy_hash
  11 => uint,                 ; timestamp_utc_ns
  ? 12 => bytes32,            ; state_root_full (optional 32B root)
  ? 13 => bytes32,            ; model_attestation digest
  ? 14 => uint,               ; hash_alg_id (1=SHA-256, 2=BLAKE3)
  * int => any
}

causal-coord = bstr .size 32
bytes32      = bstr .size 32
label        = int / tstr
~~~
{: #fig-cddl title="CDDL Schema for CausalTrace COSE Envelope and Receipt Payload" sourcecode-markers="true"}

## CBOR Diagnostic Notation Example

~~~ cbor-diag
18([
  / protected header (deterministic CBOR) /
  << {
    1: -8,
    3: "application/causaltrace-receipt+cbor",
    4: h'6b65792d323032362d3031',
    TBD1: h'10010002a1b2c3d40000000000000001
            0000000002ed49d39f3a1c7e11223344',
    TBD2: h'4e07408562bedb8b60ce05c1decfe3ad
            16b72230967de01f640b7e4729b49fce'
  } >>,
  / unprotected header (optional SCITT inclusion receipts) /
  {},
  / deterministic CBOR payload /
  << {
    1: 1,
    2: h'4bf92f3577b34da6a3ce929d0e0e4736',
    3: h'00f067aa0ba902b7',
    4: 14,
    5: h'10010002a1b2c3d40000000000000001
         0000000002ed49d28a114f00ccdd0011',
    6: h'10010002a1b2c3d40000000000000001
         0000000002ed49d39f3a1c7e11223344',
    7: h'9f86d081884c7d659a2feaa0c55ad015
         a3bf4f1b2b0b822cd15d6c15b0f00a08',
    8: h'2c26b46b68ffc68ff99b453c1d304134
         13422d706483bfa0f98a5e886266e7ae',
    9: h'f5ca38f748a1d6eaf726b8a42fb575c3
         c71f1864a8143301782de13da2d9202b',
    10: h'4e07408562bedb8b60ce05c1decfe3ad
          16b72230967de01f640b7e4729b49fce',
    11: 1797931200000000000
  } >>,
  / signature bytes (64B Ed25519 or 3309B ML-DSA-65) /
  h'a41b...9f02'
])
~~~
{: #fig-cbor-diag title="Illustrative CBOR Diagnostic Notation of a CausalTrace Receipt"}

# SCITT Registration and Offline Verification

To register a decision receipt with a SCITT Transparency Service
({{?I-D.ietf-scitt-architecture}}), the Issuer submits the complete
`causaltrace-envelope` as a SCITT Signed Statement. The Transparency
Service verifies the Issuer's COSE signature(s) and Registration
Policy, appends the statement to its verifiable append-only log, and
returns a countersigned SCITT Receipt (inclusion proof) that MAY be
attached in unprotected header `394`.

An offline verifier validating a receipt chain `R[0]..R[k]` MUST:

1. Verify that every CBOR structure conforms to Core Deterministic
   Encoding ({{!RFC8949}}, Section 4.2) and validates against
   {{fig-cddl}}.
2. Verify that protected header `TBD1` (`causal-coord`) equals
   payload field `6` (`post_coord`), and protected header `TBD2`
   (`rls-policy-hash`) equals payload field `10` (`rls_policy_hash`).
3. If payload field `12` (`state_root_full`) is present, verify that
   its first 8 bytes equal bytes 24..31 of `post_coord`.
4. Verify all COSE signatures over the `Sig_structure` ({{!RFC9052}})
   using trusted Issuer verification keys. If `PQ_SIGNED` is set or
   local policy mandates post-quantum assurance, an `ML-DSA-65`
   signature MUST verify successfully.
5. Verify step hash-chain continuity: for `step_index == 0`,
   `prev_receipt_hash` MUST be 32 zero bytes; for `step_index > 0`,
   `prev_receipt_hash` MUST equal the digest of the prior receipt
   envelope `R[step_index - 1]` and `R[i].pre_coord.scn >= R[i-1].post_coord.scn`
   within the same branch.
6. When a SCITT Transparency Receipt is attached, verify the
   Transparency Service signature and Merkle inclusion proof
   ({{?I-D.ietf-scitt-architecture}}, {{?RFC9162}}).

# Security Considerations

## Post-Quantum Non-Repudiation and Hybrid Downgrade Prevention

Long-retention regulatory audit logs (7-10+ years) are exposed to
future cryptographically relevant quantum computers capable of
forging classical `Ed25519` signatures retroactively. Deployments
requiring multi-year non-repudiation SHOULD adopt `ML-DSA-65`
({{!FIPS204}}) or the hybrid `COSE_Sign` profile combining `Ed25519`
and `ML-DSA-65`. To prevent hybrid-stripping downgrade attacks,
verifiers enforcing post-quantum policy MUST reject envelopes lacking
a valid `ML-DSA-65` signature even if a classical `Ed25519` signature
verifies.

## Equivocation and Selective Step Omission

A compromised emitter might attempt to omit an embarrassing decision
step from an exported trace. Linking every step via
`prev_receipt_hash` and anchoring receipts into an external SCITT
Transparency Service prevents silent deletion or post-hoc reordering
of decision steps.

## RLS Policy Substitution Attacks

If an auditor verifies only a query and result hash without binding
the active authorization policy, a misconfigured or tampered engine
could return filtered or widened rows under an altered RLS predicate.
Binding `rls_policy_hash` directly into both the COSE protected
header (`TBD2`) and signed payload (`10`) cryptographically proves
which policy governed row visibility at `(branch, scn)`.

## CBOR Malleability and Signature Verification

Non-canonical CBOR encodings could cause identical logical payloads
to produce differing `prev_receipt_hash` values across verifiers.
Requiring Core Deterministic Encoding ({{!RFC8949}}, Section 4.2)
eliminates encoding ambiguity.

## Privacy and Transparency Log Confidentiality

SCITT Transparency Services are frequently readable by auditors or
third parties. Because `causaltrace-payload` records only fixed-size
cryptographic digests (`query_ast_hash`, `result_merkle_root`,
`rls_policy_hash`) and opaque numeric coordinates (`branch`, `scn`),
raw customer PII and proprietary query text are never exposed inside
the signed receipt envelope.

# IANA Considerations

## Media Type Registration

IANA is requested to register the following Media Type in the
"Media Types" registry ({{!RFC6838}}, {{!RFC6839}}):

| Parameter | Value |
|---|---|
| Type name | `application` |
| Subtype name | `causaltrace-receipt+cbor` |
| Required parameters | N/A |
| Optional parameters | N/A |
| Encoding considerations | binary (Deterministic CBOR / COSE) |
| Security considerations | See Security Considerations of this document |
| Interoperability considerations | Uses COSE Tags 18/98 and RFC 8949 deterministic encoding |
| Published specification | This document |
| Applications that use this media type | Databases, SCITT transparency services, AI audit and replay engines |
| Fragment identifier considerations | N/A |
| Additional information (File extension) | `.ctrc` |
| Person & email address to contact | HeliosDB Research & Engineering `<support@heliosdb.com>` |
| Intended usage | COMMON |
| Change controller | IETF |
{: #tbl-iana-mt title="IANA Media Type Registration Template"}

## COSE Header Parameters Registration

IANA is requested to register the following two entries in the
"COSE Header Parameters" registry established by {{!RFC9052}} and
maintained at `https://www.iana.org/assignments/cose`:

| Name | Label | Value Type | Value Registry | Description | Reference |
|---|---|---|---|---|---|
| `causal-coord` | TBD1 | bstr | N/A | 32-byte immutable storage temporal coordinate | This document |
| `rls-policy-hash` | TBD2 | bstr | N/A | 32-byte digest of active RLS authorization policy | This document |
{: #tbl-iana-cose title="IANA COSE Header Parameters Registry Entries"}

--- back

# Acknowledgments

The authors thank the SCITT and COSE Working Groups for advancing
interoperable transparency architectures and post-quantum COSE
signature profiles.
