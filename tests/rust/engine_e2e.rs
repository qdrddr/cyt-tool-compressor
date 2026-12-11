use cyt_tool_compressor::transform;
use cyt_tool_compressor::types::{Protocol, TransformOptions, TransformStatus};
use serde_json::json;

fn sample_tools() -> serde_json::Value {
    json!([
        {
            "name": "mcp__search__find_files",
            "description": "Find files by glob pattern in the workspace",
            "input_schema": {
                "type": "object",
                "properties": {
                    "pattern": {"type": "string", "description": "glob"},
                    "path": {"type": "string"},
                },
            },
        },
        {
            "name": "mcp__search__grep",
            "description": "Search file contents with regular expressions",
            "input_schema": {
                "type": "object",
                "properties": {
                    "pattern": {"type": "string"},
                    "path": {"type": "string"},
                },
            },
        },
        {
            "name": "Read",
            "description": "Read a file",
            "input_schema": {"type": "object"},
        },
    ])
}

#[test]
fn bm25_prune_applies_for_anthropic() {
    let body = json!({
        "model": "claude",
        "messages": [{"role": "user", "content": "find all TypeScript files named test"}],
        "tools": sample_tools(),
    });
    let out = transform(
        Protocol::AnthropicMessage,
        &body,
        &TransformOptions::default(),
    )
    .expect("transform");
    assert_eq!(out.report.status, TransformStatus::Applied);
    assert!(out.report.query.is_some());
    let tools = out.body["tools"].as_array().unwrap();
    assert!(tools.iter().any(|t| t["name"] == "Read"));
    let user = out.body["messages"][0]["content"].as_str().unwrap();
    assert!(user.contains("<agent-tools"));
}
