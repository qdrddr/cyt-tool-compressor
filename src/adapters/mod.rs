pub mod anthropic;
pub mod openai;

use serde_json::Value;

use crate::types::{Protocol, TransformOptions, TransformReport, TransformResult, TransformStatus};

pub struct PruneSelection {
    pub pruned_tools: Vec<Value>,
    pub status: TransformStatus,
    pub error: Option<String>,
}

pub fn transform_with_pruned(
    protocol: Protocol,
    body: &Value,
    options: &TransformOptions,
    pruned: PruneSelection,
    query: Option<String>,
    tools_in: usize,
    mcp_in: usize,
) -> TransformResult {
    match protocol {
        Protocol::AnthropicMessage => anthropic::message::transform_with_pruned(
            body, options, pruned, query, tools_in, mcp_in,
        ),
        Protocol::OpenAiChatCompletions => openai::completions::transform_with_pruned(
            body, options, pruned, query, tools_in, mcp_in,
        ),
        Protocol::OpenAiResponses => {
            openai::responses::transform_with_pruned(body, options, pruned, query, tools_in, mcp_in)
        }
    }
}

pub fn transform_body(
    protocol: Protocol,
    body: &Value,
    options: &TransformOptions,
) -> TransformResult {
    match protocol {
        Protocol::AnthropicMessage => anthropic::message::transform(body, options),
        Protocol::OpenAiChatCompletions => openai::completions::transform(body, options),
        Protocol::OpenAiResponses => openai::responses::transform(body, options),
    }
}

#[derive(Copy, Clone)]
pub(crate) struct ReportMetrics {
    pub tools_in: usize,
    pub mcp_in: usize,
    pub tools_out: usize,
    pub tokens_in: usize,
    pub tokens_out: usize,
}

impl ReportMetrics {
    #[must_use]
    pub(crate) fn counts(
        tools_in: usize,
        mcp_in: usize,
        tools_out: usize,
        tokens_in: usize,
        tokens_out: usize,
    ) -> Self {
        Self {
            tools_in,
            mcp_in,
            tools_out,
            tokens_in,
            tokens_out,
        }
    }
}

pub(crate) fn finish_report(
    status: TransformStatus,
    query: Option<String>,
    metrics: ReportMetrics,
    error: Option<String>,
) -> TransformReport {
    TransformReport {
        status,
        query,
        tools_in: metrics.tools_in,
        mcp_tools_in: metrics.mcp_in,
        tools_out: Some(metrics.tools_out),
        tokens_in: Some(metrics.tokens_in),
        tokens_out: Some(metrics.tokens_out),
        tokens_saved: Some(metrics.tokens_in.saturating_sub(metrics.tokens_out)),
        error,
    }
}
