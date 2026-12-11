use cyt_tool_compressor::adapters::{self, PruneSelection};
use cyt_tool_compressor::types::{InjectMode, Protocol, TransformOptions, TransformStatus};
use serde_json::json;

#[test]
fn inject_keeps_system_tools_and_stubs_mcp() {
    let body = json!({
        "model": "claude-test",
        "messages": [{"role": "user", "content": "use context7 docs"}],
        "tools": [
            {"name": "Read", "description": "Read", "input_schema": {"type": "object"}},
            {"name": "Write", "description": "Write", "input_schema": {"type": "object"}},
            {"name": "mcp__ctx7__query-docs", "description": "Docs", "input_schema": {}},
        ],
    });
    let pruned = PruneSelection {
        pruned_tools: vec![json!({
            "name": "mcp__ctx7__query-docs",
            "description": "Docs pruned",
            "input_schema": {
                "type": "object",
                "properties": {"libraryId": {"type": "string"}},
            },
        })],
        status: TransformStatus::Applied,
        error: None,
    };
    let options = TransformOptions {
        inject_mode: InjectMode::UserMessage,
        ..TransformOptions::default()
    };
    let out = adapters::transform_with_pruned(
        Protocol::AnthropicMessage,
        &body,
        &options,
        pruned,
        Some("User_Asks: use context7 docs".into()),
        3,
        1,
    );
    let tools = out.body["tools"].as_array().unwrap();
    let names: Vec<_> = tools.iter().map(|t| t["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["Read", "Write", "mcp__ctx7__query-docs"]);
    let mcp_stub = &tools[2];
    assert!(mcp_stub.get("description").is_none());
    assert_eq!(
        mcp_stub["input_schema"],
        json!({"type": "object", "properties": {}})
    );
    let user_text = out.body["messages"][0]["content"].as_str().unwrap();
    assert!(user_text.contains("<agent-tools"));
    assert!(user_text.contains("mcp__ctx7__query-docs"));
    assert!(user_text.contains("Docs pruned"));
}

#[test]
fn inject_appends_to_tool_result_user_turn() {
    let body = json!({
        "model": "claude-test",
        "messages": [
            {"role": "user", "content": "find files on disk"},
            {
                "role": "user",
                "content": [{"type": "tool_result", "tool_use_id": "t1", "content": "ok"}],
            },
        ],
        "tools": [{"name": "mcp__a__grep", "input_schema": {}}],
    });
    let pruned = PruneSelection {
        pruned_tools: vec![json!({
            "name": "mcp__a__grep",
            "description": "Grep",
            "input_schema": {},
        })],
        status: TransformStatus::Applied,
        error: None,
    };
    let options = TransformOptions {
        inject_mode: InjectMode::UserMessage,
        ..Default::default()
    };
    let out = adapters::transform_with_pruned(
        Protocol::AnthropicMessage,
        &body,
        &options,
        pruned,
        Some("User_Asks: find files".into()),
        1,
        1,
    );
    assert_eq!(out.body["tools"].as_array().unwrap().len(), 1);
    let last_user = &out.body["messages"].as_array().unwrap()[1];
    assert_eq!(last_user["role"], "user");
    let blocks = last_user["content"].as_array().unwrap();
    let text = blocks.last().unwrap()["text"].as_str().unwrap();
    assert!(text.contains("<agent-tools"));
}

#[test]
fn skipped_when_no_query() {
    let body = json!({
        "messages": [{
            "role": "user",
            "content": [{"type": "tool_result", "content": "only"}],
        }],
        "tools": [{"name": "mcp__x__y", "input_schema": {}}],
    });
    let out = cyt_tool_compressor::transform(
        Protocol::AnthropicMessage,
        &body,
        &TransformOptions::default(),
    )
    .unwrap();
    assert_eq!(out.report.status, TransformStatus::Skipped);
}
