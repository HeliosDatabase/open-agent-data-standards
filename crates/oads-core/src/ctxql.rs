#![forbid(unsafe_code)]
//! `OADS-004` CtxQL: KV-prefix-stable, token-budgeted greedy context compilation planner.

use crate::error::OadsError;

/// Ordering tier controlling prompt-cache stability and inclusion priority.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ContextTier {
    /// Byte-stable immutable rules placed first for high LLM prompt-cache hit rates.
    Pinned = 0,
    /// Exact relational facts placed second.
    Exact = 1,
    /// Hybrid Vector + BM25 + Graph chunks packed via a greedy value-per-token heuristic.
    Ranked = 2,
}

/// Candidate chunk considered by [`compile_knapsack_context`].
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ContextChunk {
    /// Stable deterministic chunk identifier.
    pub id: String,
    /// Source table name.
    pub table: String,
    /// Source primary key formatted as text.
    pub pk: String,
    /// Snapshot commit sequence number.
    pub scn: u64,
    /// Inclusion/ordering tier.
    pub tier: ContextTier,
    /// Estimated token length.
    pub tokens: usize,
    /// Utility score (must be finite; `NaN`/`Infinity` rejected).
    pub utility_score: f64,
    /// Chunk text payload.
    pub content: String,
}

impl ContextChunk {
    /// Return the canonical citation marker for this chunk.
    pub fn citation(&self) -> String {
        format!("[hdb:{}:{}@scn={}]", self.table, self.pk, self.scn)
    }
}

/// Compiled context payload emitted by [`compile_knapsack_context`].
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CompiledContext {
    /// Total tokens selected across all tiers.
    pub total_tokens: usize,
    /// Configured budget ceiling.
    pub budget_tokens: usize,
    /// Number of leading `Pinned` chunks forming the cacheable prefix.
    pub prefix_hash_chunks: usize,
    /// Ordered selected chunks.
    pub chunks: Vec<ContextChunk>,
}

/// Compile a deterministic, KV-prefix-stable context within `budget_tokens`.
///
/// `Pinned` and `Exact` tiers are sorted lexicographically by `id`. `Ranked` chunks
/// use a greedy utility-per-token heuristic (tie-broken by `id`). Uses checked arithmetic
/// so untrusted token counts cannot overflow.
pub fn compile_knapsack_context(
    mut candidates: Vec<ContextChunk>,
    budget_tokens: usize,
) -> Result<CompiledContext, OadsError> {
    for c in &candidates {
        if !c.utility_score.is_finite() {
            return Err(OadsError::InvalidSyntax(format!(
                "non-finite utility_score on chunk '{}'",
                c.id
            )));
        }
    }

    let mut pinned = Vec::new();
    let mut exact = Vec::new();
    let mut ranked = Vec::new();

    for c in candidates.drain(..) {
        match c.tier {
            ContextTier::Pinned => pinned.push(c),
            ContextTier::Exact => exact.push(c),
            ContextTier::Ranked => ranked.push(c),
        }
    }

    pinned.sort_by(|a, b| a.id.cmp(&b.id));
    exact.sort_by(|a, b| a.id.cmp(&b.id));

    ranked.sort_by(|a, b| {
        let da = a.utility_score / (a.tokens.max(1) as f64);
        let db = b.utility_score / (b.tokens.max(1) as f64);
        db.total_cmp(&da).then_with(|| a.id.cmp(&b.id))
    });

    let mut selected = Vec::new();
    let mut used = 0usize;

    for chunk in pinned {
        let next = used
            .checked_add(chunk.tokens)
            .ok_or(OadsError::TokenBudgetExceeded {
                requested: usize::MAX,
                budget: budget_tokens,
            })?;
        if next > budget_tokens {
            return Err(OadsError::TokenBudgetExceeded {
                requested: next,
                budget: budget_tokens,
            });
        }
        used = next;
        selected.push(chunk);
    }
    let prefix_hash_chunks = selected.len();

    for chunk in exact {
        if let Some(next) = used.checked_add(chunk.tokens) {
            if next <= budget_tokens {
                used = next;
                selected.push(chunk);
            }
        }
    }

    for chunk in ranked {
        if let Some(next) = used.checked_add(chunk.tokens) {
            if next <= budget_tokens {
                used = next;
                selected.push(chunk);
            }
        }
    }

    Ok(CompiledContext {
        total_tokens: used,
        budget_tokens,
        prefix_hash_chunks,
        chunks: selected,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enforces_kv_prefix_stability_and_token_budget() {
        let chunks = vec![
            ContextChunk {
                id: "r1".into(),
                table: "kb".into(),
                pk: "10".into(),
                scn: 5,
                tier: ContextTier::Ranked,
                tokens: 60,
                utility_score: 0.9,
                content: "low density".into(),
            },
            ContextChunk {
                id: "p2".into(),
                table: "policies".into(),
                pk: "2".into(),
                scn: 1,
                tier: ContextTier::Pinned,
                tokens: 30,
                utility_score: 1.0,
                content: "rule B".into(),
            },
            ContextChunk {
                id: "p1".into(),
                table: "policies".into(),
                pk: "1".into(),
                scn: 1,
                tier: ContextTier::Pinned,
                tokens: 20,
                utility_score: 1.0,
                content: "rule A".into(),
            },
            ContextChunk {
                id: "r2".into(),
                table: "kb".into(),
                pk: "11".into(),
                scn: 5,
                tier: ContextTier::Ranked,
                tokens: 25,
                utility_score: 0.95,
                content: "high density".into(),
            },
            ContextChunk {
                id: "e1".into(),
                table: "orders".into(),
                pk: "99".into(),
                scn: 8,
                tier: ContextTier::Exact,
                tokens: 20,
                utility_score: 1.0,
                content: "order 99".into(),
            },
        ];

        let compiled = compile_knapsack_context(chunks, 100).expect("fits budget");
        assert!(compiled.total_tokens <= 100);
        let ids: Vec<&str> = compiled.chunks.iter().map(|c| c.id.as_str()).collect();
        assert_eq!(ids, vec!["p1", "p2", "e1", "r2"]);
        assert_eq!(compiled.total_tokens, 95);
        assert_eq!(compiled.chunks[2].citation(), "[hdb:orders:99@scn=8]");
    }

    #[test]
    fn rejects_pinned_overflow_and_nan_utility() {
        let overflow = vec![
            ContextChunk {
                id: "a".into(),
                table: "t".into(),
                pk: "1".into(),
                scn: 1,
                tier: ContextTier::Pinned,
                tokens: usize::MAX,
                utility_score: 1.0,
                content: "".into(),
            },
            ContextChunk {
                id: "b".into(),
                table: "t".into(),
                pk: "2".into(),
                scn: 1,
                tier: ContextTier::Pinned,
                tokens: 1,
                utility_score: 1.0,
                content: "".into(),
            },
        ];
        assert_eq!(
            compile_knapsack_context(overflow, usize::MAX)
                .unwrap_err()
                .sqlstate(),
            "CX001"
        );

        let nan_chunk = vec![ContextChunk {
            id: "nan".into(),
            table: "t".into(),
            pk: "1".into(),
            scn: 1,
            tier: ContextTier::Ranked,
            tokens: 10,
            utility_score: f64::NAN,
            content: "".into(),
        }];
        assert_eq!(
            compile_knapsack_context(nan_chunk, 100)
                .unwrap_err()
                .sqlstate(),
            "42601"
        );
    }
}
