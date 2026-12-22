#![forbid(unsafe_code)]
//! `OADS-003` TrustTags: 2-byte storage-kernel provenance & taint join-semilattice.

use crate::error::OadsError;

/// Compact 16-bit trust & taint bitmask propagated across SQL joins, views, and RAG reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TrustBitmask(pub u16);

impl TrustBitmask {
    pub const CLEAN: Self = Self(0x0000);
    pub const TRUSTED_SYSTEM: Self = Self(1 << 0);
    pub const VERIFIED_USER: Self = Self(1 << 1);
    pub const USER_INPUT: Self = Self(1 << 2);
    pub const UNTRUSTED_WEB: Self = Self(1 << 3);
    pub const LLM_SYNTHETIC: Self = Self(1 << 4);
    pub const PII_SENSITIVE: Self = Self(1 << 5);
    pub const NO_WRITE_TRIGGER: Self = Self(1 << 6);

    /// Join-semilattice operation: taint accumulates monotonically across reads and joins.
    pub const fn join(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    pub const fn contains(self, flag: Self) -> bool {
        (self.0 & flag.0) == flag.0
    }

    pub const fn intersects(self, mask: Self) -> bool {
        (self.0 & mask.0) != 0
    }

    /// Encode standardized `X-Trust-Envelope` header value.
    pub fn to_envelope_header(self) -> String {
        let mut labels = Vec::new();
        if self.contains(Self::TRUSTED_SYSTEM) { labels.push("TRUSTED_SYSTEM"); }
        if self.contains(Self::VERIFIED_USER) { labels.push("VERIFIED_USER"); }
        if self.contains(Self::USER_INPUT) { labels.push("USER_INPUT"); }
        if self.contains(Self::UNTRUSTED_WEB) { labels.push("UNTRUSTED_WEB"); }
        if self.contains(Self::LLM_SYNTHETIC) { labels.push("LLM_SYNTHETIC"); }
        if self.contains(Self::PII_SENSITIVE) { labels.push("PII_SENSITIVE"); }
        if self.contains(Self::NO_WRITE_TRIGGER) { labels.push("NO_WRITE_TRIGGER"); }
        format!("mask=0x{:04x};tags={}", self.0, labels.join(","))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaintPolicy {
    pub name: String,
    pub deny_when_taint_intersects: TrustBitmask,
    pub protected_tables: Vec<String>,
}

impl TaintPolicy {
    /// Enforce the Lethal-Trifecta guard: block privileged writes once a session is tainted.
    pub fn check_write(&self, session_taint: TrustBitmask, target_table: &str) -> Result<(), OadsError> {
        let is_protected = self
            .protected_tables
            .iter()
            .any(|t| t == "*" || t.eq_ignore_ascii_case(target_table));
        if is_protected && session_taint.intersects(self.deny_when_taint_intersects) {
            return Err(OadsError::TaintPolicyViolation {
                policy: self.name.clone(),
                detail: format!(
                    "session taint {} denied write to protected table '{target_table}'",
                    session_taint.to_envelope_header()
                ),
            });
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lethal_trifecta_blocks_poisoned_session_writes() {
        let policy = TaintPolicy {
            name: "block_poisoned_writes".into(),
            deny_when_taint_intersects: TrustBitmask::UNTRUSTED_WEB.join(TrustBitmask::NO_WRITE_TRIGGER),
            protected_tables: vec!["payments".into(), "permissions".into()],
        };

        let clean_session = TrustBitmask::TRUSTED_SYSTEM;
        assert!(policy.check_write(clean_session, "payments").is_ok());

        // Reading one scraped web row taints the session monotonically.
        let tainted_session = clean_session.join(TrustBitmask::UNTRUSTED_WEB);
        let err = policy.check_write(tainted_session, "payments").unwrap_err();
        assert_eq!(err.sqlstate(), "TT001");
        assert_eq!(err.http_status(), 403);
        assert!(policy.check_write(tainted_session, "scratch_notes").is_ok());
    }
}
