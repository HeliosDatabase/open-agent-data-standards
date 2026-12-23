#![forbid(unsafe_code)]
//! `OADS-001` SpecTX / `DataPR`: speculative commit grammar, signed manifest, and `RACE` types.

use crate::error::OadsError;
use crate::jcs::JsonValue;
use crate::sha256::oci_digest;

/// Declarative guard rule supported by `CREATE GUARD` and proposal `GUARD` clauses.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum GuardRule {
    /// SQL assertion expected to evaluate to true.
    SqlAssertion(String),
    /// Rejects DDL drop statements inside the proposal.
    NoDdlDrop,
    /// Caps total mutated rows inside the proposal.
    MaxRowsAffected(u64),
    /// Rejects promotion if the session taint mask intersects the specified bitmask.
    TrustGate(u16),
}

impl GuardRule {
    /// Parse a guard expression string into a structured [`GuardRule`].
    pub fn parse(raw: &str) -> Result<Self, OadsError> {
        let trimmed = raw.trim();
        let upper = trimmed.to_ascii_uppercase();
        if upper == "NO_DDL_DROP" {
            return Ok(Self::NoDdlDrop);
        }
        if let Some(rest) = upper.strip_prefix("MAX_ROWS_AFFECTED") {
            let after = trimmed[trimmed.len() - rest.len()..].trim();
            let num_str = after
                .strip_prefix("<=")
                .or_else(|| after.strip_prefix('<'))
                .or_else(|| after.strip_prefix('='))
                .map(str::trim)
                .unwrap_or(after);
            let limit = num_str.parse::<u64>().map_err(|_| {
                OadsError::InvalidSyntax(format!("invalid MAX_ROWS_AFFECTED limit: {trimmed}"))
            })?;
            return Ok(Self::MaxRowsAffected(limit));
        }
        if let Some(rest) = upper.strip_prefix("TRUST_GATE") {
            let after = trimmed[trimmed.len() - rest.len()..].trim();
            let mask = if let Some(hex) = after
                .strip_prefix("0x")
                .or_else(|| after.strip_prefix("0X"))
            {
                u16::from_str_radix(hex, 16)
            } else {
                after.parse::<u16>()
            }
            .map_err(|_| OadsError::InvalidSyntax(format!("invalid TRUST_GATE mask: {trimmed}")))?;
            return Ok(Self::TrustGate(mask));
        }
        if trimmed.is_empty() {
            return Err(OadsError::InvalidSyntax("empty guard rule".into()));
        }
        Ok(Self::SqlAssertion(trimmed.to_string()))
    }
}

/// Parsed `SpecTX` SQL statement AST (`OADS-001`).
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum SpecTxStmt {
    /// `BEGIN PROPOSAL <name> [TTL <dur>] [GUARD <expr>]...`
    BeginProposal {
        /// Proposal identifier.
        name: String,
        /// Proposal TTL in seconds.
        ttl_secs: u64,
        /// Guard expressions attached to the proposal.
        guards: Vec<String>,
    },
    /// `PROVE PROPOSAL <name>`
    ProveProposal {
        /// Proposal identifier.
        name: String,
    },
    /// `PROMOTE PROPOSAL <name> [WITH REBASE]`
    PromoteProposal {
        /// Proposal identifier.
        name: String,
        /// Whether to rebase disjoint writes before promoting.
        with_rebase: bool,
    },
    /// `REVERT PROPOSAL <name>`
    RevertProposal {
        /// Proposal identifier.
        name: String,
    },
    /// `RACE <n> PROPOSALS FOR <prefix> SCORE BY <expr> PROMOTE TOP <k> [WITH REBASE]`
    RaceProposals {
        /// Number of candidate proposals (`>= 1`).
        count: u32,
        /// Prefix used to name candidate branches.
        prefix: String,
        /// SQL scoring expression evaluated per valid candidate.
        score_expr: String,
        /// Number of winning candidates to promote (`1..=count`).
        promote_top: u32,
        /// Whether to rebase winners before promotion.
        with_rebase: bool,
    },
    /// `CREATE GUARD <name> AS <rule>`
    CreateGuard {
        /// Guard identifier.
        name: String,
        /// Parsed guard rule.
        rule: GuardRule,
    },
    /// `DROP GUARD <name>`
    DropGuard {
        /// Guard identifier.
        name: String,
    },
    /// `SHOW PROPOSALS`
    ShowProposals,
}

