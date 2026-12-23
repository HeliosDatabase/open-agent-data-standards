#![forbid(unsafe_code)]
//! `oads-tck`: Black-box conformance test runner for Open Agent-Data Standards (`OADS-001`–`020`).
//!
//! Zero external runtime dependencies by default (`std` + `oads-core` only) and `#![forbid(unsafe_code)]`.
//! Enable `--features tls` for `https://` targets via `rustls` + `webpki-roots`.

use oads_core::ctxql::{compile_knapsack_context, ContextChunk, ContextTier};
use oads_core::jcs::JsonValue;
use oads_core::ocb::{CognitivePlane, OcbLayer, OcbManifest};
use oads_core::polyspec::{FidelityLevel, PolySpecStack, ProtocolBinding};
use oads_core::sha256::{constant_time_eq, hmac_sha256, oci_digest, sha256_bytes, sha256_hex};
use oads_core::spectx::{parse_spectx_sql, DataPrManifest, GuardEvaluation};
use oads_core::trusttags::{TaintPolicy, TrustBitmask};
use oads_core::wave2::{
    validate_wasm_module, DataLease, MaskKind, MaskRule, SchemaContract, WasmSandboxLimits,
};
use oads_core::wave3::{
    BlindDeltaEnvelope, QueryBudget, SemanticConstraintSpec, ShadowParityReport,
};
use oads_core::{StandardStatus, ALL_STANDARDS, OADS_SPEC_VERSION};
use std::collections::BTreeSet;
use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const CRATE_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug)]
struct CheckResult {
    id: String,
    passed: bool,
    detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ParsedUrl {
    is_https: bool,
    authority: String,
    host: String,
    port: u16,
    base_path: String,
}

#[derive(Debug, Clone)]
struct PgConfig {
    addr: String,
    user: String,
    password: Option<String>,
    db: String,
    timeout: Duration,
}

fn print_help() {
    println!(
        "oads-tck {CRATE_VERSION} (OADS spec v{OADS_SPEC_VERSION})\n\
Black-box conformance test runner for Open Agent-Data Standards (OADS-001..020).\n\n\
USAGE:\n\
  oads-tck [--self-test]\n\
  oads-tck --list\n\
  oads-tck --http-url <url> [OPTIONS]\n\n\
OPTIONS:\n\
  --self-test            Run offline canonical/RFC/security checks (default)\n\
  --list                 Print the 20-standard registry with publication status\n\
  --http-url <url>       Target HTTP/1.1 control plane (https:// requires --features tls)\n\
  --pg-addr <host:port>  Optional PostgreSQL v3 wire address for SELECT 1 probe\n\
  --pg-user <user>       PostgreSQL user (default: postgres)\n\
  --pg-password <pw>     PostgreSQL password (falls back to PGPASSWORD env var)\n\
  --pg-db <db>           PostgreSQL database (default: postgres)\n\
  --suite <list>         ALL, WAVE1, WAVE2, WAVE3, or OADS-001..020 (default: ALL)\n\
  --api-key <token>      Bearer token for Authorization header\n\
  --timeout-secs <n>     TCP connect/read/write timeout in seconds (default: 5)\n\
  --json-out <path>      Write canonical JSON report to <path>\n\
  -h, --help             Print this help message\n\
  -V, --version          Print version information"
    );
}

fn run_self_test() -> Result<usize, String> {
    let mut passed = 0usize;

    // 1. SHA-256 NIST vector
    if sha256_hex(b"abc") != "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad" {
        return Err("SHA-256 NIST vector failed".into());
    }
    passed += 1;

    // 2. OADS-001 SpecTX parser & manifest
    parse_spectx_sql("BEGIN PROPOSAL 'tck-1' TTL '10m' GUARD (SELECT COUNT(*) FROM ledger) >= 0;")
        .map_err(|e| e.to_string())?;
    parse_spectx_sql(
        "RACE 8 PROPOSALS FOR 'opt' SCORE BY (SELECT score FROM evals) PROMOTE TOP 1 WITH REBASE;",
    )
    .map_err(|e| e.to_string())?;
    let manifest = DataPrManifest {
        spec_version: OADS_SPEC_VERSION.into(),
        proposal: "tck-1".into(),
        base_branch: "main".into(),
        base_scn: 42,
        rows_inserted: 1,
        rows_updated: 0,
        rows_deleted: 0,
        guards: vec![GuardEvaluation {
            expr: "count >= 0".into(),
            passed: true,
            observed_value: "1".into(),
        }],
        actor_role: "agent".into(),
        model_id: "tck-runner".into(),
    };
    if !manifest.all_guards_passed() || !manifest.digest().starts_with("sha256:") {
        return Err("OADS-001 manifest proof failed".into());
    }
    passed += 1;

    // 3. OADS-003 TrustTags write gate
    let policy = TaintPolicy {
        name: "tck_no_poisoned_writes".into(),
        deny_when_taint_intersects: TrustBitmask::UNTRUSTED_WEB,
        protected_tables: vec!["payments".into()],
    };
    let tainted = TrustBitmask::TRUSTED_SYSTEM.join(TrustBitmask::UNTRUSTED_WEB);
    match policy.check_write(tainted, "payments") {
        Err(e) if e.sqlstate() == "TT001" => passed += 1,
        other => return Err(format!("OADS-003 expected TT001, got: {other:?}")),
    }

    // 4. OADS-004 CtxQL context compiler
    let compiled = compile_knapsack_context(
        vec![
            ContextChunk {
                id: "p1".into(),
                table: "rules".into(),
                pk: "1".into(),
                scn: 1,
                tier: ContextTier::Pinned,
                tokens: 20,
                utility_score: 1.0,
                content: "policy".into(),
            },
            ContextChunk {
                id: "r1".into(),
                table: "kb".into(),
                pk: "7".into(),
                scn: 9,
                tier: ContextTier::Ranked,
                tokens: 30,
                utility_score: 0.9,
                content: "doc".into(),
            },
        ],
        60,
    )
    .map_err(|e| e.to_string())?;
    if compiled.total_tokens != 50 || compiled.prefix_hash_chunks != 1 {
        return Err("OADS-004 knapsack result mismatch".into());
    }
    passed += 1;

    // 5. OADS-005 OCB 5-plane validation
    let ocb = OcbManifest {
        schema_version: 2,
        name: "ghcr.io/heliosdatabase/tck-brain".into(),
        version: OADS_SPEC_VERSION.into(),
        engine_profile: "1-container-nano".into(),
        layers: vec![
            OcbLayer {
                plane: CognitivePlane::WorkingSql,
                digest: oci_digest(b"1"),
                size_bytes: 1,
                encrypted_zke: false,
            },
            OcbLayer {
                plane: CognitivePlane::SemanticVectors,
                digest: oci_digest(b"2"),
                size_bytes: 1,
                encrypted_zke: false,
            },
            OcbLayer {
                plane: CognitivePlane::CausalGraph,
                digest: oci_digest(b"3"),
                size_bytes: 1,
                encrypted_zke: false,
            },
            OcbLayer {
                plane: CognitivePlane::ProceduralSkills,
                digest: oci_digest(b"4"),
                size_bytes: 1,
                encrypted_zke: false,
            },
            OcbLayer {
                plane: CognitivePlane::MerkleLedger,
                digest: oci_digest(b"5"),
                size_bytes: 1,
                encrypted_zke: false,
            },
        ],
    };
    ocb.validate().map_err(|e| e.to_string())?;
    passed += 1;

    // 6. OADS-006 PolySpec fail-closed check
    let stack = PolySpecStack {
        name: "tck-stack".into(),
        engine_tier: "nano".into(),
        branch_per_test: true,
        bindings: vec![ProtocolBinding {
            protocol: "postgres".into(),
            port: 5432,
            fidelity: FidelityLevel::FullNative,
        }],
    };
    stack.validate_fail_closed().map_err(|e| e.to_string())?;
    passed += 1;

    // 7. Wave 2 offline conformance checks (keyed PII masking)
    let mask = MaskRule {
        table: "users".into(),
        column: "email".into(),
        kind: MaskKind::Synthetic,
    };
    let masked = mask.apply_text_keyed("tck@example.com", b"tck-secret-key");
    if !masked.ends_with("@example.invalid") || masked.contains("tck@") {
        return Err("OADS-009 keyed synthetic mask failed".into());
    }
    let wasm = [0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00];
    validate_wasm_module(&wasm, &WasmSandboxLimits::default()).map_err(|e| e.to_string())?;
    let contract = SchemaContract {
        name: "orders_v1".into(),
        version: 1,
        table: "orders".into(),
        required_columns: vec!["id".into()],
        lenses: vec![],
    };
    contract
        .validate_columns(&["id".into()])
        .map_err(|e| e.to_string())?;
    let lease = DataLease {
        lease_id: "tck".into(),
        principal: "agent".into(),
        tables: vec!["orders".into()],
        max_rows: 10,
        expires_at_unix_secs: 9_999_999_999,
        client_key_hash: None,
        revoked: false,
    };
    lease
        .check_access("orders", 5, 1, None)
        .map_err(|e| e.to_string())?;
    passed += 1;

    // 8. Wave 3 offline conformance checks (incl. NaN fail-closed)
    let budget = QueryBudget {
        max_latency_ms: 100,
        max_rows_scanned: 50,
        priority: 1,
        allow_approximate: true,
        max_error_pct: 1.5,
    };
    if !budget.check_scan_rows(100).map_err(|e| e.to_string())? {
        return Err("OADS-017 approximate fallback mismatch".into());
    }
    let delta = BlindDeltaEnvelope {
        peer_id: "edge-1".into(),
        clock_seq: 1,
        ciphertext_digest: oci_digest(b"cipher"),
        ciphertext_bytes: 6,
        key_id: "k1".into(),
    };
    delta.validate().map_err(|e| e.to_string())?;
    let sem = SemanticConstraintSpec {
        name: "min_cos".into(),
        table: "docs".into(),
        column: "emb".into(),
        min_similarity: 0.7,
    };
    if sem.check_similarity(f64::NAN).is_ok() {
        return Err("OADS-018 failed to reject NaN cosine similarity".into());
    }
    let report = ShadowParityReport {
        cut_id: "c1".into(),
        primary_branch: "main".into(),
        shadow_branch: "twin".into(),
        queries_compared: 10,
        mismatches: 0,
    };
    report.can_promote().map_err(|e| e.to_string())?;
    passed += 1;

    // 9. RFC 8785 JCS UTF-16 ordering & NaN rejection
    let jcs_obj = JsonValue::object(vec![
        ("\u{fb33}", JsonValue::Int(1)),
        ("\u{1f600}", JsonValue::Int(2)),
    ]);
    if jcs_obj.try_to_canonical_json().map_err(|e| e.to_string())?
        != "{\"\u{1f600}\":2,\"\u{fb33}\":1}"
    {
        return Err("RFC 8785 UTF-16 key ordering failed".into());
    }
    if JsonValue::Float(f64::NAN).try_to_canonical_json().is_ok() {
        return Err("RFC 8785 JCS failed to reject NaN".into());
    }
    passed += 1;

    Ok(passed)
}

fn parse_http_url(url: &str) -> Result<ParsedUrl, String> {
    let (is_https, default_port, rest) = if let Some(r) = url.strip_prefix("https://") {
        (true, 443u16, r)
    } else if let Some(r) = url.strip_prefix("http://") {
        (false, 80u16, r)
    } else {
        return Err(format!(
            "unsupported URL scheme (expected http:// or https://): {url}"
        ));
    };

    let (authority, path_rest) = match rest.find('/') {
        Some(idx) => (&rest[..idx], &rest[idx..]),
        None => (rest, ""),
    };
    let authority = authority.trim();
    if authority.is_empty() {
        return Err(format!("missing host in URL: {url}"));
    }

    let (host, port) = if let Some(after_open) = authority.strip_prefix('[') {
        let (ipv6, tail) = after_open
            .split_once(']')
            .ok_or_else(|| format!("unterminated IPv6 host in URL: {url}"))?;
        let port = if let Some(port_str) = tail.strip_prefix(':') {
            port_str
                .parse::<u16>()
                .map_err(|_| format!("invalid port in URL: {url}"))?
        } else if tail.is_empty() {
            default_port
        } else {
            return Err(format!("invalid authority in URL: {url}"));
        };
        (ipv6.to_string(), port)
    } else if let Some((h, port_str)) = authority.rsplit_once(':') {
        let port = port_str
            .parse::<u16>()
            .map_err(|_| format!("invalid port in URL: {url}"))?;
        (h.to_string(), port)
    } else {
        (authority.to_string(), default_port)
    };

    let base_path = path_rest.trim_end_matches('/').to_string();
    Ok(ParsedUrl {
        is_https,
        authority: authority.to_string(),
        host,
        port,
        base_path,
    })
}

fn decode_chunked_body(raw: &[u8]) -> Result<String, String> {
    let mut pos = 0usize;
    let mut out = Vec::new();
    loop {
        let rel_end = raw[pos..]
            .windows(2)
            .position(|w| w == b"\r\n")
            .ok_or_else(|| "malformed chunked response: missing size CRLF".to_string())?;
        let size_line = std::str::from_utf8(&raw[pos..pos + rel_end])
            .map_err(|_| "malformed chunked response: non-UTF8 size line".to_string())?;
        let hex_size = size_line.split(';').next().unwrap_or(size_line).trim();
        let chunk_len = usize::from_str_radix(hex_size, 16)
            .map_err(|_| format!("malformed chunked response: invalid size '{hex_size}'"))?;
        pos += rel_end + 2;
        if chunk_len == 0 {
            break;
        }
        let end = pos
            .checked_add(chunk_len)
            .ok_or_else(|| "malformed chunked response: size overflow".to_string())?;
        if end + 2 > raw.len() {
            return Err("malformed chunked response: truncated chunk".to_string());
        }
        out.extend_from_slice(&raw[pos..end]);
        if &raw[end..end + 2] != b"\r\n" {
            return Err("malformed chunked response: missing chunk terminator CRLF".to_string());
        }
        pos = end + 2;
    }
    Ok(String::from_utf8_lossy(&out).into_owned())
}

fn parse_http_response(raw: &[u8]) -> Result<(u16, String), String> {
    let split = raw
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .ok_or_else(|| "invalid HTTP response: missing header terminator".to_string())?;
    let head = String::from_utf8_lossy(&raw[..split]);
    let body_bytes = &raw[split + 4..];

    let mut lines = head.lines();
    let status = lines
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|c| c.parse::<u16>().ok())
        .unwrap_or(0);
    let is_chunked = lines.any(|l| {
        if let Some((k, v)) = l.split_once(':') {
            k.trim().eq_ignore_ascii_case("transfer-encoding")
                && v.to_ascii_lowercase().contains("chunked")
        } else {
            false
        }
    });
    let body = if is_chunked {
        decode_chunked_body(body_bytes)?
    } else {
        String::from_utf8_lossy(body_bytes).into_owned()
    };
    Ok((status, body))
}

