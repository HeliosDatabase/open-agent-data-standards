# `oads-core`

[![Crates.io](https://img.shields.io/crates/v/oads-core.svg)](https://crates.io/crates/oads-core)
[![docs.rs](https://docs.rs/oads-core/badge.svg)](https://docs.rs/oads-core)
[![License: Apache-2.0](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](https://github.com/HeliosDatabase/open-agent-data-standards/blob/main/LICENSE)

Zero-storage, vendor-neutral core traits, parsers, canonical codecs (RFC 8785 JCS, RFC 6234 SHA-256, RFC 2104 HMAC-SHA256), and deterministic SQLSTATE/HTTP error mappings for the **Open Agent-Data Standards (`OADS-001`–`020`)**.

- **`#![forbid(unsafe_code)]`** on every module
- **Zero external dependencies by default** (`std`-only; optional `serde` derive support)
- **MSRV:** Rust `1.85`
- **Spec Version:** `OADS_SPEC_VERSION = "0.1.0"`

## Installation

```toml
[dependencies]
oads-core = "0.2"
```

With optional `serde` derives:

```toml
[dependencies]
oads-core = { version = "0.2", features = ["serde"] }
```

Minimal Wave 1 subset (no Wave 2/3 modules):

```toml
[dependencies]
oads-core = { version = "0.2", default-features = false, features = ["spectx", "trusttags"] }
```

## Feature Flags

| Feature | Default | Description |
|---|---|---|
| `wave1` | Yes | Enables `spectx`, `branchgym`, `trusttags`, `ctxql`, `ocb-mind`, `polyspec` |
| `spectx` | Via `wave1` | `OADS-001` SpecTX / DataPR parser, guard rules, and signed manifest |
| `branchgym` | Via `wave1` | `OADS-002` BranchGym episode and step-outcome DTOs |
| `trusttags` | Via `wave1` | `OADS-003` TrustTags bitmask, policies, and signed `X-Trust-Envelope` |
| `ctxql` | Via `wave1` | `OADS-004` CtxQL KV-prefix-stable greedy context compiler |
| `ocb-mind` | Via `wave1` | `OADS-005` OCI v1.1 5-plane cognitive bundle manifest validator |
| `polyspec` | Via `wave1` | `OADS-006` PolySpec multi-protocol fail-closed fidelity gate |
| `wave2` | Yes | `OADS-007`–`013` descriptors, keyed PII masking, WASM header check, leases |
| `wave3` | Yes | `OADS-014`–`020` descriptors, SLA budgets, semantic constraints, blind deltas, shadow cut |
| `serde` | No | Optional `serde::Serialize` / `serde::Deserialize` derives (`Serialize` on `StandardDescriptor`) |

## Quickstart

### Parse a `SpecTX` Proposal (`OADS-001`)

```rust
use oads_core::spectx::{parse_spectx_sql, SpecTxStmt};

let stmt = parse_spectx_sql(
    "BEGIN PROPOSAL 'refund-492' TTL '15m' GUARD (SELECT SUM(balance) FROM ledger) >= 0;"
).unwrap();
assert!(matches!(stmt, SpecTxStmt::BeginProposal { ttl_secs: 900, .. }));
```

### Signed `X-Trust-Envelope` & Lethal-Trifecta Policy (`OADS-003`)

```rust
use oads_core::trusttags::{SignedTrustEnvelope, TaintPolicy, TrustBitmask};

let secret = b"example-signing-key";
let mask = TrustBitmask::TRUSTED_SYSTEM.join(TrustBitmask::UNTRUSTED_WEB);
let env = SignedTrustEnvelope::try_sign("sess-1", mask, 1_760_000_000, vec!["web:1".into()], secret).unwrap();
let header = env.to_header_value();

let verified = SignedTrustEnvelope::parse_and_verify_with_window(&header, secret, 1_760_000_030, 300, 60).unwrap();
let policy = TaintPolicy {
    name: "block_poisoned_writes".into(),
    deny_when_taint_intersects: TrustBitmask::UNTRUSTED_WEB,
    protected_tables: vec!["payments".into()],
};
assert_eq!(policy.check_write(verified.mask, "payments").unwrap_err().sqlstate(), "TT001");
```

### KV-Prefix-Stable Context Compilation (`OADS-004`)

```rust
use oads_core::ctxql::{compile_knapsack_context, ContextChunk, ContextTier};

let compiled = compile_knapsack_context(vec![
    ContextChunk {
        id: "sys".into(), table: "rules".into(), pk: "1".into(), scn: 1,
        tier: ContextTier::Pinned, tokens: 20, utility_score: 1.0, content: "policy".into(),
    },
], 100).unwrap();
assert_eq!(compiled.prefix_hash_chunks, 1);
```

### Keyed PII Masking (`OADS-009`)

```rust
use oads_core::wave2::{MaskKind, MaskRule};

let rule = MaskRule { table: "users".into(), column: "email".into(), kind: MaskKind::Synthetic };
let masked = rule.apply_text_keyed("alice@example.com", b"tenant-hmac-key");
assert!(masked.ends_with("@example.invalid"));
assert!(!masked.contains("alice"));
```

## Links

- Specification repository & RFCs (`01`–`20`): https://github.com/HeliosDatabase/open-agent-data-standards
- Conformance runner (`oads-tck`): https://crates.io/crates/oads-tck
- Reference implementations: [`spectx`](https://github.com/HeliosDatabase/spectx), [`trusttags`](https://github.com/HeliosDatabase/trusttags), [`agent-data-tools`](https://github.com/HeliosDatabase/agent-data-tools)
- License: Apache-2.0