/// Evaluation outcome of a single proposal guard.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct GuardEvaluation {
    /// Guard expression string.
    pub expr: String,
    /// Whether the guard assertion succeeded.
    pub passed: bool,
    /// Observed value formatted for audit logs.
    pub observed_value: String,
}

/// Deterministic proof manifest emitted when proving a `SpecTX` proposal.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct DataPrManifest {
    /// OADS spec version (e.g., `"0.1.0"`).
    pub spec_version: String,
    /// Proposal identifier.
    pub proposal: String,
    /// Base branch name.
    pub base_branch: String,
    /// Base snapshot commit sequence number.
    pub base_scn: u64,
    /// Inserted row count inside the proposal.
    pub rows_inserted: u64,
    /// Updated row count inside the proposal.
    pub rows_updated: u64,
    /// Deleted row count inside the proposal.
    pub rows_deleted: u64,
    /// Guard evaluations recorded during proof.
    pub guards: Vec<GuardEvaluation>,
    /// Role executing the proposal.
    pub actor_role: String,
    /// Model identifier attached to the proposal.
    pub model_id: String,
}

impl DataPrManifest {
    /// Return `true` iff every recorded guard passed.
    pub fn all_guards_passed(&self) -> bool {
        self.guards.iter().all(|g| g.passed)
    }

    /// Encode this manifest as canonical RFC 8785 JSON.
    pub fn to_canonical_json(&self) -> String {
        let guards_json: Vec<JsonValue> = self
            .guards
            .iter()
            .map(|g| {
                JsonValue::object(vec![
                    ("expr", JsonValue::Str(g.expr.clone())),
                    ("observed_value", JsonValue::Str(g.observed_value.clone())),
                    ("passed", JsonValue::Bool(g.passed)),
                ])
            })
            .collect();

        JsonValue::object(vec![
            ("actor_role", JsonValue::Str(self.actor_role.clone())),
            (
                "all_guards_passed",
                JsonValue::Bool(self.all_guards_passed()),
            ),
            ("base_branch", JsonValue::Str(self.base_branch.clone())),
            ("base_scn", JsonValue::Uint(self.base_scn)),
            ("guards", JsonValue::Array(guards_json)),
            ("model_id", JsonValue::Str(self.model_id.clone())),
            ("proposal", JsonValue::Str(self.proposal.clone())),
            ("rows_deleted", JsonValue::Uint(self.rows_deleted)),
            ("rows_inserted", JsonValue::Uint(self.rows_inserted)),
            ("rows_updated", JsonValue::Uint(self.rows_updated)),
            ("spec_version", JsonValue::Str(self.spec_version.clone())),
        ])
        .to_canonical_json()
    }

    /// Return the OCI SHA-256 digest of the canonical manifest JSON.
    pub fn digest(&self) -> String {
        oci_digest(self.to_canonical_json().as_bytes())
    }
}

