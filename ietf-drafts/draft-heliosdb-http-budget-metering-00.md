---
v: 3
title: "HTTP Structured Header Fields for Cost-Bounded Query Budgets and Execution Metering"
abbrev: "HTTP Query Budget & Metering"
docname: draft-heliosdb-http-budget-metering-00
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
  - Query Budget
  - Metering
  - HTTP 402
  - Approximate Query Processing
  - AI Agents
author:
  - name: HeliosDB Research & Engineering
    org: HeliosDatabase
    email: support@heliosdb.com

informative:
  OADS-017:
    title: "OADS-017: BudgetSQL (FinSQL + HTTP 402/AP2) -- Gas-Limited Queries, Bounded Approximate Fallback & Autonomous Pay-Per-Query Agent Commerce"
    author:
      - org: HeliosDB Research & Engineering
    date: 2026-12
    target: https://github.com/HeliosDatabase/open-agent-data-standards/blob/main/rfcs/17-budgetsql.md

--- abstract

This document specifies two HTTP Structured Header Fields --
`Query-Budget` (for requests) and `Query-Cost-Receipt` (for
responses) -- enabling HTTP clients, autonomous AI agents, API
gateways, and data engines to negotiate hard per-request cost, token,
and latency ceilings, select bounded approximate degradation policies
when exact execution exceeds budget, receive verifiable metering
receipts, and interoperate cleanly with HTTP `402 Payment Required`
challenges.

--- middle

# Introduction

Autonomous AI agents issue high-fanout analytical, hybrid-search,
and SQL-over-HTTP queries inside iterative reasoning loops. Without
wire-level budget signaling, a single poorly filtered join or
retry loop can trigger unbounded cloud compute charges, exhaust
downstream latency budgets, or overflow an agent's LLM context window
with hundreds of thousands of tokens. Conversely, data providers
seeking to offer pay-per-query HTTP endpoints lack a standard header
contract for declaring execution ceilings, reporting bounded
approximate accuracy guarantees, and returning actual micro-USD
settlement receipts.

This document defines two HTTP Structured Field Dictionaries
({{!RFC9651}}) over HTTP ({{!RFC9110}}):

1. `Query-Budget`: A request header field expressing hard monetary
   (`max-micro-usd`), output token (`max-tokens`), and wall-clock
   latency (`max-ms`) ceilings together with an explicit exceed
   policy (`on-exceed`).
2. `Query-Cost-Receipt`: A response (or trailer) header field
   reporting actual consumed cost (`spent-micro-usd`), statistical
   relative error bound in basis points (`err-bound-bps`), execution
   mode, and a cryptographic receipt digest (`receipt-digest`).

This specification also defines interoperability profiles combining
these headers with the `402 (Payment Required)` HTTP status code
({{!RFC9110}}, Section 15.5.3) for pre-flight cost quotes and
metered pay-per-query exchanges.

## Conventions and Definitions

The key words "MUST", "MUST NOT", "REQUIRED", "SHALL", "SHALL NOT",
"SHOULD", "SHOULD NOT", "RECOMMENDED", "NOT RECOMMENDED", "MAY", and
"OPTIONAL" in this document are to be interpreted as described in
BCP 14 {{!RFC2119}} {{!RFC8174}} when, and only when, they appear in
all capitals, as shown here.

This document uses the Structured Field Dictionary, Integer, Token,
String, Byte Sequence, and Parameter types defined in {{!RFC9651}},
and ABNF notation from {{!RFC5234}} and {{!RFC7405}}.

Monetary values in this specification are expressed as integer
micro-USD (`1 micro-USD = 10^-6 USD`, so USD 0.02 is represented as
`20000`) to avoid binary floating-point rounding discrepancies across
implementations. Relative error bounds and confidence levels are
expressed in integer basis points (`1 bps = 0.01% = 10^-4`).

## Change Control and Scope Boundary

This document specifies ONLY the HTTP wire contract: the
`Query-Budget` and `Query-Cost-Receipt` Structured Field Headers,
their metering and HTTP `402` challenge semantics, and their IANA
HTTP Field Name registrations.

The full `BudgetSQL` SQL dialect (`WITH BUDGET`, `EXPLAIN BUDGET`,
`CREATE BUDGET_TARIFF`), storage-kernel approximate query processing
algorithms (ZoneMaps, Count-Min Sketches, HyperLogLog, PQ codebooks),
and payment-rail settlement protocols remain maintained in the
open-source `OADS-017` specification at
`https://github.com/HeliosDatabase/open-agent-data-standards`
({{?OADS-017}}), preventing dual-normative conflict with open-source
or foundation governance (such as LF/AAIF).

