---
v: 3
title: "The Trust-Envelope HTTP Header Field for Monotonic Data-Provenance and Taint Signaling"
abbrev: "HTTP Trust-Envelope Header"
docname: draft-heliosdb-http-trust-envelope-00
category: std
ipr: trust200902
area: Web and Internet Transport
workgroup: HTTP
submissiontype: IETF
stand_alone: true
date: 2026-12-22
pi: [toc, sortrefs, symrefs]
keyword:
  - HTTP
  - Structured Fields
  - Data Provenance
  - Taint Tracking
  - Information Flow Control
  - Prompt Injection
  - MCP
author:
  - name: HeliosDB Research & Engineering
    org: HeliosDatabase
    email: support@heliosdb.com

informative:
  OADS-003:
    title: "OADS-003: TrustTags -- Storage-Kernel Cell-Level Provenance, Taint Lattice & Prompt-Injection Defense Standard"
    author:
      - org: HeliosDB Research & Engineering
    date: 2026-12
    target: https://github.com/HeliosDatabase/open-agent-data-standards/blob/main/rfcs/03-trusttags.md
  OADS-001:
    title: "OADS-001: SpecTX (DataPR) -- Speculative Commit, Guarded Proofs & Multi-World RACE Protocol"
    author:
      - org: HeliosDB Research & Engineering
    date: 2026-12
    target: https://github.com/HeliosDatabase/open-agent-data-standards/blob/main/rfcs/01-spectx-datapr.md
  OWASP-LLM01:
    title: "OWASP Top 10 for Large Language Model Applications: LLM01 Prompt Injection"
    author:
      - org: OWASP Foundation
    date: 2025
    target: https://genai.owasp.org/llmrisk/llm01-prompt-injection/

--- abstract

This document specifies the `Trust-Envelope` HTTP Structured Field
Header, a compact wire mechanism for propagating monotonic
data-provenance, sensitivity classification, and execution-control
taint metadata across HTTP and Model Context Protocol (MCP)
boundaries. By representing a 16-bit provenance and taint bitmask,
symbolic capability tags, source origin reference, policy epoch, and
cryptographic integrity digest in a Structured Field Dictionary,
`Trust-Envelope` enables gateways, databases, retrieval services,
and agent runtimes to enforce deterministic information-flow gates
against indirect prompt injection and unauthorized data exfiltration.

--- middle

# Introduction

Autonomous software agents routinely combine data retrieved from
internal operational stores with untrusted external content (such as
inbound support tickets, scraped web documents, or third-party
webhooks) before invoking state-mutating APIs or outbound messaging
tools. When untrusted data and private records are serialized into
plain HTTP responses or retrieval payloads without wire-level
provenance metadata, downstream intermediaries and tool gateways
cannot distinguish trusted system instructions from untrusted content
that may carry indirect prompt-injection payloads ({{?OWASP-LLM01}}).

Information-Flow Control (IFC) mitigates this vulnerability by
attaching provenance and capability-denial labels to data and
propagating them monotonically across computational boundaries.
However, when data traverses HTTP APIs, retrieval gateways, and
HTTP-transported Model Context Protocol (MCP) servers, no standard
HTTP header field exists to convey cryptographically bound,
monotonically composable taint state.

This document defines the `Trust-Envelope` HTTP header field as a
Structured Field Dictionary ({{!RFC9651}}) over HTTP ({{!RFC9110}}).
The header carries five interoperable dictionary members (`mask`,
`tags`, `origin`, `policy`, and `digest`) and defines mandatory
monotonic join-semilattice merge rules so that taint and sensitivity
markers can only accumulate, never silently dilute, across hops.

## Conventions and Definitions

The key words "MUST", "MUST NOT", "REQUIRED", "SHALL", "SHALL NOT",
"SHOULD", "SHOULD NOT", "RECOMMENDED", "NOT RECOMMENDED", "MAY", and
"OPTIONAL" in this document are to be interpreted as described in
BCP 14 {{!RFC2119}} {{!RFC8174}} when, and only when, they appear in
all capitals, as shown here.

This specification uses the Structured Field data types Dictionary,
Inner List, Integer, Token, String, Byte Sequence, and Parameters
defined in {{!RFC9651}}, and the Augmented Backus-Naur Form (ABNF)
notation defined in {{!RFC5234}} with case-sensitive string support
from {{!RFC7405}}.

The following terms are used throughout this document:

Origin Gateway / Policy Enforcement Point (PEP):
: An HTTP origin server, database HTTP gateway, or MCP reverse proxy
  that assigns, merges, signs, or verifies `Trust-Envelope` headers
  against an active security policy.