/// Parse a `SpecTX` SQL statement (`BEGIN PROPOSAL`, `PROVE PROPOSAL`,
/// `PROMOTE PROPOSAL`, `REVERT PROPOSAL`, `CREATE GUARD`, `DROP GUARD`,
/// `SHOW PROPOSALS`, or `RACE`).
pub fn parse_spectx_sql(input: &str) -> Result<SpecTxStmt, OadsError> {
    let trimmed = input.trim().trim_end_matches(';').trim();
    if trimmed.is_empty() {
        return Err(OadsError::InvalidSyntax("empty SpecTX statement".into()));
    }

    if let Some(rest) = strip_keywords(trimmed, &["BEGIN", "PROPOSAL"]) {
        let (name, after_name) = take_quoted_or_ident(rest)?;
        let mut ttl_secs = 900u64; // default 15m
        let mut guards = Vec::new();

        let mut cursor = after_name.trim();
        if let Some(after_ttl) = strip_keywords(cursor, &["TTL"]) {
            let (ttl_str, rem) = take_quoted_or_ident(after_ttl)?;
            ttl_secs = parse_duration_secs(&ttl_str)?;
            cursor = rem.trim();
        }

        while !cursor.is_empty() {
            let after_guard = strip_keywords(cursor, &["GUARD"]).ok_or_else(|| {
                OadsError::InvalidSyntax(format!("expected GUARD clause, found: {cursor}"))
            })?;
            match find_keyword_outside_quotes(after_guard, "GUARD") {
                Some((start, _end)) => {
                    let expr = after_guard[..start].trim();
                    if expr.is_empty() {
                        return Err(OadsError::InvalidSyntax("empty GUARD expression".into()));
                    }
                    guards.push(expr.to_string());
                    cursor = after_guard[start..].trim();
                }
                None => {
                    let expr = after_guard.trim();
                    if expr.is_empty() {
                        return Err(OadsError::InvalidSyntax("empty GUARD expression".into()));
                    }
                    guards.push(expr.to_string());
                    cursor = "";
                }
            }
        }

        return Ok(SpecTxStmt::BeginProposal {
            name,
            ttl_secs,
            guards,
        });
    }

    if let Some(rest) = strip_keywords(trimmed, &["PROVE", "PROPOSAL"]) {
        let (name, rem) = take_quoted_or_ident(rest)?;
        ensure_no_trailing(rem, "PROVE PROPOSAL")?;
        return Ok(SpecTxStmt::ProveProposal { name });
    }

    if let Some(rest) = strip_keywords(trimmed, &["PROMOTE", "PROPOSAL"]) {
        let (name, rem) = take_quoted_or_ident(rest)?;
        let rem = rem.trim();
        let with_rebase = if rem.is_empty() {
            false
        } else if let Some(after) = strip_keywords_end(rem, &["WITH", "REBASE"]) {
            ensure_no_trailing(after, "PROMOTE PROPOSAL")?;
            true
        } else {
            return Err(OadsError::InvalidSyntax(format!(
                "unexpected trailing tokens in PROMOTE PROPOSAL: {rem}"
            )));
        };
        return Ok(SpecTxStmt::PromoteProposal { name, with_rebase });
    }

    if let Some(rest) = strip_keywords(trimmed, &["REVERT", "PROPOSAL"]) {
        let (name, rem) = take_quoted_or_ident(rest)?;
        ensure_no_trailing(rem, "REVERT PROPOSAL")?;
        return Ok(SpecTxStmt::RevertProposal { name });
    }

    if let Some(rest) = strip_keywords(trimmed, &["CREATE", "GUARD"]) {
        let (name, after_name) = take_quoted_or_ident(rest)?;
        let rule_str = strip_keywords(after_name.trim(), &["AS"])
            .ok_or_else(|| OadsError::InvalidSyntax("expected AS <rule> in CREATE GUARD".into()))?;
        let rule = GuardRule::parse(rule_str)?;
        return Ok(SpecTxStmt::CreateGuard { name, rule });
    }

    if let Some(rest) = strip_keywords(trimmed, &["DROP", "GUARD"]) {
        let (name, rem) = take_quoted_or_ident(rest)?;
        ensure_no_trailing(rem, "DROP GUARD")?;
        return Ok(SpecTxStmt::DropGuard { name });
    }

    if let Some(rem) = strip_keywords_end(trimmed, &["SHOW", "PROPOSALS"]) {
        ensure_no_trailing(rem, "SHOW PROPOSALS")?;
        return Ok(SpecTxStmt::ShowProposals);
    }

    if let Some(rest) = strip_keywords(trimmed, &["RACE"]) {
        let (count_str, rem) = take_word(rest)?;
        let count: u32 = count_str
            .parse()
            .map_err(|_| OadsError::InvalidSyntax(format!("invalid RACE count: {count_str}")))?;
        if count == 0 {
            return Err(OadsError::InvalidSyntax("RACE count must be >= 1".into()));
        }
        let after_for = strip_keywords(rem.trim(), &["PROPOSALS", "FOR"])
            .ok_or_else(|| OadsError::InvalidSyntax("expected PROPOSALS FOR".into()))?;
        let (prefix, after_prefix) = take_quoted_or_ident(after_for)?;
        let after_prefix = after_prefix.trim();
        let (score_kw_start, score_kw_end) =
            find_keyword_seq_outside_quotes(after_prefix, &["SCORE", "BY"])
                .ok_or_else(|| OadsError::InvalidSyntax("missing SCORE BY clause".into()))?;
        if score_kw_start != 0 {
            return Err(OadsError::InvalidSyntax(format!(
                "unexpected tokens before SCORE BY: {}",
                after_prefix[..score_kw_start].trim()
            )));
        }
        let after_score = after_prefix[score_kw_end..].trim();
        let (promote_start, promote_end) =
            find_keyword_seq_outside_quotes(after_score, &["PROMOTE", "TOP"])
                .ok_or_else(|| OadsError::InvalidSyntax("missing PROMOTE TOP clause".into()))?;
        let score_expr = after_score[..promote_start].trim().to_string();
        if score_expr.is_empty() {
            return Err(OadsError::InvalidSyntax(
                "RACE SCORE BY expression cannot be empty".into(),
            ));
        }
        let after_promote = after_score[promote_end..].trim();
        let (top_token, trailing) = take_word(after_promote)?;
        let promote_top: u32 = top_token
            .parse()
            .map_err(|_| OadsError::InvalidSyntax(format!("invalid TOP k: {top_token}")))?;
        if promote_top == 0 || promote_top > count {
            return Err(OadsError::InvalidSyntax(format!(
                "RACE PROMOTE TOP {promote_top} must be within 1..={count}"
            )));
        }
        let trailing = trailing.trim();
        let with_rebase = if trailing.is_empty() {
            false
        } else if let Some(after) = strip_keywords_end(trailing, &["WITH", "REBASE"]) {
            ensure_no_trailing(after, "RACE")?;
            true
        } else {
            return Err(OadsError::InvalidSyntax(format!(
                "unexpected trailing tokens in RACE: {trailing}"
            )));
        };
        return Ok(SpecTxStmt::RaceProposals {
            count,
            prefix,
            score_expr,
            promote_top,
            with_rebase,
        });
    }

    Err(OadsError::InvalidSyntax(format!(
        "unrecognized SpecTX statement: {trimmed}"
    )))
}