fn connect_tcp(host: &str, port: u16, timeout: Duration) -> Result<TcpStream, String> {
    let addr = (host, port)
        .to_socket_addrs()
        .map_err(|e| format!("resolve {host}:{port}: {e}"))?
        .next()
        .ok_or_else(|| format!("no socket address for {host}:{port}"))?;
    let stream =
        TcpStream::connect_timeout(&addr, timeout).map_err(|e| format!("connect {addr}: {e}"))?;
    let _ = stream.set_read_timeout(Some(timeout));
    let _ = stream.set_write_timeout(Some(timeout));
    Ok(stream)
}

fn http_request(
    base_url: &str,
    method: &str,
    path: &str,
    body: Option<&str>,
    api_key: Option<&str>,
    timeout: Duration,
) -> Result<(u16, String), String> {
    let parsed = parse_http_url(base_url)?;
    let full_path = format!("{}{}", parsed.base_path, path);
    let payload = body.unwrap_or("");
    let mut req = format!(
        "{method} {full_path} HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n",
        parsed.authority
    );
    if body.is_some() {
        req.push_str("Content-Type: application/json\r\n");
        req.push_str(&format!("Content-Length: {}\r\n", payload.len()));
    }
    if let Some(key) = api_key {
        req.push_str(&format!("Authorization: Bearer {key}\r\n"));
    }
    req.push_str("\r\n");
    req.push_str(payload);

    let mut raw = Vec::new();
    if parsed.is_https {
        send_https_request(&parsed, req.as_bytes(), timeout, &mut raw)?;
    } else {
        let mut stream = connect_tcp(&parsed.host, parsed.port, timeout)?;
        stream
            .write_all(req.as_bytes())
            .map_err(|e| format!("write {path}: {e}"))?;
        stream
            .read_to_end(&mut raw)
            .map_err(|e| format!("read {path}: {e}"))?;
    }
    parse_http_response(&raw)
}

