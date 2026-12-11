//! Internal prepare/apply split so a future host can inject rerank/LLM between steps.

use serde_json::Value;

use crate::engine::{prune_tools, token_count_tools};
use crate::types::{TransformOptions, TransformStatus};

/// BM25 tool selection (prepare step).
///
/// # Errors
///
/// Returns an error when the cyt-indexer pipeline fails.
pub fn prepare_tools(
    query: &str,
    flat_tools: &[Value],
    options: &TransformOptions,
) -> Result<Vec<Value>, String> {
    prune_tools(query, flat_tools, options)
}

#[derive(Debug, Clone)]
pub struct PrepareOutcome {
    pub pruned_tools: Vec<Value>,
    pub status: TransformStatus,
    pub error: Option<String>,
}

/// Run prepare or return a failed/pass-through selection for adapters.
#[must_use]
pub fn prepare_or_fallback(
    query: &str,
    flat_tools: &[Value],
    options: &TransformOptions,
) -> PrepareOutcome {
    match prepare_tools(query, flat_tools, options) {
        Ok(p) => PrepareOutcome {
            pruned_tools: p,
            status: TransformStatus::Applied,
            error: None,
        },
        Err(e) if options.pass_through_on_error => PrepareOutcome {
            pruned_tools: flat_tools.to_vec(),
            status: TransformStatus::Failed,
            error: Some(e),
        },
        Err(e) => PrepareOutcome {
            pruned_tools: flat_tools.to_vec(),
            status: TransformStatus::Failed,
            error: Some(e),
        },
    }
}

#[must_use]
pub fn count_flat_mcp(flat_tools: &[Value]) -> usize {
    crate::inject::mcp_tools_from_pruned(flat_tools).len()
}

#[must_use]
pub fn token_count_tool_list(tools: &[Value]) -> usize {
    token_count_tools(tools)
}