Session Watermark:
: An authoritative server-side 16-bit bitmask accumulated across all
  reads delivered within an authenticated session or workflow context.

Monotonic Join:
: The binary join-semilattice operation that merges two taint bitmasks
  such that untrusted origin, sensitivity, and capability-denial bits
  are unioned while trusted integrity bits are intersected and cleared
  upon contact with any untrusted source.

## Change Control and Scope Boundary

This document specifies ONLY the thin HTTP wire interoperability
profile: the `Trust-Envelope` HTTP Structured Field syntax, its
dictionary members, monotonic HTTP/MCP merge rules, failure behavior,
and IANA HTTP Field Name registration.

The full storage-kernel provenance architecture -- including inline
2-byte cell storage layouts, SQL/DDL taint policies, relational and
vector/graph operator propagation semantics, deterministic sanitizer
registries, and the black-box conformance test suite -- is defined in
the open-source `OADS-003` (`TrustTags`) specification maintained at
`https://github.com/HeliosDatabase/open-agent-data-standards`
({{?OADS-003}}). Separating this thin wire specification from the
broader agent-data standard avoids dual-normative authority conflicts
between the IETF and open-source or foundation governance bodies
(such as the Linux Foundation / Agentic AI Foundation).

# Field Naming and Transition from Pre-Standard Aliases

In strict compliance with {{!RFC6648}}, this specification registers
the unprefixed HTTP field name `Trust-Envelope`. Implementations
producing standards-compliant HTTP messages MUST emit `Trust-Envelope`
and MUST NOT emit `X-Trust-Envelope`.

Early pre-standard prototypes and companion documents ({{?OADS-003}})
referenced an experimental header name `X-Trust-Envelope`. That
legacy name is deprecated, is NOT registered with IANA, and MUST NOT
be used in new deployments. For backward compatibility during
migration, a receiving PEP MAY accept `X-Trust-Envelope` only when
explicitly enabled by local policy and only if `Trust-Envelope` is
absent. If both `Trust-Envelope` and `X-Trust-Envelope` appear in the
same HTTP message, the receiver MUST reject the message with status
code `400 (Bad Request)` or `403 (Forbidden)` to prevent header
smuggling and parser-differential attacks.

# The Trust-Envelope HTTP Header Field

`Trust-Envelope` is an HTTP Structured Field Dictionary ({{!RFC9651}},
Section 3.2) valid in both HTTP requests and HTTP responses
({{!RFC9110}}).

## Dictionary Members

A `Trust-Envelope` dictionary MUST contain the `mask` member and
SHOULD contain `tags`, `origin`, `policy`, and `digest` members.
Security-enforcing PEPs operating across trust boundaries MUST
require `digest` (unless equivalent transport-level message signing
such as {{?RFC9421}} covers the `Trust-Envelope` field) and fail
closed if verification fails.

`mask` (REQUIRED, Integer):
: An RFC 9651 Integer in the range `0` to `65535` (inclusive),
  representing the unsigned 16-bit cumulative provenance, sensitivity,
  and capability-denial bitmask defined in {{bitmask-layout}}. Values
  outside `0..65535` MUST be treated as malformed and fail closed.

`tags` (OPTIONAL, Inner List of Tokens):
: An RFC 9651 Inner List of lowercase Token items corresponding to
  the symbolic flag names set in `mask` (see {{bitmask-layout}}).
  When present, every symbolic token in `tags` MUST be consistent
  with the corresponding bit set in `mask`. If a receiver detects
  a mismatch between `mask` and `tags`, the receiver MUST either
  reject the message fail-closed (`403 Forbidden`) or, when configured
  for defensive normalization on untrusted inputs, compute the
  monotonic join of `mask` and the bitmask implied by `tags`.

`origin` (OPTIONAL, String):
: An RFC 9651 String identifying the provenance authority, session
  identifier, or canonical source reference from which the taint
  state originated (for example, `"urn:oads:sess:01JFQ8A3B9C1"` or
  `"support_tickets:tk_8821.body@184920"`). Implementations SHOULD
  restrict `origin` to at most 256 ASCII characters to bound header
  overhead.

`policy` (OPTIONAL, String or Token):
: An RFC 9651 Token or String identifying the policy epoch or digest
  under which the envelope was evaluated (for example, `epoch-17` or
  `"sha256:4e074085..."`). PEPs MUST reject envelopes referencing a
  revoked or stale policy epoch when strict epoch enforcement is
  configured.