fn ensure_no_trailing(rem: &str, stmt: &str) -> Result<(), OadsError> {
    let t = rem.trim();
    if !t.is_empty() {
        return Err(OadsError::InvalidSyntax(format!(
            "unexpected trailing tokens in {stmt}: {t}"
        )));
    }
    Ok(())
}

fn take_word(s: &str) -> Result<(&str, &str), OadsError> {
    let s = s.trim_start();
    if s.is_empty() {
        return Err(OadsError::InvalidSyntax("expected token".into()));
    }
    let end = s.find(char::is_whitespace).unwrap_or(s.len());
    Ok((&s[..end], &s[end..]))
}

/// Match a sequence of keywords separated by arbitrary ASCII/Unicode whitespace,
/// requiring trailing whitespace after the final keyword.
fn strip_keywords<'a>(input: &'a str, keywords: &[&str]) -> Option<&'a str> {
    let mut rest = input.trim_start();
    for (idx, kw) in keywords.iter().enumerate() {
        let len = kw.len();
        if rest.len() < len || !rest.is_char_boundary(len) {
            return None;
        }
        if !rest[..len].eq_ignore_ascii_case(kw) {
            return None;
        }
        let after = &rest[len..];
        let mut chars = after.chars();
        match chars.next() {
            Some(c) if c.is_whitespace() => {
                rest = after.trim_start();
            }
            _ => {
                let _ = idx;
                return None;
            }
        }
    }
    Some(rest)
}

/// Match a sequence of keywords separated by arbitrary whitespace where the final
/// keyword may terminate at end-of-string or whitespace.
fn strip_keywords_end<'a>(input: &'a str, keywords: &[&str]) -> Option<&'a str> {
    let mut rest = input.trim_start();
    for (idx, kw) in keywords.iter().enumerate() {
        let len = kw.len();
        if rest.len() < len || !rest.is_char_boundary(len) {
            return None;
        }
        if !rest[..len].eq_ignore_ascii_case(kw) {
            return None;
        }
        let after = &rest[len..];
        if idx + 1 < keywords.len() {
            let first = after.chars().next()?;
            if !first.is_whitespace() {
                return None;
            }
            rest = after.trim_start();
        } else {
            if let Some(first) = after.chars().next() {
                if !first.is_whitespace() {
                    return None;
                }
            }
            rest = after.trim_start();
        }
    }
    Some(rest)
}

fn take_quoted_or_ident(s: &str) -> Result<(String, &str), OadsError> {
    let s = s.trim_start();
    if let Some(quote) = s.chars().next().filter(|&c| c == '\'' || c == '"') {
        let mut out = String::new();
        let mut iter = s[quote.len_utf8()..].char_indices();
        let mut closed = None;
        while let Some((idx, ch)) = iter.next() {
            if ch == quote {
                let next_pos = idx + ch.len_utf8();
                let rem = &s[quote.len_utf8() + next_pos..];
                if let Some(escaped_next) = rem.chars().next() {
                    if escaped_next == quote {
                        out.push(quote);
                        let _ = iter.next();
                        continue;
                    }
                }
                closed = Some(rem);
                break;
            }
            out.push(ch);
        }
        let rem = closed
            .ok_or_else(|| OadsError::InvalidSyntax("unterminated quoted identifier".into()))?;
        return Ok((out, rem));
    }
    let end = s.find(char::is_whitespace).unwrap_or(s.len());
    if end == 0 {
        return Err(OadsError::InvalidSyntax("expected identifier".into()));
    }
    Ok((s[..end].to_string(), &s[end..]))
}

