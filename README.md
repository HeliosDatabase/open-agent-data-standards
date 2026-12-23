# Open Agent-Data Standards (`OADS` v0.1 Spec / `0.2.0` Crates)

[![Crates.io oads-core](https://img.shields.io/crates/v/oads-core.svg?label=oads-core)](https://crates.io/crates/oads-core)
[![Crates.io oads-tck](https://img.shields.io/crates/v/oads-tck.svg?label=oads-tck)](https://crates.io/crates/oads-tck)
[![License: Apache-2.0](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](LICENSE)
[![Specs: CC-BY-4.0](https://img.shields.io/badge/Specs-CC--BY--4.0-green.svg)](rfcs/)
[![Zenodo DOI](https://img.shields.io/badge/Zenodo-Omnibus_DOI_Pending-orange.svg)](https://zenodo.org)

**Canonical hub for `OADS-001` through `OADS-020`:** 20 vendor-neutral open standards for AI-agent transactional safety, copy-on-write RL gyms, cell-level prompt-injection taint tracking, KV-cache-stable context compilation, OCI cognitive bundles (`.mind`), and single-binary multi-protocol data twins.

- **Organization:** `github.com/HeliosDatabase/open-agent-data-standards`
- **Reference Engine:** *Powered by HeliosDB* (`HeliosDB-Nano` Apache-2.0, `HeliosDB-Proxy` Apache-2.0, `HeliosDB-Lite` Commercial, `HeliosDB-Full` Commercial)
- **Zero-Storage Core Crate:** [`oads-core`](crates/oads-core/README.md) (`#![forbid(unsafe_code)]`, zero external dependencies by default, optional `serde`, MSRV `1.85`)
- **Black-Box Wire Conformance Runner:** [`oads-tck`](crates/oads-tck/README.md) (`#![forbid(unsafe_code)]`, zero external dependencies by default, optional `tls` via `rustls`, pure-Rust SCRAM-SHA-256)

## Installation

```bash
# Add core library to Cargo.toml
cargo add oads-core            # or with serde: cargo add oads-core --features serde

# Install the black-box conformance runner CLI
cargo install oads-tck         # or with HTTPS/TLS: cargo install oads-tck --features tls
```

## Workspace Layout

```text
open-agent-data-standards/
├── Cargo.toml
├── LICENSE                       # Apache-2.0 (RFC prose: CC-BY-4.0 / LF Community Spec 1.0)
├── GOVERNANCE.md                 # LF Community Specification governance & AAIF TSC transition charter
├── DCO.txt                       # Developer Certificate of Origin v1.1
├── TRADEMARKS.md                 # Strict Schedule A (neutral specs) vs. Schedule B (HeliosDB marks)
├── crates/
│   ├── oads-core/                # Shared AST, RFC 8785 JCS, SHA-256/HMAC, traits, SQLSTATEs
│   └── oads-tck/                 # Black-box HTTP/TLS + PG wire (SCRAM) conformance harness
├── rfcs/                         # All 20 standalone v0.1 Open Standard RFCs (`01`..`20`)
├── ietf-drafts/                  # 5 compilation-ready kramdown-rfc IETF Internet-Drafts (`-00`)
└── oci-registration/             # RFC 6838 IANA media-type registration & OCI v1.1 artifact spec
```

## Dual-Track Standardization & Governance

- **Primary Track (MCP Playbook → LF AAIF):** Governed from Day 1 under [GOVERNANCE.md](GOVERNANCE.md) (LF Community Specification 1.0 + [DCO.txt](DCO.txt) + [TRADEMARKS.md](TRADEMARKS.md)) to enable clean vendor-neutral transition to the Linux Foundation **Agentic AI Foundation (AAIF)**.
- **Parallel Wire/IANA Track (IETF):** Thin HTTP header, JWT capability claim, HTTP `402` metering, COSE/SCITT PQ receipt, and ISE Informational drafts live in [ietf-drafts/README.md](ietf-drafts/README.md).
- **Container/Artifact Track (OCI & IANA `vnd.`):** RFC 6838 media-type registration forms for `.mind` live in [oci-registration/ocb-mind-iana-media-types.md](oci-registration/ocb-mind-iana-media-types.md).

## Quick Verification

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo run -p oads-tck -- --self-test
```

## Live Public Repositories (`github.com/HeliosDatabase`)

| Repository | Standards / Role |
|---|---|
| [`open-agent-data-standards`](https://github.com/HeliosDatabase/open-agent-data-standards) | All 20 RFCs (`01`–`20`), `oads-core`, and `oads-tck` |
| [`spectx`](https://github.com/HeliosDatabase/spectx) | `OADS-001` SpecTX / DataPR (`spectx-proxy`) |
| [`trusttags`](https://github.com/HeliosDatabase/trusttags) | `OADS-003` TrustTags (`trusttags-proxy`, `X-Trust-Envelope`) |
| [`agent-data-tools`](https://github.com/HeliosDatabase/agent-data-tools) | 7 shipped binaries: `ghostbranch` (`OADS-009`), `semcache-proxy` (`OADS-011`), `contractsql` (`OADS-012`), `datalease` (`OADS-013`), `causaltrace` (`OADS-016`), `budgetsql-proxy` (`OADS-017`), `shadowcut` (`OADS-020`) |
| [`HeliosDB-Proxy`](https://github.com/HeliosDatabase/HeliosDB-Proxy) | Reference PostgreSQL proxy with `oads` HTTP/wire seams |
| [`HeliosDB-Nano`](https://github.com/HeliosDatabase/HeliosDB-Nano) | Embedded/server Apache-2.0 reference storage engine |

## Spec-Only / Planned Standalone Implementations

The following standards are specified in `rfcs/` and modeled in `oads-core` / `oads-tck` (`status = StandardStatus::SpecOnly` in `ALL_STANDARDS`), and do **not** yet have separate standalone public repositories:

- `OADS-002` BranchGym (`rfcs/02-*`)
- `OADS-004` CtxQL (`rfcs/04-*`)
- `OADS-005` OCB `.mind` (`rfcs/05-*`)
- `OADS-006` PolySpec (`rfcs/06-*`)
- `OADS-007` ToolDDL, `OADS-008` LiveBind, `OADS-010` AgentWASM, `OADS-014` AWP, `OADS-015` KVSQL, `OADS-018` SemanticSQL, `OADS-019` MeshSync
