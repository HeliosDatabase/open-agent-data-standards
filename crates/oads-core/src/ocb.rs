#![forbid(unsafe_code)]
//! `OADS-005` OCB (`.mind`): OCI v1.1 5-plane cognitive bundle manifest & layer validator.

use crate::error::OadsError;
use crate::jcs::JsonValue;
use crate::sha256::{is_valid_oci_sha256_digest, oci_digest};

/// OCI config media type for `.mind` cognitive bundles.
pub const OCB_CONFIG_MEDIA_TYPE: &str = "application/vnd.ocb.mind.config.v1+json";
/// OCI v1.1 image manifest media type.
pub const OCI_MANIFEST_MEDIA_TYPE: &str = "application/vnd.oci.image.manifest.v1+json";

/// One of the five cognitive planes required in an OCB (`.mind`) bundle.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum CognitivePlane {
    /// Relational working-memory SQL snapshot.
    WorkingSql,
    /// Compressed vector index layer.
    SemanticVectors,
    /// Causal graph JSONL layer.
    CausalGraph,
    /// Procedural skills tar archive.
    ProceduralSkills,
    /// Merkle audit ledger JSON.
    MerkleLedger,
}

impl CognitivePlane {
    /// Return the IANA vendor media type for this cognitive plane.
    pub fn media_type(self) -> &'static str {
        match self {
            Self::WorkingSql => "application/vnd.ocb.plane.sql.v1+tar+zstd",
            Self::SemanticVectors => "application/vnd.ocb.plane.vectors.v1+pq",
            Self::CausalGraph => "application/vnd.ocb.plane.graph.v1+jsonl",
            Self::ProceduralSkills => "application/vnd.ocb.plane.skills.v1+tar",
            Self::MerkleLedger => "application/vnd.ocb.plane.merkle.v1+json",
        }
    }
}

/// Content-addressed layer entry within an [`OcbManifest`].
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct OcbLayer {
    /// Cognitive plane carried by this layer.
    pub plane: CognitivePlane,
    /// OCI digest (`sha256:<64-hex>`).
    pub digest: String,
    /// Compressed byte size.
    pub size_bytes: u64,
    /// Whether this layer is zero-knowledge encrypted.
    pub encrypted_zke: bool,
}

/// OCI v1.1 manifest describing a portable 5-plane `.mind` cognitive bundle.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct OcbManifest {
    /// OCI manifest schema version (must be `2`).
    pub schema_version: u32,
    /// Bundle image reference.
    pub name: String,
    /// Bundle version tag.
    pub version: String,
    /// Target engine profile label.
    pub engine_profile: String,
    /// Cognitive plane layers.
    pub layers: Vec<OcbLayer>,
}

impl OcbManifest {
    /// Return `true` iff all 5 required cognitive planes are present.
    pub fn has_all_five_planes(&self) -> bool {
        [
            CognitivePlane::WorkingSql,
            CognitivePlane::SemanticVectors,
            CognitivePlane::CausalGraph,
            CognitivePlane::ProceduralSkills,
            CognitivePlane::MerkleLedger,
        ]
        .iter()
        .all(|p| self.layers.iter().any(|l| l.plane == *p))
    }

    /// Validate schema version, non-empty name, presence of all 5 planes, and SHA-256 hex digests.
    pub fn validate(&self) -> Result<(), OadsError> {
        if self.schema_version != 2 {
            return Err(OadsError::InvalidSyntax(format!(
                "OCB schema_version must be 2, got {}",
                self.schema_version
            )));
        }
        if self.name.trim().is_empty() {
            return Err(OadsError::InvalidSyntax(
                "OCB manifest name cannot be empty".into(),
            ));
        }
        if !self.has_all_five_planes() {
            return Err(OadsError::InvalidSyntax(
                "OCB manifest must contain all 5 cognitive planes".into(),
            ));
        }
        for layer in &self.layers {
            if !is_valid_oci_sha256_digest(&layer.digest) {
                return Err(OadsError::InvalidSyntax(format!(
                    "invalid OCB layer digest: {}",
                    layer.digest
                )));
            }
        }
        Ok(())
    }

    /// Encode this manifest as canonical RFC 8785 JSON.
    pub fn to_canonical_json(&self) -> String {
        let layers_json: Vec<JsonValue> = self
            .layers
            .iter()
            .map(|l| {
                JsonValue::object(vec![
                    ("digest", JsonValue::Str(l.digest.clone())),
                    ("encrypted_zke", JsonValue::Bool(l.encrypted_zke)),
                    ("mediaType", JsonValue::Str(l.plane.media_type().into())),
                    ("size", JsonValue::Uint(l.size_bytes)),
                ])
            })
            .collect();

        JsonValue::object(vec![
            (
                "configMediaType",
                JsonValue::Str(OCB_CONFIG_MEDIA_TYPE.into()),
            ),
            ("engineProfile", JsonValue::Str(self.engine_profile.clone())),
            ("layers", JsonValue::Array(layers_json)),
            ("mediaType", JsonValue::Str(OCI_MANIFEST_MEDIA_TYPE.into())),
            ("name", JsonValue::Str(self.name.clone())),
            ("schemaVersion", JsonValue::Uint(self.schema_version as u64)),
            ("version", JsonValue::Str(self.version.clone())),
        ])
        .to_canonical_json()
    }

    /// Return the OCI SHA-256 digest of the canonical manifest JSON.
    pub fn manifest_digest(&self) -> String {
        oci_digest(self.to_canonical_json().as_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_manifest() -> OcbManifest {
        OcbManifest {
            schema_version: 2,
            name: "ghcr.io/heliosdatabase/sre-brain".into(),
            version: "0.1.0".into(),
            engine_profile: "1-container-nano".into(),
            layers: vec![
                OcbLayer {
                    plane: CognitivePlane::WorkingSql,
                    digest: oci_digest(b"sql"),
                    size_bytes: 3,
                    encrypted_zke: false,
                },
                OcbLayer {
                    plane: CognitivePlane::SemanticVectors,
                    digest: oci_digest(b"vec"),
                    size_bytes: 3,
                    encrypted_zke: false,
                },
                OcbLayer {
                    plane: CognitivePlane::CausalGraph,
                    digest: oci_digest(b"grp"),
                    size_bytes: 3,
                    encrypted_zke: false,
                },
                OcbLayer {
                    plane: CognitivePlane::ProceduralSkills,
                    digest: oci_digest(b"skl"),
                    size_bytes: 3,
                    encrypted_zke: false,
                },
                OcbLayer {
                    plane: CognitivePlane::MerkleLedger,
                    digest: oci_digest(b"mrk"),
                    size_bytes: 3,
                    encrypted_zke: false,
                },
            ],
        }
    }

    #[test]
    fn validates_five_plane_oci_manifest() {
        let m = sample_manifest();
        assert!(m.has_all_five_planes());
        assert!(m.validate().is_ok());
        assert!(m.manifest_digest().starts_with("sha256:"));
    }

    #[test]
    fn rejects_invalid_schema_missing_plane_and_bad_digest() {
        let mut bad_schema = sample_manifest();
        bad_schema.schema_version = 1;
        assert!(bad_schema.validate().is_err());

        let mut missing = sample_manifest();
        missing.layers.pop();
        assert!(missing.validate().is_err());

        let mut bad_digest = sample_manifest();
        bad_digest.layers[0].digest = format!("sha256:{}", "z".repeat(64));
        assert!(bad_digest.validate().is_err());
    }
}
