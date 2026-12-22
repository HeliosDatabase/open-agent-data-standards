#![forbid(unsafe_code)]
//! `OADS-003` TrustTags: 2-byte storage-kernel provenance & taint join-semilattice.

use crate::error::OadsError;
use crate::sha256::{hmac_sha256_hex, verify_hmac_sha256_hex};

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
    pub const NO_EXTERNAL_EGRESS: Self = Self(1 << 7);
    pub const SECRET_CREDENTIAL: Self = Self(1 << 8);
    pub const INJECTION_SUSPECT: Self = Self(1 << 9);
    pub const REGULATED_FINANCE: Self = Self(1 << 10);
    pub const REGULATED_HEALTH: Self = Self(1 << 11);
    pub const PROPOSAL_REQUIRED: Self = Self(1 << 12);
    pub const TENANT_PRIVATE: Self = Self(1 << 13);
    pub const EXTERNAL_RAG: Self = Self(1 << 14);
    pub const AUDIT_REQUIRED: Self = Self(1 << 15);

    const ALL_LABELS: [(Self, &'static str); 16] = [
        (Self::TRUSTED_SYSTEM, "TRUSTED_SYSTEM"),
        (Self::VERIFIED_USER, "VERIFIED_USER"),
        (Self::USER_INPUT, "USER_INPUT"),
        (Self::UNTRUSTED_WEB, "UNTRUSTED_WEB"),
        (Self::LLM_SYNTHETIC, "LLM_SYNTHETIC"),
        (Self::PII_SENSITIVE, "PII_SENSITIVE"),
        (Self::NO_WRITE_TRIGGER, "NO_WRITE_TRIGGER"),
        (Self::NO_EXTERNAL_EGRESS, "NO_EXTERNAL_EGRESS"),
        (Self::SECRET_CREDENTIAL, "SECRET_CREDENTIAL"),
        (Self::INJECTION_SUSPECT, "INJECTION_SUSPECT"),
        (Self::REGULATED_FINANCE, "REGULATED_FINANCE"),
        (Self::REGULATED_HEALTH, "REGULATED_HEALTH"),
        (Self::PROPOSAL_REQUIRED, "PROPOSAL_REQUIRED"),
        (Self::TENANT_PRIVATE, "TENANT_PRIVATE"),
        (Self::EXTERNAL_RAG, "EXTERNAL_RAG"),
        (Self::AUDIT_REQUIRED, "AUDIT_REQUIRED"),
    ];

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

    /// Resolve a single canonical taint flag name into its bitmask.
    pub fn from_label(label: &str) -> Option<Self> {
        let upper = label.trim().to_ascii_uppercase();
        for (bit, name) in Self::ALL_LABELS {
            if upper == name {
                return Some(bit);
            }
        }
        None
    }

    /// Parse a `|`- or `,`-separated list of taint labels or hex literal (`0x0048`).
    pub fn parse_mask_list(raw: &str) -> Result<Self, OadsError> {
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("CLEAN") {
            return Ok(Self::CLEAN);
        }
        if let Some(hex) = trimmed
            .strip_prefix("0x")
            .or_else(|| trimmed.strip_prefix("0X"))
        {
            let v = u16::from_str_radix(hex, 16).map_err(|_| {
                OadsError::InvalidSyntax(format!("invalid TrustBitmask hex: {trimmed}"))
            })?;
            return Ok(Self(v));
        }
        let mut mask = Self::CLEAN;
        for part in trimmed.split([',', '|']) {
            let p = part.trim();
            if p.is_empty() {
                continue;
            }
            if let Some(hex) = p.strip_prefix("0x").or_else(|| p.strip_prefix("0X")) {
                let v = u16::from_str_radix(hex, 16).map_err(|_| {
                    OadsError::InvalidSyntax(format!("invalid TrustBitmask hex token: {p}"))
                })?;
                mask = mask.join(Self(v));
            } else if let Some(bit) = Self::from_label(p) {
                mask = mask.join(bit);
            } else {
                return Err(OadsError::InvalidSyntax(format!(
                    "unknown TrustBitmask label: {p}"
                )));
            }
        }
        Ok(mask)
    }

    /// Parse an `X-Trust-Envelope` header value (`mask=0x...;tags=...`) into a [`TrustBitmask`].
    pub fn parse_envelope_header(header: &str) -> Result<Self, OadsError> {
        let mut mask = Self::CLEAN;
        let mut saw_field = false;
        for part in header.split(';') {
            let part = part.trim();
            if let Some(val) = part.strip_prefix("mask=") {
                mask = mask.join(Self::parse_mask_list(val)?);
                saw_field = true;
            } else if let Some(val) = part.strip_prefix("tags=") {
                if !val.trim().is_empty() {
                    mask = mask.join(Self::parse_mask_list(val)?);
                }
                saw_field = true;
            }
        }
        if !saw_field {
            return Err(OadsError::InvalidSyntax(format!(
                "invalid X-Trust-Envelope header: {header}"
            )));
        }
        Ok(mask)
    }

    /// Encode standardized `X-Trust-Envelope` header value.
    pub fn to_envelope_header(self) -> String {
        let mut labels = Vec::new();
        for (bit, name) in Self::ALL_LABELS {
            if self.contains(bit) {
                labels.push(name);
            }
        }
        format!("mask=0x{:04x};tags={}", self.0, labels.join(","))
    }
}

