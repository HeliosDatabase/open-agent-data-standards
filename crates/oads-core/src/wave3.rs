#![forbid(unsafe_code)]
//! Wave 3 Open Agent-Data Standards (`OADS-014`..`OADS-020`) vendor-neutral ASTs,
//! canonical JCS codecs, and pure-Rust validation helpers.

use crate::error::OadsError;
use crate::jcs::JsonValue;
use crate::sha256::oci_digest;

/// `OADS-014` AWP: Agent World Protocol descriptor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentWorldDescriptor {
    pub world_id: String,
    pub base_branch: String,
    pub max_agents: u32,
    pub hibernated: bool,
    pub participants: Vec<String>,
}

impl AgentWorldDescriptor {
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
pub struct KvBlockDescriptor {
    pub prefix_hash: String,
    pub namespace: String,
    pub layer_index: u32,
    pub size_bytes: u64,
    pub encrypted: bool,
}

impl KvBlockDescriptor {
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
pub struct CausalReceipt {
    pub trace_id: String,
    pub branch: String,
    pub as_of_scn: u64,
    pub statement_fingerprint: u64,
    pub row_count: u64,
    pub prev_chain_hash: String,
}

impl CausalReceipt {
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
pub struct QueryBudget {
    pub max_latency_ms: u64,
    pub max_rows_scanned: u64,
    pub priority: u8,
    pub allow_approximate: bool,
    pub max_error_pct: f64,
}

impl QueryBudget {
    pub fn check_scan_rows(&self, estimated_rows: u64) -> Result<bool, OadsError> {
        if estimated_rows <= self.max_rows_scanned {
            return Ok(false); // exact path fits budget
        }
        if self.allow_approximate {
            return Ok(true); // route to bounded approximate sketch path
        }
        Err(OadsError::BudgetExceeded(format!(
            "estimated scan {estimated_rows} rows exceeds budget {} rows",
            self.max_rows_scanned
        )))
    }
}

/// `OADS-018` SemanticSQL: vector-threshold semantic integrity constraint.
#[derive(Debug, Clone, PartialEq)]
pub struct SemanticConstraintSpec {
    pub name: String,
    pub table: String,
    pub column: String,
    pub min_similarity: f64,
}

impl SemanticConstraintSpec {
    pub fn check_similarity(&self, observed_cosine: f64) -> Result<(), OadsError> {
        if observed_cosine < self.min_similarity {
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
pub struct BlindDeltaEnvelope {
    pub peer_id: String,
    pub clock_seq: u64,
    pub ciphertext_digest: String,
    pub ciphertext_bytes: u64,
    pub key_id: String,
}

impl BlindDeltaEnvelope {
    pub fn validate(&self) -> Result<(), OadsError> {
        if self.peer_id.trim().is_empty() || self.key_id.trim().is_empty() {
            return Err(OadsError::MeshSyncError(
                "blind delta envelope requires non-empty peer_id and key_id".into(),
            ));
        }
        if !self.ciphertext_digest.starts_with("sha256:") || self.ciphertext_digest.len() != 71 {
            return Err(OadsError::MeshSyncError(
                "invalid ciphertext_digest (expected sha256:<64-hex>)".into(),
            ));
        }
        Ok(())
    }
}

/// `OADS-020` ShadowCut: side-by-side protocol/engine cutover parity report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShadowParityReport {
    pub cut_id: String,
    pub primary_branch: String,
    pub shadow_branch: String,
    pub queries_compared: u64,
    pub mismatches: u64,
}

impl ShadowParityReport {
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
    fn budget_sql_routes_approximate_or_rejects_fail_closed() {
        let strict = QueryBudget {
            max_latency_ms: 50,
            max_rows_scanned: 1000,
            priority: 1,
            allow_approximate: false,
            max_error_pct: 0.0,
        };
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
    fn shadow_cut_blocks_promotion_on_mismatch() {
        let bad = ShadowParityReport {
            cut_id: "ora-mig-1".into(),
            primary_branch: "main".into(),
            shadow_branch: "ora_twin".into(),
            queries_compared: 100,
            mismatches: 1,
        };
        assert_eq!(bad.can_promote().unwrap_err().sqlstate(), "SH001");
    }
}
