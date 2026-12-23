# Changelog

All notable changes to the Open Agent-Data Standards (`OADS`) workspace, RFCs, `oads-core`, and `oads-tck` are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and crate versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-12-23

### Added
- **20 vendor-neutral v0.1 RFC specifications (`rfcs/01`..`20`):** `SpecTX`/`DataPR`, `BranchGym`, `TrustTags`, `CtxQL`, `OCB (.mind)`, `PolySpec`, `ToolDDL`, `LiveBind`, `GhostBranch`, `AgentWasm`, `SemCacheWire`, `ContractSQL`, `DataLease`, `AWP`, `KV-SQL`, `CausalTrace`, `BudgetSQL`, `SemanticSQL`, `MeshSync`, and `ShadowCut`.
- **`crates/oads-core`:** `#![forbid(unsafe_code)]`, zero external runtime dependency Rust crate providing ASTs, canonical JSON (RFC 8785), SHA-256 / HMAC-SHA256, `TrustTags` bitmasks/envelopes/policies, `SpecTX` guard evaluators, shared traits, and SQLSTATE definitions (`MSRV 1.85`).
- **`crates/oads-tck`:** Black-box conformance test runner (`oads-tck`) supporting `--self-test`, live HTTP/PG wire conformance suites (`CATALOG`, `OADS-001`–`020`, `PG-WIRE`).
- **Standardization & governance artifacts:** LF Community Specification governance charter (`GOVERNANCE.md`), `DCO.txt`, `TRADEMARKS.md`, 5 compilation-ready IETF Internet-Drafts (`ietf-drafts/`), and RFC 6838 / OCI v1.1 media-type registration (`oci-registration/`).
- **CI & release workflows:** `fmt`, `clippy -D warnings`, `--all-features` / `--no-default-features` test matrix, `oads-tck --self-test`, MSRV `1.85` check, and optional tag-driven `crates.io` publish workflow.