/// Enforcement action taken when a [`TaintPolicy`] triggers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TaintAction {
    Block,
    DowngradeToProposal { proposal_prefix: String },
    Redact { replacement: String },
    AuditOnly,
}

/// Result of evaluating a [`TaintPolicy`] with an explicit [`TaintAction`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TaintDecision {
    Allowed,
    Blocked(OadsError),
    Downgraded {
        policy: String,
        proposal_prefix: String,
        detail: String,
    },
    Redacted {
        policy: String,
        replacement: String,
    },
}

/// HMAC-SHA256-signed `X-Trust-Envelope` value for cross-service provenance propagation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignedTrustEnvelope {
    pub session_id: String,
    pub mask: TrustBitmask,
    pub issued_at_unix: u64,
    pub sources: Vec<String>,
    pub signature_hex: String,
}

impl SignedTrustEnvelope {
    fn canonical_payload(
        session_id: &str,
        mask: TrustBitmask,
        issued_at_unix: u64,
        sources: &[String],
    ) -> String {
        format!(
            "v1|{session_id}|0x{:04x}|{issued_at_unix}|{}",
            mask.0,
            sources.join(",")
        )
    }

    pub fn sign(
        session_id: impl Into<String>,
        mask: TrustBitmask,
        issued_at_unix: u64,
        sources: Vec<String>,
        secret: &[u8],
    ) -> Self {
        let session_id = session_id.into();
        let payload = Self::canonical_payload(&session_id, mask, issued_at_unix, &sources);
        let signature_hex = hmac_sha256_hex(secret, payload.as_bytes());
        Self {
            session_id,
            mask,
            issued_at_unix,
            sources,
            signature_hex,
        }
    }

    pub fn verify(&self, secret: &[u8]) -> bool {
        let payload = Self::canonical_payload(
            &self.session_id,
            self.mask,
            self.issued_at_unix,
            &self.sources,
        );
        verify_hmac_sha256_hex(secret, payload.as_bytes(), &self.signature_hex)
    }

    pub fn to_header_value(&self) -> String {
        let mut out = format!(
            "{};session={};ts={}",
            self.mask.to_envelope_header(),
            self.session_id,
            self.issued_at_unix
        );
        if !self.sources.is_empty() {
            out.push_str(";sources=");
            out.push_str(&self.sources.join(","));
        }
        out.push_str(";sig=");
        out.push_str(&self.signature_hex);
        out
    }

