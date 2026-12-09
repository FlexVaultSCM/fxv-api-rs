//! Trigger output shared by the payloads of operations that run triggers. Mirrors `TriggerOutputJson` in
//! `fxv-core/crates/fxv_cli/src/view/trigger.rs`.

// == External crates
use serde::{Deserialize, Serialize};

/// What one trigger printed during an operation.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct TriggerOutputJson {
    pub trigger_name: String,
    pub event: TriggerEvent,
    pub stdout: String,
    pub stderr: String,
}

/// The event a trigger ran for. Each payload's schema narrows which events it can carry.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum TriggerEvent {
    PrePublish,
    PostPublish,
    PostSync,
    /// An event added by a newer `fxv` than this crate knows. Never serialized by `fxv`.
    #[serde(other)]
    Other,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_events_use_the_cli_spelling() {
        for (event, wire) in [
            (TriggerEvent::PrePublish, "pre-publish"),
            (TriggerEvent::PostPublish, "post-publish"),
            (TriggerEvent::PostSync, "post-sync"),
        ] {
            assert_eq!(serde_json::to_value(event).unwrap(), wire);
            assert_eq!(serde_json::from_value::<TriggerEvent>(wire.into()).unwrap(), event);
        }
        assert_eq!(
            serde_json::from_value::<TriggerEvent>("post-teleport".into()).unwrap(),
            TriggerEvent::Other
        );
    }
}
