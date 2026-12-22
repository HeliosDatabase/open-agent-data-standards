#![forbid(unsafe_code)]
//! `oads-tck`: Black-box conformance test runner for Open Agent-Data Standards (`OADS-001`–`020`).
//!
//! Zero external dependencies (`std` only) and `#![forbid(unsafe_code)]`. Supports:
//! - `--list`: print the 20-standard registry
//! - `--self-test` (default when no `--http-url` given): offline canonical/RFC checks
//! - `--http-url <http://host:port> [--pg-addr <host:port>] [--suite ALL|WAVE1|WAVE2|WAVE3|OADS-...] [--api-key <tok>] [--json-out <path>]`:
//!   live black-box HTTP/1.1 + PostgreSQL v3 wire conformance checks across all 20 standards.

use oads_core::ctxql::{compile_knapsack_context, ContextChunk, ContextTier};
use oads_core::ocb::{CognitivePlane, OcbLayer, OcbManifest};
use oads_core::polyspec::{FidelityLevel, PolySpecStack, ProtocolBinding};
use oads_core::sha256::{oci_digest, sha256_hex};
use oads_core::spectx::{parse_spectx_sql, DataPrManifest, GuardEvaluation};
use oads_core::trusttags::{TaintPolicy, TrustBitmask};
use oads_core::wave2::{
    validate_wasm_module, DataLease, MaskKind, MaskRule, SchemaContract, WasmSandboxLimits,
};
use oads_core::wave3::{BlindDeltaEnvelope, QueryBudget, ShadowParityReport};
use oads_core::{ALL_STANDARDS, OADS_SPEC_VERSION};
use std::collections::BTreeSet;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

#[derive(Debug)]
struct CheckResult {
    id: String,
    passed: bool,
    detail: String,
}

fn run_self_test() -> Result<usize, String> {
    let mut passed = 0usize;

    if sha256_hex(b"abc") != "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad" {
        return Err("SHA-256 NIST vector failed".into());
    }
    passed += 1;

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
    if !ocb.has_all_five_planes() {
        return Err("OADS-005 missing plane".into());
    }
    passed += 1;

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

    // Wave 2 offline conformance checks
    let mask = MaskRule {
        table: "users".into(),
        column: "email".into(),
        kind: MaskKind::Synthetic,
    };
    if !mask
        .apply_text("tck@example.com")
        .ends_with("@example.invalid")
    {
        return Err("OADS-009 synthetic mask failed".into());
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

    // Wave 3 offline conformance checks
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
    let report = ShadowParityReport {
        cut_id: "c1".into(),
        primary_branch: "main".into(),
        shadow_branch: "twin".into(),
        queries_compared: 10,
        mismatches: 0,
    };
    report.can_promote().map_err(|e| e.to_string())?;
    passed += 1;

    Ok(passed)
}

fn parse_http_host_port(url: &str) -> Result<(String, String), String> {
    let rest = url
        .strip_prefix("http://")
        .ok_or_else(|| format!("only http:// URLs supported in std-only oads-tck: {url}"))?;
    let authority = rest.split('/').next().unwrap_or(rest).trim();
    if authority.contains(':') {
        let host = authority.split(':').next().unwrap_or("127.0.0.1");
        Ok((authority.to_string(), host.to_string()))
    } else {
        Ok((format!("{authority}:80"), authority.to_string()))
    }
}

fn http_request(
    base_url: &str,
    method: &str,
    path: &str,
    body: Option<&str>,
    api_key: Option<&str>,
) -> Result<(u16, String), String> {
    let (addr, host) = parse_http_host_port(base_url)?;
    let mut stream = TcpStream::connect(&addr).map_err(|e| format!("connect {addr}: {e}"))?;
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));

    let payload = body.unwrap_or("");
    let mut req = format!("{method} {path} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n");
    if body.is_some() {
        req.push_str("Content-Type: application/json\r\n");
        req.push_str(&format!("Content-Length: {}\r\n", payload.len()));
    }
    if let Some(key) = api_key {
        req.push_str(&format!("Authorization: Bearer {key}\r\n"));
    }
    req.push_str("\r\n");
    req.push_str(payload);

    stream
        .write_all(req.as_bytes())
        .map_err(|e| format!("write {path}: {e}"))?;
    let mut raw = Vec::new();
    stream
        .read_to_end(&mut raw)
        .map_err(|e| format!("read {path}: {e}"))?;
    let text = String::from_utf8_lossy(&raw).into_owned();
    let status = text
        .lines()
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|c| c.parse::<u16>().ok())
        .unwrap_or(0);
    let body_text = text
        .split_once("\r\n\r\n")
        .map(|(_, b)| b.to_string())
        .unwrap_or_default();
    Ok((status, body_text))
}

