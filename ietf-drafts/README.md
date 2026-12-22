# IETF Internet-Drafts (`OADS` Thin Wire & Registry Profiles)

This directory is the canonical source of truth for the **five `kramdown-rfc` (RFCXML v3 Markdown) IETF Internet-Drafts** extracted from the Open Agent-Data Standards (`OADS`) portfolio at `https://github.com/HeliosDatabase/open-agent-data-standards`.

Each draft is authored in authentic `kramdown-rfc` syntax so that `kdrfc <draft>.md` compiles directly into RFCXML v3 suitable for submission to `https://datatracker.ietf.org/submit/`.

---

## 1. Draft Inventory & Target WG Routing Table

| # | Draft File | OADS Source | Category | Stream | Area | Target WG / Routing | Mailing List | IANA Registries Targeted |
|---:|---|---|---|---|---|---|---|---|
| 1 | [`draft-heliosdb-http-trust-envelope-00.md`](draft-heliosdb-http-trust-envelope-00.md) | `OADS-003` (`TrustTags`) | Standards Track (`std`) | `IETF` | Web and Internet Transport (`WIT`) | **HTTP** (`httpbis`) | `ietf-http-wg@w3.org` | HTTP Field Name Registry (`Trust-Envelope`, RFC 9651 Dictionary; no `X-` prefix per RFC 6648) |
| 2 | [`draft-heliosdb-oauth-datalease-claims-00.md`](draft-heliosdb-oauth-datalease-claims-00.md) | `OADS-013` (`DataLease`) | Standards Track (`std`) | `IETF` | Security (`SEC`) | **OAuth** (`oauth`) | `oauth@ietf.org` | JSON Web Token Claims Registry (`db_lease`) |
| 3 | [`draft-heliosdb-http-budget-metering-00.md`](draft-heliosdb-http-budget-metering-00.md) | `OADS-017` (`BudgetSQL`) | Standards Track (`std`) | `IETF` | Web and Internet Transport (`WIT`) | **HTTP** (`httpbis`) | `ietf-http-wg@w3.org` | HTTP Field Name Registry (`Query-Budget`, `Query-Cost-Receipt`, RFC 9651 Dictionaries) |
| 4 | [`draft-heliosdb-scitt-causaltrace-receipt-00.md`](draft-heliosdb-scitt-causaltrace-receipt-00.md) | `OADS-016` (`CausalTrace`) | Standards Track (`std`) | `IETF` | Security (`SEC`) | **SCITT** (`scitt`; liaison `cose`) | `scitt@ietf.org` (`cose@ietf.org`) | Media Types (`application/causaltrace-receipt+cbor`) & COSE Header Parameters (`causal-coord`, `rls-policy-hash`) |
| 5 | [`draft-heliosdb-spectx-datapr-envelope-00.md`](draft-heliosdb-spectx-datapr-envelope-00.md) | `OADS-001` (`SpecTX` / `DataPR`) | Informational (`info`) | `independent` (ISE) | Independent | **Independent Submission** (ISE) + Media Types review | `rfc-ise@rfc-editor.org` (`media-types@iana.org`) | Vendor-Tree Media Types (`application/vnd.spectx.dpr+json`, Change Controller: `HeliosDatabase`) |

---

## 2. Change-Control Boundary (Avoiding Dual-Normative Conflict)

A deliberate architectural boundary separates these five IETF drafts from the full 20-standard `OADS` suite in [`../rfcs/`](../rfcs/):

- **What belongs in IETF (Thin Wire & IANA Registry Profiles):**
  - Unprefixed HTTP Structured Field Headers (`Trust-Envelope`, `Query-Budget`, `Query-Cost-Receipt`) following RFC 9110, RFC 9651, and RFC 6648.
  - Standard OAuth 2.0 / JWT capability claims (`db_lease`) extending RFC 7519, RFC 9068, and DPoP (RFC 9449).
  - COSE/CBOR/CDDL post-quantum decision receipts (`application/causaltrace-receipt+cbor`) aligned with IETF SCITT and COSE (`Ed25519` / NIST FIPS 204 `ML-DSA-65`).
  - Informational Independent Submission documentation of `.dpr.json` canonical RFC 8785 JCS envelopes and its Vendor-Tree media type (`application/vnd.spectx.dpr+json`).
- **What stays in `HeliosDatabase/open-agent-data-standards` (and LF/AAIF Governance):**
  - Full SQL/DDL grammars (`BEGIN PROPOSAL`, `CREATE TAINT POLICY`, `CREATE DATA LEASE`, `WITH BUDGET`, `FORK REPLAY BRANCH`).
  - Storage-kernel implementations, vector/graph/relational engine propagation semantics, MCP tool surfaces, proxy adapters, and the `oads-tck` black-box conformance suite.

