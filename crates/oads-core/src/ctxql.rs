#![forbid(unsafe_code)]
//! `OADS-004` CtxQL: KV-prefix-stable, token-budgeted context compilation planner.

use crate::error::OadsError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ContextTier {
    /// Byte-stable immutable rules placed first for 85-95% LLM prompt-cache hit rate.
    Pinned = 0,
    /// Exact relational facts placed second.
    Exact = 1,
    /// Hybrid Vector + BM25 + Graph chunks packed via value-per-token knapsack.
    Ranked = 2,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ContextChunk {
    pub id: String,
    pub table: String,
    pub pk: String,
    pub scn: u64,
    pub tier: ContextTier,
    pub tokens: usize,
    pub utility_score: f64,
    pub content: String,
}

impl ContextChunk {
    pub fn citation(&self) -> String {
        format!("[hdb:{}:{}@scn={}]", self.table, self.pk, self.scn)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct CompiledContext {
    pub total_tokens: usize,
    pub budget_tokens: usize,
    pub prefix_hash_chunks: usize,
    pub chunks: Vec<ContextChunk>,
}

/// Compile a deterministic, KV-prefix-stable context within `budget_tokens`.
pub fn compile_knapsack_context(
    mut candidates: Vec<ContextChunk>,
    budget_tokens: usize,
) -> Result<CompiledContext, OadsError> {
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

    // Deterministic lexical sort for Pinned and Exact tiers guarantees KV-prefix stability.
    pinned.sort_by(|a, b| a.id.cmp(&b.id));
    exact.sort_by(|a, b| a.id.cmp(&b.id));

    // Utility-per-token greedy knapsack ordering for Ranked tier (tie-break by id).
    ranked.sort_by(|a, b| {
        let da = a.utility_score / (a.tokens.max(1) as f64);
        let db = b.utility_score / (b.tokens.max(1) as f64);
        db.total_cmp(&da).then_with(|| a.id.cmp(&b.id))
    });

    let mut selected = Vec::new();
    let mut used = 0usize;

    for chunk in pinned {
        if used + chunk.tokens > budget_tokens {
            return Err(OadsError::TokenBudgetExceeded {
                requested: used + chunk.tokens,
                budget: budget_tokens,
            });
        }
        used += chunk.tokens;
        selected.push(chunk);
    }
    let prefix_hash_chunks = selected.len();

    for chunk in exact {
        if used + chunk.tokens <= budget_tokens {
            used += chunk.tokens;
            selected.push(chunk);
        }
    }

    for chunk in ranked {
        if used + chunk.tokens <= budget_tokens {
            used += chunk.tokens;
            selected.push(chunk);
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
        // Pinned sorted lexicographically first (p1, p2 = 50), then exact (e1 = 20), then highest-density ranked (r2 = 25); r1 (60) skipped.
        assert_eq!(ids, vec!["p1", "p2", "e1", "r2"]);
        assert_eq!(compiled.total_tokens, 95);
        assert_eq!(compiled.chunks[2].citation(), "[hdb:orders:99@scn=8]");
    }
}