fn pg_simple_query(pg_addr: &str, user: &str, sql: &str) -> Result<String, String> {
    let mut stream =
        TcpStream::connect(pg_addr).map_err(|e| format!("pg connect {pg_addr}: {e}"))?;
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));

    // StartupMessage v3.0 (196608)
    let mut startup_body = Vec::new();
    startup_body.extend_from_slice(&196_608u32.to_be_bytes());
    startup_body.extend_from_slice(b"user\0");
    startup_body.extend_from_slice(user.as_bytes());
    startup_body.push(0);
    startup_body.extend_from_slice(b"database\0postgres\0\0");
    let startup_len = (startup_body.len() + 4) as u32;
    let mut startup = Vec::with_capacity(startup_body.len() + 4);
    startup.extend_from_slice(&startup_len.to_be_bytes());
    startup.extend_from_slice(&startup_body);
    stream.write_all(&startup).map_err(|e| e.to_string())?;

    // Drain until ReadyForQuery ('Z')
    drain_until_ready(&mut stream)?;

    // Simple Query ('Q')
    let mut q_body = sql.as_bytes().to_vec();
    q_body.push(0);
    let q_len = (q_body.len() + 4) as u32;
    let mut q_pkt = Vec::with_capacity(q_body.len() + 5);
    q_pkt.push(b'Q');
    q_pkt.extend_from_slice(&q_len.to_be_bytes());
    q_pkt.extend_from_slice(&q_body);
    stream.write_all(&q_pkt).map_err(|e| e.to_string())?;

    let resp = drain_until_ready(&mut stream)?;
    let _ = stream.write_all(&[b'X', 0, 0, 0, 4]);
    Ok(resp)
}

fn drain_until_ready(stream: &mut TcpStream) -> Result<String, String> {
    let mut collected = String::new();
    let mut hdr = [0u8; 5];
    for _ in 0..64 {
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
    pg_addr: Option<&str>,
    api_key: Option<&str>,
    suite: &BTreeSet<String>,
) -> Vec<CheckResult> {
    let mut results = Vec::new();
    let check = |id: &str, ok: bool, detail: String, out: &mut Vec<CheckResult>| {
        out.push(CheckResult {
            id: id.to_string(),
            passed: ok,
            detail,
        });
    };

    // Catalog check
    if let Ok((st, body)) = http_request(http_url, "GET", "/v1/oads/standards", None, api_key) {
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
            )?;
            if s3 != 200 {
                return Err(format!("revert status={s3}"));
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
        )
        .and_then(|(s1, _)| {
            if s1 != 200 && s1 != 201 {
                return Err(format!("policy status={s1}"));
            }
            let (s2, b2) = http_request(
                http_url,
                "POST",
                "/v1/trusttags/check",
                Some(r#"{"session_mask":8,"table":"tck_protected"}"#),
                api_key,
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
        );
        let pass = matches!(&ok, Ok((501, b)) if b.contains("PS001"));
        check("OADS-006", pass, format!("{ok:?}"), &mut results);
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
            "OADS-017",
            "/v1/budgetsql/evaluate",
            r#"{"max_latency_ms":50,"max_rows_scanned":10,"estimated_rows":100,"allow_approximate":false}"#,
            429,
            "BS001",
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
            let res = http_request(http_url, "POST", path, Some(payload), api_key);
            let pass = matches!(&res, Ok((st, body)) if (*st == expect_status || (expect_status == 200 && *st == 201)) && body.contains(expect_substr));
            check(id, pass, format!("{res:?}"), &mut results);
        }
    }

    if let Some(pg) = pg_addr {
        let pg_res = pg_simple_query(pg, "postgres", "SELECT 1");
        let pass = matches!(&pg_res, Ok(s) if s.contains("C:SELECT") || s.contains("D:"));
        check("PG-WIRE", pass, format!("{pg_res:?}"), &mut results);
    }

    results
}

fn flag_value(args: &[String], flag: &str) -> Option<String> {
    args.windows(2).find(|w| w[0] == flag).map(|w| w[1].clone())
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--list") {
        println!("Open Agent-Data Standards (OADS v{OADS_SPEC_VERSION}) — 20 Standards:");
        for s in ALL_STANDARDS {
            println!(
                "  {} [Wave {}] {:14} tool={:16} repo={} ({})",
                s.id, s.wave, s.name, s.tool, s.repo, s.license
            );
        }
        return;
    }

    if let Some(http_url) = flag_value(&args, "--http-url") {
        let pg_addr = flag_value(&args, "--pg-addr");
        let api_key = flag_value(&args, "--api-key");
        let suite_raw = flag_value(&args, "--suite").unwrap_or_else(|| "ALL".to_string());
        let json_out = flag_value(&args, "--json-out");
        let suite = expand_suite(&suite_raw);
        let results = run_live_suite(&http_url, pg_addr.as_deref(), api_key.as_deref(), &suite);
        let passed = results.iter().filter(|r| r.passed).count();
        let failed = results.len() - passed;
        for r in &results {
            let tag = if r.passed { "PASS" } else { "FAIL" };
            println!("  [{tag}] {:10} {}", r.id, r.detail);
        }
        if let Some(path) = json_out {
            let entries: Vec<String> = results
                .iter()
                .map(|r| format!(r#"{{"id":"{}","passed":{}}}"#, r.id, r.passed))
                .collect();
            let doc = format!(
                r#"{{"spec_version":"{OADS_SPEC_VERSION}","passed":{passed},"failed":{failed},"checks":[{}]}}"#,
                entries.join(",")
            );
            let _ = std::fs::write(&path, doc);
        }
        println!("oads-tck live: {passed} passed, {failed} failed");
        if failed > 0 || passed == 0 {
            std::process::exit(1);
        }
        return;
    }

    match run_self_test() {
        Ok(n) => println!("oads-tck v{OADS_SPEC_VERSION}: PASS ({n}/{n} core conformance checks)"),
        Err(err) => {
            eprintln!("oads-tck FAIL: {err}");
            std::process::exit(1);
        }
    }
}
