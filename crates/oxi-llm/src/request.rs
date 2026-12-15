use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::message::Message;

/// A tool the model is allowed to call.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolDefinition {
    pub name: String,
    pub description: String,
    /// JSON Schema describing the tool's input object.
    pub input_schema: Value,
}

/// Everything a provider needs to produce the next assistant turn.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChatRequest {
    pub model: String,
    pub system: Option<String>,
    pub messages: Vec<Message>,
    pub tools: Vec<ToolDefinition>,
    pub max_tokens: u32,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn request_round_trip() {
        let request = ChatRequest {
            model: "claude-sonnet-5-5".into(),
            system: Some("You are a coding agent.".into()),
            messages: vec![Message::user("list the files")],
            tools: vec![ToolDefinition {
                name: "glob".into(),
                description: "Find files by pattern".into(),
                input_schema: json!({
                    "type": "object",
                    "properties": {"pattern": {"type": "string"}},
                    "required": ["pattern"]
                }),
            }],
            max_tokens: 4096,
        };
        let json = serde_json::to_string(&request).unwrap();
        assert_eq!(serde_json::from_str::<ChatRequest>(&json).unwrap(), request);
    }
}
