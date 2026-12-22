#![forbid(unsafe_code)]
//! `oads-tck`: Black-box conformance test runner for Open Agent-Data Standards (`OADS-001`–`020`).

use oads_core::ctxql::{compile_knapsack_context, ContextChunk, ContextTier};
use oads_core::ocb::{CognitivePlane, OcbLayer, OcbManifest};
use oads_core::polyspec::{FidelityLevel, PolySpecStack, ProtocolBinding};
use oads_core::sha256::{oci_digest, sha256_hex};
use oads_core::spectx::{parse_spectx_sql, DataPrManifest, GuardEvaluation};
use oads_core::trusttags::{TaintPolicy, TrustBitmask};
use oads_core::{ALL_STANDARDS, OADS_SPEC_VERSION};

fn run_self_test() -> Result<usize, String> {
    let mut passed = 0usize;

    // 1. SHA-256 NIST vector
    if sha256_hex(b"abc") != "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad" {
        return Err("SHA-256 NIST vector failed".into());
    }
    passed += 1;

    // 2. OADS-001 SpecTX grammar + canonical manifest digest
    parse_spectx_sql(
        "BEGIN PROPOSAL 'tck-1' TTL '10m' GUARD (SELECT COUNT(*) FROM ledger) >= 0;",
    )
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

    // 3. OADS-003 TrustTags Lethal-Trifecta guard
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

    // 4. OADS-004 CtxQL deterministic prefix-stable knapsack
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

    // 5. OADS-005 OCB (.mind) 5-plane OCI manifest
    let ocb = OcbManifest {
        schema_version: 2,
        name: "ghcr.io/heliosdatabase/tck-brain".into(),
        version: OADS_SPEC_VERSION.into(),
        engine_profile: "1-container-nano".into(),
        layers: vec![
            OcbLayer { plane: CognitivePlane::WorkingSql, digest: oci_digest(b"1"), size_bytes: 1, encrypted_zke: false },
            OcbLayer { plane: CognitivePlane::SemanticVectors, digest: oci_digest(b"2"), size_bytes: 1, encrypted_zke: false },
            OcbLayer { plane: CognitivePlane::CausalGraph, digest: oci_digest(b"3"), size_bytes: 1, encrypted_zke: false },
            OcbLayer { plane: CognitivePlane::ProceduralSkills, digest: oci_digest(b"4"), size_bytes: 1, encrypted_zke: false },
            OcbLayer { plane: CognitivePlane::MerkleLedger, digest: oci_digest(b"5"), size_bytes: 1, encrypted_zke: false },
        ],
    };
    if !ocb.has_all_five_planes() {
        return Err("OADS-005 missing plane".into());
    }
    passed += 1;

    // 6. OADS-006 PolySpec fail-closed verification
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

    Ok(passed)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--list") {
        println!("Open Agent-Data Standards (OADS v{OADS_SPEC_VERSION}) — 20 Standards:");
        for s in ALL_STANDARDS {
            println!("  {} [Wave {}] {:14} tool={:16} repo={} ({})", s.id, s.wave, s.name, s.tool, s.repo, s.license);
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
