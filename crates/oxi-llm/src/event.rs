use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::usage::Usage;

/// Why the model stopped generating, normalized across providers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StopReason {
    EndTurn,
    /// The model wants one or more tools to run before continuing.
    ToolUse,
    MaxTokens,
    StopSequence,
    Refusal,
}

/// Provider-independent streaming event. Each provider translates its own
/// wire format (SSE chunks, deltas...) into this sequence.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    TextDelta {
        text: String,
    },
    ToolCallStart {
        id: String,
        name: String,
    },
    /// Carries the fully assembled input: providers stream tool arguments as
    /// partial JSON, but consumers only ever see the parsed result.
    ToolCallEnd {
        id: String,
        input: Value,
    },
    /// Always the last event of a successful stream.
    Done {
        stop_reason: StopReason,
        usage: Usage,
    },
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn assert_round_trip(event: Event, expected: Value) {
        let json = serde_json::to_value(&event).unwrap();
        assert_eq!(json, expected);
        assert_eq!(serde_json::from_value::<Event>(json).unwrap(), event);
    }

    #[test]
    fn text_delta() {
        assert_round_trip(
            Event::TextDelta { text: "Hel".into() },
            json!({"type": "text_delta", "text": "Hel"}),
        );
    }

    #[test]
    fn tool_call_start_and_end() {
        assert_round_trip(
            Event::ToolCallStart {
                id: "call_1".into(),
                name: "bash".into(),
            },
            json!({"type": "tool_call_start", "id": "call_1", "name": "bash"}),
        );
        assert_round_trip(
            Event::ToolCallEnd {
                id: "call_1".into(),
                input: json!({"command": "ls"}),
            },
            json!({"type": "tool_call_end", "id": "call_1", "input": {"command": "ls"}}),
        );
    }

    #[test]
    fn done_carries_stop_reason_and_usage() {
        assert_round_trip(
            Event::Done {
                stop_reason: StopReason::ToolUse,
                usage: Usage {
                    input_tokens: 100,
                    output_tokens: 20,
                    ..Usage::default()
                },
            },
            json!({
                "type": "done",
                "stop_reason": "tool_use",
                "usage": {
                    "input_tokens": 100,
                    "output_tokens": 20,
                    "cache_creation_tokens": 0,
                    "cache_read_tokens": 0
                }
            }),
        );
    }
}
