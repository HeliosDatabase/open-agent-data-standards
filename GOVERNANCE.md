# Governance Charter — Open Agent-Data Standards (`OADS`)

**Repository:** `https://github.com/HeliosDatabase/open-agent-data-standards`  
**Effective Date:** `2026-12-22`  
**Stewarding Organization (Incubation):** HeliosDB Research & Engineering (`HeliosDatabase`, `support@heliosdb.com`)  
**Target Neutral Home:** Linux Foundation — Agentic AI Foundation (`AAIF`) Technical Steering Committee (`TSC`)

---

## 1. Mission & Vendor-Neutral Scope

The **Open Agent-Data Standards (`OADS`)** project maintains open, royalty-free, vendor-neutral technical specifications (`OADS-001` through `OADS-020`), the zero-storage Rust core crate (`crates/oads-core`), and the black-box conformance suite (`crates/oads-tck`) for stateful AI agent infrastructure.

1. **Neutrality First:** Every `OADS` specification, SQL/DDL grammar, HTTP/MCP header, OCI artifact format, and conformance check MUST remain implementable across any database engine, wire proxy, agent framework, or cloud runtime without vendor lock-in.
2. **Naming Discipline:** Standard names, wire identifiers, CLI tools, and media types remain strictly vendor-neutral (never incorporating `-DB` suffixes or proprietary vendor prefixes).
3. **Engine Independence:** Reference engines (including `HeliosDB-Nano`, `HeliosDB-Proxy`, `HeliosDB-Lite`, and `HeliosDB-Full`) and third-party adapters (PostgreSQL, MySQL, Oracle, vector/graph stores, and MCP/A2A gateways) are verified on equal footing strictly through public `oads-tck` black-box conformance tests.
4. **Trademark Boundary:** Neutral specification marks (`OADS`, `SpecTX`, `TrustTags`, `CtxQL`, `OCB`, `AWP`, and sibling standard names) are strictly separated from `HeliosDatabase` commercial and engine trademarks, which are never transferred or encumbered. See [TRADEMARKS.md](TRADEMARKS.md).

---

## 2. Licensing & Intellectual Property Policy

### 2.1 Specification Documents (LF Community Specification License 1.0 Model)

- **Normative Specifications (`rfcs/*.md`, schemas, and grammars):** Developed under the **Linux Foundation Community Specification License 1.0** framework (`https://github.com/CommunitySpecification/Community_Specification/blob/main/1._Community_Specification_License-v1.md`). Contributors grant a perpetual, worldwide, royalty-free copyright license and a royalty-free patent license over **Necessary Claims** strictly required to implement the contributed specification, subject to standard defensive reciprocity.
- **Archival Preprints:** Companion Zenodo research preprints (`DOI #0`–`#20`) are published under **`CC-BY-4.0`** as public defensive prior art.

### 2.2 Reference Code, Traits & Conformance Tests

- **Core Crates, TCK & Wire Proxies** (`crates/oads-core`, `crates/oads-tck`, and proxy repositories): Licensed under **`Apache-2.0`** (see [LICENSE](LICENSE)).
- **Companion CLI & Research SDK Repositories** (`ocb-mind`, `branchgym`, thin client SDKs): Licensed under **`MIT`**.
- **License Hygiene:** Inbound contributions MUST match the repository's outbound license. Copyleft (`GPL`/`AGPL`) or unverified third-party code is not permitted.

### 2.3 Developer Certificate of Origin (`DCO 1.1`)

Every commit submitted to this repository MUST include a valid DCO sign-off line certifying compliance with [DCO.txt](DCO.txt) (`https://developercertificate.org/`):

```text
Signed-off-by: Contributor Name <contributor@example.org>
```

Pull requests containing commits without a valid `Signed-off-by:` trailer cannot be merged. Upon donation to the Linux Foundation / AAIF, this repository will onboard **LFX EasyCLA** to support both individual DCO sign-off and corporate Community Specification agreements.

---

## 3. RFC & Specification Lifecycle

All specifications in `rfcs/` progress through four explicit lifecycle stages:

| Stage | Version | Stability & Breaking-Change Policy | Promotion Criteria |
|---|---|---|---|
| **Draft RFC** | `v0.1` – `v0.4` | Active design and prototyping; breaking revisions allowed via PR review. | Validated RFC structure, threat model, Claims Discipline notice, and DCO-signed PR approval. |
| **Candidate Spec** | `v0.5` – `v0.9` | Frozen wire/SQL/OCI surface for interop testing; breaking edits require Steering Committee / TSC supermajority. | `>= 1` conformant reference implementation passing `oads-tck`; zero P0 ambiguities; 14-day public Final Comment Period (`FCP`). |
| **Stable Standard** | `v1.0+` | Semantically versioned (`MAJOR.MINOR.PATCH`); backward-compatible within major versions. | `>= 2` independent implementations (including `>= 1` non-`HeliosDatabase` implementer) passing `100%` of `oads-tck`; completed security review; 30-day FCP; `2/3` supermajority TSC vote. |
| **Deprecated** | `Deprecated` | Archived permanently for audit reproducibility; discouraged for new adoption. | `2/3` supermajority TSC vote, documented migration path, and 180-day deprecation window for `v1.0+` specs. |