#[cfg(feature = "tls")]
fn send_https_request(
    parsed: &ParsedUrl,
    req_bytes: &[u8],
    timeout: Duration,
    out: &mut Vec<u8>,
) -> Result<(), String> {
    use rustls::pki_types::ServerName;
    use std::sync::Arc;

    #[allow(deprecated)] // ring provider kept to avoid native CMake/aws-lc-sys build deps
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let mut roots = rustls::RootCertStore::empty();
    roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    let config = rustls::ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(|e| format!("tls versions: {e}"))?
        .with_root_certificates(roots)
        .with_no_client_auth();
    let server_name = ServerName::try_from(parsed.host.clone())
        .map_err(|e| format!("invalid TLS server name '{}': {e}", parsed.host))?;
    let conn = rustls::ClientConnection::new(Arc::new(config), server_name)
        .map_err(|e| format!("tls client init: {e}"))?;
    let tcp = connect_tcp(&parsed.host, parsed.port, timeout)?;
    let mut tls = rustls::StreamOwned::new(conn, tcp);
    tls.write_all(req_bytes)
        .map_err(|e| format!("tls write: {e}"))?;
    tls.flush().map_err(|e| format!("tls flush: {e}"))?;
    match tls.read_to_end(out) {
        Ok(_) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof && !out.is_empty() => Ok(()),
        Err(e) => Err(format!("tls read: {e}")),
    }
}

#[cfg(not(feature = "tls"))]
fn send_https_request(
    _parsed: &ParsedUrl,
    _req_bytes: &[u8],
    _timeout: Duration,
    _out: &mut Vec<u8>,
) -> Result<(), String> {
    Err("https:// support requires rebuilding oads-tck with `--features tls`".to_string())
}

// ---------- Base64, PBKDF2-HMAC-SHA256 & SCRAM-SHA-256 (RFC 7677) ----------

