#![forbid(unsafe_code)]
//! Wave 3 Open Agent-Data Standards (`OADS-014`..`OADS-020`) vendor-neutral ASTs,
//! canonical JCS codecs, and pure-Rust validation helpers.

use crate::error::OadsError;
use crate::jcs::JsonValue;
use crate::sha256::{is_valid_oci_sha256_digest, oci_digest};

/// `OADS-014` AWP: Agent World Protocol descriptor.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct AgentWorldDescriptor {
    /// World identifier.
    pub world_id: String,
    /// Base branch name.
    pub base_branch: String,
    /// Maximum concurrent agents allowed.
    pub max_agents: u32,
    /// Whether the world is hibernated.
    pub hibernated: bool,
    /// Participating agent IDs (sorted canonically on serialization).
    pub participants: Vec<String>,
}

impl AgentWorldDescriptor {
    /// Encode this descriptor as canonical RFC 8785 JSON.
    pub fn to_canonical_json(&self) -> String {
        let mut members = self.participants.clone();
        members.sort();
        JsonValue::object(vec![
            ("base_branch", JsonValue::Str(self.base_branch.clone())),
            ("hibernated", JsonValue::Bool(self.hibernated)),
            ("max_agents", JsonValue::Uint(u64::from(self.max_agents))),
            (
                "participants",
                JsonValue::Array(members.into_iter().map(JsonValue::Str).collect()),
            ),
            ("world_id", JsonValue::Str(self.world_id.clone())),
        ])
        .to_canonical_json()
    }
}

/// `OADS-015` KVSQL: content-addressed LLM KV-cache block descriptor.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct KvBlockDescriptor {
    /// Prompt prefix hash.
    pub prefix_hash: String,
    /// Tenant/model namespace.
    pub namespace: String,
    /// Transformer layer index.
    pub layer_index: u32,
    /// Raw block byte length.
    pub size_bytes: u64,
    /// Whether the stored block is encrypted at rest.
    pub encrypted: bool,
}

impl KvBlockDescriptor {
    /// Compute the deterministic OCI SHA-256 digest for this descriptor.
    pub fn digest(&self) -> String {
        oci_digest(
            JsonValue::object(vec![
                ("encrypted", JsonValue::Bool(self.encrypted)),
                ("layer_index", JsonValue::Uint(u64::from(self.layer_index))),
                ("namespace", JsonValue::Str(self.namespace.clone())),
                ("prefix_hash", JsonValue::Str(self.prefix_hash.clone())),
                ("size_bytes", JsonValue::Uint(self.size_bytes)),
            ])
            .to_canonical_json()
            .as_bytes(),
        )
    }
}

/// `OADS-016` CausalTrace: immutable causal replay receipt.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CausalReceipt {
    /// Trace identifier.
    pub trace_id: String,
    /// Branch executed against.
    pub branch: String,
    /// Snapshot SCN read at execution time.
    pub as_of_scn: u64,
    /// Normalized SQL fingerprint hash.
    pub statement_fingerprint: u64,
    /// Row count returned or affected.
    pub row_count: u64,
    /// Hash of the preceding receipt in the chain.
    pub prev_chain_hash: String,
}

impl CausalReceipt {
    /// Compute the canonical OCI SHA-256 receipt hash.
    pub fn canonical_hash(&self) -> String {
        oci_digest(
            JsonValue::object(vec![
                ("as_of_scn", JsonValue::Uint(self.as_of_scn)),
                ("branch", JsonValue::Str(self.branch.clone())),
                (
                    "prev_chain_hash",
                    JsonValue::Str(self.prev_chain_hash.clone()),
                ),
                ("row_count", JsonValue::Uint(self.row_count)),
                (
                    "statement_fingerprint",
                    JsonValue::Uint(self.statement_fingerprint),
                ),
                ("trace_id", JsonValue::Str(self.trace_id.clone())),
            ])
            .to_canonical_json()
            .as_bytes(),
        )
    }
}

/// `OADS-017` BudgetSQL: SLA query budget & bounded approximate fallback spec.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct QueryBudget {
    /// Latency target in milliseconds.
    pub max_latency_ms: u64,
    /// Row-scan ceiling before fallback/rejection.
    pub max_rows_scanned: u64,
    /// Scheduling priority level.
    pub priority: u8,
    /// Whether bounded approximate sketches may satisfy over-budget queries.
    pub allow_approximate: bool,
    /// Maximum tolerated relative error percentage.
    pub max_error_pct: f64,
}

