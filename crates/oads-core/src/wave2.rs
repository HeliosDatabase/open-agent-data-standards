#![forbid(unsafe_code)]
//! Wave 2 Open Agent-Data Standards (`OADS-007`..`OADS-013`) vendor-neutral ASTs,
//! canonical JCS codecs, and pure-Rust validation helpers.

use crate::error::OadsError;
use crate::jcs::JsonValue;
use crate::sha256::{constant_time_eq, hmac_sha256_hex, oci_digest};

/// `OADS-007` ToolDDL: declarative SQL/procedure exposure as governed MCP tools.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct AgentToolSpec {
    /// Tool name exposed to agents.
    pub name: String,
    /// Backing SQL table, view, or procedure.
    pub source_object: String,
    /// Human/model-readable tool description.
    pub description: String,
    /// Whether the tool is read-only.
    pub read_only: bool,
    /// Optional required database/RBAC role.
    pub required_role: Option<String>,
}

impl AgentToolSpec {
    /// Encode this tool specification as canonical RFC 8785 JSON.
    pub fn to_canonical_json(&self) -> String {
        JsonValue::object(vec![
            ("description", JsonValue::Str(self.description.clone())),
            ("name", JsonValue::Str(self.name.clone())),
            ("read_only", JsonValue::Bool(self.read_only)),
            (
                "required_role",
                self.required_role
                    .as_ref()
                    .map_or(JsonValue::Null, |r| JsonValue::Str(r.clone())),
            ),
            ("source_object", JsonValue::Str(self.source_object.clone())),
        ])
        .to_canonical_json()
    }
}

/// `OADS-008` LiveBind: reactive query binding over delta materialized views.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct LiveBindingSpec {
    /// Binding identifier.
    pub name: String,
    /// Source SQL query.
    pub query_sql: String,
    /// Target notification/stream channel.
    pub target_channel: String,
    /// Whether row-level security scoping applies.
    pub rls_scoped: bool,
}

impl LiveBindingSpec {
    /// Encode this binding specification as canonical RFC 8785 JSON.
    pub fn to_canonical_json(&self) -> String {
        JsonValue::object(vec![
            ("name", JsonValue::Str(self.name.clone())),
            ("query_sql", JsonValue::Str(self.query_sql.clone())),
            ("rls_scoped", JsonValue::Bool(self.rls_scoped)),
            (
                "target_channel",
                JsonValue::Str(self.target_channel.clone()),
            ),
        ])
        .to_canonical_json()
    }
}

/// `OADS-009` GhostBranch: format-preserving masking rule applied on read.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum MaskKind {
    /// Constant `[REDACTED]` replacement.
    Redact,
    /// Keyed/digest replacement.
    Hash,
    /// Format-preserving synthetic placeholder.
    Synthetic,
    /// Deterministic token prefix.
    Tokenize,
}

impl MaskKind {
    /// Return the uppercase canonical keyword for this mask kind.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Redact => "REDACT",
            Self::Hash => "HASH",
            Self::Synthetic => "SYNTHETIC",
            Self::Tokenize => "TOKENIZE",
        }
    }

    /// Parse a mask kind keyword case-insensitively.
    pub fn parse(raw: &str) -> Result<Self, OadsError> {
        match raw.trim().to_ascii_uppercase().as_str() {
            "REDACT" => Ok(Self::Redact),
            "HASH" => Ok(Self::Hash),
            "SYNTHETIC" => Ok(Self::Synthetic),
            "TOKENIZE" => Ok(Self::Tokenize),
            other => Err(OadsError::MaskPolicyError(format!(
                "unknown mask kind '{other}'; expected REDACT|HASH|SYNTHETIC|TOKENIZE"
            ))),
        }
    }
}

/// Column-level masking rule for `OADS-009` GhostBranch.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MaskRule {
    /// Target table name.
    pub table: String,
    /// Target column name.
    pub column: String,
    /// Masking transformation.
    pub kind: MaskKind,
}

