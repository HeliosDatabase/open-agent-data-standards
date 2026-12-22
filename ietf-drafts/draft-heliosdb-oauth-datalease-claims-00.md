---
v: 3
title: "JSON Web Token (JWT) Claims for Intent-Scoped Database Capability Leases"
abbrev: "OAuth DataLease JWT Claims"
docname: draft-heliosdb-oauth-datalease-claims-00
category: std
ipr: trust200902
area: Security
workgroup: OAuth
submissiontype: IETF
stand_alone: true
date: 2026-12-22
pi: [toc, sortrefs, symrefs]
keyword:
  - OAuth
  - JWT
  - Capability Token
  - Database Authorization
  - AI Agents
  - DPoP
  - Least Privilege
author:
  - name: HeliosDB Research & Engineering
    org: HeliosDatabase
    email: support@heliosdb.com

informative:
  OADS-013:
    title: "OADS-013: DataLease -- Zero-Secret Intent-Scoped Capability Token Auth Standard"
    author:
      - org: HeliosDB Research & Engineering
    date: 2026-12
    target: https://github.com/HeliosDatabase/open-agent-data-standards/blob/main/rfcs/13-datalease.md
  FIPS204:
    title: "Module-Lattice-Based Digital Signature Standard"
    author:
      - org: National Institute of Standards and Technology (NIST)
    seriesinfo:
      FIPS: "204"
    date: 2024-08
    target: https://doi.org/10.6028/NIST.FIPS.204

--- abstract

This document defines the `db_lease` JSON Web Token (JWT) claim for
conveying ephemeral, intent-scoped, least-privilege database
authorization capabilities inside OAuth 2.0 JWT Access Tokens. By
expressing explicit table grants, allowed operations, cumulative row
ceilings, row-level security predicates, branch-isolation
requirements, and cryptographic task hashes inside a signed JWT,
`db_lease` enables autonomous AI agents and short-lived workloads to
authenticate to databases and data proxies without static database
passwords while enforcing strict blast-radius bounds.

--- middle

# Introduction

Autonomous AI agents, Model Context Protocol (MCP) tool servers, and
ephemeral CI/CD workers frequently require bounded, task-specific
access to operational databases. Deploying static, long-lived
database credentials (such as `DATABASE_URL` connection strings) into
agent configurations creates severe credential-sprawl and
privilege-escalation risks: a single prompt-injection event or log
leak exposes broad database access indefinitely.

OAuth 2.0 JWT Access Tokens ({{!RFC9068}}) built on JSON Web Tokens
({{!RFC7519}}) and optionally sender-constrained via Demonstrating
Proof of Possession (DPoP) ({{?RFC9449}}) or Mutual-TLS
({{?RFC8705}}) provide mature cryptographic identity and short-lived
token issuance, but lack a standard claim vocabulary for fine-grained
relational and multi-model database capabilities.

This document standardizes the `db_lease` JWT claim and its member
structure (`tables`, `max_rows`, `rls_pred`, `branch_only`, `ops`,
and `task_hash`) so that OAuth 2.0 Authorization Servers, database
proxies, and native database engines can interoperate on
intent-scoped, least-privilege capability leases.

## Conventions and Definitions

The key words "MUST", "MUST NOT", "REQUIRED", "SHALL", "SHALL NOT",
"SHOULD", "SHOULD NOT", "RECOMMENDED", "NOT RECOMMENDED", "MAY", and
"OPTIONAL" in this document are to be interpreted as described in
BCP 14 {{!RFC2119}} {{!RFC8174}} when, and only when, they appear in
all capitals, as shown here.

Data structures in this document are specified using Concise Data
Definition Language (CDDL) ({{!RFC8610}}) applied to JSON
({{!RFC8259}}), and string sub-grammars are specified using Augmented
Backus-Naur Form (ABNF) ({{!RFC5234}}, {{!RFC7405}}).

## Change Control and Scope Boundary

This document specifies ONLY the `db_lease` JWT claim syntax,
verification and enforcement semantics for OAuth 2.0 JWT Access
Tokens ({{!RFC7519}}, {{!RFC9068}}), monotonic attenuation rules,
and IANA JWT Claims Registry registration.

The broader `DataLease` architecture -- including standalone `dl1`
compact capability tokens, SQL DDL (`CREATE DATA LEASE`), wire-level
adaptations for PostgreSQL, MySQL, and Oracle TNS handshakes, and
conformance test suites -- is defined in the open-source `OADS-013`
specification maintained at
`https://github.com/HeliosDatabase/open-agent-data-standards`
({{?OADS-013}}). Keeping this specification narrowly scoped to the
OAuth/JWT claim layer prevents dual-normative conflict with
open-source or foundation governance (such as LF/AAIF).