impl QueryBudget {
    /// Check whether `estimated_rows` fits the budget (`Ok(false)` exact, `Ok(true)` approximate,
    /// `Err(BS001)` fail-closed rejection).
    pub fn check_scan_rows(&self, estimated_rows: u64) -> Result<bool, OadsError> {
        if estimated_rows <= self.max_rows_scanned {
            return Ok(false);
        }
        if self.allow_approximate {
            return Ok(true);
        }
        Err(OadsError::BudgetExceeded(format!(
            "estimated scan {estimated_rows} rows exceeds budget {} rows",
            self.max_rows_scanned
        )))
    }
}

/// `OADS-018` SemanticSQL: vector-threshold semantic integrity constraint.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SemanticConstraintSpec {
    /// Constraint identifier.
    pub name: String,
    /// Target table name.
    pub table: String,
    /// Target vector column name.
    pub column: String,
    /// Minimum required cosine similarity (must be finite).
    pub min_similarity: f64,
}

impl SemanticConstraintSpec {
    /// Enforce the minimum cosine similarity threshold, failing closed (`SS001`) on `NaN` or `Infinity`.
    pub fn check_similarity(&self, observed_cosine: f64) -> Result<(), OadsError> {
        if !self.min_similarity.is_finite()
            || !observed_cosine.is_finite()
            || observed_cosine < self.min_similarity
        {
            return Err(OadsError::SemanticConstraintViolation(format!(
                "constraint '{}' on {}.{} failed: similarity {:.4} < {:.4}",
                self.name, self.table, self.column, observed_cosine, self.min_similarity
            )));
        }
        Ok(())
    }
}

/// `OADS-019` MeshSync: blind encrypted delta envelope (no plaintext keys on relay).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct BlindDeltaEnvelope {
    /// Origin peer identifier.
    pub peer_id: String,
    /// Logical clock sequence number.
    pub clock_seq: u64,
    /// Content digest of the ciphertext (`sha256:<64-hex>`).
    pub ciphertext_digest: String,
    /// Ciphertext length in bytes.
    pub ciphertext_bytes: u64,
    /// Encryption key identifier.
    pub key_id: String,
}

impl BlindDeltaEnvelope {
    /// Validate required identifiers and strict OCI SHA-256 hex format of `ciphertext_digest`.
    pub fn validate(&self) -> Result<(), OadsError> {
        if self.peer_id.trim().is_empty() || self.key_id.trim().is_empty() {
            return Err(OadsError::MeshSyncError(
                "blind delta envelope requires non-empty peer_id and key_id".into(),
            ));
        }
        if !is_valid_oci_sha256_digest(&self.ciphertext_digest) {
            return Err(OadsError::MeshSyncError(
                "invalid ciphertext_digest (expected sha256:<64-hex>)".into(),
            ));
        }
        Ok(())
    }
}

/// `OADS-020` ShadowCut: side-by-side protocol/engine cutover parity report.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ShadowParityReport {
    /// Cutover identifier.
    pub cut_id: String,
    /// Primary branch or engine label.
    pub primary_branch: String,
    /// Shadow branch or engine label.
    pub shadow_branch: String,
    /// Total queries compared (`> 0` required to promote).
    pub queries_compared: u64,
    /// Number of observed mismatches (`0` required to promote).
    pub mismatches: u64,
}

