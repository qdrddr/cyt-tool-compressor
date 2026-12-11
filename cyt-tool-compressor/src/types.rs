use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Protocol {
    AnthropicMessage,
    OpenAiChatCompletions,
    OpenAiResponses,
}

impl Protocol {
    #[must_use]
    pub fn from_str_label(s: &str) -> Option<Self> {
        match s {
            "anthropic/message" | "anthropic_messages" | "anthropic" => {
                Some(Self::AnthropicMessage)
            }
            "openai/completions" | "openai_chat_completions" | "chat_completions" => {
                Some(Self::OpenAiChatCompletions)
            }
            "openai/responses" | "openai_responses" | "responses" => Some(Self::OpenAiResponses),
            _ => None,
        }
    }

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::AnthropicMessage => "anthropic/message",
            Self::OpenAiChatCompletions => "openai/completions",
            Self::OpenAiResponses => "openai/responses",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InjectMode {
    #[default]
    UserMessage,
    NativeToolsOnly,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransformOptions {
    #[serde(default)]
    pub inject_mode: InjectMode,
    pub bm25_score_tool: Option<f64>,
    #[serde(default = "default_pass_through_on_error")]
    pub pass_through_on_error: bool,
}

fn default_pass_through_on_error() -> bool {
    true
}

impl Default for TransformOptions {
    fn default() -> Self {
        Self {
            inject_mode: InjectMode::default(),
            bm25_score_tool: None,
            pass_through_on_error: true,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum TransformStatus {
    Applied,
    #[default]
    Skipped,
    PassThrough,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TransformReport {
    #[serde(default)]
    pub status: TransformStatus,
    pub query: Option<String>,
    pub tools_in: usize,
    pub mcp_tools_in: usize,
    pub tools_out: Option<usize>,
    pub tokens_in: Option<usize>,
    pub tokens_out: Option<usize>,
    pub tokens_saved: Option<usize>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransformResult {
    pub body: Value,
    pub report: TransformReport,
}

#[derive(Debug, thiserror::Error)]
pub enum TransformError {
    #[error("invalid protocol")]
    InvalidProtocol,
    #[error("transform failed: {0}")]
    Failed(String),
}