# The `db_lease` JWT Claim

The `db_lease` claim is a JSON object carried inside a signed JWT
({{!RFC7519}}) formatted as an OAuth 2.0 JWT Access Token
({{!RFC9068}}). Authorization Servers emitting `db_lease` MUST also
populate the standard `iss`, `sub`, `aud`, `exp`, `iat`, and `jti`
claims defined in {{!RFC7519}} and {{!RFC9068}}.

## Claim Members

`tables` (REQUIRED, Array of Strings or Table Grant Objects):
: A non-empty JSON array identifying the schema-qualified tables or
  views accessible under this lease. Each element is either a string
  (e.g., `"billing.invoices"`, inheriting the top-level `ops` list)
  or an object specifying `name` (required string), optional `ops`
  (array of operation strings narrowing top-level `ops`), and
  optional `deny_cols` (array of column names that MUST NOT be read
  or referenced). Wildcard table grants (`"*"`) MUST NOT be accepted
  by conformant resource servers.

`ops` (REQUIRED, Array of Strings):
: A non-empty JSON array specifying the permitted database operations
  for this lease. Standard values are `"SELECT"`, `"INSERT"`,
  `"UPDATE"`, `"DELETE"`, and `"CALL_TOOL"`. Operations not listed in
  `ops` (including all DDL such as `DROP`, `ALTER`, `TRUNCATE`, and
  administrative commands) MUST be unconditionally denied. If a
  table grant object specifies its own `ops` array, the effective
  operations for that table MUST be the set intersection of the
  top-level `ops` and the table-level `ops`.

`max_rows` (REQUIRED, Unsigned Integer):
: A positive integer specifying the cumulative maximum number of rows
  that MAY be returned or mutated across the entire lifetime of the
  lease (`jti`), summed across all statements and connections using
  that lease (and any delegated child leases). A lease MAY also
  include `max_rows_per_query` (unsigned integer `<= max_rows`) to
  cap any single statement.

`rls_pred` (OPTIONAL, String):
: A restricted conjunctive Row-Level Security (RLS) predicate string
  constrained to the safe subset grammar in {{rls-abnf}}. Resource
  servers MUST unconditionally conjoin (`AND`) this predicate onto
  every query targeting leased tables so that user-supplied `WHERE`
  clauses (e.g., `OR 1=1`) cannot widen row visibility.

`branch_only` (OPTIONAL, Boolean or Object):
: Constrains whether mutations (or all queries) are restricted to an
  isolated database branch rather than the primary (`main`) branch.
  When encoded as boolean `true`, direct writes to `main` MUST be
  blocked and the session MUST execute on an ephemeral branch. When
  encoded as an object, it carries:
  - `required` (boolean, REQUIRED): MUST be `true` to enforce branch
    isolation.
  - `pattern` (string, OPTIONAL): Glob pattern constraining allowed
    branch names (e.g., `"ephemeral/agent-triage-*"`).
  - `auto_from` (string, OPTIONAL): Base branch from which the engine
    MAY auto-fork an isolated ephemeral branch upon connect.

`task_hash` (RECOMMENDED, String):
: A cryptographic digest string formatted per {{rls-abnf}} (for
  example, `"sha256:9f86d081..."`) binding the lease to the specific
  agent task, issue ticket, or approved prompt artifact. Resource
  servers MUST record `task_hash` alongside `jti` and `sub` in
  tamper-evident audit logs.

Optional extension members MAY include `max_rows_per_query`
(unsigned integer), `rate_limit_qps` (unsigned integer), and
`delegatable` (boolean, default `false`). Resource servers that do
not recognize a critical extension MUST fail closed if local policy
marks unknown constraints as unsupported.

## Formal Schema (CDDL)

The following CDDL ({{!RFC8610}}) specifies the JSON schema for the
`db_lease` claim:

~~~ cddl
db-lease-claim = {
  tables: [+ table-grant],
  ops: [+ lease-op],
  max_rows: uint .gt 0,
  ? max_rows_per_query: uint .gt 0,
  ? rls_pred: tstr .size (1..1024),
  ? branch_only: bool / branch-constraint,
  ? task_hash: tstr .regexp
      "^(sha256|sha384|sha512|blake3):[0-9a-f]{64,128}$",
  ? rate_limit_qps: uint .gt 0,
  ? delegatable: bool,
  * tstr => any
}

