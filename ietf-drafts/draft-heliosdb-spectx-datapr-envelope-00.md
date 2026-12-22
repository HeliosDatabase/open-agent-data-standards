---
v: 3
title: "Speculative Transaction Data Pull Request (DataPR) Envelope Format (.dpr.json)"
abbrev: "SpecTX DataPR Envelope"
docname: draft-heliosdb-spectx-datapr-envelope-00
category: info
ipr: trust200902
area: Independent
workgroup: Independent Submission
submissiontype: independent
stand_alone: true
date: 2026-12-22
pi: [toc, sortrefs, symrefs]
keyword:
  - SpecTX
  - DataPR
  - JCS
  - RFC 8785
  - Media Type
  - JSON
  - AI Agents
  - Database Transactions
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
  OADS-001:
    title: "OADS-001: SpecTX (DataPR) -- Speculative Commit, Guarded Proofs & Multi-World RACE Protocol"
    author:
      - org: HeliosDB Research & Engineering
    date: 2026-12
    target: https://github.com/HeliosDatabase/open-agent-data-standards/blob/main/rfcs/01-spectx-datapr.md
  OADS-003:
    title: "OADS-003: TrustTags -- Storage-Kernel Cell-Level Provenance, Taint Lattice & Prompt-Injection Defense Standard"
    author:
      - org: HeliosDB Research & Engineering
    date: 2026-12
    target: https://github.com/HeliosDatabase/open-agent-data-standards/blob/main/rfcs/03-trusttags.md

--- abstract

This Informational document specifies the canonical JSON envelope
format (`.dpr.json`) and Vendor-Tree Media Type
(`application/vnd.spectx.dpr+json`) used by the Speculative
Transaction (`SpecTX` / `DataPR`) protocol to represent
cryptographically signed, human- and CI-reviewable database change
proposals produced by autonomous AI agents. Canonicalization relies
on the JSON Canonicalization Scheme (JCS, RFC 8785) to guarantee
deterministic digest computation and signature verification across
heterogeneous database engines, proxies, and approval platforms.

--- middle

# Introduction

Autonomous AI agents performing database maintenance, billing
reconciliation, and incident remediation often require write access
to operational databases. Granting probabilistic LLM workflows
unrestricted SQL `COMMIT` authority against `main` creates severe
blast-radius hazards. The Speculative Transaction (`SpecTX` /
`DataPR`, {{?OADS-001}}) model resolves this risk by isolating agent
writes inside speculative proposals, evaluating declarative storage
invariants (`GUARD`), and producing a portable, cryptographically
signed proof manifest -- a Data Pull Request (`.dpr.json`) -- before
human reviewers or automated CI policies approve promotion onto
`main`.

For `.dpr.json` manifests to move reliably across database engines,
wire proxies, Git pull-request bots, chat approval cards, and
compliance archives, all producers and verifiers require a single,
unambiguous serialization, canonical digest, and media-type
specification. This document publishes that interoperable envelope
format as an Independent Submission Stream Informational document.

## Conventions and Definitions

The key words "MUST", "MUST NOT", "REQUIRED", "SHALL", "SHALL NOT",
"SHOULD", "SHOULD NOT", "RECOMMENDED", "NOT RECOMMENDED", "MAY", and
"OPTIONAL" in this document are to be interpreted as described in
BCP 14 {{!RFC2119}} {{!RFC8174}} when, and only when, they appear in
all capitals, as shown here.

JSON structures are defined per {{!RFC8259}}, canonicalized using
the JSON Canonicalization Scheme (JCS) ({{!RFC8785}}), and formally
typed using CDDL ({{!RFC8610}}) and ABNF ({{!RFC5234}},
{{!RFC7405}}).

## Change Control and Scope Boundary

This document is submitted via the **Independent Submission Stream**
as an **Informational** specification solely to document the wire
format of `.dpr.json` manifests, their RFC 8785 canonical signing
rules, and the Vendor-Tree Media Type
`application/vnd.spectx.dpr+json` ({{!RFC6838}}).

