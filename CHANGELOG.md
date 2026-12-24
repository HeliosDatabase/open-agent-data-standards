# Changelog

All notable changes to the Open Agent-Data Standards (`OADS`) workspace, RFCs, `oads-core`, and `oads-tck` are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and crate versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Removed
- Install commands from the quickstarts of `rfcs/01` to `rfcs/08` and `rfcs/14` to `rfcs/20`. The script, packages, and images they named are not available, and these tools have no packaged release yet.

## [0.2.0] - 2026-12-23

### Added
- Crate-level `README.md`s, inherited `homepage`, `keywords`, `categories`, and `[package.metadata.docs.rs]` (`all-features = true`) for both `oads-core` and `oads-tck`.
- Optional `serde` feature on `oads-core` (`Serialize`/`Deserialize` on data structs/enums; `Serialize` on `StandardDescriptor`).
- Optional `tls` feature on `oads-tck` (`rustls` + `webpki-roots`) for `https://` targets.
- `StandardStatus` (`Published` / `SpecOnly`) on `StandardDescriptor` in `ALL_STANDARDS` (all `repo` fields now point to live repositories).
- `sha256::{constant_time_eq, decode_hex_32, is_valid_oci_sha256_digest}`.
- `jcs::{format_es6_f64, escape_json_str}` and strict fail-closed `JsonValue::try_to_canonical_json`.
- `SignedTrustEnvelope::try_sign` and `SignedTrustEnvelope::parse_and_verify_with_window` (expiry & future-skew enforcement).
- `GymStepOutcome::try_to_canonical_json`, `OcbManifest::validate`, and keyed `MaskRule::apply_text_keyed` (HMAC-SHA256).
- `oads-tck` CLI flags (`--help`, `--version`, `--timeout-secs`, `--pg-user`, `--pg-password`, `--pg-db`), HTTP/1.1 chunked decoding, pure-Rust PostgreSQL `cleartext` and `SCRAM-SHA-256` auth, negative-case live conformance checks, properly escaped `--json-out` (with error exit on failure), and comprehensive unit tests.
- Runnable doc-tests in `oads-core` and expanded unit tests across `branchgym`, `ctxql`, `jcs`, `ocb`, `sha256`, `spectx`, `trusttags`, `wave2`, `wave3`, and `oads-tck`.

### Changed
- Added `#[non_exhaustive]` to public enums in `oads-core` and `: Send + Sync` supertraits to all 12 provider traits in `traits.rs`.
- Deprecated `SignedTrustEnvelope::sign` (in favor of `try_sign`) and `MaskRule::apply_text` (in favor of `apply_text_keyed`).
- Updated root `README.md` to link crates.io packages and clearly separate live public repos from spec-only standards.

### Fixed
- **RFC 8785 JCS compliance (`jcs.rs`):** UTF-16 code-unit key ordering, ECMA-262 ES6 float formatting, and fail-closed rejection of `NaN`/`Infinity` in `try_to_canonical_json`.
- **`NaN` bypass (`wave3.rs`):** `SemanticConstraintSpec::check_similarity` now fails closed (`SS001`) on non-finite `min_similarity` or `observed_cosine`.
- **Digest hex validation (`wave3.rs`, `sha256.rs`):** `BlindDeltaEnvelope::validate` rejects malformed non-hex SHA-256 digests; `verify_hmac_sha256_hex` decodes hex and compares in constant time.
- **Constant-time lease key check (`wave2.rs`):** `DataLease::check_access` compares `client_key_hash` using `constant_time_eq`.
- **Envelope ambiguity (`trusttags.rs`):** `parse_envelope_header` rejects mismatched `mask=`/`tags=`; delimiter injection rejected in `session_id` and `sources`.
- **SpecTX parser & overflow guards (`spectx.rs`, `ctxql.rs`):** quote-aware `GUARD` splitting, SQL `''` unescaping, multiline whitespace, trailing-token rejection, `RACE` bounds checks, `checked_mul` in `parse_duration_secs`, `checked_add` in `compile_knapsack_context`, and `NaN` `utility_score` rejection.

## [0.1.0] - 2026-12-23

### Added
- **20 vendor-neutral v0.1 RFC specifications (`rfcs/01`..`20`):** `SpecTX`/`DataPR`, `BranchGym`, `TrustTags`, `CtxQL`, `OCB (.mind)`, `PolySpec`, `ToolDDL`, `LiveBind`, `GhostBranch`, `AgentWasm`, `SemCacheWire`, `ContractSQL`, `DataLease`, `AWP`, `KV-SQL`, `CausalTrace`, `BudgetSQL`, `SemanticSQL`, `MeshSync`, and `ShadowCut`.
- **`crates/oads-core`:** `#![forbid(unsafe_code)]`, zero external runtime dependency Rust crate providing ASTs, canonical JSON (RFC 8785), SHA-256 / HMAC-SHA256, `TrustTags` bitmasks/envelopes/policies, `SpecTX` guard evaluators, shared traits, and SQLSTATE definitions (`MSRV 1.85`).
- **`crates/oads-tck`:** Black-box conformance test runner (`oads-tck`) supporting `--self-test`, live HTTP/PG wire conformance suites (`CATALOG`, `OADS-001`–`020`, `PG-WIRE`).
- **Standardization & governance artifacts:** LF Community Specification governance charter (`GOVERNANCE.md`), `DCO.txt`, `TRADEMARKS.md`, 5 compilation-ready IETF Internet-Drafts (`ietf-drafts/`), and RFC 6838 / OCI v1.1 media-type registration (`oci-registration/`).
- **CI & release workflows:** `fmt`, `clippy -D warnings`, `--all-features` / `--no-default-features` test matrix, `oads-tck --self-test`, MSRV `1.85` check, and optional tag-driven `crates.io` publish workflow.
