#![forbid(unsafe_code)]
//! Zero-storage, vendor-neutral core traits, parsers, canonical codecs, and
//! canonical SQLSTATE errors for the Open Agent-Data Standards (`OADS-001`–`020`).
//!
//! Reference engine family: *Powered by HeliosDB* (`HeliosDB-Nano`, `HeliosDB-Proxy`,
//! `HeliosDB-Lite`, `HeliosDB-Full`).
//!
//! # Guarantees
//!
//! - `#![forbid(unsafe_code)]` across every module.
//! - Zero external runtime dependencies by default (`std`-only; optional `serde` feature).
//! - Deterministic SQLSTATE and HTTP status mappings via [`error::OadsError`].
//! - RFC 6234 SHA-256, RFC 2104 HMAC-SHA256, and constant-time comparison in [`sha256`].
//! - RFC 8785 JSON Canonicalization Scheme (JCS) with UTF-16 key ordering and ES6 floats in [`jcs`].
//!
//! # Quickstart
//!
//! ```
//! use oads_core::{ALL_STANDARDS, StandardStatus, OADS_SPEC_VERSION};
//!
//! assert_eq!(OADS_SPEC_VERSION, "0.1.0");
//! assert_eq!(ALL_STANDARDS.len(), 20);
//! assert!(ALL_STANDARDS.iter().any(|s| s.id == "OADS-001" && s.status == StandardStatus::Published));
//! ```
//!
//! ```
//! use oads_core::sha256::{is_valid_oci_sha256_digest, oci_digest};
//!
//! let digest = oci_digest(b"oads");
//! assert!(is_valid_oci_sha256_digest(&digest));
//! assert!(!is_valid_oci_sha256_digest("sha256:not-hex"));
//! ```

pub mod error;
pub mod jcs;
pub mod sha256;
pub mod traits;

#[cfg(feature = "spectx")]
pub mod spectx;

#[cfg(feature = "branchgym")]
pub mod branchgym;

#[cfg(feature = "trusttags")]
pub mod trusttags;

#[cfg(feature = "ctxql")]
pub mod ctxql;

#[cfg(feature = "ocb-mind")]
pub mod ocb;

#[cfg(feature = "polyspec")]
pub mod polyspec;

#[cfg(feature = "wave2")]
pub mod wave2;

#[cfg(feature = "wave3")]
pub mod wave3;

/// Version of the Open Agent-Data Standards specification suite implemented by this crate.
pub const OADS_SPEC_VERSION: &str = "0.1.0";

/// Publication status of a standard's standalone reference repository.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum StandardStatus {
    /// A public standalone repository with runnable reference code is published.
    Published,
    /// Specification RFC and core DTOs exist in `open-agent-data-standards`; standalone repo is not yet published.
    SpecOnly,
}

/// Metadata entry describing one of the 20 Open Agent-Data Standards (`OADS-001`–`020`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct StandardDescriptor {
    /// Stable identifier (e.g., `"OADS-001"`).
    pub id: &'static str,
    /// Standardization wave (`1`, `2`, or `3`).
    pub wave: u8,
    /// Short vendor-neutral standard name.
    pub name: &'static str,
    /// Canonical reference CLI/tool name.
    pub tool: &'static str,
    /// Existing GitHub repository path (`owner/repo`).
    pub repo: &'static str,
    /// SPDX license identifier for the reference implementation.
    pub license: &'static str,
    /// Whether the standalone implementation repository is currently published.
    pub status: StandardStatus,
}

