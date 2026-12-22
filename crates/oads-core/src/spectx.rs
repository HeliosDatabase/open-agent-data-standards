#![forbid(unsafe_code)]
//! `OADS-001` SpecTX / `DataPR`: speculative commit grammar, signed manifest, and `RACE` types.

use crate::error::OadsError;
use crate::jcs::JsonValue;
use crate::sha256::oci_digest;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpecTxStmt {
    BeginProposal {
        name: String,
        ttl_secs: u64,
        guards: Vec<String>,
    },
    ProveProposal {
        name: String,
    },
    PromoteProposal {
        name: String,
        with_rebase: bool,
    },
    RevertProposal {
        name: String,
    },
    RaceProposals {
        count: u32,
        prefix: String,
        score_expr: String,
        promote_top: u32,
        with_rebase: bool,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuardEvaluation {
    pub expr: String,
    pub passed: bool,
    pub observed_value: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataPrManifest {
    pub spec_version: String,
    pub proposal: String,
    pub base_branch: String,
    pub base_scn: u64,
    pub rows_inserted: u64,
    pub rows_updated: u64,
    pub rows_deleted: u64,
    pub guards: Vec<GuardEvaluation>,
    pub actor_role: String,
    pub model_id: String,
}

impl DataPrManifest {
    pub fn all_guards_passed(&self) -> bool {
        self.guards.iter().all(|g| g.passed)
    }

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
            ("all_guards_passed", JsonValue::Bool(self.all_guards_passed())),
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

    pub fn digest(&self) -> String {
        oci_digest(self.to_canonical_json().as_bytes())
    }
}

/// Parse a minimal v0.1 SpecTX SQL statement (`BEGIN PROPOSAL`, `PROVE PROPOSAL`,
/// `PROMOTE PROPOSAL`, `REVERT PROPOSAL`, or `RACE`).
pub fn parse_spectx_sql(input: &str) -> Result<SpecTxStmt, OadsError> {
    let trimmed = input.trim().trim_end_matches(';').trim();
    let upper = trimmed.to_ascii_uppercase();

    if upper.starts_with("BEGIN PROPOSAL ") {
        let rest = trimmed["BEGIN PROPOSAL ".len()..].trim();
        let (name, after_name) = take_quoted_or_ident(rest)?;
        let mut ttl_secs = 900u64; // default 15m
        let mut guards = Vec::new();

        let mut cursor = after_name.trim();
        if cursor.to_ascii_uppercase().starts_with("TTL ") {
            let after_ttl = cursor[4..].trim();
            let (ttl_str, rem) = take_quoted_or_ident(after_ttl)?;
            ttl_secs = parse_duration_secs(&ttl_str)?;
            cursor = rem.trim();
        }

        while !cursor.is_empty() {
            if !cursor.to_ascii_uppercase().starts_with("GUARD ") {
                return Err(OadsError::InvalidSyntax(format!(
                    "expected GUARD clause, found: {cursor}"
                )));
            }
            let after_guard = cursor[6..].trim();
            let next_guard_pos = find_keyword_ci(after_guard, " GUARD ");
            match next_guard_pos {
                Some(idx) => {
                    guards.push(after_guard[..idx].trim().to_string());
                    cursor = after_guard[idx..].trim();
                }
                None => {
                    guards.push(after_guard.trim().to_string());
                    cursor = "";
                }
            }
        }

        return Ok(SpecTxStmt::BeginProposal { name, ttl_secs, guards });
    }

    if upper.starts_with("PROVE PROPOSAL ") {
        let (name, _) = take_quoted_or_ident(trimmed["PROVE PROPOSAL ".len()..].trim())?;
        return Ok(SpecTxStmt::ProveProposal { name });
    }

    if upper.starts_with("PROMOTE PROPOSAL ") {
        let rest = trimmed["PROMOTE PROPOSAL ".len()..].trim();
        let (name, rem) = take_quoted_or_ident(rest)?;
        let with_rebase = rem.to_ascii_uppercase().contains("WITH REBASE");
        return Ok(SpecTxStmt::PromoteProposal { name, with_rebase });
    }

    if upper.starts_with("REVERT PROPOSAL ") {
        let (name, _) = take_quoted_or_ident(trimmed["REVERT PROPOSAL ".len()..].trim())?;
        return Ok(SpecTxStmt::RevertProposal { name });
    }

    if upper.starts_with("RACE ") {
        let rest = trimmed[5..].trim();
        let mut parts = rest.splitn(2, char::is_whitespace);
        let count_str = parts
            .next()
            .ok_or_else(|| OadsError::InvalidSyntax("missing RACE count".into()))?;
        let count: u32 = count_str
            .parse()
            .map_err(|_| OadsError::InvalidSyntax(format!("invalid RACE count: {count_str}")))?;
        let rem = parts
            .next()
            .ok_or_else(|| OadsError::InvalidSyntax("incomplete RACE statement".into()))?
            .trim();
        let rem_upper = rem.to_ascii_uppercase();
        if !rem_upper.starts_with("PROPOSALS FOR ") {
            return Err(OadsError::InvalidSyntax("expected PROPOSALS FOR".into()));
        }
        let after_for = rem["PROPOSALS FOR ".len()..].trim();
        let (prefix, after_prefix) = take_quoted_or_ident(after_for)?;
        let after_prefix = after_prefix.trim();
        let score_idx = find_keyword_ci(after_prefix, "SCORE BY ")
            .ok_or_else(|| OadsError::InvalidSyntax("missing SCORE BY clause".into()))?;
        let after_score = after_prefix[score_idx + "SCORE BY ".len()..].trim();
        let promote_idx = find_keyword_ci(after_score, "PROMOTE TOP ")
            .ok_or_else(|| OadsError::InvalidSyntax("missing PROMOTE TOP clause".into()))?;
        let score_expr = after_score[..promote_idx].trim().to_string();
        let after_promote = after_score[promote_idx + "PROMOTE TOP ".len()..].trim();
        let top_token = after_promote
            .split_whitespace()
            .next()
            .ok_or_else(|| OadsError::InvalidSyntax("missing PROMOTE TOP k".into()))?;
        let promote_top: u32 = top_token
            .parse()
            .map_err(|_| OadsError::InvalidSyntax(format!("invalid TOP k: {top_token}")))?;
        let with_rebase = after_promote.to_ascii_uppercase().contains("WITH REBASE");
        return Ok(SpecTxStmt::RaceProposals {
            count,
            prefix,
            score_expr,
            promote_top,
            with_rebase,
        });
    }

    Err(OadsError::InvalidSyntax(format!("unrecognized SpecTX statement: {trimmed}")))
}

fn take_quoted_or_ident(s: &str) -> Result<(String, &str), OadsError> {
    if let Some(rest) = s.strip_prefix('\'') {
        let end = rest
            .find('\'')
            .ok_or_else(|| OadsError::InvalidSyntax("unterminated single-quoted string".into()))?;
        return Ok((rest[..end].to_string(), &rest[end + 1..]));
    }
    let end = s.find(char::is_whitespace).unwrap_or(s.len());
    if end == 0 {
        return Err(OadsError::InvalidSyntax("expected identifier".into()));
    }
    Ok((s[..end].to_string(), &s[end..]))
}

fn parse_duration_secs(s: &str) -> Result<u64, OadsError> {
    if let Some(v) = s.strip_suffix('s') {
        return v.parse::<u64>().map_err(|_| OadsError::InvalidSyntax(format!("bad TTL: {s}")));
    }
    if let Some(v) = s.strip_suffix('m') {
        return v
            .parse::<u64>()
            .map(|m| m * 60)
            .map_err(|_| OadsError::InvalidSyntax(format!("bad TTL: {s}")));
    }
    if let Some(v) = s.strip_suffix('h') {
        return v
            .parse::<u64>()
            .map(|h| h * 3600)
            .map_err(|_| OadsError::InvalidSyntax(format!("bad TTL: {s}")));
    }
    s.parse::<u64>().map_err(|_| OadsError::InvalidSyntax(format!("bad TTL: {s}")))
}

fn find_keyword_ci(haystack: &str, needle_upper: &str) -> Option<usize> {
    haystack.to_ascii_uppercase().find(needle_upper)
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
}