table-grant = qualified-table-name / {
  name: qualified-table-name,
  ? ops: [+ lease-op],
  ? deny_cols: [+ sql-ident]
}

branch-constraint = {
  required: bool,
  ? pattern: tstr .size (1..128),
  ? auto_from: tstr .size (1..128)
}

lease-op = "SELECT" / "INSERT" / "UPDATE" / "DELETE" / "CALL_TOOL"

qualified-table-name = tstr .regexp
  "^[A-Za-z_][A-Za-z0-9_]*(\\.[A-Za-z_][A-Za-z0-9_]*){0,2}$"

sql-ident = tstr .regexp "^[A-Za-z_][A-Za-z0-9_]{0,127}$"
~~~
{: #fig-cddl title="CDDL Schema for the db_lease JWT Claim" sourcecode-markers="true"}

## Safe Restricted Grammar for `rls_pred` and `task_hash` (ABNF) {#rls-abnf}

To eliminate SQL-injection and subquery-exfiltration risks inside
`rls_pred`, conformant issuers and verifiers MUST restrict `rls_pred`
to the side-effect-free boolean predicate grammar below
({{!RFC5234}}, {{!RFC7405}}):

~~~ abnf
rls-pred      = rls-atom *( 1*SP %s"AND" 1*SP rls-atom )
rls-atom      = ident OWS comp-op OWS literal
              / ident 1*SP %s"IN" OWS "(" OWS literal
                *( OWS "," OWS literal ) OWS ")"
              / ident 1*SP %s"IS" 1*SP [ %s"NOT" 1*SP ] %s"NULL"

ident         = ( ALPHA / "_" ) *( ALPHA / DIGIT / "_" )
comp-op       = "=" / "!=" / "<>" / "<" / "<=" / ">" / ">="
literal       = sq-string / num-lit / %s"TRUE" / %s"FALSE"
sq-string     = "'" *( %x20-26 / %x28-7E / "''" ) "'"
num-lit       = [ "-" ] 1*DIGIT [ "." 1*DIGIT ]

task-hash     = hash-alg ":" 64*128HEXDIG-LC
hash-alg      = %s"sha256" / %s"sha384" / %s"sha512" / %s"blake3"
HEXDIG-LC     = DIGIT / %x61-66
OWS           = *( SP / HTAB )
~~~
{: #fig-abnf title="Restricted ABNF Grammar for rls_pred and task_hash" sourcecode-markers="true"}

Subqueries, `OR` disjunctions at the top level, function invocations,
comments (`--`, `/*`), and statement terminators (`;`) are
disallowed by {{fig-abnf}}. Any `rls_pred` failing to parse against
this grammar MUST cause the resource server to reject the token
before query execution.

## Example JWT Access Token Payload

The following example illustrates an OAuth 2.0 JWT Access Token
({{!RFC9068}}) carrying `db_lease` and sender-constrained with a
DPoP confirmation key (`cnf.jkt`, {{?RFC7800}}, {{?RFC9449}}). Long
digest values are folded using single-backslash line wrapping per
{{?RFC8792}}:

~~~ json
=============== NOTE: '\' line wrapping per RFC 8792 ================
{
  "iss": "https://auth.example.com",
  "sub": "agent:support-triage-42",
  "aud": "db://prod-billing.example.com/billing",
  "exp": 1797931500,
  "iat": 1797931200,
  "jti": "dl_0193b940-8c1a-7000-9120-aa44bb55cc66",
  "client_id": "mcp-billing-agent",
  "cnf": {
    "jkt": "0ZcOCORZNYy-DWpqq30jZyJGHTN0d2HglBV3uiguA4I"
  },
  "db_lease": {
    "tables": [
      {
        "name": "billing.invoices",
        "ops": ["SELECT"],
        "deny_cols": ["card_pan_enc"]
      },
      {
        "name": "billing.refund_drafts",
        "ops": ["SELECT", "INSERT"]
      }
    ],
    "ops": ["SELECT", "INSERT"],
    "max_rows": 500,
    "max_rows_per_query": 100,
    "rls_pred": "tenant_id = 'acme_eu' AND region = 'EU'",
    "branch_only": {
      "required": true,
      "pattern": "ephemeral/agent-triage-*",
      "auto_from": "main"
    },
    "task_hash": "sha256:9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b\
0b822cd15d6c15b0f00a08",
    "rate_limit_qps": 10,
    "delegatable": false
  }
}
~~~
{: #fig-jwt-example title="Example OAuth 2.0 JWT Access Token with db_lease Claim"}

# Verification, Enforcement, and Monotonic Attenuation

## Resource Server Verification

Upon receiving a JWT containing `db_lease`, the database resource
server or database proxy MUST:

1. Require TLS 1.3 ({{!RFC8446}}) or stronger transport protection
   on all non-loopback network interfaces.
2. Validate the JWS signature ({{!RFC7515}}) using a configured
   asymmetric verification algorithm (such as EdDSA, ES256, or
   post-quantum ML-DSA-65 {{?FIPS204}}). Tokens using `alg: "none"`
   or unapproved symmetric algorithms MUST be rejected.
3. Validate `iss`, `aud` (matching the exact database cluster and
   logical database URI), `exp` (recommended maximum lifetime of
   300 seconds for autonomous agent tasks), `iat`, and `jti`
   revocation state per {{!RFC9068}}.
4. When `cnf` ({{?RFC7800}}) is present, verify proof of possession
   via DPoP ({{?RFC9449}}) or Mutual-TLS ({{?RFC8705}}).
5. Parse and validate `db_lease` against {{fig-cddl}} and
   {{fig-abnf}}, verifying `max_rows_per_query <= max_rows` when
   both are present.
6. Enforce `branch_only`, `tables`, `ops`, `deny_cols`, `rls_pred`,
   and cumulative `jti`-scoped `max_rows` deterministically on every
   statement before returning rows or committing writes.

## Monotonic Delegation (Token Exchange)

When an Authorization Server mints a delegated subagent token from a
parent `db_lease` token (for example, via OAuth 2.0 Token Exchange
{{?RFC8693}}), it MUST verify that the parent has
`delegatable: true` and MUST enforce monotonic narrowing:

- `child.exp <= parent.exp`
- `child.tables` MUST be a subset of `parent.tables`, with
  `child.deny_cols` a superset of `parent.deny_cols`
- `child.ops` MUST be a subset of `parent.ops`
- `child.max_rows <= remaining(parent.max_rows)`
- `child.rls_pred` MUST conjoin (`AND`) `parent.rls_pred`
- If `parent.branch_only` is enabled, `child.branch_only` MUST
  remain enabled with a pattern matching a subset of `parent.pattern`

# Security Considerations

## Bearer Token Theft and Replay

AI agent frameworks frequently log tool invocations, environment
variables, and prompt traces. If a bearer JWT carrying `db_lease` is
leaked, an adversary could replay it until `exp`. Deployments SHOULD
combine short expiration windows (`<= 300` seconds), strict `aud`
scoping, instant `jti` revocation lists, and sender-constraining via
DPoP ({{?RFC9449}}) or Mutual-TLS ({{?RFC8705}}).

## Row-Level Security and Catalog Escape Attacks

Even when `rls_pred` is injected onto base tables, database engines
expose system catalogs, file-reading functions, `COPY TO PROGRAM`,
`INTO OUTFILE`, and `SECURITY DEFINER` stored procedures that could
bypass RLS predicates. Conformant resource servers enforcing
`db_lease` MUST operate in strict allowlist mode, blocking all
undeclared functions, catalog tables, and stored procedures unless
explicitly permitted under `CALL_TOOL`.

## Cumulative Row Drip Exfiltration

Enforcing only a per-query `LIMIT` allows a compromised agent to
issue hundreds of small paginated queries to extract an entire table.
Resource servers MUST track row consumption atomically per `jti`
(and across delegated child tokens) against `max_rows`, aborting
scans immediately once the cumulative cap is reached.

## Privacy of Predicate Literals

Because JWTs are base64url-encoded JSON and not encrypted by default
when using JWS ({{!RFC7515}}), `rls_pred` and `task_hash` are visible
to any party holding the token. Issuers SHOULD use opaque surrogate
identifiers (e.g., `tenant_id = 't_9481'`) rather than direct PII
inside `rls_pred`, or wrap the token in JSON Web Encryption (JWE)
when confidentiality from intermediaries is required.

# IANA Considerations

## JSON Web Token Claims Registration

IANA is requested to register the following claim in the "JSON Web
Token Claims" registry established by {{!RFC7519}} and maintained at
`https://www.iana.org/assignments/jwt`:

| Claim Name | Claim Description | Change Controller | Reference |
|---|---|---|---|
| `db_lease` | Intent-scoped database capability lease constraints | IETF | This document |
{: #tbl-iana-jwt title="IANA JSON Web Token Claims Registry Entry"}

--- back

# Acknowledgments

The authors thank the OAuth Working Group and database security
engineers contributing to least-privilege, zero-secret authorization
patterns for autonomous software agents.
