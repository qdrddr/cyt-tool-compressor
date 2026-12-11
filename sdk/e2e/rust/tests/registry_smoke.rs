use cyt_tool_compressor::{Protocol, TransformOptions, TransformStatus};
use serde_json::json;

#[test]
fn transform_skipped_from_registry_crate() {
    let body = json!({
        "messages": [{"role": "user", "content": [{"type": "tool_result", "content": "x"}]}],
        "tools": [{"name": "mcp__a__b", "input_schema": {}}]
    });
    let options = TransformOptions::default();
    let result =
        cyt_tool_compressor::transform(Protocol::AnthropicMessage, &body, &options).unwrap();
    assert_eq!(result.report.status, TransformStatus::Skipped);
}
