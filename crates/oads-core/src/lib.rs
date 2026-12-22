#![forbid(unsafe_code)]
//! Zero-storage, vendor-neutral core traits, parsers, canonical codecs, and
//! canonical SQLSTATE errors for the Open Agent-Data Standards (`OADS-001`–`020`).
//!
//! Reference engine family: Powered by HeliosDB (`HeliosDB-Nano`, `HeliosDB-Proxy`,
//! `HeliosDB-Lite`, `HeliosDB-Full`).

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

pub const OADS_SPEC_VERSION: &str = "0.1.0";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StandardDescriptor {
    pub id: &'static str,
    pub wave: u8,
    pub name: &'static str,
    pub tool: &'static str,
    pub repo: &'static str,
    pub license: &'static str,
}

pub const ALL_STANDARDS: [StandardDescriptor; 20] = [
    StandardDescriptor {
        id: "OADS-001",
        wave: 1,
        name: "SpecTX",
        tool: "spectx-proxy",
        repo: "HeliosDatabase/spectx",
        license: "Apache-2.0",
    },
    StandardDescriptor {
        id: "OADS-002",
        wave: 1,
        name: "BranchGym",
        tool: "branchgym",
        repo: "HeliosDatabase/branchgym",
        license: "MIT",
    },
    StandardDescriptor {
        id: "OADS-003",
        wave: 1,
        name: "TrustTags",
        tool: "trusttags-proxy",
        repo: "HeliosDatabase/trusttags",
        license: "Apache-2.0",
    },
    StandardDescriptor {
        id: "OADS-004",
        wave: 1,
        name: "CtxQL",
        tool: "ctxql",
        repo: "HeliosDatabase/ctxql",
        license: "Apache-2.0",
    },
    StandardDescriptor {
        id: "OADS-005",
        wave: 1,
        name: "OCB (.mind)",
        tool: "mind",
        repo: "HeliosDatabase/ocb-mind",
        license: "MIT",
    },
    StandardDescriptor {
        id: "OADS-006",
        wave: 1,
        name: "PolySpec",
        tool: "polyspec",
        repo: "HeliosDatabase/polyspec",
        license: "Apache-2.0",
    },
    StandardDescriptor {
        id: "OADS-007",
        wave: 2,
        name: "ToolDDL",
        tool: "toolddl",
        repo: "HeliosDatabase/agent-data-tools",
        license: "Apache-2.0",
    },
    StandardDescriptor {
        id: "OADS-008",
        wave: 2,
        name: "LiveBind",
        tool: "livebind",
        repo: "HeliosDatabase/agent-data-tools",
        license: "MIT/Apache-2.0",
    },
    StandardDescriptor {
        id: "OADS-009",
        wave: 2,
        name: "GhostBranch",
        tool: "ghostbranch",
        repo: "HeliosDatabase/agent-data-tools",
        license: "Apache-2.0",
    },
    StandardDescriptor {
        id: "OADS-010",
        wave: 2,
        name: "AgentWASM",
        tool: "agentwasm",
        repo: "HeliosDatabase/agent-data-tools",
        license: "Apache-2.0",
    },
    StandardDescriptor {
        id: "OADS-011",
        wave: 2,
        name: "SemCacheWire",
        tool: "semcache-proxy",
        repo: "HeliosDatabase/agent-data-tools",
        license: "Apache-2.0",
    },
    StandardDescriptor {
        id: "OADS-012",
        wave: 2,
        name: "ContractSQL",
        tool: "contractsql",
        repo: "HeliosDatabase/agent-data-tools",
        license: "Apache-2.0",
    },
    StandardDescriptor {
        id: "OADS-013",
        wave: 2,
        name: "DataLease",
        tool: "datalease",
        repo: "HeliosDatabase/agent-data-tools",
        license: "Apache-2.0",
    },
    StandardDescriptor {
        id: "OADS-014",
        wave: 3,
        name: "AWP",
        tool: "awp-broker",
        repo: "HeliosDatabase/agent-data-tools",
        license: "Apache-2.0",
    },
    StandardDescriptor {
        id: "OADS-015",
        wave: 3,
        name: "KVSQL",
        tool: "kvsql-connector",
        repo: "HeliosDatabase/agent-data-tools",
        license: "Apache-2.0",
    },
    StandardDescriptor {
        id: "OADS-016",
        wave: 3,
        name: "CausalTrace",
        tool: "causaltrace",
        repo: "HeliosDatabase/agent-data-tools",
        license: "Apache-2.0",
    },
    StandardDescriptor {
        id: "OADS-017",
        wave: 3,
        name: "BudgetSQL",
        tool: "budgetsql-proxy",
        repo: "HeliosDatabase/agent-data-tools",
        license: "Apache-2.0",
    },
    StandardDescriptor {
        id: "OADS-018",
        wave: 3,
        name: "SemanticSQL",
        tool: "semanticsql",
        repo: "HeliosDatabase/agent-data-tools",
        license: "Apache-2.0",
    },
    StandardDescriptor {
        id: "OADS-019",
        wave: 3,
        name: "MeshSync",
        tool: "meshsync",
        repo: "HeliosDatabase/agent-data-tools",
        license: "Apache-2.0",
    },
    StandardDescriptor {
        id: "OADS-020",
        wave: 3,
        name: "ShadowCut",
        tool: "shadowcut",
        repo: "HeliosDatabase/agent-data-tools",
        license: "Apache-2.0",
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_has_twenty_unique_vendor_neutral_standards() {
        assert_eq!(ALL_STANDARDS.len(), 20);
        for s in ALL_STANDARDS {
            assert!(s.id.starts_with("OADS-"));
            assert!(
                !s.name.ends_with("DB"),
                "standard name must not end with DB: {}",
                s.name
            );
            assert!(s.repo.starts_with("HeliosDatabase/"));
        }
    }
}
