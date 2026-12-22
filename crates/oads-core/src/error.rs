#![forbid(unsafe_code)]

use std::fmt;

/// Canonical OADS error taxonomy with deterministic SQLSTATE and HTTP mappings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OadsError {
    ProposalNotFound(String),
    GuardInvariantFailed { guard: String, detail: String },
    RebaseConflict { proposal: String, conflicts: usize },
    ProposalExpired(String),
    TaintPolicyViolation { policy: String, detail: String },
    InvalidGymEpisode(String),
    TokenBudgetExceeded { requested: usize, budget: usize },
    InvalidSyntax(String),
    UnsupportedProtocol(String),
    FeatureNotSupported(String),
    // Wave 2 (OADS-007..013)
    ToolPolicyViolation(String),
    LiveBindingError(String),
    MaskPolicyError(String),
    WasmSandboxViolation(String),
    SemanticCacheError(String),
    ContractViolation(String),
    LeaseDenied(String),
    // Wave 3 (OADS-014..020)
    WorldProtocolError(String),
    KvStoreError(String),
    CausalTraceError(String),
    BudgetExceeded(String),
    SemanticConstraintViolation(String),
    MeshSyncError(String),
    ShadowCutMismatch(String),
}

impl OadsError {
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
