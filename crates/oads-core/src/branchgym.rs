#![forbid(unsafe_code)]
//! `OADS-002` BranchGym: sub-millisecond live-DB RL / GRPO episode & verifier DTOs.

use crate::error::OadsError;
use crate::jcs::JsonValue;

/// Descriptor for an isolated copy-on-write reinforcement-learning episode.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct GymEpisode {
    /// Unique episode identifier.
    pub episode_id: String,
    /// Ephemeral branch backing this episode.
    pub branch_name: String,
    /// Base snapshot name or reference.
    pub base_snapshot: String,
    /// Current step index within the episode.
    pub step_count: u64,
    /// Maximum allowed steps before truncation.
    pub max_steps: u64,
    /// Branch TTL in seconds.
    pub ttl_secs: u64,
}

/// Outcome returned after executing a single step inside a [`GymEpisode`].
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct GymStepOutcome {
    /// Unique episode identifier.
    pub episode_id: String,
    /// Step number completed.
    pub step: u64,
    /// Scalar reward (must be finite for strict canonical JSON).
    pub reward: f64,
    /// True if the environment reached a terminal state.
    pub terminated: bool,
    /// True if the episode hit `max_steps` or TTL truncation.
    pub truncated: bool,
    /// Branch reset/fork latency in microseconds.
    pub reset_latency_us: u64,
}

impl GymStepOutcome {
    fn as_json_value(&self) -> JsonValue {
        JsonValue::object(vec![
            ("episode_id", JsonValue::Str(self.episode_id.clone())),
            ("reset_latency_us", JsonValue::Uint(self.reset_latency_us)),
            ("reward", JsonValue::Float(self.reward)),
            ("step", JsonValue::Uint(self.step)),
            ("terminated", JsonValue::Bool(self.terminated)),
            ("truncated", JsonValue::Bool(self.truncated)),
        ])
    }

    /// Encode this outcome as strict RFC 8785 canonical JSON, rejecting non-finite rewards.
    pub fn try_to_canonical_json(&self) -> Result<String, OadsError> {
        self.as_json_value().try_to_canonical_json()
    }

    /// Encode this outcome as canonical JSON (maps non-finite rewards to `null`).
    pub fn to_canonical_json(&self) -> String {
        self.as_json_value().to_canonical_json()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_valid_outcome_and_rejects_nan_reward() {
        let ok = GymStepOutcome {
            episode_id: "ep-1".into(),
            step: 3,
            reward: 1.5,
            terminated: true,
            truncated: false,
            reset_latency_us: 450,
        };
        assert_eq!(
            ok.try_to_canonical_json().unwrap(),
            r#"{"episode_id":"ep-1","reset_latency_us":450,"reward":1.5,"step":3,"terminated":true,"truncated":false}"#
        );

        let bad = GymStepOutcome {
            reward: f64::NAN,
            ..ok
        };
        assert!(bad.try_to_canonical_json().is_err());
        assert!(bad.to_canonical_json().contains("\"reward\":null"));
    }
}
