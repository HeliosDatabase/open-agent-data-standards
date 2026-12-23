#![forbid(unsafe_code)]
//! Canonical OADS error taxonomy with deterministic SQLSTATE and HTTP status mappings.

use std::fmt;

/// Canonical OADS error taxonomy with deterministic SQLSTATE and HTTP mappings.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum OadsError {
    /// Referenced `SpecTX` proposal does not exist (`SX001` / `404`).
    ProposalNotFound(String),
    /// A `SpecTX` guard assertion evaluated to false (`SX002` / `422`).
    GuardInvariantFailed {
        /// Guard expression or identifier.
        guard: String,
        /// Observed diagnostic detail.
        detail: String,
    },
    /// Proposal promotion conflicted with concurrent base-branch writes (`SX003` / `409`).
    RebaseConflict {
        /// Proposal name.
        proposal: String,
        /// Number of conflicting rows/keys.
        conflicts: usize,
    },
    /// Proposal exceeded its configured TTL (`SX004` / `410`).
    ProposalExpired(String),
    /// `TrustTags` provenance policy denied the operation (`TT001` / `403`).
    TaintPolicyViolation {
        /// Policy name.
        policy: String,
        /// Diagnostic detail.
        detail: String,
    },
    /// Invalid `BranchGym` episode specification (`BG001` / `400`).
    InvalidGymEpisode(String),
    /// `CtxQL` pinned chunks or counts overflowed the token budget (`CX001` / `400`).
    TokenBudgetExceeded {
        /// Requested token count.
        requested: usize,
        /// Configured token budget.
        budget: usize,
    },
    /// Parser or canonical codec rejected malformed input (`42601` / `400`).
    InvalidSyntax(String),
    /// `PolySpec` binding lacks a real backing implementation (`PS001` / `501`).
    UnsupportedProtocol(String),
    /// Requested provider capability is not implemented (`0A000` / `501`).
    FeatureNotSupported(String),
    /// `OADS-007` ToolDDL policy rejected tool execution (`TD001` / `403`).
    ToolPolicyViolation(String),
    /// `OADS-008` LiveBind error (`LB001` / `400`).
    LiveBindingError(String),
    /// `OADS-009` GhostBranch masking policy error (`GB001` / `400`).
    MaskPolicyError(String),
    /// `OADS-010` AgentWASM sandbox validation failure (`AW001` / `403`).
    WasmSandboxViolation(String),
    /// `OADS-011` SemCacheWire error (`SC001` / `400`).
    SemanticCacheError(String),
    /// `OADS-012` ContractSQL schema violation (`CS001` / `422`).
    ContractViolation(String),
    /// `OADS-013` DataLease access denied (`DL001` / `403`).
    LeaseDenied(String),
    /// `OADS-014` AWP protocol error (`WP001` / `400`).
    WorldProtocolError(String),
    /// `OADS-015` KVSQL store error (`KV001` / `400`).
    KvStoreError(String),
    /// `OADS-016` CausalTrace error (`CT001` / `400`).
    CausalTraceError(String),
    /// `OADS-017` BudgetSQL quota/scan limit exceeded (`BS001` / `429`).
    BudgetExceeded(String),
    /// `OADS-018` SemanticSQL similarity constraint failed (`SS001` / `422`).
    SemanticConstraintViolation(String),
    /// `OADS-019` MeshSync blind delta error (`MS001` / `400`).
    MeshSyncError(String),
    /// `OADS-020` ShadowCut parity mismatch (`SH001` / `409`).
    ShadowCutMismatch(String),
}

