use cyt_tool_compressor::adapters::{self, PruneSelection};
use cyt_tool_compressor::types::{InjectMode, Protocol, TransformOptions, TransformStatus};
use serde_json::json;

#[test]
fn responses_inject_into_last_user_input() {
    let body = json!({
        "model": "gpt-test",
        "input": [
            {
                "type": "message",
                "role": "user",
                "content": [{"type": "input_text", "text": "search docs"}],
            },
        ],
        "tools": [
            {
                "type": "namespace",
                "name": "mcp__ctx7",
                "description": "Context7",
                "tools": [
                    {
                        "type": "function",
                        "name": "query-docs",
                        "description": "Query",
                        "parameters": {"type": "object"},
                    },
                ],
            },
        ],
    });
    let pruned = PruneSelection {
        pruned_tools: vec![json!({
            "type": "function",
            "name": "mcp__ctx7__query-docs",
            "description": "Query pruned",
            "parameters": {"type": "object", "properties": {"q": {"type": "string"}}},
        })],
        status: TransformStatus::Applied,
        error: None,
    };
    let options = TransformOptions {
        inject_mode: InjectMode::UserMessage,
        ..Default::default()
    };
    let out = adapters::transform_with_pruned(
        Protocol::OpenAiResponses,
        &body,
        &options,
        pruned,
        Some("User_Asks: search docs".into()),
        1,
        1,
    );
    let input = out.body["input"].as_array().unwrap();
    let user = input.last().unwrap();
    let content = user["content"].as_array().unwrap();
    let text = content.last().unwrap()["text"].as_str().unwrap();
    assert!(text.contains("<agent-tools"));
    assert!(text.contains("mcp__ctx7__query-docs"));
}

#[test]
fn chat_completions_inject_with_function_tools() {
    let body = json!({
        "model": "gpt-test",
        "messages": [{"role": "user", "content": "grep the repo"}],
        "tools": [
            {
                "type": "function",
                "function": {
                    "name": "mcp__proj__grep",
                    "description": "Grep",
                    "parameters": {"type": "object"},
                },
            },
        ],
    });
    let pruned = PruneSelection {
        pruned_tools: vec![json!({
            "type": "function",
            "name": "mcp__proj__grep",
            "description": "Grep detail",
            "parameters": {"type": "object"},
        })],
        status: TransformStatus::Applied,
        error: None,
    };
    let options = TransformOptions {
        inject_mode: InjectMode::UserMessage,
        ..Default::default()
    };
    let out = adapters::transform_with_pruned(
        Protocol::OpenAiChatCompletions,
        &body,
        &options,
        pruned,
        Some("User_Asks: grep the repo".into()),
        1,
        1,
    );
    let msg = out.body["messages"].as_array().unwrap().last().unwrap();
    let content = msg["content"].as_str().unwrap();
    assert!(content.contains("<agent-tools"));
}

#[test]
fn preserve_tool_search_root_tool() {
    let body = serde_json::json!({
        "model": "gpt-test",
        "input": [{
            "type": "message",
            "role": "user",
            "content": [{"type": "input_text", "text": "find grep"}],
        }],
        "tools": [
            {
                "type": "function",
                "name": "mcp__srv__tool_a",
                "description": "A",
                "parameters": {"type": "object"},
            },
            {
                "type": "tool_search",
                "description": "catalog",
                "parameters": {"type": "object"},
            },
        ],
    });
    let pruned = PruneSelection {
        pruned_tools: vec![serde_json::json!({
            "type": "function",
            "name": "mcp__srv__tool_a",
            "description": "A pruned",
            "parameters": {"type": "object"},
        })],
        status: TransformStatus::Applied,
        error: None,
    };
    let options = TransformOptions {
        inject_mode: InjectMode::NativeToolsOnly,
        ..Default::default()
    };
    let out = adapters::transform_with_pruned(
        Protocol::OpenAiResponses,
        &body,
        &options,
        pruned,
        Some("find grep".into()),
        2,
        1,
    );
    let tools = out.body["tools"].as_array().unwrap();
    assert_eq!(tools.len(), 2);
    assert_eq!(tools[1]["type"], "tool_search");
}

#[test]
fn tool_search_output_namespace_stubs_and_inject() {
    let body = serde_json::json!({
        "model": "gpt-test",
        "input": [
            {
                "type": "message",
                "role": "user",
                "content": [{"type": "input_text", "text": "explore codebase"}],
            },
            {
                "type": "tool_search_output",
                "tools": [{
                    "type": "namespace",
                    "name": "mcp__ctx7",
                    "description": "Context7",
                    "tools": [{
                        "type": "function",
                        "name": "codegraph_explore",
                        "description": "Explore",
                        "parameters": {"type": "object"},
                    }],
                }],
            },
        ],
        "tools": [{
            "type": "tool_search",
            "description": "Search",
            "parameters": {"type": "object"},
        }],
    });
    let pruned = PruneSelection {
        pruned_tools: vec![serde_json::json!({
            "type": "function",
            "name": "mcp__ctx7__codegraph_explore",
            "description": "pruned explore",
            "parameters": {"type": "object", "properties": {"q": {"type": "string"}}},
        })],
        status: TransformStatus::Applied,
        error: None,
    };
    let options = TransformOptions {
        inject_mode: InjectMode::UserMessage,
        ..Default::default()
    };
    let out = adapters::transform_with_pruned(
        Protocol::OpenAiResponses,
        &body,
        &options,
        pruned,
        Some("explore".into()),
        1,
        1,
    );
    let tso = &out.body["input"].as_array().unwrap()[1];
    assert_eq!(tso["type"], "tool_search_output");
    let ns = &tso["tools"][0];
    assert_eq!(ns["type"], "namespace");
    let child = &ns["tools"][0];
    assert_eq!(
        child["parameters"],
        serde_json::json!({"type": "object", "properties": {}})
    );
    let blocks = out.body["input"][0]["content"].as_array().unwrap();
    let user_text = blocks.last().unwrap()["text"].as_str().unwrap();
    assert!(user_text.contains("<agent-tools"));
    assert!(user_text.contains("mcp__ctx7__codegraph_explore"));
}
