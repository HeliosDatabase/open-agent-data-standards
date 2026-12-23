# `oads-tck`

[![Crates.io](https://img.shields.io/crates/v/oads-tck.svg)](https://crates.io/crates/oads-tck)
[![docs.rs](https://docs.rs/oads-tck/badge.svg)](https://docs.rs/oads-tck)
[![License: Apache-2.0](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](https://github.com/HeliosDatabase/open-agent-data-standards/blob/main/LICENSE)

Black-box conformance test runner (**TCK**) for the **Open Agent-Data Standards (`OADS-001`–`020`)**.

- **`#![forbid(unsafe_code)]`**
- **Zero external runtime dependencies by default** (`std` + `oads-core` only)
- **Optional `tls` feature:** enables `https://` targets via `rustls` (`ring` provider) + `webpki-roots`
- **MSRV:** Rust `1.85`

## Installation

Default (zero external dependencies, `http://` + PostgreSQL v3 wire):

```bash
cargo install oads-tck
```

With HTTPS/TLS support:

```bash
cargo install oads-tck --features tls
```

## Usage

```bash
# Offline RFC & canonical conformance self-test
oads-tck --self-test

# Print the 20-standard registry (status: published vs spec-only)
oads-tck --list

# Live black-box conformance check against an HTTP control plane + PG wire listener
oads-tck \
  --http-url http://127.0.0.1:8080 \
  --pg-addr 127.0.0.1:5432 \
  --pg-user postgres \
  --pg-db postgres \
  --suite ALL \
  --json-out tck-report.json
```

For password-protected PostgreSQL backends, pass `--pg-password <pw>` or set `PGPASSWORD`.

## CLI Flags

| Flag | Default | Description |
|---|---|---|
| `--self-test` | default | Run offline canonical/RFC/security conformance checks |
| `--list` | — | Print all 20 OADS standards with wave, status, repo, and license |
| `--http-url <url>` | — | Base URL for live HTTP/1.1 conformance checks (`https://` requires `--features tls`) |
| `--pg-addr <host:port>` | — | Optional PostgreSQL v3 wire address for `SELECT 1` probe |
| `--pg-user <user>` | `postgres` | PostgreSQL startup user |
| `--pg-password <pw>` | `$PGPASSWORD` | Password for cleartext or `SCRAM-SHA-256` auth |
| `--pg-db <db>` | `postgres` | PostgreSQL startup database name |
| `--suite <list>` | `ALL` | Comma-separated subset: `ALL`, `WAVE1`, `WAVE2`, `WAVE3`, or `OADS-001`..`OADS-020` |
| `--api-key <token>` | — | Bearer token sent in `Authorization` header |
| `--timeout-secs <n>` | `5` | TCP connect/read/write timeout in seconds |
| `--json-out <path>` | — | Write canonical JSON report (exits non-zero on write failure) |
| `-h`, `--help` | — | Print CLI usage |
| `-V`, `--version` | — | Print crate and spec version |

## Protocol Support

- **HTTP/1.1:** handles `Content-Length`, `Transfer-Encoding: chunked`, and optional `https://` (`--features tls`).
- **PostgreSQL v3 Wire:** supports `trust` (`AuthenticationOk`), `cleartext` (`AuthenticationCleartextPassword`), and `SCRAM-SHA-256` (`AuthenticationSASL` with PBKDF2-HMAC-SHA256 and server signature verification, implemented in pure safe Rust).
- **Negative & Positive Live Checks:** verifies both happy paths and fail-closed SQLSTATE rejections for `OADS-001` (`404`/`SX001`), `OADS-003` (clean allow + tainted `403`/`TT001`), `OADS-006` (`501`/`PS001`), and `OADS-017` (under-budget allow + over-budget `429`/`BS001`).

## Links

- Specification repository & RFCs (`01`–`20`): https://github.com/HeliosDatabase/open-agent-data-standards
- Core crate (`oads-core`): https://crates.io/crates/oads-core
- License: Apache-2.0