# Field Naming and RFC 6648 Compliance

In accordance with {{!RFC6648}}, both `Query-Budget` and
`Query-Cost-Receipt` are unprefixed HTTP field names. Any legacy
experimental headers carrying an `X-` prefix (such as
`X-Budget-Receipt` or `X-Budget-Quote-Id` referenced in early
prototypes {{?OADS-017}}) are deprecated, are NOT registered with
IANA, and MUST NOT be emitted by conformant implementations.

# The `Query-Budget` Request Header Field

`Query-Budget` is an HTTP request header field structured as an RFC
9651 Dictionary ({{!RFC9651}}, Section 3.2). Clients include
`Query-Budget` to establish hard upper bounds on server resource
consumption for the request.

## Dictionary Members

`max-micro-usd` (OPTIONAL, Integer):
: A non-negative integer (`0..999999999999999`) specifying the maximum
  monetary charge the client authorizes for this request in
  micro-USD. Servers MUST NOT charge more than `max-micro-usd`.

`max-tokens` (OPTIONAL, Integer):
: A non-negative integer specifying the maximum number of serialized
  output tokens permitted in the response body (measured according to
  the endpoint's declared tokenizer or deterministic byte-to-token
  upper bound).

`max-ms` (OPTIONAL, Integer):
: A positive integer specifying the maximum server-side execution
  wall-clock duration in milliseconds.

`on-exceed` (OPTIONAL, Token):
: Specifies the required server behavior when exact execution is
  estimated or observed to exceed any declared ceiling. Defined
  tokens are:
  - `abort` (default when `on-exceed` is omitted): Fail closed and
    halt execution without returning partial uncalibrated results.
  - `approximate`: Degrade to a statistically bounded approximate
    execution plan within budget, reporting exact achieved error
    margins via `err-bound-bps` in `Query-Cost-Receipt`.
  - `truncate`: Emit a prefix of exact results bounded by
    `max-tokens` or `max-ms` and signal `mode=truncated`.
  - `downgrade-tier`: Route execution to a lower-cost storage or
    cache tier permitted by the endpoint SLA.

`max-err-bps` (OPTIONAL, Integer):
: Non-negative integer in basis points (`0..10000`) bounding the
  maximum acceptable relative error half-width when
  `on-exceed=approximate` is active (e.g., `250` for +/-2.50%).
  MAY carry a `;conf=<int>` parameter specifying the target
  confidence level in basis points (e.g., `max-err-bps=250;conf=9500`
  for 95.00% confidence).

`quote-id` (OPTIONAL, String):
: Opaque identifier referencing a prior pre-flight quote returned in
  a `402 Payment Required` or quote-estimation response.

At least one ceiling member (`max-micro-usd`, `max-tokens`, or
`max-ms`) SHOULD be present whenever a client sends `Query-Budget`.
If a server cannot honor `Query-Budget` (or does not support the
requested `on-exceed` token), it MUST NOT silently execute an
unbounded query; it MUST fail closed with `422 (Unprocessable
Content)` or `400 (Bad Request)`.

# The `Query-Cost-Receipt` Response Header Field

`Query-Cost-Receipt` is an HTTP response header field (and valid HTTP
trailer field per {{!RFC9110}}, Section 6.5 for streamed responses)
structured as an RFC 9651 Dictionary ({{!RFC9651}}).

## Dictionary Members

`spent-micro-usd` (REQUIRED, Integer):
: Non-negative integer reporting actual consumed or settled cost in
  micro-USD. Whenever the request carried `max-micro-usd`, servers
  MUST enforce the invariant `spent-micro-usd <= max-micro-usd`.

`err-bound-bps` (REQUIRED, Integer):
: Non-negative integer in basis points indicating the statistical
  relative error half-width of the returned answer. Servers MUST set
  `err-bound-bps=0` for exact results. When `mode=approximate`,
  `err-bound-bps` MUST report the achieved relative error bound and
  SHOULD include a `;conf=<int>` parameter (in basis points, e.g.,
  `9500` for 95% confidence).

`receipt-digest` (RECOMMENDED, Byte Sequence):
: An RFC 9651 Byte Sequence carrying a cryptographic digest or
  signature over the canonical receipt record binding the request
  quote/query identifier, `spent-micro-usd`, `err-bound-bps`,
  execution `mode`, and response representation digest. MAY include
  RFC 9651 Parameters `alg` (Token, e.g., `sha-256`, `ed25519`,
  `ml-dsa-65`), `kid` (String), and `ts` (Integer UNIX seconds).

