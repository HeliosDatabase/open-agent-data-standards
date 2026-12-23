#![forbid(unsafe_code)]
//! Storage-independent provider traits implemented by `HeliosDB-Nano`,
//! `HeliosDB-Proxy` adapters, `HeliosDB-Lite` (`HeliosCore`), and `HeliosDB-Full`.

use crate::error::OadsError;

/// Isolation mode for copy-on-write database branches.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum BranchMode {
    /// Lightweight logical branch sharing base pages.
    Soft,
    /// Adaptive copy-on-write branch.
    Adaptive,
    /// Materialized eager branch copy.
    Eager,
    /// Isolated hard physical branch.
    Hard,
    /// Short-lived TTL-backed ephemeral branch.
    Ephemeral,
    /// Masked/synthetic read view branch (`OADS-009` GhostBranch).
    Ghost,
}

/// Snapshot metadata returned by branch lifecycle operations.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct BranchInfo {
    /// Branch name.
    pub name: String,
    /// Parent branch name.
    pub parent: String,
    /// Isolation mode.
    pub mode: BranchMode,
    /// Base snapshot commit sequence number.
    pub fork_scn: u64,
    /// Delta bytes currently retained on the branch.
    pub live_bytes: u64,
}

/// Copy-on-write branch lifecycle provider (`OADS-002` / `OADS-001`).
pub trait OadsBranchProvider: Send + Sync {
    /// Create a new branch from `parent`.
    fn create_branch(
        &self,
        name: &str,
        parent: &str,
        mode: BranchMode,
        ttl_secs: Option<u64>,
    ) -> Result<BranchInfo, OadsError>;

    /// Reset an existing branch back to its fork snapshot.
    fn reset_branch(&self, name: &str) -> Result<BranchInfo, OadsError>;
    /// Merge `source` into `target`, returning the resulting commit SCN.
    fn merge_branch(&self, source: &str, target: &str) -> Result<u64, OadsError>;
    /// Drop a branch and reclaim its delta storage.
    fn drop_branch(&self, name: &str) -> Result<(), OadsError>;
}

/// Speculative commit proposal provider (`OADS-001` SpecTX).
pub trait OadsProposalProvider: Send + Sync {
    /// Open a named speculative proposal with TTL and guard expressions.
    fn open_proposal(
        &self,
        name: &str,
        ttl_secs: u64,
        guards: &[String],
    ) -> Result<String, OadsError>;
    /// Evaluate guards and return the canonical `DataPrManifest` JSON.
    fn prove_proposal(&self, name: &str) -> Result<String, OadsError>;
    /// Atomically promote a proved proposal, returning the commit SCN.
    fn promote_proposal(&self, name: &str, rebase: bool) -> Result<u64, OadsError>;
    /// Discard a proposal without modifying the base branch.
    fn revert_proposal(&self, name: &str) -> Result<(), OadsError>;
}

/// Session taint tracking and write-gate provider (`OADS-003` TrustTags).
pub trait OadsTaintProvider: Send + Sync {
    /// Return the current 16-bit taint mask for `session_id`.
    fn session_taint(&self, session_id: &str) -> Result<u16, OadsError>;
    /// Join `mask` into the session taint state and return the updated mask.
    fn record_read_taint(&self, session_id: &str, mask: u16) -> Result<u16, OadsError>;
    /// Enforce configured policies before permitting a write to `table`.
    fn check_write_allowed(&self, session_id: &str, table: &str) -> Result<(), OadsError>;
}

/// Token-budgeted context compiler provider (`OADS-004` CtxQL).
pub trait OadsContextProvider: Send + Sync {
    /// Compile a deterministic context payload as JSON.
    fn compile_context_json(&self, query_spec: &str, role: &str) -> Result<String, OadsError>;
}

/// OCI cognitive bundle provider (`OADS-005` OCB `.mind`).
pub trait OadsBundleProvider: Send + Sync {
    /// Export the canonical bundle manifest JSON.
    fn export_manifest_json(&self, bundle_ref: &str) -> Result<String, OadsError>;
    /// Mount a bundle into `branch`.
    fn mount_bundle(&self, bundle_ref: &str, branch: &str) -> Result<(), OadsError>;
}

/// Per-tenant cost/query budget provider (`OADS-017`).
pub trait OadsQuotaProvider: Send + Sync {
    /// Charge or verify `estimated_cost_micro_usd`, returning remaining budget.
    fn check_budget(&self, tenant: &str, estimated_cost_micro_usd: u64) -> Result<u64, OadsError>;
}

/// Receipt signing provider for manifests and causal traces.
pub trait OadsReceiptSigner: Send + Sync {
    /// Signature algorithm identifier (e.g., `"hmac-sha256"`).
    fn algorithm(&self) -> &'static str;
    /// Sign `canonical_payload` and return an encoded signature string.
    fn sign_canonical(&self, canonical_payload: &[u8]) -> Result<String, OadsError>;
}

/// Wave 2 fail-closed default capability provider (`OADS-007` ToolDDL).
pub trait OadsToolProvider: Send + Sync {
    /// Register a database object as a governed tool.
    fn register_tool(&self, name: &str, source_object: &str) -> Result<(), OadsError> {
        let _ = (name, source_object);
        Err(OadsError::FeatureNotSupported(
            "OADS-007/register_tool".into(),
        ))
    }
}

/// Wave 2 fail-closed default capability provider (`OADS-010` AgentWASM).
pub trait OadsWasmProvider: Send + Sync {
    /// Execute a sandboxed WASM function within `fuel_limit`.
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

/// Wave 2 fail-closed default capability provider (`OADS-011` SemCacheWire).
pub trait OadsSemCacheProvider: Send + Sync {
    /// Lookup a cached semantic response within `scope_hash`.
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

/// Wave 3 fail-closed default capability provider (`OADS-015` KVSQL).
pub trait OadsKvStoreProvider: Send + Sync {
    /// Store a content-addressed KV-cache block, returning its digest.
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

/// Wave 3 fail-closed default capability provider (`OADS-019` MeshSync).
pub trait OadsSyncProvider: Send + Sync {
    /// Ingest an opaque encrypted replication delta digest.
    fn ingest_blind_delta(&self, peer_id: &str, ciphertext_digest: &str) -> Result<(), OadsError> {
        let _ = (peer_id, ciphertext_digest);
        Err(OadsError::FeatureNotSupported(
            "OADS-019/ingest_blind_delta".into(),
        ))
    }
}