impl OadsError {
    /// Return the 5-character SQLSTATE code for this error.
    pub fn sqlstate(&self) -> &'static str {
        match self {
            Self::ProposalNotFound(_) => "SX001",
            Self::GuardInvariantFailed { .. } => "SX002",
            Self::RebaseConflict { .. } => "SX003",
            Self::ProposalExpired(_) => "SX004",
            Self::TaintPolicyViolation { .. } => "TT001",
            Self::InvalidGymEpisode(_) => "BG001",
            Self::TokenBudgetExceeded { .. } => "CX001",
            Self::InvalidSyntax(_) => "42601",
            Self::UnsupportedProtocol(_) => "PS001",
            Self::FeatureNotSupported(_) => "0A000",
            Self::ToolPolicyViolation(_) => "TD001",
            Self::LiveBindingError(_) => "LB001",
            Self::MaskPolicyError(_) => "GB001",
            Self::WasmSandboxViolation(_) => "AW001",
            Self::SemanticCacheError(_) => "SC001",
            Self::ContractViolation(_) => "CS001",
            Self::LeaseDenied(_) => "DL001",
            Self::WorldProtocolError(_) => "WP001",
            Self::KvStoreError(_) => "KV001",
            Self::CausalTraceError(_) => "CT001",
            Self::BudgetExceeded(_) => "BS001",
            Self::SemanticConstraintViolation(_) => "SS001",
            Self::MeshSyncError(_) => "MS001",
            Self::ShadowCutMismatch(_) => "SH001",
        }
    }

    /// Return the canonical HTTP status code for this error.
    pub fn http_status(&self) -> u16 {
        match self {
            Self::ProposalNotFound(_) => 404,
            Self::GuardInvariantFailed { .. }
            | Self::ContractViolation(_)
            | Self::SemanticConstraintViolation(_) => 422,
            Self::RebaseConflict { .. } | Self::ShadowCutMismatch(_) => 409,
            Self::ProposalExpired(_) => 410,
            Self::TaintPolicyViolation { .. }
            | Self::ToolPolicyViolation(_)
            | Self::LeaseDenied(_)
            | Self::WasmSandboxViolation(_) => 403,
            Self::BudgetExceeded(_) => 429,
            Self::InvalidGymEpisode(_)
            | Self::TokenBudgetExceeded { .. }
            | Self::InvalidSyntax(_)
            | Self::LiveBindingError(_)
            | Self::MaskPolicyError(_)
            | Self::SemanticCacheError(_)
            | Self::WorldProtocolError(_)
            | Self::KvStoreError(_)
            | Self::CausalTraceError(_)
            | Self::MeshSyncError(_) => 400,
            Self::UnsupportedProtocol(_) | Self::FeatureNotSupported(_) => 501,
        }
    }

    /// Return `true` if callers may safely retry the operation after backoff/rebase.
    pub fn retryable(&self) -> bool {
        matches!(self, Self::RebaseConflict { .. } | Self::BudgetExceeded(_))
    }
}

impl fmt::Display for OadsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let code = self.sqlstate();
        match self {
            Self::ProposalNotFound(p) => write!(f, "[{code}] proposal not found: {p}"),
            Self::GuardInvariantFailed { guard, detail } => {
                write!(f, "[{code}] guard invariant failed ({guard}): {detail}")
            }
            Self::RebaseConflict {
                proposal,
                conflicts,
            } => {
                write!(
                    f,
                    "[{code}] rebase conflict on proposal {proposal}: {conflicts} conflict(s)"
                )
            }
            Self::ProposalExpired(p) => write!(f, "[{code}] proposal expired: {p}"),
            Self::TaintPolicyViolation { policy, detail } => {
                write!(f, "[{code}] taint policy violation ({policy}): {detail}")
            }
            Self::InvalidGymEpisode(msg) => write!(f, "[{code}] invalid gym episode: {msg}"),
            Self::TokenBudgetExceeded { requested, budget } => {
                write!(
                    f,
                    "[{code}] pinned tokens ({requested}) exceed budget ({budget})"
                )
            }
            Self::InvalidSyntax(msg) => write!(f, "[{code}] syntax error: {msg}"),
            Self::UnsupportedProtocol(p) => {
                write!(f, "[{code}] unsupported protocol (fail-closed): {p}")
            }
            Self::FeatureNotSupported(feat) => write!(f, "[{code}] feature not supported: {feat}"),
            Self::ToolPolicyViolation(m) => write!(f, "[{code}] tool policy violation: {m}"),
            Self::LiveBindingError(m) => write!(f, "[{code}] live binding error: {m}"),
            Self::MaskPolicyError(m) => write!(f, "[{code}] ghost mask policy error: {m}"),
            Self::WasmSandboxViolation(m) => write!(f, "[{code}] wasm sandbox violation: {m}"),
            Self::SemanticCacheError(m) => write!(f, "[{code}] semantic cache error: {m}"),
            Self::ContractViolation(m) => write!(f, "[{code}] schema contract violation: {m}"),
            Self::LeaseDenied(m) => write!(f, "[{code}] data lease denied: {m}"),
            Self::WorldProtocolError(m) => write!(f, "[{code}] agent world error: {m}"),
            Self::KvStoreError(m) => write!(f, "[{code}] kv store error: {m}"),
            Self::CausalTraceError(m) => write!(f, "[{code}] causal trace error: {m}"),
            Self::BudgetExceeded(m) => write!(f, "[{code}] query budget exceeded: {m}"),
            Self::SemanticConstraintViolation(m) => {
                write!(f, "[{code}] semantic constraint violation: {m}")
            }
            Self::MeshSyncError(m) => write!(f, "[{code}] mesh sync error: {m}"),
            Self::ShadowCutMismatch(m) => write!(f, "[{code}] shadow cut mismatch: {m}"),
        }
    }
}

impl std::error::Error for OadsError {}
