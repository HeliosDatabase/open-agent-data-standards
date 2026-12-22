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
        }
    }

    pub fn http_status(&self) -> u16 {
        match self {
            Self::ProposalNotFound(_) => 404,
            Self::GuardInvariantFailed { .. } => 422,
            Self::RebaseConflict { .. } => 409,
            Self::ProposalExpired(_) => 410,
            Self::TaintPolicyViolation { .. } => 403,
            Self::InvalidGymEpisode(_) | Self::TokenBudgetExceeded { .. } | Self::InvalidSyntax(_) => 400,
            Self::UnsupportedProtocol(_) | Self::FeatureNotSupported(_) => 501,
        }
    }

    pub fn retryable(&self) -> bool {
        matches!(self, Self::RebaseConflict { .. })
    }
}

impl fmt::Display for OadsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ProposalNotFound(p) => write!(f, "[SX001] proposal not found: {p}"),
            Self::GuardInvariantFailed { guard, detail } => {
                write!(f, "[SX002] guard invariant failed ({guard}): {detail}")
            }
            Self::RebaseConflict { proposal, conflicts } => {
                write!(f, "[SX003] rebase conflict on proposal {proposal}: {conflicts} conflict(s)")
            }
            Self::ProposalExpired(p) => write!(f, "[SX004] proposal expired: {p}"),
            Self::TaintPolicyViolation { policy, detail } => {
                write!(f, "[TT001] taint policy violation ({policy}): {detail}")
            }
            Self::InvalidGymEpisode(msg) => write!(f, "[BG001] invalid gym episode: {msg}"),
            Self::TokenBudgetExceeded { requested, budget } => {
                write!(f, "[CX001] pinned tokens ({requested}) exceed budget ({budget})")
            }
            Self::InvalidSyntax(msg) => write!(f, "[42601] syntax error: {msg}"),
            Self::UnsupportedProtocol(p) => write!(f, "[PS001] unsupported protocol (fail-closed): {p}"),
            Self::FeatureNotSupported(feat) => write!(f, "[0A000] feature not supported: {feat}"),
        }
    }
}

impl std::error::Error for OadsError {}