Normative change control of the full `SpecTX` (`OADS-001`) standard
-- including SQL/DDL syntax (`BEGIN PROPOSAL`, `GUARD`, `PROVE
PROPOSAL`, `RACE`, `PROMOTE`, `REVERT`), proposal state machine,
wire/MCP protocol bindings, and conformance test suite -- remains
exclusively within the open-source `OADS` repository at
`https://github.com/HeliosDatabase/open-agent-data-standards`
({{?OADS-001}}) and any designated open-source foundation governance
(such as the Linux Foundation / Agentic AI Foundation, LF/AAIF).
Accordingly, the Vendor-Tree media type registration in
{{iana-media-type}} explicitly designates `HeliosDatabase` as Change
Controller, avoiding any dual-normative conflict with IETF consensus
streams.

# Data Pull Request Envelope Format (`.dpr.json`)

A `.dpr.json` document is a UTF-8 encoded JSON object ({{!RFC8259}})
describing an isolated database proposal, its base and head snapshot
coordinates, the initiating principal and taint state, summarized
DDL and row deltas, declarative guard verdicts, a canonical digest,
and a cryptographic signature.

## Top-Level Members

`spec` (REQUIRED, String):
: Versioned profile identifier. MUST be `"oads.spectx.dpr/v0.1"`
  for envelopes conforming to this document.

`proposal_id` (REQUIRED, String):
: Globally unique proposal identifier (RECOMMENDED: `prop_`-prefixed
  ULID or UUIDv7).

`name` (REQUIRED, String):
: Human-readable proposal slug.

`engine` (REQUIRED, Object):
: Identifies the producing engine and snapshot coordinates:
  - `provider` (String): Engine or proxy identifier (e.g.,
    `"heliosdb-nano"`, `"spectx-proxy-pg"`).
  - `mode` (String): Branching isolation mode (`"SOFT"`,
    `"ADAPTIVE"`, `"EAGER"`, `"HARD"`, or `"EPHEMERAL"`).
  - `cluster_id` (String, RECOMMENDED): Globally unique logical
    cluster identifier preventing cross-cluster replay.
  - `base_branch` (String): Target branch from which the proposal
    forked (e.g., `"main"`).
  - `base_scn` (Unsigned Integer): Monotonic snapshot SCN at fork.
  - `proposal_head_scn` (Unsigned Integer): Monotonic SCN of the
    proposal's final mutation (`>= base_scn`).

`actor` (REQUIRED, Object):
: Captures attribution and provenance context:
  - `principal` (String): URI or identity of the proposing agent or
    user (e.g., `"agent://billing-reconciler-v2"`).
  - `session_taint_mask` (String, OPTIONAL): 16-bit hexadecimal taint
    mask (`"0x0000"`..`"0xffff"`) per `OADS-003` ({{?OADS-003}}).
  - `reason` (String, OPTIONAL): Human-readable rationale.

`diff_summary` (REQUIRED, Object):
: Summarizes schema and row modifications:
  - `ddl_changes` (Array of Strings): Canonical DDL statements
    executed inside the proposal (empty array when DML-only).
  - `tables` (Array of Objects): Per-table summary containing
    `table` (qualified name), `inserts`, `updates`, `deletes`
    (non-negative integers), and `affected_pk_merkle_root`
    (SHA-256 Merkle root over sorted affected primary-key tuples).
  - `row_diff_sample` (Array of Objects, OPTIONAL): Bounded sample of
    row-level deltas (`table`, `pk`, `op`, optional `before`,
    optional `after`) for human inspection.

`guards` (REQUIRED, Array of Objects):
: Evaluated declarative invariant results, each containing `name`,
  `severity` (`"BLOCK"`, `"REQUIRE_APPROVAL"`, or `"WARN"`),
  `passed` (Boolean), optional `observed` (scalar), and
  `duration_us` (non-negative integer).