fn parse_duration_secs(s: &str) -> Result<u64, OadsError> {
    if let Some(v) = s.strip_suffix('s') {
        return v
            .parse::<u64>()
            .map_err(|_| OadsError::InvalidSyntax(format!("bad TTL: {s}")));
    }
    if let Some(v) = s.strip_suffix('m') {
        let m = v
            .parse::<u64>()
            .map_err(|_| OadsError::InvalidSyntax(format!("bad TTL: {s}")))?;
        return m
            .checked_mul(60)
            .ok_or_else(|| OadsError::InvalidSyntax(format!("TTL overflow: {s}")));
    }
    if let Some(v) = s.strip_suffix('h') {
        let h = v
            .parse::<u64>()
            .map_err(|_| OadsError::InvalidSyntax(format!("bad TTL: {s}")))?;
        return h
            .checked_mul(3600)
            .ok_or_else(|| OadsError::InvalidSyntax(format!("TTL overflow: {s}")));
    }
    s.parse::<u64>()
        .map_err(|_| OadsError::InvalidSyntax(format!("bad TTL: {s}")))
}

/// Tokenize whitespace-separated words occurring outside `'...'` and `"..."` literals
/// (honoring doubled-quote SQL escaping).
fn outside_quote_tokens(haystack: &str) -> Vec<(usize, usize, &str)> {
    let mut tokens = Vec::new();
    let bytes = haystack.char_indices().collect::<Vec<_>>();
    let mut i = 0;
    let mut active_quote: Option<char> = None;

    while i < bytes.len() {
        let (pos, ch) = bytes[i];
        if let Some(q) = active_quote {
            if ch == q {
                if i + 1 < bytes.len() && bytes[i + 1].1 == q {
                    i += 2;
                    continue;
                }
                active_quote = None;
            }
            i += 1;
            continue;
        }
        if ch == '\'' || ch == '"' {
            active_quote = Some(ch);
            i += 1;
            continue;
        }
        if ch.is_whitespace() {
            i += 1;
            continue;
        }
        let start = pos;
        let mut end = pos + ch.len_utf8();
        i += 1;
        while i < bytes.len() {
            let (p2, c2) = bytes[i];
            if c2.is_whitespace() || c2 == '\'' || c2 == '"' {
                break;
            }
            end = p2 + c2.len_utf8();
            i += 1;
        }
        tokens.push((start, end, &haystack[start..end]));
    }
    tokens
}

fn find_keyword_outside_quotes(haystack: &str, keyword: &str) -> Option<(usize, usize)> {
    outside_quote_tokens(haystack)
        .into_iter()
        .find(|(_, _, tok)| tok.eq_ignore_ascii_case(keyword))
        .map(|(s, e, _)| (s, e))
}