`digest` (RECOMMENDED, Byte Sequence):
: An RFC 9651 Byte Sequence (`:...:` base64 encoding) containing a
  cryptographic authentication tag (such as HMAC-SHA256 {{!RFC2104}}
  {{!RFC6234}}) or digital signature (such as Ed25519 {{?RFC8032}})
  authenticating the envelope. The `digest` member MAY carry RFC 9651
  Parameters:
  - `alg` (Token): Cryptographic algorithm identifier, e.g.,
    `hmac-sha256` (default when omitted) or `ed25519`.
  - `kid` (String): Key identifier selecting the verification key.
  - `ts` (Integer): UNIX epoch timestamp in seconds indicating when
    the envelope digest was minted, used to bound replay windows.

Unknown dictionary members and unknown member parameters MUST be
ignored by parsers per {{!RFC9651}}, except that cryptographic
authentication inputs defined in {{envelope-mac}} MUST cover the
canonicalized core members (`mask`, `tags`, `origin`, `policy`, and
`ts` if present).

## Canonical 16-Bit Taint Bitmask Layout {#bitmask-layout}

To maintain exact wire interoperability with storage-kernel provenance
engines ({{?OADS-003}}), the 16-bit integer carried in `mask` is
partitioned into three planes: Origin Integrity (bits 0-5),
Sensitivity (bits 6-10), and Capability Denial / Control (bits 11-15).

