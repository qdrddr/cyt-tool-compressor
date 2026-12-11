//! On-request BM25 prune via cyt-indexer.

use cyt_indexer::{
    CatalogIndex, PolicyContext, PruneBm25Options, build_catalog_from_tools,
    catalog_index_to_catalog_dict, count_json_tokens, policy_context_from_values,
    prune_catalog_bm25_and_retrieve, runtime_config,
};
use serde_json::{Map, Value, json};

use crate::types::TransformOptions;

fn build_catalog_value(index: &CatalogIndex) -> Value {
    let files_obj: Map<String, Value> = index
        .files
        .iter()
        .map(|(k, v)| (k.clone(), json!(v)))
        .collect();
    json!({
        "tools": index.tools,
        "files": files_obj,
    })
}

fn default_policy_context() -> PolicyContext {
    policy_context_from_values(&json!({}))
}

/// BM25-prune flat Anthropic-shaped tool list for `query`.
///
/// # Errors
///
/// Returns an error when the cyt-indexer pipeline fails.
pub fn prune_tools(
    query: &str,
    tools: &[Value],
    options: &TransformOptions,
) -> Result<Vec<Value>, String> {
    if tools.is_empty() {
        return Ok(vec![]);
    }
    let index = build_catalog_from_tools(tools);
    let catalog_data = catalog_index_to_catalog_dict(&index);
    let build_catalog = build_catalog_value(&index);
    let ctx = default_policy_context();
    let score = options
        .bm25_score_tool
        .unwrap_or_else(runtime_config::decomposed_score);
    let prune_opts = PruneBm25Options {
        score_tool: score,
        score_tool_enum: runtime_config::enum_score(),
        prune_enums: true,
        pipeline: vec!["bm25".into()],
    };
    let result = prune_catalog_bm25_and_retrieve(
        &catalog_data,
        &build_catalog,
        &index,
        query,
        &ctx,
        &ctx,
        &prune_opts,
    )?;
    Ok(result.tools)
}

#[must_use]
pub fn token_count_tools(tools: &[Value]) -> usize {
    count_json_tokens(&Value::Array(tools.to_vec())).unwrap_or(0)
}
