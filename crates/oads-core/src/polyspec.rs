#![forbid(unsafe_code)]
//! `OADS-006` PolySpec (`dbstack.yaml`): declarative multi-protocol twin & fail-closed fidelity gate.

use crate::error::OadsError;

/// Declared storage-backing fidelity of a protocol binding.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum FidelityLevel {
    /// Full native wire and storage semantics.
    FullNative,
    /// Verified subset documented explicitly.
    SubsetVerified,
    /// Emulated at the proxy layer.
    ProxyEmulated,
    /// No backing implementation; startup must fail closed (`PS001` / `501`).
    RefusedFailClosed,
}

/// Single protocol listener declared inside a [`PolySpecStack`].
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ProtocolBinding {
    /// Protocol name (e.g., `"postgres"`).
    pub protocol: String,
    /// Listening TCP port.
    pub port: u16,
    /// Declared backing fidelity level.
    pub fidelity: FidelityLevel,
}

/// Declarative multi-protocol stack definition (`dbstack.yaml`).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PolySpecStack {
    /// Stack name.
    pub name: String,
    /// Target engine tier.
    pub engine_tier: String,
    /// Whether each test run isolates onto a fresh branch.
    pub branch_per_test: bool,
    /// Protocol bindings exposed by the stack.
    pub bindings: Vec<ProtocolBinding>,
}

impl PolySpecStack {
    /// Enforce the Claims & Fail-Closed Discipline: reject startup if any requested
    /// protocol is marked [`FidelityLevel::RefusedFailClosed`] instead of silently serving a facade.
    pub fn validate_fail_closed(&self) -> Result<(), OadsError> {
        for b in &self.bindings {
            if b.fidelity == FidelityLevel::RefusedFailClosed {
                return Err(OadsError::UnsupportedProtocol(format!(
                    "{} on port {} has no real storage backing in tier {}",
                    b.protocol, b.port, self.engine_tier
                )));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuses_unbacked_facade_protocols() {
        let stack = PolySpecStack {
            name: "ci-twin".into(),
            engine_tier: "nano".into(),
            branch_per_test: true,
            bindings: vec![
                ProtocolBinding {
                    protocol: "postgres".into(),
                    port: 5432,
                    fidelity: FidelityLevel::FullNative,
                },
                ProtocolBinding {
                    protocol: "oracle".into(),
                    port: 1521,
                    fidelity: FidelityLevel::RefusedFailClosed,
                },
            ],
        };
        let err = stack.validate_fail_closed().unwrap_err();
        assert_eq!(err.sqlstate(), "PS001");
        assert_eq!(err.http_status(), 501);
    }
}
