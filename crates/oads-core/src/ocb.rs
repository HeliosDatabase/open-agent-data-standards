#![forbid(unsafe_code)]
//! `OADS-005` OCB (`.mind`): OCI v1.1 5-plane cognitive bundle manifest & layer validator.

use crate::jcs::JsonValue;
use crate::sha256::oci_digest;

pub const OCB_CONFIG_MEDIA_TYPE: &str = "application/vnd.ocb.mind.config.v1+json";
pub const OCI_MANIFEST_MEDIA_TYPE: &str = "application/vnd.oci.image.manifest.v1+json";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CognitivePlane {
    WorkingSql,
    SemanticVectors,
    CausalGraph,
    ProceduralSkills,
    MerkleLedger,
}

impl CognitivePlane {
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OcbLayer {
    pub plane: CognitivePlane,
    pub digest: String,
    pub size_bytes: u64,
    pub encrypted_zke: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OcbManifest {
    pub schema_version: u32,
    pub name: String,
    pub version: String,
    pub engine_profile: String,
    pub layers: Vec<OcbLayer>,
}

impl OcbManifest {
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

    pub fn manifest_digest(&self) -> String {
        oci_digest(self.to_canonical_json().as_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_five_plane_oci_manifest() {
        let m = OcbManifest {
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
        };
        assert!(m.has_all_five_planes());
        assert!(m.manifest_digest().starts_with("sha256:"));
    }
}