impl MaskRule {
    /// Apply this masking rule using a secret HMAC-SHA256 key so low-entropy PII
    /// (emails, IDs) cannot be reversed via rainbow/dictionary lookups.
    pub fn apply_text_keyed(&self, value: &str, key: &[u8]) -> String {
        let mac = hmac_sha256_hex(key, value.as_bytes());
        match self.kind {
            MaskKind::Redact => "[REDACTED]".to_string(),
            MaskKind::Hash => format!("hmac-sha256:{mac}"),
            MaskKind::Synthetic => {
                let suffix = &mac[..8];
                if value.contains('@') {
                    format!("anon-{suffix}@example.invalid")
                } else {
                    format!("syn_{suffix}")
                }
            }
            MaskKind::Tokenize => format!("tok_{}", &mac[..12]),
        }
    }

    /// Apply this masking rule using unsalted SHA-256.
    #[deprecated(
        since = "0.2.0",
        note = "uses unsalted SHA-256; use apply_text_keyed with a secret key for PII"
    )]
    pub fn apply_text(&self, value: &str) -> String {
        match self.kind {
            MaskKind::Redact => "[REDACTED]".to_string(),
            MaskKind::Hash => oci_digest(value.as_bytes()),
            MaskKind::Synthetic => {
                let digest = oci_digest(value.as_bytes());
                let suffix = digest.get(7..15).unwrap_or("00000000");
                if value.contains('@') {
                    format!("anon-{suffix}@example.invalid")
                } else {
                    format!("syn_{suffix}")
                }
            }
            MaskKind::Tokenize => {
                let digest = oci_digest(value.as_bytes());
                let suffix = digest.get(7..19).unwrap_or("000000000000");
                format!("tok_{suffix}")
            }
        }
    }
}

/// WebAssembly binary magic header (`\0asm`).
pub const WASM_MAGIC: [u8; 4] = [0x00, 0x61, 0x73, 0x6d];
/// WebAssembly binary format version 1 header bytes.
pub const WASM_VERSION_1: [u8; 4] = [0x01, 0x00, 0x00, 0x00];

/// Sandbox resource limits for `OADS-010` AgentWASM modules.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct WasmSandboxLimits {
    /// Maximum accepted module size in bytes.
    pub max_module_bytes: usize,
    /// Maximum execution fuel budget.
    pub fuel_limit: u64,
    /// Maximum linear memory size in bytes.
    pub max_memory_bytes: usize,
}

impl Default for WasmSandboxLimits {
    fn default() -> Self {
        Self {
            max_module_bytes: 4 * 1024 * 1024,
            fuel_limit: 1_000_000,
            max_memory_bytes: 16 * 1024 * 1024,
        }
    }
}

/// Validate WebAssembly binary magic, version 1 header, and size bounds.
///
/// Note: this performs header validation only; runtime hosts must enforce full
/// section/import validation and fuel metering inside the WASM engine.
pub fn validate_wasm_module(bytes: &[u8], limits: &WasmSandboxLimits) -> Result<String, OadsError> {
    if bytes.len() > limits.max_module_bytes {
        return Err(OadsError::WasmSandboxViolation(format!(
            "module size {} exceeds limit {}",
            bytes.len(),
            limits.max_module_bytes
        )));
    }
    if bytes.len() < 8 {
        return Err(OadsError::WasmSandboxViolation(
            "module shorter than 8-byte WASM header".into(),
        ));
    }
    if bytes.get(..4) != Some(&WASM_MAGIC) {
        return Err(OadsError::WasmSandboxViolation(
            "invalid WASM magic bytes".into(),
        ));
    }
    if bytes.get(4..8) != Some(&WASM_VERSION_1) {
        return Err(OadsError::WasmSandboxViolation(
            "unsupported WASM binary version (expected v1)".into(),
        ));
    }
    Ok(oci_digest(bytes))
}

/// `OADS-011` SemCacheWire: semantic cache entry key metadata.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SemCacheScope {
    /// RBAC role bound into the cache key.
    pub role: String,
    /// Tenant identifier preventing cross-tenant hits.
    pub tenant_id: String,
    /// Canonical query/prompt key hash.
    pub key_hash: String,
}

impl SemCacheScope {
    /// Derive the isolated content-addressed cache namespace digest.
    pub fn cache_namespace(&self) -> String {
        oci_digest(
            JsonValue::object(vec![
                ("key_hash", JsonValue::Str(self.key_hash.clone())),
                ("role", JsonValue::Str(self.role.clone())),
                ("tenant_id", JsonValue::Str(self.tenant_id.clone())),
            ])
            .to_canonical_json()
            .as_bytes(),
        )
    }
}