`mode` (OPTIONAL, Token):
: Execution outcome token: `exact`, `approximate`, `truncated`, or
  `aborted`.

`spent-tokens` (OPTIONAL, Integer):
: Non-negative integer reporting serialized output tokens emitted.

`elapsed-ms` (OPTIONAL, Integer):
: Non-negative integer reporting server execution duration in
  milliseconds.

`refund-micro-usd` (OPTIONAL, Integer):
: Non-negative integer reporting unused pre-authorized escrow
  refunded to the client in `402` payment workflows.

# Formal Wire Grammar (ABNF)

The following ABNF ({{!RFC5234}}, {{!RFC7405}}) defines the
Structured Field Dictionary profiles for `Query-Budget` and
`Query-Cost-Receipt`:

~~~ abnf
Query-Budget       = qb-member *( OWS "," OWS qb-member )
qb-member          = %s"max-micro-usd=" sf-uint parameters
                   / %s"max-tokens=" sf-uint parameters
                   / %s"max-ms=" sf-pos-uint parameters
                   / %s"on-exceed=" exceed-policy parameters
                   / %s"max-err-bps=" bps-int *( ";" OWS conf-param )
                   / %s"quote-id=" sf-string parameters
                   / dict-member

exceed-policy      = %s"approximate"
                   / %s"abort"
                   / %s"truncate"
                   / %s"downgrade-tier"
                   / sf-token

Query-Cost-Receipt = qcr-member *( OWS "," OWS qcr-member )
qcr-member         = %s"spent-micro-usd=" sf-uint parameters
                   / %s"err-bound-bps=" bps-int
                     *( ";" OWS conf-param )
                   / %s"receipt-digest=" sf-binary
                     *( ";" OWS rcpt-param )
                   / %s"mode=" exec-mode parameters
                   / %s"spent-tokens=" sf-uint parameters
                   / %s"elapsed-ms=" sf-uint parameters
                   / %s"refund-micro-usd=" sf-uint parameters
                   / dict-member

exec-mode          = %s"exact" / %s"approximate"
                   / %s"truncated" / %s"aborted"
conf-param         = %s"conf=" bps-int / parameter
rcpt-param         = %s"alg=" sf-token
                   / %s"kid=" sf-string
                   / %s"ts=" sf-uint
                   / parameter

