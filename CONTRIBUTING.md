# Contributing to Open Agent-Data Standards (`OADS`)

Thank you for helping keep `OADS-001` through `OADS-020` open, vendor-neutral, and rigorously testable.

## Developer Certificate of Origin (DCO)

Every commit must include a `Signed-off-by` trailer certifying agreement with [DCO.txt](DCO.txt):

```bash
git commit -s -m "docs(rfc-01): clarify guard evaluation timing"
```

## Governance & Scope

- Standards governance follows [GOVERNANCE.md](GOVERNANCE.md) (Linux Foundation Community Specification 1.0 framework).
- Trademark separation between neutral standard marks and reference-engine marks is defined in [TRADEMARKS.md](TRADEMARKS.md).
- `crates/oads-core` remains `#![forbid(unsafe_code)]` with zero external runtime dependencies in `v0.1`.

## Local Verification Checklist

Before opening a pull request, run:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --all-features --locked
cargo test --workspace --no-default-features --locked
cargo run --locked -p oads-tck -- --self-test
```

## Submitting RFC or Code Changes

1. Open an issue describing the protocol, SQLSTATE, or conformance change.
2. Keep RFC prose vendor-neutral (CC-BY-4.0) and code under Apache-2.0 (`LICENSE`).
3. Include unit tests or `oads-tck` conformance assertions for any normative change.
