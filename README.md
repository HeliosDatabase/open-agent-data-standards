# Open Agent-Data Standards (`OADS` v0.1)

[![License: Apache-2.0](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](LICENSE)
[![Specs: CC-BY-4.0](https://img.shields.io/badge/Specs-CC--BY--4.0-green.svg)](rfcs/)
[![Zenodo DOI](https://img.shields.io/badge/Zenodo-Omnibus_DOI_Pending-orange.svg)](https://zenodo.org)

**Canonical hub for `OADS-001` through `OADS-020`:** 20 vendor-neutral open standards for AI-agent transactional safety, copy-on-write RL gyms, cell-level prompt-injection taint tracking, KV-cache-stable context compilation, OCI cognitive bundles (`.mind`), and single-binary multi-protocol data twins.

- **Organization:** `github.com/HeliosDatabase/open-agent-data-standards`
- **Reference Engine:** *Powered by HeliosDB* (`HeliosDB-Nano` Apache-2.0, `HeliosDB-Proxy` Apache-2.0, `HeliosDB-Lite` Commercial, `HeliosDB-Full` Commercial)
- **Zero-Storage Core Crate:** `crates/oads-core` (`#![forbid(unsafe_code)]`, zero external runtime dependencies in v0.1)
- **Black-Box Wire Conformance Runner:** `crates/oads-tck`

## Workspace Layout

```text
open-agent-data-standards/
├── Cargo.toml
├── LICENSE                       # Apache-2.0 (RFC prose: CC-BY-4.0 / LF Community Spec 1.0)
├── GOVERNANCE.md                 # LF Community Specification governance & AAIF TSC transition charter
├── DCO.txt                       # Developer Certificate of Origin v1.1
├── TRADEMARKS.md                 # Strict Schedule A (neutral specs) vs. Schedule B (HeliosDB marks)
├── crates/
│   ├── oads-core/                # Shared AST, canonical JSON (RFC 8785), SHA-256, traits, SQLSTATEs
│   └── oads-tck/                 # Black-box conformance harness (`oads-tck`)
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
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo run -p oads-tck -- --self-test
```

## Flagship Repositories Under `github.com/HeliosDatabase`

- `HeliosDatabase/spectx` (`OADS-001`, Apache-2.0) — `SpecTX` / `DataPR` (`PROPOSE`, `GUARD`, `PROVE`, `RACE`, `PROMOTE`)
- `HeliosDatabase/branchgym` (`OADS-002`, MIT) — `0.45 ms` live-DB RL / GRPO Gymnasium standard
- `HeliosDatabase/trusttags` (`OADS-003`, Apache-2.0) — Storage-kernel cell taint propagation & `X-Trust-Envelope`
- `HeliosDatabase/ctxql` (`OADS-004`, Apache-2.0) — Declarative token-knapsack & `KV_PREFIX_STABLE` context compiler
- `HeliosDatabase/ocb-mind` (`OADS-005`, MIT) — OCI `.mind` living AI brain container (`1 Container = 1 Engine`)
- `HeliosDatabase/polyspec` (`OADS-006`, Apache-2.0) — `dbstack.yaml` compose-to-single-binary multi-DB twin