impl ShadowParityReport {
    /// Return `Ok(())` iff at least one query was compared and zero mismatches occurred.
    pub fn can_promote(&self) -> Result<(), OadsError> {
        if self.queries_compared == 0 {
            return Err(OadsError::ShadowCutMismatch(format!(
                "shadow cut '{}' has zero compared queries",
                self.cut_id
            )));
        }
        if self.mismatches > 0 {
            return Err(OadsError::ShadowCutMismatch(format!(
                "shadow cut '{}' has {} mismatch(es) across {} queries",
                self.cut_id, self.mismatches, self.queries_compared
            )));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn world_kv_and_causal_receipt_are_deterministic() {
        let w1 = AgentWorldDescriptor {
            world_id: "w1".into(),
            base_branch: "main".into(),
            max_agents: 4,
            hibernated: false,
            participants: vec!["b".into(), "a".into()],
        };
        let w2 = AgentWorldDescriptor {
            participants: vec!["a".into(), "b".into()],
            ..w1.clone()
        };
        assert_eq!(w1.to_canonical_json(), w2.to_canonical_json());

        let kv = KvBlockDescriptor {
            prefix_hash: "p1".into(),
            namespace: "ns".into(),
            layer_index: 2,
            size_bytes: 4096,
            encrypted: true,
        };
        assert!(is_valid_oci_sha256_digest(&kv.digest()));

        let receipt = CausalReceipt {
            trace_id: "t1".into(),
            branch: "main".into(),
            as_of_scn: 42,
            statement_fingerprint: 99,
            row_count: 1,
            prev_chain_hash: oci_digest(b"genesis"),
        };
        assert!(is_valid_oci_sha256_digest(&receipt.canonical_hash()));
    }

    #[test]
    fn budget_sql_routes_approximate_or_rejects_fail_closed() {
        let strict = QueryBudget {
            max_latency_ms: 50,
            max_rows_scanned: 1000,
            priority: 1,
            allow_approximate: false,
            max_error_pct: 0.0,
        };
        assert_eq!(strict.check_scan_rows(500), Ok(false));
        assert_eq!(
            strict.check_scan_rows(2000).unwrap_err().sqlstate(),
            "BS001"
        );

        let approx = QueryBudget {
            allow_approximate: true,
            max_error_pct: 2.0,
            ..strict
        };
        assert_eq!(approx.check_scan_rows(2000), Ok(true));
    }

    #[test]
    fn semantic_constraint_rejects_nan_and_infinity() {
        let c = SemanticConstraintSpec {
            name: "min_cos".into(),
            table: "docs".into(),
            column: "emb".into(),
            min_similarity: 0.8,
        };
        assert!(c.check_similarity(0.85).is_ok());
        assert_eq!(c.check_similarity(0.75).unwrap_err().sqlstate(), "SS001");
        assert_eq!(
            c.check_similarity(f64::NAN).unwrap_err().sqlstate(),
            "SS001"
        );
        assert_eq!(
            c.check_similarity(f64::INFINITY).unwrap_err().sqlstate(),
            "SS001"
        );
        let bad_threshold = SemanticConstraintSpec {
            min_similarity: f64::NAN,
            ..c
        };
        assert_eq!(
            bad_threshold.check_similarity(1.0).unwrap_err().sqlstate(),
            "SS001"
        );
    }

    #[test]
    fn blind_delta_rejects_non_hex_digest_and_empty_ids() {
        let valid = BlindDeltaEnvelope {
            peer_id: "p1".into(),
            clock_seq: 1,
            ciphertext_digest: oci_digest(b"cipher"),
            ciphertext_bytes: 6,
            key_id: "k1".into(),
        };
        assert!(valid.validate().is_ok());

        let non_hex = BlindDeltaEnvelope {
            ciphertext_digest: format!("sha256:{}", "z".repeat(64)),
            ..valid.clone()
        };
        assert_eq!(non_hex.validate().unwrap_err().sqlstate(), "MS001");

        let empty_peer = BlindDeltaEnvelope {
            peer_id: "   ".into(),
            ..valid
        };
        assert_eq!(empty_peer.validate().unwrap_err().sqlstate(), "MS001");
    }

    #[test]
    fn shadow_cut_blocks_promotion_on_zero_or_mismatch() {
        let bad = ShadowParityReport {
            cut_id: "ora-mig-1".into(),
            primary_branch: "main".into(),
            shadow_branch: "ora_twin".into(),
            queries_compared: 100,
            mismatches: 1,
        };
        assert_eq!(bad.can_promote().unwrap_err().sqlstate(), "SH001");

        let empty = ShadowParityReport {
            queries_compared: 0,
            mismatches: 0,
            ..bad.clone()
        };
        assert_eq!(empty.can_promote().unwrap_err().sqlstate(), "SH001");

        let ok = ShadowParityReport {
            mismatches: 0,
            ..bad
        };
        assert!(ok.can_promote().is_ok());
    }
}