const B64_CHARS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn base64_encode(input: &[u8]) -> String {
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = u32::from(chunk[0]);
        let b1 = if chunk.len() > 1 {
            u32::from(chunk[1])
        } else {
            0
        };
        let b2 = if chunk.len() > 2 {
            u32::from(chunk[2])
        } else {
            0
        };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(B64_CHARS[((n >> 18) & 0x3f) as usize] as char);
        out.push(B64_CHARS[((n >> 12) & 0x3f) as usize] as char);
        if chunk.len() > 1 {
            out.push(B64_CHARS[((n >> 6) & 0x3f) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(B64_CHARS[(n & 0x3f) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

fn b64_val(b: u8) -> Option<u32> {
    match b {
        b'A'..=b'Z' => Some(u32::from(b - b'A')),
        b'a'..=b'z' => Some(u32::from(b - b'a' + 26)),
        b'0'..=b'9' => Some(u32::from(b - b'0' + 52)),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    }
}

fn base64_decode(input: &str) -> Result<Vec<u8>, String> {
    let bytes = input.trim().as_bytes();
    if bytes.is_empty() {
        return Ok(Vec::new());
    }
    if bytes.len() % 4 != 0 {
        return Err("invalid base64 length".into());
    }
    let mut out = Vec::with_capacity(bytes.len() / 4 * 3);
    for chunk in bytes.chunks_exact(4) {
        let a = b64_val(chunk[0]).ok_or_else(|| "invalid base64 char".to_string())?;
        let b = b64_val(chunk[1]).ok_or_else(|| "invalid base64 char".to_string())?;
        let c_pad = chunk[2] == b'=';
        let d_pad = chunk[3] == b'=';
        let c = if c_pad {
            0
        } else {
            b64_val(chunk[2]).ok_or_else(|| "invalid base64 char".to_string())?
        };
        let d = if d_pad {
            0
        } else {
            b64_val(chunk[3]).ok_or_else(|| "invalid base64 char".to_string())?
        };
        let n = (a << 18) | (b << 12) | (c << 6) | d;
        out.push(((n >> 16) & 0xff) as u8);
        if !c_pad {
            out.push(((n >> 8) & 0xff) as u8);
        }
        if !d_pad {
            out.push((n & 0xff) as u8);
        }
    }
    Ok(out)
}

/// PBKDF2-HMAC-SHA256 producing a 32-byte key (single SHA-256 block, per RFC 5802 / RFC 7677).
fn pbkdf2_hmac_sha256_32(password: &[u8], salt: &[u8], iterations: u32) -> [u8; 32] {
    let mut block = Vec::with_capacity(salt.len() + 4);
    block.extend_from_slice(salt);
    block.extend_from_slice(&1u32.to_be_bytes());
    let mut u = hmac_sha256(password, &block);
    let mut out = u;
    for _ in 1..iterations {
        u = hmac_sha256(password, &u);
        for (o, b) in out.iter_mut().zip(u.iter()) {
            *o ^= b;
        }
    }
    out
}

fn generate_scram_nonce() -> String {
    let mut raw = [0u8; 18];
    if let Ok(mut f) = std::fs::File::open("/dev/urandom") {
        if f.read_exact(&mut raw).is_ok() {
            return base64_encode(&raw);
        }
    }
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let seed = format!("{}:{nanos}", std::process::id());
    let digest = sha256_bytes(seed.as_bytes());
    raw.copy_from_slice(&digest[..18]);
    base64_encode(&raw)
}

fn scram_client_first(nonce: &str) -> (String, String) {
    let bare = format!("n=,r={nonce}");
    (format!("n,,{bare}"), bare)
}

fn scram_client_final(
    password: &str,
    client_first_bare: &str,
    server_first: &str,
) -> Result<(String, String), String> {
    let mut r_val = None;
    let mut s_val = None;
    let mut i_val = None;
    for field in server_first.split(',') {
        if let Some(v) = field.strip_prefix("r=") {
            r_val = Some(v);
        } else if let Some(v) = field.strip_prefix("s=") {
            s_val = Some(v);
        } else if let Some(v) = field.strip_prefix("i=") {
            i_val = Some(v);
        }
    }
    let nonce = r_val.ok_or_else(|| "SCRAM server-first missing r=".to_string())?;
    let salt_b64 = s_val.ok_or_else(|| "SCRAM server-first missing s=".to_string())?;
    let iter_str = i_val.ok_or_else(|| "SCRAM server-first missing i=".to_string())?;
    let iterations: u32 = iter_str
        .parse()
        .map_err(|_| format!("SCRAM invalid iteration count: {iter_str}"))?;
    if iterations == 0 {
        return Err("SCRAM iteration count must be >= 1".into());
    }
    let salt = base64_decode(salt_b64)?;
    let salted_password = pbkdf2_hmac_sha256_32(password.as_bytes(), &salt, iterations);
    let client_key = hmac_sha256(&salted_password, b"Client Key");
    let stored_key = sha256_bytes(&client_key);
    let client_final_without_proof = format!("c=biws,r={nonce}");
    let auth_message = format!("{client_first_bare},{server_first},{client_final_without_proof}");
    let client_sig = hmac_sha256(&stored_key, auth_message.as_bytes());
    let mut client_proof = [0u8; 32];
    for i in 0..32 {
        client_proof[i] = client_key[i] ^ client_sig[i];
    }
    let server_key = hmac_sha256(&salted_password, b"Server Key");
    let server_sig = hmac_sha256(&server_key, auth_message.as_bytes());
    let final_msg = format!(
        "{client_final_without_proof},p={}",
        base64_encode(&client_proof)
    );
    Ok((final_msg, base64_encode(&server_sig)))
}

// ---------- PostgreSQL v3 Wire Client ----------

fn pg_read_frame(stream: &mut TcpStream) -> Result<(u8, Vec<u8>), String> {
    let mut hdr = [0u8; 5];
    stream
        .read_exact(&mut hdr)
        .map_err(|e| format!("pg read header: {e}"))?;
    let tag = hdr[0];
    let len = u32::from_be_bytes([hdr[1], hdr[2], hdr[3], hdr[4]]) as usize;
    if !(4..=16 * 1024 * 1024).contains(&len) {
        return Err(format!("invalid pg frame len {len}"));
    }
    let mut payload = vec![0u8; len - 4];
    if !payload.is_empty() {
        stream
            .read_exact(&mut payload)
            .map_err(|e| format!("pg read payload: {e}"))?;
    }
    Ok((tag, payload))
}

fn pg_write_msg(stream: &mut TcpStream, tag: u8, body: &[u8]) -> Result<(), String> {
    let len = (body.len() + 4) as u32;
    let mut pkt = Vec::with_capacity(body.len() + 5);
    pkt.push(tag);
    pkt.extend_from_slice(&len.to_be_bytes());
    pkt.extend_from_slice(body);
    stream.write_all(&pkt).map_err(|e| e.to_string())
}

fn pg_simple_query(cfg: &PgConfig, sql: &str) -> Result<String, String> {
    let (host, port_str) = cfg
        .addr
        .rsplit_once(':')
        .ok_or_else(|| format!("invalid --pg-addr (expected host:port): {}", cfg.addr))?;
    let host = host.trim_start_matches('[').trim_end_matches(']');
    let port: u16 = port_str
        .parse()
        .map_err(|_| format!("invalid --pg-addr port: {port_str}"))?;
    let mut stream = connect_tcp(host, port, cfg.timeout)?;

    // StartupMessage v3.0 (196608)
    let mut startup_body = Vec::new();
    startup_body.extend_from_slice(&196_608u32.to_be_bytes());
    startup_body.extend_from_slice(b"user\0");
    startup_body.extend_from_slice(cfg.user.as_bytes());
    startup_body.push(0);
    startup_body.extend_from_slice(b"database\0");
    startup_body.extend_from_slice(cfg.db.as_bytes());
    startup_body.extend_from_slice(b"\0\0");
    let startup_len = (startup_body.len() + 4) as u32;
    let mut startup = Vec::with_capacity(startup_body.len() + 4);
    startup.extend_from_slice(&startup_len.to_be_bytes());
    startup.extend_from_slice(&startup_body);
    stream.write_all(&startup).map_err(|e| e.to_string())?;

    // Authenticate and drain until ReadyForQuery ('Z')
    let mut scram_state: Option<(String, String)> = None;
    for _ in 0..64 {
        let (tag, payload) = pg_read_frame(&mut stream)?;
        match tag {
            b'R' if payload.len() >= 4 => {
                let code = u32::from_be_bytes([payload[0], payload[1], payload[2], payload[3]]);
                match code {
                    0 => {} // AuthenticationOk
                    3 => {
                        let pw = cfg.password.as_deref().ok_or_else(|| {
                            "PG server requested cleartext password; pass --pg-password or set PGPASSWORD".to_string()
                        })?;
                        let mut body = pw.as_bytes().to_vec();
                        body.push(0);
                        pg_write_msg(&mut stream, b'p', &body)?;
                    }
                    10 => {
                        let mechs = String::from_utf8_lossy(&payload[4..]);
                        if !mechs.split('\0').any(|m| m == "SCRAM-SHA-256") {
                            return Err(format!("unsupported PG SASL mechanisms: {mechs:?}"));
                        }
                        if cfg.password.is_none() {
                            return Err("PG server requested SCRAM-SHA-256; pass --pg-password or set PGPASSWORD".into());
                        }
                        let nonce = generate_scram_nonce();
                        let (first, bare) = scram_client_first(&nonce);
                        let mut body = b"SCRAM-SHA-256\0".to_vec();
                        body.extend_from_slice(&(first.len() as u32).to_be_bytes());
                        body.extend_from_slice(first.as_bytes());
                        pg_write_msg(&mut stream, b'p', &body)?;
                        scram_state = Some((bare, String::new()));
                    }
                    11 => {
                        let pw = cfg.password.as_deref().ok_or_else(|| {
                            "SCRAM-SHA-256 requires --pg-password or PGPASSWORD".to_string()
                        })?;
                        let (bare, _) = scram_state
                            .take()
                            .ok_or_else(|| "unexpected AuthenticationSASLContinue".to_string())?;
                        let server_first = std::str::from_utf8(&payload[4..])
                            .map_err(|_| "non-UTF8 SCRAM server-first".to_string())?;
                        let (client_final, expected_sig) =
                            scram_client_final(pw, &bare, server_first)?;
                        pg_write_msg(&mut stream, b'p', client_final.as_bytes())?;
                        scram_state = Some((bare, expected_sig));
                    }
                    12 => {
                        let server_final = std::str::from_utf8(&payload[4..])
                            .map_err(|_| "non-UTF8 SCRAM server-final".to_string())?;
                        let (_, expected_sig) = scram_state
                            .take()
                            .ok_or_else(|| "unexpected AuthenticationSASLFinal".to_string())?;
                        let presented = server_final
                            .strip_prefix("v=")
                            .ok_or_else(|| format!("SCRAM server-final error: {server_final}"))?;
                        if !constant_time_eq(expected_sig.as_bytes(), presented.as_bytes()) {
                            return Err("SCRAM-SHA-256 server signature mismatch".into());
                        }
                    }
                    other => {
                        return Err(format!("unsupported PG authentication type: {other}"));
                    }
                }
            }
            b'E' => {
                return Err(format!(
                    "pg auth error: {}",
                    String::from_utf8_lossy(&payload)
                ));
            }
            b'Z' => break,
            _ => {}
        }
    }

    let mut q_body = sql.as_bytes().to_vec();
    q_body.push(0);
    pg_write_msg(&mut stream, b'Q', &q_body)?;

    let mut collected = String::new();
    for _ in 0..64 {
        let (tag, payload) = pg_read_frame(&mut stream)?;
        if tag == b'E' || tag == b'C' || tag == b'D' {
            collected.push(tag as char);
            collected.push(':');
            collected.push_str(&String::from_utf8_lossy(&payload));
            collected.push('\n');
        }
        if tag == b'Z' {
            break;
        }
    }
    let _ = stream.write_all(&[b'X', 0, 0, 0, 4]);
    Ok(collected)
}

fn expand_suite(raw: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for tok in raw.split(',') {
        match tok.trim().to_ascii_uppercase().as_str() {
            "ALL" | "" => {
                for s in ALL_STANDARDS {
                    out.insert(s.id.to_string());
                }
            }
            "WAVE1" => {
                for s in ALL_STANDARDS.iter().filter(|s| s.wave == 1) {
                    out.insert(s.id.to_string());
                }
            }
            "WAVE2" => {
                for s in ALL_STANDARDS.iter().filter(|s| s.wave == 2) {
                    out.insert(s.id.to_string());
                }
            }
            "WAVE3" => {
                for s in ALL_STANDARDS.iter().filter(|s| s.wave == 3) {
                    out.insert(s.id.to_string());
                }
            }
            other => {
                out.insert(other.to_string());
            }
        }
    }
    out
}

fn run_live_suite(
    http_url: &str,
    pg_cfg: Option<&PgConfig>,
    api_key: Option<&str>,
    suite: &BTreeSet<String>,
    timeout: Duration,
) -> Vec<CheckResult> {
    let mut results = Vec::new();
    let check = |id: &str, ok: bool, detail: String, out: &mut Vec<CheckResult>| {
        out.push(CheckResult {
            id: id.to_string(),
            passed: ok,
            detail,
        });
    };

    if let Ok((st, body)) = http_request(
        http_url,
        "GET",
        "/v1/oads/standards",
        None,
        api_key,
        timeout,
    ) {
        check(
            "CATALOG",
            st == 200 && body.contains("OADS-020"),
            format!("status={st}"),
            &mut results,
        );
    }

    if suite.contains("OADS-001") {
        let ok = http_request(
            http_url,
            "POST",
            "/v1/proposals",
            Some(r#"{"name":"tck_prop_1","ttl_secs":300,"guards":[]}"#),
            api_key,
            timeout,
        )
        .and_then(|(s1, _)| {
            if s1 != 200 && s1 != 201 {
                return Err(format!("create status={s1}"));
            }
            let (s2, b2) = http_request(
                http_url,
                "POST",
                "/v1/proposals/tck_prop_1/prove",
                Some("{}"),
                api_key,
                timeout,
            )?;
            if s2 != 200 || !b2.contains("sha256:") {
                return Err(format!("prove status={s2} body={b2}"));
            }
            let (s3, _) = http_request(
                http_url,
                "POST",
                "/v1/proposals/tck_prop_1/revert",
                Some("{}"),
                api_key,
                timeout,
            )?;
            if s3 != 200 {
                return Err(format!("revert status={s3}"));
            }
            let (s_miss, b_miss) = http_request(
                http_url,
                "POST",
                "/v1/proposals/tck_missing_prop/prove",
                Some("{}"),
                api_key,
                timeout,
            )?;
            if s_miss != 404 || !b_miss.contains("SX001") {
                return Err(format!(
                    "expected negative 404/SX001 got status={s_miss} body={b_miss}"
                ));
            }
            Ok(())
        });
        check("OADS-001", ok.is_ok(), format!("{ok:?}"), &mut results);
    }

    if suite.contains("OADS-002") {
        let ok = http_request(
            http_url,
            "POST",
            "/v1/gym/snapshots",
            Some(r#"{"name":"tck_gym_snap"}"#),
            api_key,
            timeout,
        )
        .and_then(|(s1, _)| {
            if s1 != 200 && s1 != 201 {
                return Err(format!("snap status={s1}"));
            }
            let (s2, b2) = http_request(
                http_url,
                "POST",
                "/v1/gym/fork",
                Some(r#"{"snapshot":"tck_gym_snap","prefix":"tck_ep","count":2}"#),
                api_key,
                timeout,
            )?;
            if s2 != 200 || !b2.contains("tck_ep_0") {
                return Err(format!("fork status={s2} body={b2}"));
            }
            let (s3, _) = http_request(
                http_url,
                "POST",
                "/v1/gym/destroy",
                Some(r#"{"prefix":"tck_ep"}"#),
                api_key,
                timeout,
            )?;
            if s3 != 200 {
                return Err(format!("destroy status={s3}"));
            }
            Ok(())
        });
        check("OADS-002", ok.is_ok(), format!("{ok:?}"), &mut results);
    }

    if suite.contains("OADS-003") {
        let ok = http_request(
            http_url,
            "POST",
            "/v1/trusttags/policies",
            Some(r#"{"name":"tck_deny_web","mask":8,"protected_tables":["tck_protected"]}"#),
            api_key,
            timeout,
        )
        .and_then(|(s1, _)| {
            if s1 != 200 && s1 != 201 {
                return Err(format!("policy status={s1}"));
            }
            let (s_clean, b_clean) = http_request(
                http_url,
                "POST",
                "/v1/trusttags/check",
                Some(r#"{"session_mask":1,"table":"tck_protected"}"#),
                api_key,
                timeout,
            )?;
            if s_clean != 200 {
                return Err(format!("expected clean 200 got {s_clean} {b_clean}"));
            }
            let (s2, b2) = http_request(
                http_url,
                "POST",
                "/v1/trusttags/check",
                Some(r#"{"session_mask":8,"table":"tck_protected"}"#),
                api_key,
                timeout,
            )?;
            if s2 != 403 || !b2.contains("TT001") {
                return Err(format!("expected 403/TT001 got {s2} {b2}"));
            }
            Ok(())
        });
        check("OADS-003", ok.is_ok(), format!("{ok:?}"), &mut results);
    }

    if suite.contains("OADS-004") {
        let ok = http_request(
            http_url,
            "POST",
            "/v1/context/compile",
            Some(r#"{"query":"tck","budget_tokens":128,"kv_prefix_stable":true}"#),
            api_key,
            timeout,
        );
        let pass = matches!(&ok, Ok((200, b)) if b.contains("total_tokens"));
        check("OADS-004", pass, format!("{ok:?}"), &mut results);
    }

    if suite.contains("OADS-005") {
        let ok = http_request(
            http_url,
            "POST",
            "/v1/mind/export",
            Some(r#"{"name":"tck_mind","branch":"main"}"#),
            api_key,
            timeout,
        )
        .and_then(|(s1, b1)| {
            if s1 != 200 || !b1.contains("sha256:") {
                return Err(format!("export status={s1} body={b1}"));
            }
            let (s2, _) = http_request(
                http_url,
                "POST",
                "/v1/mind/hibernate",
                Some(r#"{"name":"tck_mind"}"#),
                api_key,
                timeout,
            )?;
            if s2 != 200 {
                return Err(format!("hibernate status={s2}"));
            }
            let (s3, _) = http_request(
                http_url,
                "POST",
                "/v1/mind/wake",
                Some(r#"{"name":"tck_mind"}"#),
                api_key,
                timeout,
            )?;
            if s3 != 200 {
                return Err(format!("wake status={s3}"));
            }
            Ok(())
        });
        check("OADS-005", ok.is_ok(), format!("{ok:?}"), &mut results);
    }

    if suite.contains("OADS-006") {
        let ok = http_request(
            http_url,
            "POST",
            "/v1/polyspec/validate",
            Some(
                r#"{"name":"tck","engine_tier":"lite","bindings":[{"protocol":"unknown_proto","port":9999}]}"#,
            ),
            api_key,
            timeout,
        );
        let pass = matches!(&ok, Ok((501, b)) if b.contains("PS001"));
        check("OADS-006", pass, format!("{ok:?}"), &mut results);
    }

    if suite.contains("OADS-017") {
        let ok = http_request(
            http_url,
            "POST",
            "/v1/budgetsql/evaluate",
            Some(r#"{"max_latency_ms":50,"max_rows_scanned":10,"estimated_rows":5,"allow_approximate":false}"#),
            api_key,
            timeout,
        )
        .and_then(|(s_ok, b_ok)| {
            if s_ok != 200 {
                return Err(format!("expected under-budget 200 got {s_ok} {b_ok}"));
            }
            let (s_over, b_over) = http_request(
                http_url,
                "POST",
                "/v1/budgetsql/evaluate",
                Some(r#"{"max_latency_ms":50,"max_rows_scanned":10,"estimated_rows":100,"allow_approximate":false}"#),
                api_key,
                timeout,
            )?;
            if s_over != 429 || !b_over.contains("BS001") {
                return Err(format!("expected 429/BS001 got {s_over} {b_over}"));
            }
            Ok(())
        });
        check("OADS-017", ok.is_ok(), format!("{ok:?}"), &mut results);
    }

    for (id, path, payload, expect_status, expect_substr) in [
        (
            "OADS-007",
            "/v1/toolddl/tools",
            r#"{"name":"tck_tool","source_object":"dual","description":"tck","read_only":true}"#,
            200u16,
            "tck_tool",
        ),
        (
            "OADS-008",
            "/v1/livebind/bindings",
            r#"{"name":"tck_bind","query_sql":"SELECT 1","target_channel":"ch_tck"}"#,
            200,
            "tck_bind",
        ),
        (
            "OADS-009",
            "/v1/ghostbranch/branches",
            r#"{"name":"tck_ghost","parent":"main","masks":[{"table":"users","column":"email","kind":"SYNTHETIC"}]}"#,
            200,
            "tck_ghost",
        ),
        (
            "OADS-010",
            "/v1/agentwasm/functions",
            r#"{"name":"tck_wasm","wasm_hex":"0061736d01000000","fuel_limit":10000}"#,
            200,
            "sha256:",
        ),
        (
            "OADS-011",
            "/v1/semcache/put",
            r#"{"role":"agent","tenant_id":"t1","query":"hello","response":"world"}"#,
            200,
            "cached",
        ),
        (
            "OADS-012",
            "/v1/contractsql/contracts",
            r#"{"name":"tck_c","version":1,"table":"orders","required_columns":["id"]}"#,
            200,
            "tck_c",
        ),
        (
            "OADS-013",
            "/v1/datalease/leases",
            r#"{"lease_id":"tck_l1","principal":"agent","tables":["orders"],"max_rows":50,"ttl_secs":60}"#,
            200,
            "tck_l1",
        ),
        (
            "OADS-014",
            "/v1/awp/worlds",
            r#"{"world_id":"tck_w1","base_branch":"main","max_agents":4}"#,
            200,
            "tck_w1",
        ),
        (
            "OADS-015",
            "/v1/kvsql/blocks",
            r#"{"namespace":"tck_ns","prefix_hash":"p1","layer_index":0,"payload_b64":"aGVsbG8="}"#,
            200,
            "sha256:",
        ),
        (
            "OADS-016",
            "/v1/causaltrace/record",
            r#"{"trace_id":"tck_t1","branch":"main","sql":"SELECT 1"}"#,
            200,
            "sha256:",
        ),
        (
            "OADS-018",
            "/v1/semanticsql/constraints",
            r#"{"name":"tck_sc","table":"docs","column":"emb","min_similarity":0.8}"#,
            200,
            "tck_sc",
        ),
        (
            "OADS-019",
            "/v1/meshsync/deltas",
            &format!(
                r#"{{"peer_id":"p1","clock_seq":1,"ciphertext_digest":"{}","ciphertext_bytes":16,"key_id":"k1"}}"#,
                oci_digest(b"tck")
            ),
            200,
            "accepted",
        ),
        (
            "OADS-020",
            "/v1/shadowcut/cuts",
            r#"{"cut_id":"tck_cut","primary_branch":"main","shadow_branch":"main"}"#,
            200,
            "tck_cut",
        ),
    ] {
        if suite.contains(id) {
            let res = http_request(http_url, "POST", path, Some(payload), api_key, timeout);
            let pass = matches!(&res, Ok((st, body)) if (*st == expect_status || (expect_status == 200 && *st == 201)) && body.contains(expect_substr));
            check(id, pass, format!("{res:?}"), &mut results);
        }
    }

    if let Some(cfg) = pg_cfg {
        let pg_res = pg_simple_query(cfg, "SELECT 1");
        let pass = matches!(&pg_res, Ok(s) if s.contains("C:SELECT") || s.contains("D:"));
        check("PG-WIRE", pass, format!("{pg_res:?}"), &mut results);
    }

    results
}

fn format_json_report(results: &[CheckResult]) -> String {
    let passed = results.iter().filter(|r| r.passed).count();
    let failed = results.len() - passed;
    let checks: Vec<JsonValue> = results
        .iter()
        .map(|r| {
            JsonValue::object(vec![
                ("detail", JsonValue::Str(r.detail.clone())),
                ("id", JsonValue::Str(r.id.clone())),
                ("passed", JsonValue::Bool(r.passed)),
            ])
        })
        .collect();
    JsonValue::object(vec![
        ("checks", JsonValue::Array(checks)),
        ("failed", JsonValue::Uint(failed as u64)),
        ("passed", JsonValue::Uint(passed as u64)),
        ("spec_version", JsonValue::Str(OADS_SPEC_VERSION.into())),
        ("tck_version", JsonValue::Str(CRATE_VERSION.into())),
    ])
    .to_canonical_json()
}

fn flag_value(args: &[String], flag: &str) -> Option<String> {
    args.windows(2).find(|w| w[0] == flag).map(|w| w[1].clone())
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "-h" || a == "--help") {
        print_help();
        return;
    }
    if args.iter().any(|a| a == "-V" || a == "--version") {
        println!("oads-tck {CRATE_VERSION} (OADS spec v{OADS_SPEC_VERSION})");
        return;
    }
    if args.iter().any(|a| a == "--list") {
        println!("Open Agent-Data Standards (OADS spec v{OADS_SPEC_VERSION}) — 20 Standards:");
        for s in ALL_STANDARDS {
            let status = match s.status {
                StandardStatus::Published => "published",
                StandardStatus::SpecOnly => "spec-only",
                _ => "other",
            };
            println!(
                "  {} [Wave {}] {:14} status={:9} tool={:16} repo={} ({})",
                s.id, s.wave, s.name, status, s.tool, s.repo, s.license
            );
        }
        return;
    }

    if let Some(http_url) = flag_value(&args, "--http-url") {
        let timeout_secs: u64 = match flag_value(&args, "--timeout-secs") {
            Some(v) => match v.parse::<u64>() {
                Ok(n) if n > 0 => n,
                _ => {
                    eprintln!("oads-tck error: invalid --timeout-secs value '{v}'");
                    std::process::exit(2);
                }
            },
            None => 5,
        };
        let timeout = Duration::from_secs(timeout_secs);
        let pg_cfg = flag_value(&args, "--pg-addr").map(|addr| PgConfig {
            addr,
            user: flag_value(&args, "--pg-user").unwrap_or_else(|| "postgres".into()),
            password: flag_value(&args, "--pg-password")
                .or_else(|| std::env::var("PGPASSWORD").ok()),
            db: flag_value(&args, "--pg-db").unwrap_or_else(|| "postgres".into()),
            timeout,
        });
        let api_key = flag_value(&args, "--api-key");
        let suite_raw = flag_value(&args, "--suite").unwrap_or_else(|| "ALL".to_string());
        let json_out = flag_value(&args, "--json-out");
        let suite = expand_suite(&suite_raw);
        let results = run_live_suite(
            &http_url,
            pg_cfg.as_ref(),
            api_key.as_deref(),
            &suite,
            timeout,
        );
        let passed = results.iter().filter(|r| r.passed).count();
        let failed = results.len() - passed;
        for r in &results {
            let tag = if r.passed { "PASS" } else { "FAIL" };
            println!("  [{tag}] {:10} {}", r.id, r.detail);
        }
        if let Some(path) = json_out {
            let doc = format_json_report(&results);
            if let Err(err) = std::fs::write(&path, doc) {
                eprintln!("oads-tck error: failed writing report to '{path}': {err}");
                std::process::exit(1);
            }
        }
        println!("oads-tck live: {passed} passed, {failed} failed");
        if failed > 0 || passed == 0 {
            std::process::exit(1);
        }
        return;
    }

    match run_self_test() {
        Ok(n) => println!("oads-tck v{CRATE_VERSION} (spec v{OADS_SPEC_VERSION}): PASS ({n}/{n} core conformance checks)"),
        Err(err) => {
            eprintln!("oads-tck FAIL: {err}");
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_http_and_https_urls() {
        assert_eq!(
            parse_http_url("http://127.0.0.1:8080/api/").unwrap(),
            ParsedUrl {
                is_https: false,
                authority: "127.0.0.1:8080".into(),
                host: "127.0.0.1".into(),
                port: 8080,
                base_path: "/api".into(),
            }
        );
        assert_eq!(
            parse_http_url("https://proxy.example.com").unwrap(),
            ParsedUrl {
                is_https: true,
                authority: "proxy.example.com".into(),
                host: "proxy.example.com".into(),
                port: 443,
                base_path: "".into(),
            }
        );
        assert_eq!(parse_http_url("http://[::1]:9000/v1").unwrap().host, "::1");
        assert!(parse_http_url("ftp://example.com").is_err());
    }

    #[test]
    fn decodes_chunked_http_bodies() {
        let raw = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n5\r\nhello\r\n6\r\n world\r\n0\r\n\r\n";
        let (status, body) = parse_http_response(raw).unwrap();
        assert_eq!(status, 200);
        assert_eq!(body, "hello world");
        assert!(decode_chunked_body(b"zz\r\nbad\r\n").is_err());
    }

    #[test]
    fn expands_suite_selectors() {
        assert_eq!(expand_suite("ALL").len(), 20);
        assert_eq!(expand_suite("WAVE1").len(), 6);
        assert_eq!(expand_suite("OADS-001,OADS-003").len(), 2);
    }

    #[test]
    fn base64_roundtrip() {
        for input in [&b""[..], b"f", b"fo", b"foo", b"foob", b"fooba", b"foobar"] {
            let enc = base64_encode(input);
            assert_eq!(base64_decode(&enc).unwrap(), input);
        }
        assert!(base64_decode("abc").is_err());
    }

    #[test]
    fn scram_sha256_rfc_7677_vector() {
        // RFC 7677 Section 3 (SCRAM-SHA-256)
        let (client_final, server_sig) = scram_client_final(
            "pencil",
            "n=user,r=rOprNGfwEbeRWgbNEkqO",
            "r=rOprNGfwEbeRWgbNEkqO%hvYDpWUa2RaTCAfuxFIlj)hNlF$k0,s=W22ZaJ0SNY7soEsUEjb6gQ==,i=4096",
        )
        .unwrap();
        assert_eq!(
            client_final,
            "c=biws,r=rOprNGfwEbeRWgbNEkqO%hvYDpWUa2RaTCAfuxFIlj)hNlF$k0,p=dHzbZapWIk4jUhN+Ute9ytag9zjfMHgsqmmiz7AndVQ="
        );
        assert_eq!(server_sig, "6rriTRBi23WpRR/wtup+mMhUZUn/dB5nLTJRsjl95G4=");
    }

    #[test]
    fn formats_escaped_json_report() {
        let report = format_json_report(&[CheckResult {
            id: "OADS-001".into(),
            passed: false,
            detail: "quoted \"err\"\nline2".into(),
        }]);
        assert!(report.contains("\"failed\":1"));
        assert!(report.contains("\"passed\":0"));
        assert!(report.contains("quoted \\\"err\\\"\\nline2"));
    }

    #[test]
    fn self_test_passes() {
        assert_eq!(run_self_test().unwrap(), 9);
    }
}
