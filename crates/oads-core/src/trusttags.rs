#![forbid(unsafe_code)]
//! `OADS-003` TrustTags: 2-byte storage-kernel provenance & taint join-semilattice.

use crate::error::OadsError;
use crate::sha256::{hmac_sha256_hex, verify_hmac_sha256_hex};

/// Compact 16-bit trust & taint bitmask propagated across SQL joins, views, and RAG reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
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

    /// Return `true` iff every bit in `flag` is set in `self`.
    pub const fn contains(self, flag: Self) -> bool {
        (self.0 & flag.0) == flag.0
    }

    /// Return `true` iff `self` and `mask` share at least one bit.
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
    ///
    /// If both `mask=` and `tags=` are present, they must encode the exact same bitmask.
    pub fn parse_envelope_header(header: &str) -> Result<Self, OadsError> {
        let mut mask_field: Option<Self> = None;
        let mut tags_field: Option<Self> = None;
        for part in header.split(';') {
            let part = part.trim();
            if let Some(val) = part.strip_prefix("mask=") {
                mask_field = Some(Self::parse_mask_list(val)?);
            } else if let Some(val) = part.strip_prefix("tags=") {
                let parsed = if val.trim().is_empty() {
                    Self::CLEAN
                } else {
                    Self::parse_mask_list(val)?
                };
                tags_field = Some(parsed);
            }
        }
        match (mask_field, tags_field) {
            (Some(m), Some(t)) if m != t => Err(OadsError::InvalidSyntax(format!(
                "X-Trust-Envelope mask (0x{:04x}) does not match tags (0x{:04x})",
                m.0, t.0
            ))),
            (Some(m), _) => Ok(m),
            (None, Some(t)) => Ok(t),
            (None, None) => Err(OadsError::InvalidSyntax(format!(
                "invalid X-Trust-Envelope header: {header}"
            ))),
        }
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
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum TaintAction {
    /// Reject the write immediately (`TT001` / HTTP `403`).
    Block,
    /// Redirect the write into a speculative `SpecTX` proposal.
    DowngradeToProposal {
        /// Prefix for the created proposal branch.
        proposal_prefix: String,
    },
    /// Replace sensitive content with `replacement`.
    Redact {
        /// Redaction placeholder string.
        replacement: String,
    },
    /// Allow the operation while emitting an audit event.
    AuditOnly,
}

/// Result of evaluating a [`TaintPolicy`] with an explicit [`TaintAction`].
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum TaintDecision {
    /// Operation permitted.
    Allowed,
    /// Operation blocked with a canonical `TT001` error.
    Blocked(OadsError),
    /// Operation downgraded to a speculative proposal.
    Downgraded {
        /// Policy that triggered.
        policy: String,
        /// Proposal branch prefix.
        proposal_prefix: String,
        /// Diagnostic detail.
        detail: String,
    },
    /// Output redacted by policy.
    Redacted {
        /// Policy that triggered.
        policy: String,
        /// Redaction placeholder.
        replacement: String,
    },
}

fn contains_forbidden_delimiter(s: &str) -> bool {
    s.chars()
        .any(|c| matches!(c, '|' | ';' | ',' | '\r' | '\n'))
}

fn sanitize_delimiters(s: &str) -> String {
    s.chars()
        .map(|c| {
            if matches!(c, '|' | ';' | ',' | '\r' | '\n') {
                '_'
            } else {
                c
            }
        })
        .collect()
}

/// HMAC-SHA256-signed `X-Trust-Envelope` value for cross-service provenance propagation.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SignedTrustEnvelope {
    /// Session identifier bound into the signature.
    pub session_id: String,
    /// Taint bitmask bound into the signature.
    pub mask: TrustBitmask,
    /// Issuance timestamp in Unix seconds.
    pub issued_at_unix: u64,
    /// Optional source identifiers contributing taint.
    pub sources: Vec<String>,
    /// Lowercase hex-encoded HMAC-SHA256 signature.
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

    /// Sign a new envelope, rejecting empty `session_id` or delimiter characters
    /// (`|`, `;`, `,`, `\r`, `\n`) in `session_id` or `sources`.
    pub fn try_sign(
        session_id: impl Into<String>,
        mask: TrustBitmask,
        issued_at_unix: u64,
        sources: Vec<String>,
        secret: &[u8],
    ) -> Result<Self, OadsError> {
        let session_id = session_id.into();
        if session_id.trim().is_empty() {
            return Err(OadsError::InvalidSyntax(
                "X-Trust-Envelope session_id cannot be empty".into(),
            ));
        }
        if contains_forbidden_delimiter(&session_id) {
            return Err(OadsError::InvalidSyntax(
                "X-Trust-Envelope session_id contains forbidden delimiter characters".into(),
            ));
        }
        for src in &sources {
            if contains_forbidden_delimiter(src) {
                return Err(OadsError::InvalidSyntax(format!(
                    "X-Trust-Envelope source '{src}' contains forbidden delimiter characters"
                )));
            }
        }
        let payload = Self::canonical_payload(&session_id, mask, issued_at_unix, &sources);
        let signature_hex = hmac_sha256_hex(secret, payload.as_bytes());
        Ok(Self {
            session_id,
            mask,
            issued_at_unix,
            sources,
            signature_hex,
        })
    }

    /// Sign a new envelope, sanitizing delimiter characters.
    #[deprecated(since = "0.2.0", note = "use try_sign to reject delimiter injection")]
    pub fn sign(
        session_id: impl Into<String>,
        mask: TrustBitmask,
        issued_at_unix: u64,
        sources: Vec<String>,
        secret: &[u8],
    ) -> Self {
        let clean_session = sanitize_delimiters(&session_id.into());
        let clean_sources: Vec<String> = sources.iter().map(|s| sanitize_delimiters(s)).collect();
        let payload = Self::canonical_payload(&clean_session, mask, issued_at_unix, &clean_sources);
        let signature_hex = hmac_sha256_hex(secret, payload.as_bytes());
        Self {
            session_id: clean_session,
            mask,
            issued_at_unix,
            sources: clean_sources,
            signature_hex,
        }
    }

    /// Verify the HMAC-SHA256 signature against `secret` in constant time.
    pub fn verify(&self, secret: &[u8]) -> bool {
        if self.session_id.trim().is_empty()
            || contains_forbidden_delimiter(&self.session_id)
            || self.sources.iter().any(|s| contains_forbidden_delimiter(s))
        {
            return false;
        }
        let payload = Self::canonical_payload(
            &self.session_id,
            self.mask,
            self.issued_at_unix,
            &self.sources,
        );
        verify_hmac_sha256_hex(secret, payload.as_bytes(), &self.signature_hex)
    }

    /// Serialize this envelope as an `X-Trust-Envelope` header value.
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

    /// Parse and cryptographically verify an `X-Trust-Envelope` header value.
    pub fn parse_and_verify(header: &str, secret: &[u8]) -> Result<Self, OadsError> {
        let mask = TrustBitmask::parse_envelope_header(header)?;
        let mut session_id = None;
        let mut issued_at_unix = None;
        let mut sources = Vec::new();
        let mut signature_hex = None;
        for part in header.split(';') {
            let part = part.trim();
            if let Some(v) = part.strip_prefix("session=") {
                if v.trim().is_empty() || contains_forbidden_delimiter(v) {
                    return Err(OadsError::TaintPolicyViolation {
                        policy: "envelope_signature".into(),
                        detail: "invalid session field in signed X-Trust-Envelope".into(),
                    });
                }
                session_id = Some(v.to_string());
            } else if let Some(v) = part.strip_prefix("ts=") {
                issued_at_unix = Some(v.parse::<u64>().map_err(|_| {
                    OadsError::InvalidSyntax(format!("invalid envelope timestamp: {v}"))
                })?);
            } else if let Some(v) = part.strip_prefix("sources=") {
                if !v.is_empty() {
                    let parsed: Vec<String> = v.split(',').map(str::to_string).collect();
                    if parsed.iter().any(|s| contains_forbidden_delimiter(s)) {
                        return Err(OadsError::TaintPolicyViolation {
                            policy: "envelope_signature".into(),
                            detail: "invalid source field in signed X-Trust-Envelope".into(),
                        });
                    }
                    sources = parsed;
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

    /// Parse, verify HMAC-SHA256 signature, and enforce replay/expiry and future-skew windows.
    pub fn parse_and_verify_with_window(
        header: &str,
        secret: &[u8],
        now_unix: u64,
        max_age_secs: u64,
        max_future_skew_secs: u64,
    ) -> Result<Self, OadsError> {
        let env = Self::parse_and_verify(header, secret)?;
        if now_unix > env.issued_at_unix && now_unix - env.issued_at_unix > max_age_secs {
            return Err(OadsError::TaintPolicyViolation {
                policy: "envelope_expiry".into(),
                detail: format!(
                    "X-Trust-Envelope expired (age {}s > max {}s)",
                    now_unix - env.issued_at_unix,
                    max_age_secs
                ),
            });
        }
        if env.issued_at_unix > now_unix && env.issued_at_unix - now_unix > max_future_skew_secs {
            return Err(OadsError::TaintPolicyViolation {
                policy: "envelope_skew".into(),
                detail: format!(
                    "X-Trust-Envelope timestamp is {}s in the future (max skew {}s)",
                    env.issued_at_unix - now_unix,
                    max_future_skew_secs
                ),
            });
        }
        Ok(env)
    }
}

/// Write-gate policy enforcing the Lethal-Trifecta guard.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TaintPolicy {
    /// Policy name emitted in error messages.
    pub name: String,
    /// Taint bits that trigger this policy on intersection.
    pub deny_when_taint_intersects: TrustBitmask,
    /// Table names protected by this policy (`"*"` matches all tables).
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
        let env = SignedTrustEnvelope::try_sign(
            "sess-42",
            mask,
            1_760_000_000,
            vec!["tickets:88".into()],
            b"super-secret-key",
        )
        .unwrap();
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
    fn rejects_delimiter_injection_and_mask_tag_mismatch() {
        assert!(SignedTrustEnvelope::try_sign(
            "sess|0x0001",
            TrustBitmask::CLEAN,
            100,
            vec![],
            b"k"
        )
        .is_err());
        assert!(SignedTrustEnvelope::try_sign(
            "sess-ok",
            TrustBitmask::CLEAN,
            100,
            vec!["src,bad".into()],
            b"k"
        )
        .is_err());
        assert!(SignedTrustEnvelope::try_sign("", TrustBitmask::CLEAN, 100, vec![], b"k").is_err());
        assert!(TrustBitmask::parse_envelope_header("mask=0x0001;tags=UNTRUSTED_WEB").is_err());
        assert_eq!(
            TrustBitmask::parse_envelope_header("mask=0x0008;tags=UNTRUSTED_WEB").unwrap(),
            TrustBitmask::UNTRUSTED_WEB
        );
    }

    #[test]
    fn enforces_envelope_replay_and_skew_windows() {
        let env = SignedTrustEnvelope::try_sign(
            "sess-w",
            TrustBitmask::UNTRUSTED_WEB,
            1_000,
            vec!["web:1".into()],
            b"secret",
        )
        .unwrap();
        let hdr = env.to_header_value();
        assert!(
            SignedTrustEnvelope::parse_and_verify_with_window(&hdr, b"secret", 1_050, 60, 10)
                .is_ok()
        );
        let expired =
            SignedTrustEnvelope::parse_and_verify_with_window(&hdr, b"secret", 1_100, 60, 10)
                .unwrap_err();
        assert_eq!(expired.sqlstate(), "TT001");
        let future =
            SignedTrustEnvelope::parse_and_verify_with_window(&hdr, b"secret", 900, 60, 10)
                .unwrap_err();
        assert_eq!(future.sqlstate(), "TT001");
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