/// `OADS-012` ContractSQL: rolling versioned schema contract & column lens.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ColumnLens {
    /// Legacy source column name.
    pub source_column: String,
    /// Contract target column name.
    pub target_column: String,
    /// Optional fallback SQL expression.
    pub default_expr: Option<String>,
}

/// Versioned table contract validated prior to rolling migrations.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SchemaContract {
    /// Contract name.
    pub name: String,
    /// Contract version number.
    pub version: u32,
    /// Target table name.
    pub table: String,
    /// Columns required to exist directly or via a [`ColumnLens`].
    pub required_columns: Vec<String>,
    /// Compatibility column rewrite lenses.
    pub lenses: Vec<ColumnLens>,
}

impl SchemaContract {
    /// Verify every required column is either present or bridged by a lens.
    pub fn validate_columns(&self, present_columns: &[String]) -> Result<(), OadsError> {
        for req in &self.required_columns {
            let exists = present_columns.iter().any(|c| c.eq_ignore_ascii_case(req));
            let bridged = self
                .lenses
                .iter()
                .any(|l| l.target_column.eq_ignore_ascii_case(req));
            if !exists && !bridged {
                return Err(OadsError::ContractViolation(format!(
                    "contract '{}' v{} missing required column '{req}' on table '{}'",
                    self.name, self.version, self.table
                )));
            }
        }
        Ok(())
    }
}

/// `OADS-013` DataLease: time-bounded, quota-capped capability token descriptor.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct DataLease {
    /// Lease identifier.
    pub lease_id: String,
    /// Principal authorized to hold this lease.
    pub principal: String,
    /// Allowed table names (`"*"` matches all tables).
    pub tables: Vec<String>,
    /// Maximum permitted row scan/return count.
    pub max_rows: u64,
    /// Expiry timestamp in Unix seconds.
    pub expires_at_unix_secs: u64,
    /// Optional client key hash verified in constant time.
    pub client_key_hash: Option<String>,
    /// Whether this lease has been revoked.
    pub revoked: bool,
}