Every draft contains an explicit **Change Control and Scope Boundary** section codifying this split so IETF working groups own wire interoperability and IANA registry hygiene while `OADS` / LF AAIF retains clean normative ownership of the agent-data specifications.

---

## 3. Local Build & Validation Commands (`kdrfc`, `xml2rfc`, `idnits`)

### Prerequisites

```bash
# Ruby kramdown-rfc (provides `kramdown-rfc` and `kdrfc`)
gem install kramdown-rfc

# Python xml2rfc (RFCXML v3 -> .txt, .html, .pdf)
pip install xml2rfc

# idnits (IETF Internet-Draft lint / submission gate)
pip install idnits
```

### Compile and Lint a Single Draft

```bash
cd open-agent-data-standards/ietf-drafts

# One-step compile (Markdown -> RFCXML v3 + TXT + HTML)
kdrfc draft-heliosdb-http-trust-envelope-00.md

# Or explicit two-step pipeline with strict RFCXML v3 rendering
kramdown-rfc draft-heliosdb-http-trust-envelope-00.md > draft-heliosdb-http-trust-envelope-00.xml
xml2rfc --v3 --text --html draft-heliosdb-http-trust-envelope-00.xml

# Run IETF idnits pre-submission validation (target: 0 errors)
idnits --verbose draft-heliosdb-http-trust-envelope-00.txt
```

### Batch Compile All 5 Drafts

```bash
for draft in draft-heliosdb-*-00.md; do
  base="${draft%.md}"
  echo "=== Building ${base} ==="
  kramdown-rfc "${draft}" > "${base}.xml" \
    && xml2rfc --v3 --text --html "${base}.xml" \
    && idnits "${base}.txt"
done
```

### Optional BCP 78 Formal Grammar Validation

Every draft marks formal ABNF and CDDL blocks with `sourcecode-markers="true"` (`<CODE BEGINS>` / `<CODE ENDS>`) for BCP 78 code-component extraction:

- **ABNF check:** Extract `abnf` `<sourcecode>` sections and validate with `bap` / `abnfgen` (`RFC 5234` + `RFC 7405`).
- **CDDL check:** Extract `cddl` `<sourcecode>` sections and validate with `cddl` (`gem install cddl`) or `cddlc` (`RFC 8610`).
- **JSON JCS check:** Verify `.dpr.json` canonicalization against an RFC 8785 JCS serializer.

*(Note: Keep generated `.xml`, `.txt`, and `.html` build outputs out of version control unless explicitly snapshotting a submitted Datatracker release.)*

---

## 4. IETF Datatracker Upload Checklist (`datatracker.ietf.org/submit/`)

Before uploading any `.xml` (generated from `.md` via `kramdown-rfc`) to `https://datatracker.ietf.org/submit/`:

1. **Zero `xml2rfc` and `idnits` Errors:**
   - [ ] `kramdown-rfc <draft>.md > <draft>.xml` exits `0` with all bibxml references resolved.
   - [ ] `xml2rfc --v3 --text --html <draft>.xml` produces clean TXT and HTML with no line-length overflows (`<= 72` columns in `<sourcecode>`/`<artwork>`).
   - [ ] `idnits <draft>.txt` reports `0` errors and no unaddressed warnings.
2. **Normative Hygiene & Boilerplate:**
   - [ ] YAML `ipr: trust200902` matches IETF Trust Legal Provisions (BCP 78 / BCP 79).
   - [ ] RFC 2119 + RFC 8174 requirements language boilerplate is intact and normative references use `{{!RFC...}}`.
   - [ ] HTTP header drafts register unprefixed field names only (RFC 6648) and specify RFC 9651 Structured Field types.
   - [ ] Change Control & Scope Boundary section clearly points to `https://github.com/HeliosDatabase/open-agent-data-standards`.
   - [ ] Author metadata uses `HeliosDB Research & Engineering`, `HeliosDatabase`, `support@heliosdb.com`.
3. **Datatracker Submission & Mailing-List Routing:**
   - [ ] Upload the generated RFCXML v3 `.xml` file (preferred over `.txt`) at `https://datatracker.ietf.org/submit/`.
   - [ ] Confirm the automated authorization email sent to `support@heliosdb.com`.
   - [ ] Announce the `-00` draft on the corresponding target WG mailing list listed in Section 1 (and send the Vendor-Tree Media Type registration review request for `application/vnd.spectx.dpr+json` to `media-types@iana.org` per RFC 6838).
   - [ ] For subsequent revisions (`-01`, `-02`, ...), bump `docname:` and filename suffix in lockstep and record a Changelog appendix in the `--- back` section.