| Bit | Hex Value | Decimal | Symbolic `tags` Token | Plane |
|---:|---:|---:|---|---|
| 0 | 0x0001 | 1 | `trusted-system` | Origin |
| 1 | 0x0002 | 2 | `verified-human` | Origin |
| 2 | 0x0004 | 4 | `user-input` | Origin |
| 3 | 0x0008 | 8 | `untrusted-web` | Origin |
| 4 | 0x0010 | 16 | `llm-synthetic` | Origin |
| 5 | 0x0020 | 32 | `third-party-api` | Origin |
| 6 | 0x0040 | 64 | `pii` | Sensitivity |
| 7 | 0x0080 | 128 | `pci-financial` | Sensitivity |
| 8 | 0x0100 | 256 | `phi-health` | Sensitivity |
| 9 | 0x0200 | 512 | `secret-credential` | Sensitivity |
| 10 | 0x0400 | 1024 | `confidential-ip` | Sensitivity |
| 11 | 0x0800 | 2048 | `no-write-trigger` | Control |
| 12 | 0x1000 | 4096 | `no-external-egress` | Control |
| 13 | 0x2000 | 8192 | `no-llm-context` | Control |
| 14 | 0x4000 | 16384 | `injection-suspect` | Control |
| 15 | 0x8000 | 32768 | `extended-label` | Control |
{: #tbl-bitmask title="Canonical 16-Bit Trust-Envelope Bitmask and Symbolic Tags"}

## Formal Wire Grammar (ABNF)

The following ABNF ({{!RFC5234}}, {{!RFC7405}}) specializes the
`sf-dictionary` production of {{!RFC9651}} for `Trust-Envelope`:

~~~ abnf
Trust-Envelope = te-member *( OWS "," OWS te-member )

te-member      = mask-member
               / tags-member
               / origin-member
               / policy-member
               / digest-member
               / ext-member

mask-member    = %s"mask=" te-uint16 parameters
te-uint16      = 1*5DIGIT  ; decimal integer 0..65535

tags-member    = %s"tags=(" [ te-tag *( 1*SP te-tag ) ] ")"
                 parameters
te-tag         = %s"trusted-system"
               / %s"verified-human"
               / %s"user-input"
               / %s"untrusted-web"
               / %s"llm-synthetic"
               / %s"third-party-api"
               / %s"pii"
               / %s"pci-financial"
               / %s"phi-health"
               / %s"secret-credential"
               / %s"confidential-ip"
               / %s"no-write-trigger"
               / %s"no-external-egress"
               / %s"no-llm-context"
               / %s"injection-suspect"
               / %s"extended-label"
               / sf-token  ; extension tokens only if bit 15 set

origin-member  = %s"origin=" sf-string parameters
policy-member  = %s"policy=" ( sf-token / sf-string ) parameters

digest-member  = %s"digest=" sf-binary *( ";" OWS digest-param )
digest-param   = %s"alg=" ( %s"hmac-sha256" / %s"ed25519"
                          / sf-token )
               / %s"kid=" sf-string
               / %s"ts=" 1*15DIGIT
               / parameter

ext-member     = dict-member  ; per RFC 9651 Section 3.2
~~~
{: #fig-abnf title="ABNF Profile for Trust-Envelope Structured Dictionary" sourcecode-markers="true"}

Note: `OWS`, `SP`, `DIGIT`, `sf-token`, `sf-string`, `sf-binary`,
`parameters`, `parameter`, and `dict-member` are imported from
{{!RFC9110}} and {{!RFC9651}}.

## Wire Examples

The following response header illustrates a gateway returning a join
of an untrusted inbound support ticket (`0x0808`) and an internal
customer PII record (`0x1044`), producing cumulative mask `0x184c`
(decimal `6220`):

~~~ http-message
HTTP/1.1 200 OK
Content-Type: application/json
Vary: Trust-Envelope
Trust-Envelope: mask=6220,
  tags=(user-input untrusted-web pii no-write-trigger
        no-external-egress),
  origin="urn:oads:sess:01JFQ8A3B9C1",
  policy=epoch-17,
  digest=:9xK2m4pQr8vWz1nL0aBcDeFgHiJkLmNoPqRsTuVwXyZ=:;
    alg=hmac-sha256;kid="trust-gate-k1";ts=1797931200
~~~
{: #fig-http-resp title="Example HTTP Response Carrying Trust-Envelope"}

When an agent runtime subsequently invokes a mutating HTTP or MCP
endpoint, it echoes the received `Trust-Envelope`. A PEP inspects
the effective taint mask and rejects or downgrades the write:

~~~ http-message
POST /mcp/v1/tools/call HTTP/1.1
Host: gateway.example.com
Content-Type: application/json
Trust-Envelope: mask=6220,
  tags=(user-input untrusted-web pii no-write-trigger
        no-external-egress),
  origin="urn:oads:sess:01JFQ8A3B9C1",
  policy=epoch-17,
  digest=:9xK2m4pQr8vWz1nL0aBcDeFgHiJkLmNoPqRsTuVwXyZ=:;
    alg=hmac-sha256;kid="trust-gate-k1";ts=1797931200
~~~
{: #fig-http-req title="Example Mutating HTTP/MCP Request Carrying Trust-Envelope"}

# Processing and Monotonic Lattice Semantics

## Monotonic Join Operator

Given two 16-bit masks `a` and `b`, the monotonic join `join(a, b)`
is defined bitwise as:

~~~
untrusted_or_ctrl = (a | b) & 0xFFFC
if (untrusted_or_ctrl & 0x003C) == 0:
    trusted = (a & b) & 0x0003
else:
    trusted = 0
join(a, b) = trusted | untrusted_or_ctrl
~~~
{: #fig-join title="Monotonic 16-Bit Join-Semilattice Operation"}

This operation satisfies commutativity, associativity, and
idempotence. Crucially, whenever any untrusted origin bit (bits 2-5,
mask `0x003C`) is present in either operand, both trusted integrity
bits (`trusted-system` and `verified-human`, mask `0x0003`) are
unconditionally cleared.

## Cryptographic Integrity Computation {#envelope-mac}

To compute or verify `digest`, implementations MUST construct the
UTF-8 canonical signing input by concatenating the RFC 9651 canonical
serializations of the present core members separated by ASCII LF
(`0x0A`) in fixed field order:

~~~
"trust-envelope-v1" LF
"mask=" <decimal-mask> LF
"tags=" <canonical-sf-tags-or-empty> LF
"origin=" <canonical-sf-origin-or-empty> LF
"policy=" <canonical-sf-policy-or-empty> LF
"ts=" <decimal-ts-or-empty> LF
~~~
{: #fig-mac-input title="Canonical Signing Input for Trust-Envelope Digest"}

The `digest` value is computed over this exact octet sequence using
the algorithm specified in `alg` (HMAC-SHA256 {{!RFC2104}}
{{!RFC6234}} or Ed25519 {{?RFC8032}}). Verification MUST use
constant-time tag comparison for MAC algorithms.

## Gateway, Proxy, and Caching Behavior

1. **Server-Side Watermark Authority:** A PEP MUST NOT rely solely on
   an untrusted client to faithfully echo `Trust-Envelope`. For
   stateful authenticated sessions, the PEP SHOULD maintain a
   server-side `session_watermark` and compute:
   `effective_mask = join(session_watermark, verified_client_mask)`.
2. **Fail-Closed Enforcement:** If `Trust-Envelope` is syntactically
   invalid per {{!RFC9651}}, has a `mask` outside `0..65535`, fails
   `digest` verification, exceeds the configured `ts` replay window,
   or violates an active execution gate (such as `no-write-trigger`
   on a `POST`/`PUT`/`PATCH`/`DELETE` request), the PEP MUST reject
   the request with `403 (Forbidden)` (optionally returning an
   {{?RFC9457}} Problem Details body) or route the mutation into an
   isolated approval workflow (such as {{?OADS-001}}).
3. **Hop-by-Hop Prohibition:** Senders MUST NOT list `Trust-Envelope`
   in the `Connection` header field ({{!RFC9110}}, Section 7.6.1).
   Intermediaries that aggregate multiple upstream responses MUST
   merge their respective `mask` values via `join()` and re-sign
   `digest` under the intermediary's key.
4. **HTTP Caching:** Origin servers and gateways returning responses
   whose content or policy decision depends on `Trust-Envelope` MUST
   include `Vary: Trust-Envelope` or mark the response
   `Cache-Control: private, no-store` ({{!RFC9110}}) to prevent
   tainted or sensitive responses from leaking across shared caches.

# Security Considerations

## Threat Model

`Trust-Envelope` operates under an adversarial model in which an AI
agent runtime or LLM context has been subverted by indirect prompt
injection ({{?OWASP-LLM01}}) and actively attempts to invoke
privileged write APIs or exfiltrate sensitive records through
outbound HTTP/MCP tools.

## Header Stripping and Downgrade Attacks

A compromised client might omit `Trust-Envelope` or substitute a
forged header claiming `mask=1` (`trusted-system`). PEPs defend
against stripping and downgrade attacks via three mandatory controls:
(a) authenticating `digest` with a key unavailable to the untrusted
agent runtime, (b) maintaining an authoritative server-side session
watermark merged via `join()`, and (c) treating absent envelopes on
protected write/egress endpoints as fail-closed (`403 Forbidden`) or
defaulting unknown external origins to
`third-party-api | no-write-trigger` (`mask=2080`).

## Replay and Cross-Session Substitution

An attacker who captures a clean `Trust-Envelope` (`mask=1`) from an
earlier benign response could attempt to replay it on a later tainted
request. Binding `origin` to the active session identifier,
enforcing short `ts` validity windows, tracking `policy` epochs, and
applying server-side monotonic watermarking prevents cross-session
and stale-envelope replay. For high-assurance environments, combining
`Trust-Envelope` with HTTP Message Signatures ({{?RFC9421}}) covering
request target, method, and `Trust-Envelope` binds the header to a
specific HTTP exchange.

## Privacy and Metadata Leakage

The `mask` and `tags` fields reveal whether an HTTP payload contains
regulated data classes (`pii`, `pci-financial`, `phi-health`,
`secret-credential`). `Trust-Envelope` MUST only be transmitted over
confidentiality-protected transports such as TLS 1.3 ({{!RFC8446}}).
Gateways exporting telemetry logs SHOULD avoid persisting raw
`origin` values that contain sensitive primary keys or user
identifiers.

## Sanitizer Laundering and Implicit Flows

Clearance of `untrusted-web` or `no-write-trigger` bits MUST NEVER be
delegated to probabilistic models (such as an LLM classifier). Only
explicitly authorized PEPs executing deterministic, type-narrowing
parsers may mint a fresh envelope with reduced taint bits, and such
declassification events SHOULD be written to an immutable audit log.

# IANA Considerations

## HTTP Field Name Registration

IANA is requested to register the following entry in the "Hypertext
Transfer Protocol (HTTP) Field Name Registry" maintained at
`https://www.iana.org/assignments/http-fields` in accordance with
{{!RFC9110}} and {{!RFC9651}}:

| Field Name | Status | Structured Type | Reference |
|---|---|---|---|
| `Trust-Envelope` | permanent | Dictionary | This document |
{: #tbl-iana-http title="IANA HTTP Field Name Registry Entry"}

In accordance with {{!RFC6648}}, the legacy pre-standard alias
`X-Trust-Envelope` is explicitly NOT requested for registration.

## Trust-Envelope Bitmask and Tag Registry

If adopted as a Working Group item, IANA is requested to establish a
"Trust-Envelope Bitmask Flags" registry under Specification Required
({{?RFC8126}}) policies initialized with the 16 entries in
{{tbl-bitmask}}.

--- back

# Acknowledgments

The authors thank the HTTP, OAuth, and AI security engineering
communities for feedback on information-flow control over structured
HTTP headers and agent tool gateways.