impl DataLease {
    /// Authorize a read request against revocation, expiry, key hash, table list, and row cap.
    pub fn check_access(
        &self,
        table: &str,
        requested_rows: u64,
        now_unix_secs: u64,
        presented_key_hash: Option<&str>,
    ) -> Result<(), OadsError> {
        if self.revoked {
            return Err(OadsError::LeaseDenied(format!(
                "lease '{}' is revoked",
                self.lease_id
            )));
        }
        if now_unix_secs > self.expires_at_unix_secs {
            return Err(OadsError::LeaseDenied(format!(
                "lease '{}' has expired",
                self.lease_id
            )));
        }
        if let Some(expected) = self.client_key_hash.as_deref() {
            let matches = presented_key_hash.is_some_and(|presented| {
                constant_time_eq(expected.as_bytes(), presented.as_bytes())
            });
            if !matches {
                return Err(OadsError::LeaseDenied(format!(
                    "lease '{}' key hash mismatch",
                    self.lease_id
                )));
            }
        }
        let table_ok = self
            .tables
            .iter()
            .any(|t| t == "*" || t.eq_ignore_ascii_case(table));
        if !table_ok {
            return Err(OadsError::LeaseDenied(format!(
                "lease '{}' does not permit table '{table}'",
                self.lease_id
            )));
        }
        if requested_rows > self.max_rows {
            return Err(OadsError::LeaseDenied(format!(
                "lease '{}' row cap exceeded ({requested_rows} > {})",
                self.lease_id, self.max_rows
            )));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_wasm_header_and_rejects_bad_magic() {
        let valid = [0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00];
        let digest =
            validate_wasm_module(&valid, &WasmSandboxLimits::default()).expect("valid wasm");
        assert!(digest.starts_with("sha256:"));
        let err = validate_wasm_module(b"not-wasm", &WasmSandboxLimits::default()).unwrap_err();
        assert_eq!(err.sqlstate(), "AW001");
        let tiny = validate_wasm_module(&[0x00, 0x61], &WasmSandboxLimits::default()).unwrap_err();
        assert_eq!(tiny.sqlstate(), "AW001");
        let bad_ver = validate_wasm_module(
            &[0x00, 0x61, 0x73, 0x6d, 0x02, 0x00, 0x00, 0x00],
            &WasmSandboxLimits::default(),
        )
        .unwrap_err();
        assert_eq!(bad_ver.sqlstate(), "AW001");
    }

    #[test]
    fn keyed_mask_rules_preserve_format_and_vary_by_key() {
        let email = MaskRule {
            table: "users".into(),
            column: "email".into(),
            kind: MaskKind::Synthetic,
        };
        let a = email.apply_text_keyed("alice@example.com", b"key-1");
        let b = email.apply_text_keyed("alice@example.com", b"key-2");
        assert!(a.ends_with("@example.invalid"));
        assert!(!a.contains("alice"));
        assert_ne!(a, b);

        let hash_rule = MaskRule {
            kind: MaskKind::Hash,
            ..email.clone()
        };
        assert!(hash_rule
            .apply_text_keyed("secret", b"key-1")
            .starts_with("hmac-sha256:"));
        assert_eq!(MaskKind::parse("tokenize").unwrap(), MaskKind::Tokenize);
        assert_eq!(MaskKind::parse("bad").unwrap_err().sqlstate(), "GB001");
    }

    #[test]
    fn tool_livebind_semcache_and_contract_codecs() {
        let tool = AgentToolSpec {
            name: "get_order".into(),
            source_object: "orders".into(),
            description: "Fetch order".into(),
            read_only: true,
            required_role: None,
        };
        assert!(tool.to_canonical_json().contains("\"required_role\":null"));

        let bind = LiveBindingSpec {
            name: "open_tickets".into(),
            query_sql: "SELECT id FROM tickets".into(),
            target_channel: "ch_tickets".into(),
            rls_scoped: true,
        };
        assert!(bind.to_canonical_json().contains("\"rls_scoped\":true"));

        let s1 = SemCacheScope {
            role: "agent".into(),
            tenant_id: "t1".into(),
            key_hash: "h1".into(),
        };
        let s2 = SemCacheScope {
            tenant_id: "t2".into(),
            ..s1.clone()
        };
        assert_ne!(s1.cache_namespace(), s2.cache_namespace());

        let contract = SchemaContract {
            name: "orders_v2".into(),
            version: 2,
            table: "orders".into(),
            required_columns: vec!["id".into(), "display_name".into()],
            lenses: vec![ColumnLens {
                source_column: "name".into(),
                target_column: "display_name".into(),
                default_expr: None,
            }],
        };
        assert!(contract.validate_columns(&["id".into()]).is_ok());
        assert_eq!(
            contract.validate_columns(&[]).unwrap_err().sqlstate(),
            "CS001"
        );
    }

    #[test]
    fn data_lease_enforces_all_access_guards() {
        let lease = DataLease {
            lease_id: "l1".into(),
            principal: "agent_a".into(),
            tables: vec!["orders".into()],
            max_rows: 100,
            expires_at_unix_secs: 200,
            client_key_hash: Some("sha256:abc".into()),
            revoked: false,
        };
        assert!(lease
            .check_access("orders", 50, 150, Some("sha256:abc"))
            .is_ok());
        assert_eq!(
            lease
                .check_access("orders", 50, 150, Some("sha256:wrong"))
                .unwrap_err()
                .sqlstate(),
            "DL001"
        );
        assert_eq!(
            lease
                .check_access("orders", 50, 150, None)
                .unwrap_err()
                .sqlstate(),
            "DL001"
        );
        assert_eq!(
            lease
                .check_access("orders", 50, 201, Some("sha256:abc"))
                .unwrap_err()
                .sqlstate(),
            "DL001"
        );
        assert_eq!(
            lease
                .check_access("secrets", 50, 150, Some("sha256:abc"))
                .unwrap_err()
                .sqlstate(),
            "DL001"
        );
        assert_eq!(
            lease
                .check_access("orders", 101, 150, Some("sha256:abc"))
                .unwrap_err()
                .sqlstate(),
            "DL001"
        );
        let revoked = DataLease {
            revoked: true,
            ..lease
        };
        assert_eq!(
            revoked
                .check_access("orders", 1, 150, Some("sha256:abc"))
                .unwrap_err()
                .sqlstate(),
            "DL001"
        );
    }
}