Normative PRs modifying wire formats, SQL/DDL grammars, error SQLSTATEs, or OCI manifests MUST update `crates/oads-core` and add matching `crates/oads-tck` conformance assertions in the same PR.

---

## 4. Roles, Steering Committee & Transition to Multi-Company AAIF TSC

### 4.1 Contributor Ladder

- **Contributor:** Any individual submitting issues, RFC feedback, or DCO-signed pull requests.
- **Reviewer / Spec Editor:** Trusted domain reviewer nominated by a Maintainer after `>= 60` days of constructive reviews; approved via lazy consensus (72 business hours without objection).
- **Maintainer:** Holds merge rights for designated RFCs or crates; elected by `2/3` Steering Committee / TSC vote after `>= 90` days of sustained normative or TCK contributions.
- **Steering Committee / TSC Member:** Votes on RFC promotions, cross-standard architecture, security advisories, and Maintainer appointments.

### 4.2 Incubation Phase (Provisional Steering Committee)

During incubation under `github.com/HeliosDatabase/open-agent-data-standards`:
- A **Provisional Steering Committee (PSC)** of **3–5 members** oversees the repository, initially seeded by `HeliosDB Research & Engineering`.
- At least **2 seats** are explicitly reserved for unaffiliated external implementers earning Maintainer status.

### 4.3 Post-Donation Phase (Multi-Company AAIF TSC)

Upon formal transfer to the **Linux Foundation Agentic AI Foundation (AAIF)**:
- Governance transitions to an elected **5-to-9-member Technical Steering Committee (TSC)** serving 12-month staggered terms.
- **Employer Cap (`<= 40%`):** No single company or affiliated corporate group may hold more than **40% of voting TSC seats**.
- **Voting Thresholds:** Routine operations use 72-hour lazy consensus; standard votes require `>= 50%` quorum and simple majority; `v1.0` promotions, deprecations, Maintainer elections, and Charter amendments require a **`2/3` supermajority** of all voting TSC members.
- **Emeritus Policy:** Maintainers or TSC members inactive for 180 consecutive days without notice may be moved to Emeritus status by majority vote to preserve quorum.

---

## 5. Conflict-of-Interest & Neutrality Safeguards

1. **Affiliation Transparency:** All Reviewers, Maintainers, and TSC members MUST disclose their employer and material affiliations publicly and update changes within 14 days.
2. **Recusal:** Members MUST recuse from votes directly adjudicating conformance disputes or listings for their employer's products.
3. **No Proprietary Dependencies:** Passing `oads-tck` MUST never require closed-source libraries, proprietary hardware, or single-vendor services.
4. **Public Decision Record:** All normative decisions, FCP periods, and votes occur publicly on GitHub Issues/Discussions or LFX archives.

---

## 6. Change-Control Split with IETF & IANA

To prevent conflicting normative ownership across standards bodies:
- **OADS PSC / LF AAIF TSC** retains exclusive normative change control over full `OADS` specifications, SQL/DDL/MCP grammars, `oads-core`, `oads-tck`, and `.mind` multi-plane semantics.
- **IETF Working Groups & IANA Registries** (`BCP 78` / `RFC 5378`) govern thin wire-level primitives submitted to `ietf-drafts/` (HTTP Structured Field headers `Trust-Envelope`, `Query-Budget`, `Query-Cost-Receipt`; OAuth/WIMSE `db_lease` claims; COSE/SCITT receipts) and `RFC 6838` IANA `vnd.ocb.*` media-type registrations.
- **IETF Independent Submission Editor (`ISE`)** Informational drafts (such as `SpecTX` `.dpr.json`) document wire formats without transferring normative change control away from `OADS` / AAIF.

---

## 7. Security Reporting, Code of Conduct & Amendments

- **Code of Conduct:** Participants adhere to the **Contributor Covenant v2.1** (and the Linux Foundation Code of Conduct upon AAIF transfer).
- **Security Disclosures:** Report vulnerabilities privately via GitHub Security Advisories or `support@heliosdb.com` (subject: `[OADS SECURITY]`). Target response: 48 hours; coordinated disclosure window: 90 days.
- **Amendments:** Modifications to this Governance Charter require a 14-day public comment period and a `2/3` supermajority vote of the Steering Committee / TSC. Trademark exclusions in [TRADEMARKS.md](TRADEMARKS.md) protecting `HeliosDatabase` commercial marks cannot be modified without written authorization from `HeliosDatabase`.