sf-uint            = 1*15DIGIT   ; 0..999999999999999 (RFC 9651)
sf-pos-uint        = %x31-39 0*14DIGIT
bps-int            = 1*5DIGIT    ; 0..10000
~~~
{: #fig-abnf title="ABNF Profiles for Query-Budget and Query-Cost-Receipt" sourcecode-markers="true"}

# HTTP `402 Payment Required` Challenge Interoperability

`Query-Budget` and `Query-Cost-Receipt` interoperate directly with
HTTP `402 (Payment Required)` ({{!RFC9110}}, Section 15.5.3) to
support stateless pay-per-query data exchanges without binding this
header specification to a single payment network:

1. **Initial Budgeted Request:** The client sends a query request
   carrying `Query-Budget`.
2. **Pre-Flight Quote / Payment Challenge (`402`):** If payment
   authorization is absent or insufficient, the server responds with
   `402 Payment Required`, returning a structured problem/quote body
   (e.g., `application/problem+json` {{?RFC9457}}) containing a
   signed `quote_id`, estimated exact and approximate `micro_usd`
   costs, expiry timestamp, and accepted payment authorization
   mechanisms. The server MAY include `Query-Cost-Receipt` with
   `spent-micro-usd=0, err-bound-bps=0, mode=aborted` if quote
   estimation itself incurred zero charge.
3. **Authorized Retry and Settlement (`200 OK`):** The client retries
   the request attaching its payment authorization header and
   referencing `quote-id` inside `Query-Budget`. The server executes
   within the bound, settles ONLY actual consumed cost
   (`spent-micro-usd <= quoted ceiling`), and emits
   `Query-Cost-Receipt` (including `refund-micro-usd` when pre-funded
   escrow exceeds actual spend).

## Wire Exchange Example

~~~ http-message
POST /v1/query HTTP/1.1
Host: marketdata.example.com
Content-Type: application/sql
Query-Budget: max-micro-usd=20000, max-tokens=2048, max-ms=50,
  on-exceed=approximate, max-err-bps=250;conf=9500

SELECT region, SUM(revenue_usd) FROM global_orders GROUP BY region;
~~~
{: #fig-req-1 title="Step 1: Budget-Bounded Query Request"}

~~~ http-message
HTTP/1.1 402 Payment Required
Content-Type: application/problem+json
Cache-Control: no-store
Query-Cost-Receipt: spent-micro-usd=0, err-bound-bps=0, mode=aborted

{
  "type": "https://example.com/probs/payment-required",
  "title": "Query Payment Authorization Required",
  "status": 402,
  "quote_id": "bq_01JBSQL7749A",
  "estimated_exact_micro_usd": 48000,
  "estimated_approx_micro_usd": 6500,
  "max_charge_micro_usd": 20000
}
~~~
{: #fig-resp-402 title="Step 2: HTTP 402 Pre-Flight Quote Challenge"}

~~~ http-message
HTTP/1.1 200 OK
Content-Type: application/json
Cache-Control: private, no-store
Vary: Query-Budget
Query-Cost-Receipt: spent-micro-usd=4000, spent-tokens=412,
  elapsed-ms=18, mode=approximate, err-bound-bps=140;conf=9500,
  refund-micro-usd=16000,
  receipt-digest=:a7f9c12e8b4d603f1a2b3c4d5e6f708192a3b4c5d6e7:=;
    alg=ed25519;kid="billing-k2";ts=1797931210
~~~
{: #fig-resp-200 title="Step 3: Metered Approximate Response with Receipt"}

## Streaming Responses and HTTP Trailers

When a server streams rows using chunked transfer encoding or HTTP/2
and HTTP/3 DATA frames before total cost or token count is finalized,
the server SHOULD declare `Trailer: Query-Cost-Receipt` in the
initial response headers and emit the finalized `Query-Cost-Receipt`
in the trailing section ({{!RFC9110}}, Section 6.5). Intermediaries
forwarding metered streams MUST preserve trailing
`Query-Cost-Receipt` fields.

# Security Considerations

## Query-Bomb Denial of Service

Adversarial or buggy agents may submit Cartesian joins, recursive
CTEs, or regex queries designed to exhaust server memory or CPU.
Servers MUST enforce `Query-Budget` ceilings both pre-flight (during
query planning) and continuously inside the execution loop, halting
promptly before exceeding `max-ms` or `max-micro-usd`.

## Overcharge and Quote Manipulation

A malicious or faulty server could under-quote a query during `402`
negotiation and attempt to settle a higher amount. Clients MUST
verify that `spent-micro-usd` in `Query-Cost-Receipt` never exceeds
the lesser of the client's `max-micro-usd` and the signed pre-flight
quote ceiling. Cryptographic payment mandates SHOULD enforce this
ceiling independently at the settlement layer.

## Replay and Double-Charging

Network retries on `POST` query endpoints can cause accidental
duplicate charges. Servers MUST bind each paid execution to a
unique `quote-id` and payment idempotency nonce, ensuring at-most-once
settlement per authorized quote.

## Receipt Integrity and Error-Bound Honesty

Without cryptographic protection, an intermediary or client could
tamper with `spent-micro-usd` or `err-bound-bps` to falsify FinOps
accounting or pass approximate answers off as exact. Servers SHOULD
sign `receipt-digest` using an asymmetric key (and MAY additionally
apply HTTP Message Signatures {{?RFC9421}} covering
`Query-Cost-Receipt` and `Content-Digest` {{?RFC9530}}). Clients
processing financial or safety-critical decisions MUST verify
`err-bound-bps` and reject approximate responses when exactness is
required (`on-exceed=abort`).

## Integer Overflow and Transport Confidentiality

All integer fields MUST respect the 15-digit signed integer ceiling
of {{!RFC9651}} (`999999999999999`), and parsers MUST reject negative
values or arithmetic overflow fail-closed. Because spend receipts and
budget ceilings reveal commercial pricing and workload volume,
`Query-Budget` and `Query-Cost-Receipt` MUST be transmitted over
TLS 1.3 ({{!RFC8446}}) or stronger transport encryption.

# IANA Considerations

## HTTP Field Name Registrations

IANA is requested to register the following two entries in the
"Hypertext Transfer Protocol (HTTP) Field Name Registry" maintained
at `https://www.iana.org/assignments/http-fields` in accordance with
{{!RFC9110}} and {{!RFC9651}}:

| Field Name | Status | Structured Type | Reference |
|---|---|---|---|
| `Query-Budget` | permanent | Dictionary | This document |
| `Query-Cost-Receipt` | permanent | Dictionary | This document |
{: #tbl-iana-http title="IANA HTTP Field Name Registry Entries"}

--- back

# Acknowledgments

The authors thank the HTTP and agentic FinOps communities for
discussions on structured metering headers, bounded approximate
query processing, and HTTP `402` interoperability.