fn find_keyword_seq_outside_quotes(haystack: &str, keywords: &[&str]) -> Option<(usize, usize)> {
    let tokens = outside_quote_tokens(haystack);
    if keywords.is_empty() || tokens.len() < keywords.len() {
        return None;
    }
    for win in tokens.windows(keywords.len()) {
        if win
            .iter()
            .zip(keywords.iter())
            .all(|((_, _, tok), kw)| tok.eq_ignore_ascii_case(kw))
        {
            return Some((win[0].0, win[win.len() - 1].1));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_begin_proposal_with_ttl_and_multiple_guards() {
        let sql = "BEGIN PROPOSAL 'refund-492' TTL '15m' GUARD (SELECT SUM(balance) FROM ledger) >= 0 GUARD (SELECT COUNT(*) FROM deleted_rows) < 50;";
        let stmt = parse_spectx_sql(sql).expect("valid SpecTX SQL");
        assert_eq!(
            stmt,
            SpecTxStmt::BeginProposal {
                name: "refund-492".into(),
                ttl_secs: 900,
                guards: vec![
                    "(SELECT SUM(balance) FROM ledger) >= 0".into(),
                    "(SELECT COUNT(*) FROM deleted_rows) < 50".into(),
                ],
            }
        );
    }

    #[test]
    fn parses_race_statement() {
        let sql = "RACE 16 PROPOSALS FOR 'pricing_rebalance' SCORE BY (SELECT expected_margin FROM sim_metrics) PROMOTE TOP 1 WITH REBASE;";
        let stmt = parse_spectx_sql(sql).expect("valid RACE SQL");
        assert_eq!(
            stmt,
            SpecTxStmt::RaceProposals {
                count: 16,
                prefix: "pricing_rebalance".into(),
                score_expr: "(SELECT expected_margin FROM sim_metrics)".into(),
                promote_top: 1,
                with_rebase: true,
            }
        );
    }

    #[test]
    fn manifest_digest_is_deterministic() {
        let m = DataPrManifest {
            spec_version: "0.1.0".into(),
            proposal: "refund-492".into(),
            base_branch: "main".into(),
            base_scn: 1024,
            rows_inserted: 1,
            rows_updated: 2,
            rows_deleted: 0,
            guards: vec![GuardEvaluation {
                expr: "sum(balance) >= 0".into(),
                passed: true,
                observed_value: "12500.00".into(),
            }],
            actor_role: "support_agent".into(),
            model_id: "claude-sonnet".into(),
        };
        assert!(m.all_guards_passed());
        assert!(m.digest().starts_with("sha256:"));
        assert_eq!(m.digest().len(), 71);
    }

    #[test]
    fn parses_create_drop_guard_and_show_proposals() {
        assert_eq!(
            parse_spectx_sql("CREATE GUARD 'no_drop' AS NO_DDL_DROP;").unwrap(),
            SpecTxStmt::CreateGuard {
                name: "no_drop".into(),
                rule: GuardRule::NoDdlDrop,
            }
        );
        assert_eq!(
            parse_spectx_sql("CREATE GUARD max_rows AS MAX_ROWS_AFFECTED <= 100;").unwrap(),
            SpecTxStmt::CreateGuard {
                name: "max_rows".into(),
                rule: GuardRule::MaxRowsAffected(100),
            }
        );
        assert_eq!(
            parse_spectx_sql("CREATE GUARD gate AS TRUST_GATE 0x0048;").unwrap(),
            SpecTxStmt::CreateGuard {
                name: "gate".into(),
                rule: GuardRule::TrustGate(0x0048),
            }
        );
        assert_eq!(
            parse_spectx_sql("DROP GUARD 'no_drop';").unwrap(),
            SpecTxStmt::DropGuard {
                name: "no_drop".into(),
            }
        );
        assert_eq!(
            parse_spectx_sql("SHOW PROPOSALS;").unwrap(),
            SpecTxStmt::ShowProposals
        );
    }

    #[test]
    fn handles_multiline_escaped_quotes_and_guard_inside_literal() {
        let sql = "BEGIN\n\tPROPOSAL 'bob''s-plan'\n  TTL '2h'\n  GUARD (SELECT COUNT(*) FROM notes WHERE body = 'do not GUARD here') = 0\n  GUARD NO_DDL_DROP;";
        let stmt = parse_spectx_sql(sql).unwrap();
        assert_eq!(
            stmt,
            SpecTxStmt::BeginProposal {
                name: "bob's-plan".into(),
                ttl_secs: 7200,
                guards: vec![
                    "(SELECT COUNT(*) FROM notes WHERE body = 'do not GUARD here') = 0".into(),
                    "NO_DDL_DROP".into(),
                ],
            }
        );
    }

    #[test]
    fn rejects_overflow_trailing_tokens_and_invalid_race_bounds() {
        assert!(
            parse_spectx_sql("BEGIN PROPOSAL 'p' TTL '18446744073709551615h';").is_err(),
            "TTL overflow must fail"
        );
        assert!(parse_spectx_sql("PROVE PROPOSAL p EXTRA;").is_err());
        assert!(parse_spectx_sql("REVERT PROPOSAL p EXTRA;").is_err());
        assert!(parse_spectx_sql("DROP GUARD g EXTRA;").is_err());
        assert!(parse_spectx_sql("PROMOTE PROPOSAL p WITH MAGIC;").is_err());
        assert!(parse_spectx_sql("RACE 0 PROPOSALS FOR 'p' SCORE BY 1 PROMOTE TOP 0;").is_err());
        assert!(parse_spectx_sql("RACE 2 PROPOSALS FOR 'p' SCORE BY 1 PROMOTE TOP 3;").is_err());
        assert!(parse_spectx_sql("RACE 2 PROPOSALS FOR 'p' SCORE BY   PROMOTE TOP 1;").is_err());
    }
}
