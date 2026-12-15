use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Who produced a message. The system prompt is not a message: it travels
/// separately in the request so every provider can place it its own way.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    User,
    Assistant,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Message {
    pub role: Role,
    pub content: Vec<ContentBlock>,
}

impl Message {
    pub fn user(text: impl Into<String>) -> Self {
        Self {
            role: Role::User,
            content: vec![ContentBlock::text(text)],
        }
    }

    pub fn assistant(content: Vec<ContentBlock>) -> Self {
        Self {
            role: Role::Assistant,
            content,
        }
    }
}

/// One piece of a message. The JSON uses an internal `type` tag so a stored
/// session reads the same way regardless of which provider produced it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ContentBlock {
    Text {
        text: String,
    },
    /// The model asking for a tool to be run.
    ToolUse {
        id: String,
        name: String,
        input: Value,
    },
    /// The outcome of a tool call, sent back as a user message.
    ToolResult {
        tool_use_id: String,
        content: String,
        // Omitted when false to keep the common case compact
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        is_error: bool,
    },
    Image {
        media_type: String,
        /// Base64-encoded bytes.
        data: String,
    },
}

impl ContentBlock {
    pub fn text(text: impl Into<String>) -> Self {
        Self::Text { text: text.into() }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    // Serializes, checks the exact JSON, then reads it back to prove the round trip
    fn assert_round_trip(block: ContentBlock, expected: Value) {
        let json = serde_json::to_value(&block).unwrap();
        assert_eq!(json, expected);
        assert_eq!(serde_json::from_value::<ContentBlock>(json).unwrap(), block);
    }

    #[test]
    fn text_block() {
        assert_round_trip(
            ContentBlock::text("hello"),
            json!({"type": "text", "text": "hello"}),
        );
    }

    #[test]
    fn tool_use_block() {
        assert_round_trip(
            ContentBlock::ToolUse {
                id: "call_1".into(),
                name: "read_file".into(),
                input: json!({"path": "src/main.rs"}),
            },
            json!({
                "type": "tool_use",
                "id": "call_1",
                "name": "read_file",
                "input": {"path": "src/main.rs"}
            }),
        );
    }

    #[test]
    fn tool_result_omits_is_error_when_false() {
        assert_round_trip(
            ContentBlock::ToolResult {
                tool_use_id: "call_1".into(),
                content: "ok".into(),
                is_error: false,
            },
            json!({"type": "tool_result", "tool_use_id": "call_1", "content": "ok"}),
        );
    }

    #[test]
    fn tool_result_keeps_is_error_when_true() {
        assert_round_trip(
            ContentBlock::ToolResult {
                tool_use_id: "call_1".into(),
                content: "denied".into(),
                is_error: true,
            },
            json!({
                "type": "tool_result",
                "tool_use_id": "call_1",
                "content": "denied",
                "is_error": true
            }),
        );
    }

    #[test]
    fn image_block() {
        assert_round_trip(
            ContentBlock::Image {
                media_type: "image/png".into(),
                data: "aGVsbG8=".into(),
            },
            json!({"type": "image", "media_type": "image/png", "data": "aGVsbG8="}),
        );
    }

    #[test]
    fn message_round_trip() {
        let message = Message::assistant(vec![
            ContentBlock::text("let me look"),
            ContentBlock::ToolUse {
                id: "call_1".into(),
                name: "glob".into(),
                input: json!({"pattern": "*.rs"}),
            },
        ]);
        let json = serde_json::to_string(&message).unwrap();
        assert_eq!(serde_json::from_str::<Message>(&json).unwrap(), message);
        assert!(json.starts_with(r#"{"role":"assistant""#));
    }

    #[test]
    fn unknown_block_type_is_rejected() {
        let result = serde_json::from_value::<ContentBlock>(json!({"type": "video"}));
        assert!(result.is_err());
    }
}
