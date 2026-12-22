#![forbid(unsafe_code)]
//! `OADS-002` BranchGym: sub-millisecond live-DB RL / GRPO episode & verifier DTOs.

use crate::jcs::JsonValue;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GymEpisode {
    pub episode_id: String,
    pub branch_name: String,
    pub base_snapshot: String,
    pub step_count: u64,
    pub max_steps: u64,
    pub ttl_secs: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GymStepOutcome {
    pub episode_id: String,
    pub step: u64,
    pub reward: f64,
    pub terminated: bool,
    pub truncated: bool,
    pub reset_latency_us: u64,
}

impl GymStepOutcome {
    pub fn to_canonical_json(&self) -> String {
        JsonValue::object(vec![
            ("episode_id", JsonValue::Str(self.episode_id.clone())),
            ("reset_latency_us", JsonValue::Uint(self.reset_latency_us)),
            ("reward", JsonValue::Float(self.reward)),
            ("step", JsonValue::Uint(self.step)),
            ("terminated", JsonValue::Bool(self.terminated)),
            ("truncated", JsonValue::Bool(self.truncated)),
        ])
        .to_canonical_json()
    }
}
