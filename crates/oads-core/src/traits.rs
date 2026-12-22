#![forbid(unsafe_code)]
//! Storage-independent provider traits implemented by HeliosDB-Nano,
//! HeliosDB-Proxy adapters, HeliosDB-Lite (`HeliosCore`), and HeliosDB-Full.

use crate::error::OadsError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BranchMode {
    Soft,
    Adaptive,
    Eager,
    Hard,
    Ephemeral,
    Ghost,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BranchInfo {
    pub name: String,
    pub parent: String,
    pub mode: BranchMode,
    pub fork_scn: u64,
    pub live_bytes: u64,
}

pub trait OadsBranchProvider {
    fn create_branch(
        &self,
        name: &str,
        parent: &str,
        mode: BranchMode,
        ttl_secs: Option<u64>,
    ) -> Result<BranchInfo, OadsError>;

    fn reset_branch(&self, name: &str) -> Result<BranchInfo, OadsError>;
    fn merge_branch(&self, source: &str, target: &str) -> Result<u64, OadsError>;
    fn drop_branch(&self, name: &str) -> Result<(), OadsError>;
}

pub trait OadsProposalProvider {
    fn open_proposal(
        &self,
        name: &str,
        ttl_secs: u64,
        guards: &[String],
    ) -> Result<String, OadsError>;
    fn prove_proposal(&self, name: &str) -> Result<String, OadsError>;
    fn promote_proposal(&self, name: &str, rebase: bool) -> Result<u64, OadsError>;
    fn revert_proposal(&self, name: &str) -> Result<(), OadsError>;
}

pub trait OadsTaintProvider {
    fn session_taint(&self, session_id: &str) -> Result<u16, OadsError>;
    fn record_read_taint(&self, session_id: &str, mask: u16) -> Result<u16, OadsError>;
    fn check_write_allowed(&self, session_id: &str, table: &str) -> Result<(), OadsError>;
}

pub trait OadsContextProvider {
    fn compile_context_json(&self, query_spec: &str, role: &str) -> Result<String, OadsError>;
}

pub trait OadsBundleProvider {
    fn export_manifest_json(&self, bundle_ref: &str) -> Result<String, OadsError>;
    fn mount_bundle(&self, bundle_ref: &str, branch: &str) -> Result<(), OadsError>;
}

pub trait OadsQuotaProvider {
    fn check_budget(&self, tenant: &str, estimated_cost_micro_usd: u64) -> Result<u64, OadsError>;
}

pub trait OadsReceiptSigner {
    fn algorithm(&self) -> &'static str;
    fn sign_canonical(&self, canonical_payload: &[u8]) -> Result<String, OadsError>;
}

/// Wave 2 fail-closed default capability traits (SQLSTATE `0A000` / HTTP `501` if unimplemented).
pub trait OadsToolProvider {
    fn register_tool(&self, name: &str, source_object: &str) -> Result<(), OadsError> {
        let _ = (name, source_object);
        Err(OadsError::FeatureNotSupported(
            "OADS-007/register_tool".into(),
        ))
    }
}

pub trait OadsWasmProvider {
    fn execute_wasm(
        &self,
        name: &str,
        input_json: &str,
        fuel_limit: u64,
    ) -> Result<String, OadsError> {
        let _ = (name, input_json, fuel_limit);
        Err(OadsError::FeatureNotSupported(
            "OADS-010/execute_wasm".into(),
        ))
    }
}

pub trait OadsSemCacheProvider {
    fn lookup_semantic(
        &self,
        scope_hash: &str,
        query_text: &str,
    ) -> Result<Option<String>, OadsError> {
        let _ = (scope_hash, query_text);
        Err(OadsError::FeatureNotSupported(
            "OADS-011/lookup_semantic".into(),
        ))
    }
}

pub trait OadsKvStoreProvider {
    fn put_kv_block(
        &self,
        namespace: &str,
        prefix_hash: &str,
        bytes: &[u8],
    ) -> Result<String, OadsError> {
        let _ = (namespace, prefix_hash, bytes);
        Err(OadsError::FeatureNotSupported(
            "OADS-015/put_kv_block".into(),
        ))
    }
}

pub trait OadsSyncProvider {
    fn ingest_blind_delta(&self, peer_id: &str, ciphertext_digest: &str) -> Result<(), OadsError> {
        let _ = (peer_id, ciphertext_digest);
        Err(OadsError::FeatureNotSupported(
            "OADS-019/ingest_blind_delta".into(),
        ))
    }
}