    pub fn parse_and_verify(header: &str, secret: &[u8]) -> Result<Self, OadsError> {
        let mask = TrustBitmask::parse_envelope_header(header)?;
        let mut session_id = None;
        let mut issued_at_unix = None;
        let mut sources = Vec::new();
        let mut signature_hex = None;
        for part in header.split(';') {
            let part = part.trim();
            if let Some(v) = part.strip_prefix("session=") {
                session_id = Some(v.to_string());
            } else if let Some(v) = part.strip_prefix("ts=") {
                issued_at_unix = Some(v.parse::<u64>().map_err(|_| {
                    OadsError::InvalidSyntax(format!("invalid envelope timestamp: {v}"))
                })?);
            } else if let Some(v) = part.strip_prefix("sources=") {
                if !v.is_empty() {
                    sources = v.split(',').map(str::to_string).collect();
                }
            } else if let Some(v) = part.strip_prefix("sig=") {
                signature_hex = Some(v.to_string());
            }
        }
        let env = Self {
            session_id: session_id.ok_or_else(|| OadsError::TaintPolicyViolation {
                policy: "envelope_signature".into(),
                detail: "missing session field in signed X-Trust-Envelope".into(),
            })?,
            mask,
            issued_at_unix: issued_at_unix.ok_or_else(|| OadsError::TaintPolicyViolation {
                policy: "envelope_signature".into(),
                detail: "missing ts field in signed X-Trust-Envelope".into(),
            })?,
            sources,
            signature_hex: signature_hex.ok_or_else(|| OadsError::TaintPolicyViolation {
                policy: "envelope_signature".into(),
                detail: "missing sig field in signed X-Trust-Envelope".into(),
            })?,
        };
        if !env.verify(secret) {
            return Err(OadsError::TaintPolicyViolation {
                policy: "envelope_signature".into(),
                detail: "invalid HMAC-SHA256 signature on X-Trust-Envelope".into(),
            });
        }
        Ok(env)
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
    pub fn check_write(
        &self,
        session_taint: TrustBitmask,
        target_table: &str,
    ) -> Result<(), OadsError> {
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

    /// Evaluate a write target under an explicit [`TaintAction`].
    pub fn evaluate_write(
        &self,
        session_taint: TrustBitmask,
        target_table: &str,
        action: &TaintAction,
    ) -> TaintDecision {
        let is_protected = self
            .protected_tables
            .iter()
            .any(|t| t == "*" || t.eq_ignore_ascii_case(target_table));
        if !is_protected || !session_taint.intersects(self.deny_when_taint_intersects) {
            return TaintDecision::Allowed;
        }
        let detail = format!(
            "session taint {} triggered policy '{}' on '{target_table}'",
            session_taint.to_envelope_header(),
            self.name
        );
        match action {
            TaintAction::Block => TaintDecision::Blocked(OadsError::TaintPolicyViolation {
                policy: self.name.clone(),
                detail,
            }),
            TaintAction::DowngradeToProposal { proposal_prefix } => TaintDecision::Downgraded {
                policy: self.name.clone(),
                proposal_prefix: proposal_prefix.clone(),
                detail,
            },
            TaintAction::Redact { replacement } => TaintDecision::Redacted {
                policy: self.name.clone(),
                replacement: replacement.clone(),
            },
            TaintAction::AuditOnly => TaintDecision::Allowed,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lethal_trifecta_blocks_poisoned_session_writes() {
        let policy = TaintPolicy {
            name: "block_poisoned_writes".into(),
            deny_when_taint_intersects: TrustBitmask::UNTRUSTED_WEB
                .join(TrustBitmask::NO_WRITE_TRIGGER),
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

    #[test]
    fn signed_envelope_roundtrip_and_tamper_detection() {
        let mask = TrustBitmask::UNTRUSTED_WEB
            .join(TrustBitmask::NO_WRITE_TRIGGER)
            .join(TrustBitmask::INJECTION_SUSPECT);
        let env = SignedTrustEnvelope::sign(
            "sess-42",
            mask,
            1_760_000_000,
            vec!["tickets:88".into()],
            b"super-secret-key",
        );
        let header = env.to_header_value();
        let parsed = SignedTrustEnvelope::parse_and_verify(&header, b"super-secret-key")
            .expect("valid signature");
        assert_eq!(parsed.session_id, "sess-42");
        assert_eq!(parsed.mask, mask);
        assert!(parsed.mask.contains(TrustBitmask::INJECTION_SUSPECT));
        assert!(SignedTrustEnvelope::parse_and_verify(&header, b"wrong-key").is_err());
        let tampered = header.replace("0x0248", "0x0001");
        assert!(SignedTrustEnvelope::parse_and_verify(&tampered, b"super-secret-key").is_err());
    }

    #[test]
    fn downgrade_to_proposal_action_works() {
        let policy = TaintPolicy {
            name: "downgrade_poisoned".into(),
            deny_when_taint_intersects: TrustBitmask::UNTRUSTED_WEB,
            protected_tables: vec!["payments".into()],
        };
        let decision = policy.evaluate_write(
            TrustBitmask::UNTRUSTED_WEB,
            "payments",
            &TaintAction::DowngradeToProposal {
                proposal_prefix: "tainted".into(),
            },
        );
        assert!(matches!(
            decision,
            TaintDecision::Downgraded { proposal_prefix, .. } if proposal_prefix == "tainted"
        ));
    }
}