/// Canonical registry of all 20 Open Agent-Data Standards (`OADS-001`–`020`).
///
/// Every `repo` entry points to a live repository under `github.com/HeliosDatabase`.
/// Standards without a separate standalone implementation repo use
/// `HeliosDatabase/open-agent-data-standards` with [`StandardStatus::SpecOnly`].
pub const ALL_STANDARDS: [StandardDescriptor; 20] = [
    StandardDescriptor {
        id: "OADS-001",
        wave: 1,
        name: "SpecTX",
        tool: "spectx-proxy",
        repo: "HeliosDatabase/spectx",
        license: "Apache-2.0",
        status: StandardStatus::Published,
    },
    StandardDescriptor {
        id: "OADS-002",
        wave: 1,
        name: "BranchGym",
        tool: "branchgym",
        repo: "HeliosDatabase/open-agent-data-standards",
        license: "Apache-2.0",
        status: StandardStatus::SpecOnly,
    },
    StandardDescriptor {
        id: "OADS-003",
        wave: 1,
        name: "TrustTags",
        tool: "trusttags-proxy",
        repo: "HeliosDatabase/trusttags",
        license: "Apache-2.0",
        status: StandardStatus::Published,
    },
    StandardDescriptor {
        id: "OADS-004",
        wave: 1,
        name: "CtxQL",
        tool: "ctxql",
        repo: "HeliosDatabase/open-agent-data-standards",
        license: "Apache-2.0",
        status: StandardStatus::SpecOnly,
    },
    StandardDescriptor {
        id: "OADS-005",
        wave: 1,
        name: "OCB (.mind)",
        tool: "mind",
        repo: "HeliosDatabase/open-agent-data-standards",
        license: "Apache-2.0",
        status: StandardStatus::SpecOnly,
    },
    StandardDescriptor {
        id: "OADS-006",
        wave: 1,
        name: "PolySpec",
        tool: "polyspec",
        repo: "HeliosDatabase/open-agent-data-standards",
        license: "Apache-2.0",
        status: StandardStatus::SpecOnly,
    },
    StandardDescriptor {
        id: "OADS-007",
        wave: 2,
        name: "ToolDDL",
        tool: "toolddl",
        repo: "HeliosDatabase/open-agent-data-standards",
        license: "Apache-2.0",
        status: StandardStatus::SpecOnly,
    },
    StandardDescriptor {
        id: "OADS-008",
        wave: 2,
        name: "LiveBind",
        tool: "livebind",
        repo: "HeliosDatabase/open-agent-data-standards",
        license: "Apache-2.0",
        status: StandardStatus::SpecOnly,
    },
    StandardDescriptor {
        id: "OADS-009",
        wave: 2,
        name: "GhostBranch",
        tool: "ghostbranch",
        repo: "HeliosDatabase/agent-data-tools",
        license: "Apache-2.0",
        status: StandardStatus::Published,
    },
    StandardDescriptor {
        id: "OADS-010",
        wave: 2,
        name: "AgentWASM",
        tool: "agentwasm",
        repo: "HeliosDatabase/open-agent-data-standards",
        license: "Apache-2.0",
        status: StandardStatus::SpecOnly,
    },
    StandardDescriptor {
        id: "OADS-011",
        wave: 2,
        name: "SemCacheWire",
        tool: "semcache-proxy",
        repo: "HeliosDatabase/agent-data-tools",
        license: "Apache-2.0",
        status: StandardStatus::Published,
    },
    StandardDescriptor {
        id: "OADS-012",
        wave: 2,
        name: "ContractSQL",
        tool: "contractsql",
        repo: "HeliosDatabase/agent-data-tools",
        license: "Apache-2.0",
        status: StandardStatus::Published,
    },
    StandardDescriptor {
        id: "OADS-013",
        wave: 2,
        name: "DataLease",
        tool: "datalease",
        repo: "HeliosDatabase/agent-data-tools",
        license: "Apache-2.0",
        status: StandardStatus::Published,
    },
    StandardDescriptor {
        id: "OADS-014",
        wave: 3,
        name: "AWP",
        tool: "awp-broker",
        repo: "HeliosDatabase/open-agent-data-standards",
        license: "Apache-2.0",
        status: StandardStatus::SpecOnly,
    },
    StandardDescriptor {
        id: "OADS-015",
        wave: 3,
        name: "KVSQL",
        tool: "kvsql-connector",
        repo: "HeliosDatabase/open-agent-data-standards",
        license: "Apache-2.0",
        status: StandardStatus::SpecOnly,
    },
    StandardDescriptor {
        id: "OADS-016",
        wave: 3,
        name: "CausalTrace",
        tool: "causaltrace",
        repo: "HeliosDatabase/agent-data-tools",
        license: "Apache-2.0",
        status: StandardStatus::Published,
    },
    StandardDescriptor {
        id: "OADS-017",
        wave: 3,
        name: "BudgetSQL",
        tool: "budgetsql-proxy",
        repo: "HeliosDatabase/agent-data-tools",
        license: "Apache-2.0",
        status: StandardStatus::Published,
    },
    StandardDescriptor {
        id: "OADS-018",
        wave: 3,
        name: "SemanticSQL",
        tool: "semanticsql",
        repo: "HeliosDatabase/open-agent-data-standards",
        license: "Apache-2.0",
        status: StandardStatus::SpecOnly,
    },
    StandardDescriptor {
        id: "OADS-019",
        wave: 3,
        name: "MeshSync",
        tool: "meshsync",
        repo: "HeliosDatabase/open-agent-data-standards",
        license: "Apache-2.0",
        status: StandardStatus::SpecOnly,
    },
    StandardDescriptor {
        id: "OADS-020",
        wave: 3,
        name: "ShadowCut",
        tool: "shadowcut",
        repo: "HeliosDatabase/agent-data-tools",
        license: "Apache-2.0",
        status: StandardStatus::Published,
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn registry_has_twenty_unique_vendor_neutral_standards() {
        assert_eq!(ALL_STANDARDS.len(), 20);
        let live_repos = [
            "HeliosDatabase/open-agent-data-standards",
            "HeliosDatabase/spectx",
            "HeliosDatabase/trusttags",
            "HeliosDatabase/agent-data-tools",
        ];
        let mut ids = BTreeSet::new();
        let mut published = 0usize;
        for s in ALL_STANDARDS {
            assert!(ids.insert(s.id), "duplicate id: {}", s.id);
            assert!(s.id.starts_with("OADS-"));
            assert!(
                !s.name.ends_with("DB"),
                "standard name must not end with DB: {}",
                s.name
            );
            assert!(
                live_repos.contains(&s.repo),
                "repo must point to a published repository: {}",
                s.repo
            );
            if s.status == StandardStatus::Published {
                published += 1;
                assert_ne!(s.repo, "HeliosDatabase/open-agent-data-standards");
            }
        }
        assert_eq!(published, 9);
    }
}
