# Trademark Policy — Open Agent-Data Standards (`OADS`)

**Effective Date:** `2026-12-22`  
**Applies To:** `github.com/HeliosDatabase/open-agent-data-standards` and all `OADS` specification repositories (`OADS-001` through `OADS-020`)  
**Brand & Trademark Contact:** `HeliosDB Research & Engineering` (`HeliosDatabase`, `support@heliosdb.com`)

---

## 1. Purpose: Protecting Open Interoperability & Commercial Brand Clarity

The **Open Agent-Data Standards (`OADS`)** ecosystem relies on **two cleanly separated classes of trademarks**:
1. **Vendor-Neutral Standard & Specification Marks** (designed for broad multi-vendor ecosystem adoption and eligible for transfer to the **Linux Foundation / Agentic AI Foundation (AAIF)** upon formal project acceptance).
2. **Exclusive `HeliosDatabase` Engine & Commercial Product Trademarks** (permanently retained by `HeliosDatabase` and **strictly excluded** from any standards-body donation or transfer).

This policy ensures developers, enterprise users, and competing vendors can freely implement and refer to `OADS` standards without confusion, while protecting `HeliosDatabase`'s distinct engine and commercial brands.

---

## 2. Schedule A — Neutral `OADS` Specification Marks (Eligible for LF / AAIF Transfer)

The following strictly vendor-neutral specification names, acronyms, and artifact identifiers (all intentionally free of `-DB` suffixes or `Helios-` prefixes) are designated as **Open Standard Marks** stewarded under `OADS` governance and **eligible for trademark assignment to the Linux Foundation / AAIF** if and when formally accepted:

| Category | Neutral Specification Marks |
|---|---|
| **Umbrella Standard** | `OADS`, `Open Agent-Data Standards`, `oads-core`, `oads-tck` |
| **Wave-1 Flagships** | `SpecTX`, `DataPR`, `BranchGym`, `TrustTags`, `CtxQL`, `OCB`, `Open Cognitive Bundle`, `.mind` *(OCB bundle format)*, `PolySpec` |
| **Wave-2 & Wave-3 Extensions** | `ToolDDL`, `LiveBind`, `GhostBranch`, `AgentWASM`, `SemCacheWire`, `ContractSQL`, `DataLease`, `AWP`, `Agent World Protocol`, `KVSQL`, `CausalTrace`, `AFRP`, `BudgetSQL`, `FinSQL`, `SemanticSQL`, `MeshSync`, `ShadowCut` |

### Permitted Use of Schedule A Marks

- **Truthful Implementation & Conformance Statements:** Any individual, open-source project, or commercial vendor may truthfully state that a software product *"implements `SpecTX` (`OADS-001`)"* or *"is `OCB (.mind)` compatible"* **provided** the product passes the corresponding `oads-tck` black-box conformance tests for the claimed specification version.
- **Unmodified Forks vs. Incompatible Variants:** If you modify a specification or drop required `oads-tck` checks so your implementation is no longer wire-compatible, you MUST NOT market it as `OADS`-conformant or use an `OADS` compliance badge.
- **Community & Educational Use:** Academic papers, benchmarks, conference talks, tutorials, and tooling integrations (e.g., *"MCP server supporting `TrustTags` (`OADS-003`)"*) are expressly encouraged with accurate attribution.

---

## 3. Schedule B — Permanently Retained `HeliosDatabase` Trademarks (NEVER Donated or Transferred)

The following trademarks, product names, architectural brand names, logos, and domains are **exclusively owned and permanently retained by `HeliosDatabase`**. Under NO circumstances are any Schedule B marks contributed, assigned, licensed for branding, or transferred to the Linux Foundation, AAIF, IETF, OCI, CNCF, or any third party as part of `OADS` standardization:

- **`HeliosDB`**
- **`HeliosDB-Nano`**
- **`HeliosDB-Lite`**
- **`HeliosDB-Full`**
- **`HeliosCore`**
- **`HeliosProxy`**
- **`Helios Cubits`**
- **`HeliosDatabase`** (including organization identity, `github.com/HeliosDatabase`, `ghcr.io/heliosdatabase/`, and `heliosdb.com`)

### Rules for Schedule B Marks

1. **No Implied Endorsement or Product Naming:** Third parties MUST NOT incorporate `HeliosDB`, `HeliosCore`, `HeliosProxy`, `Helios Cubits`, or confusingly similar variants into the name of a competing database, hosted cloud service, fork, or commercial product without prior written license from `HeliosDatabase`.
2. **Nominative Fair Use Permitted:** Truthful, factual references—such as *"benchmarked against `HeliosDB-Nano v5.3.1`"* or *"compatible with `HeliosProxy v3.1.0`"* or *"original `OADS` specification authored by `HeliosDB Research & Engineering`"*—are permitted provided they do not imply official sponsorship, certification, or affiliation.
3. **Strict Separation in Foundation Agreements:** Any Contribution, Participation, or Trademark Transfer Agreement executed with the Linux Foundation / AAIF MUST expressly incorporate **Schedule A** as the sole scope of assigned project marks and expressly list **Schedule B** as Excluded Marks retained solely by `HeliosDatabase`.

---

## 4. Conformance Badges & Claims Discipline

- Conformance claims MUST specify the exact `OADS` standard ID and version (e.g., `OADS-001 SpecTX v0.1` or `v1.0`) and distinguish clearly between **shipped production implementations** and **`v0.1` draft prototypes**.
- Neither Schedule A nor Schedule B marks may be used to misrepresent unverified or failing implementations as `oads-tck` certified.

---

## 5. Questions & Permission Requests

For trademark licensing inquiries, conformance-badge verification, or foundation legal coordination, contact:

- **HeliosDB Research & Engineering (`HeliosDatabase`)**
- **Email:** `support@heliosdb.com` (Subject: `[TRADEMARKS]`)