`overall_verdict` (REQUIRED, String):
: Aggregate evaluation status: `"PASS_READY_FOR_APPROVAL"`,
  `"PASS_AUTO_PROMOTABLE"`, or `"BLOCKED_GUARD_FAILURE"`. MUST be
  `"BLOCKED_GUARD_FAILURE"` if any guard with `severity: "BLOCK"`
  has `passed: false`.

`canonical_digest` (REQUIRED, String):
: Lowercase SHA-256 digest (`"sha256:<64-hex>"`) computed over the
  RFC 8785 JCS canonicalization of the envelope body as specified in
  {{jcs-signing}}.

`signature` (REQUIRED, Object):
: Producer cryptographic signature over `canonical_digest` containing
  `algorithm` (`"Ed25519"` {{!RFC8032}} or `"ML-DSA-65"`
  {{!FIPS204}}), `key_id` (String), and `sig_b64` (base64url without
  padding or standard base64 per {{!RFC4648}}).

`approvals` (OPTIONAL, Array of Objects):
: Zero or more detached human or CI reviewer signatures binding
  `approver`, `approved_at` (RFC 3339 timestamp {{?RFC3339}}),
  `algorithm`, `key_id`, and `sig_b64` over the exact
  `canonical_digest`.

## Formal Schema (CDDL and ABNF)

The following CDDL ({{!RFC8610}}) specifies the `.dpr.json` JSON
object schema:

~~~ cddl
dpr-envelope = {
  spec: "oads.spectx.dpr/v0.1",
  proposal_id: tstr .size (1..128),
  name: tstr .size (1..128),
  engine: {
    provider: tstr,
    mode: "SOFT" / "ADAPTIVE" / "EAGER" / "HARD" / "EPHEMERAL",
    ? cluster_id: tstr,
    base_branch: tstr,
    base_scn: uint,
    proposal_head_scn: uint
  },
  actor: {
    principal: tstr,
    ? session_taint_mask: tstr .regexp "^0x[0-9a-fA-F]{4}$",
    ? reason: tstr
  },
  diff_summary: {
    ddl_changes: [* tstr],
    tables: [* table-diff-entry],
    ? row_diff_sample: [* row-diff-item]
  },
  guards: [* guard-result],
  overall_verdict: "PASS_READY_FOR_APPROVAL"
                 / "PASS_AUTO_PROMOTABLE"
                 / "BLOCKED_GUARD_FAILURE",
  canonical_digest: sha256-str,
  signature: sig-block,
  ? approvals: [* approval-block]
}

table-diff-entry = {
  table: tstr,
  inserts: uint,
  updates: uint,
  deletes: uint,
  affected_pk_merkle_root: sha256-str
}

row-diff-item = {
  table: tstr,
  pk: { + tstr => any },
  op: "INSERT" / "UPDATE" / "DELETE",
  ? before: { * tstr => any },
  ? after: { * tstr => any }
}

guard-result = {
  name: tstr,
  severity: "BLOCK" / "REQUIRE_APPROVAL" / "WARN",
  passed: bool,
  ? observed: int / float / bool / tstr,
  duration_us: uint
}

sig-block = {
  algorithm: "Ed25519" / "ML-DSA-65",
  key_id: tstr,
  sig_b64: tstr
}

approval-block = {
  approver: tstr,
  approved_at: tstr,
  algorithm: "Ed25519" / "ML-DSA-65",
  key_id: tstr,
  sig_b64: tstr
}

