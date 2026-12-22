#![forbid(unsafe_code)]
//! `OADS-006` PolySpec (`dbstack.yaml`): declarative multi-protocol twin & fail-closed fidelity gate.

use crate::error::OadsError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FidelityLevel {
    FullNative,
    SubsetVerified,
    ProxyEmulated,
    RefusedFailClosed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProtocolBinding {
    pub protocol: String,
    pub port: u16,
    pub fidelity: FidelityLevel,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PolySpecStack {
    pub name: String,
    pub engine_tier: String,
    pub branch_per_test: bool,
    pub bindings: Vec<ProtocolBinding>,
}

impl PolySpecStack {
    /// Enforce the Claims & Fail-Closed Discipline: reject startup if any requested
    /// protocol is marked `RefusedFailClosed` instead of silently serving a façade.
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
