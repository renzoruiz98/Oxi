use std::ops::AddAssign;

use serde::{Deserialize, Serialize};

/// Token counts for one provider response.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Usage {
    #[serde(default)]
    pub input_tokens: u64,
    #[serde(default)]
    pub output_tokens: u64,
    /// Tokens written to the prompt cache while processing this request.
    #[serde(default)]
    pub cache_creation_tokens: u64,
    /// Tokens served from the prompt cache instead of being reprocessed.
    #[serde(default)]
    pub cache_read_tokens: u64,
}

// Lets the session keep a running total across the turns of a conversation
impl AddAssign for Usage {
    fn add_assign(&mut self, other: Self) {
        self.input_tokens += other.input_tokens;
        self.output_tokens += other.output_tokens;
        self.cache_creation_tokens += other.cache_creation_tokens;
        self.cache_read_tokens += other.cache_read_tokens;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_fields_default_to_zero() {
        // Providers omit counters they don't report, e.g. cache tokens
        let usage: Usage = serde_json::from_str(r#"{"input_tokens": 12}"#).unwrap();
        assert_eq!(usage.input_tokens, 12);
        assert_eq!(usage.cache_read_tokens, 0);
    }

    #[test]
    fn usage_accumulates() {
        let mut total = Usage::default();
        total += Usage {
            input_tokens: 10,
            output_tokens: 2,
            cache_read_tokens: 4,
            ..Usage::default()
        };
        total += Usage {
            input_tokens: 5,
            output_tokens: 3,
            ..Usage::default()
        };
        assert_eq!(total.input_tokens, 15);
        assert_eq!(total.output_tokens, 5);
        assert_eq!(total.cache_read_tokens, 4);
    }
}