sha256-str = tstr .regexp "^sha256:[0-9a-f]{64}$"
~~~
{: #fig-cddl title="CDDL Schema for .dpr.json Envelopes" sourcecode-markers="true"}

The following ABNF ({{!RFC5234}}, {{!RFC7405}}) specifies canonical
digest strings and domain-separated signature preimages:

~~~ abnf
sha256-digest   = %s"sha256:" 64HEXDIG-LC
HEXDIG-LC       = DIGIT / %x61-66
sig-preimage    = %s"oads.spectx.dpr.v0.1:" sha256-digest
approv-preimage = %s"oads.spectx.dpr.v0.1:approve:" sha256-digest
~~~
{: #fig-abnf title="ABNF for Canonical Digest and Signature Preimages" sourcecode-markers="true"}

## Example `.dpr.json` Envelope

Long digest strings below use single-backslash line wrapping per
{{?RFC8792}}:

~~~ json
=============== NOTE: '\' line wrapping per RFC 8792 ================
{
  "spec": "oads.spectx.dpr/v0.1",
  "proposal_id": "prop_01JFQ7X9K2M4R8T1W3Y5Z7",
  "name": "fix_stale_invoices",
  "engine": {
    "provider": "heliosdb-nano",
    "mode": "ADAPTIVE",
    "cluster_id": "prod-billing-eu-01",
    "base_branch": "main",
    "base_scn": 18492031,
    "proposal_head_scn": 18492044
  },
  "actor": {
    "principal": "agent://billing-reconciler-v2",
    "session_taint_mask": "0x0001",
    "reason": "Reconcile duplicate Q4 webhook retries"
  },
  "diff_summary": {
    "ddl_changes": [],
    "tables": [
      {
        "table": "public.invoices",
        "inserts": 0,
        "updates": 14,
        "deletes": 0,
        "affected_pk_merkle_root": "sha256:9f84c102ab34cd56ef789012\
34567890abcdef1234567890abcdef123456e20a"
      }
    ],
    "row_diff_sample": [
      {
        "table": "public.invoices",
        "pk": {"id": "inv_9921"},
        "op": "UPDATE",
        "before": {"status": "open", "amount_cents": 4900},
        "after": {"status": "void_duplicate", "amount_cents": 4900}
      }
    ]
  },
  "guards": [
    {
      "name": "NO_DDL_DROP",
      "severity": "BLOCK",
      "passed": true,
      "duration_us": 12
    },
    {
      "name": "MAX_ROWS_AFFECTED(500)",
      "severity": "BLOCK",
      "passed": true,
      "observed": 14,
      "duration_us": 41
    }
  ],
  "overall_verdict": "PASS_READY_FOR_APPROVAL",
  "canonical_digest": "sha256:c7a2e411223344556677889900aabbccddeef\
f001122334455667788990091d8",
  "signature": {
    "algorithm": "Ed25519",
    "key_id": "org-spectx-ed25519-01",
    "sig_b64": "MEUCIQDx9kL2mN4pQ6rS8tU0vW2xY4zA6bC8dE0fG2hI4jK6lQ=="
  }
}
~~~
{: #fig-example title="Example Signed .dpr.json Envelope"}

# Canonicalization, Digest, and Verification Procedure {#jcs-signing}

To prevent parser differentials and guarantee byte-identical digests
across programming languages, producers and verifiers MUST execute
the following deterministic procedure:

1. **Strict JSON Parsing:** Parse the UTF-8 document strictly per
   {{!RFC8259}}. Verifiers MUST reject documents containing duplicate
   object member names, lone UTF-16 surrogates, or non-finite
   numeric representations.
2. **Envelope Projection:** Remove the top-level `canonical_digest`,
   `signature`, and `approvals` members from a copy of the parsed
   object.
3. **JCS Canonicalization:** Serialize the projected object to a
   canonical UTF-8 byte sequence strictly in accordance with
   {{!RFC8785}} (JSON Canonicalization Scheme).
4. **Digest Verification:** Compute SHA-256 ({{!RFC6234}}) over the
   JCS UTF-8 byte sequence, encode as lowercase hexadecimal prefixed
   with `"sha256:"`, and verify exact equality with
   `canonical_digest`.
5. **Producer Signature Verification:** Construct the ASCII byte
   sequence `sig-preimage` (`"oads.spectx.dpr.v0.1:" ||
   canonical_digest`) and verify `signature.sig_b64` under the
   trusted public key identified by `signature.key_id` using
   `Ed25519` ({{!RFC8032}}) or `ML-DSA-65` ({{!FIPS204}}).
6. **Approval Verification (when required):** For each entry in
   `approvals`, construct `approv-preimage`
   (`"oads.spectx.dpr.v0.1:approve:" || canonical_digest`) and verify
   each reviewer signature against organizational approval policy.

# Security Considerations

## Guard Time-of-Check to Time-of-Use (TOCTOU)

A `.dpr.json` envelope attests to guard evaluation at
`(base_scn, proposal_head_scn)`. Concurrent transactions committed on
`base_branch` after `PROVE` may invalidate table-level invariants
before `PROMOTE`. Promoting engines MUST NOT treat a valid
`.dpr.json` signature as a bypass of post-rebase invariant checks;
all `BLOCK` guards MUST be re-evaluated atomically after rebasing
onto the target head SCN prior to final commit.

## Proposal Swap and Replay Attacks

If a compromised agent mutates a proposal after human review,
`proposal_head_scn` and `affected_pk_merkle_root` change,
invalidating `canonical_digest` and every detached approval
signature. Binding `cluster_id`, `proposal_id`, `base_branch`,
`base_scn`, and `proposal_head_scn` inside the JCS-signed payload
defeats swap and cross-environment replay attacks.

## JSON Parser Differentials

Inconsistent handling of duplicate keys, integer precision beyond
IEEE-754 safe integer limits (`2^53 - 1`), or Unicode normalization
can cause a verifier and a promotion engine to interpret a manifest
differently. Implementations MUST enforce strict duplicate-key
rejection and {{!RFC8785}} JCS serialization. Implementations SHOULD
encode 64-bit SCNs exceeding `2^53 - 1` or arbitrary-precision
monetary fields safely according to {{!RFC8785}} interoperability
guidance.

## Sensitive Data Exposure in `row_diff_sample`

Data Pull Request envelopes are frequently uploaded to issue
trackers, CI artifacts, or chat platforms. When `session_taint_mask`
indicates PII, financial, health, or credential sensitivity
({{?OADS-003}}), producers SHOULD redact or omit `row_diff_sample`
values and rely on hashed `affected_pk_merkle_root` summaries to
prevent unintended data disclosure.

## Denial of Service via Oversized Diffs

Producers MUST bound `row_diff_sample` size and summarize bulk
changes via `tables` counters and `affected_pk_merkle_root` so
verifiers and CI runners are protected from memory exhaustion.

# IANA Considerations

## Vendor-Tree Media Type Registration {#iana-media-type}

IANA is requested to register the following Vendor-Tree Media Type in
the "Media Types" registry in accordance with {{!RFC6838}} and
{{!RFC6839}}:

| Parameter | Value |
|---|---|
| Type name | `application` |
| Subtype name | `vnd.spectx.dpr+json` |
| Required parameters | N/A |
| Optional parameters | `profile` (URI identifying extension profile) |
| Encoding considerations | binary (UTF-8 encoded JSON per RFC 8259 / RFC 8785) |
| Security considerations | See Security Considerations of this document |
| Interoperability considerations | Canonicalized via RFC 8785 JCS; duplicate keys forbidden |
| Published specification | This document and `OADS-001` (`SpecTX`) |
| Applications that use this media type | Databases, SQL/MCP proxies, CI/CD Data PR review bots, compliance archives |
| Fragment identifier considerations | Same as `application/json` (RFC 8259) |
| Additional information (File extension) | `.dpr.json` |
| Person & email address to contact | HeliosDB Research & Engineering `<support@heliosdb.com>` |
| Intended usage | COMMON |
| Change controller | HeliosDatabase `<support@heliosdb.com>` |
{: #tbl-iana-mt title="IANA Vendor-Tree Media Type Registration Template"}

--- back

# Acknowledgments

The authors thank the open-source database, CI/CD, and AI-safety
engineering communities for feedback on reviewable speculative data
changes and canonical JSON proof formats.
