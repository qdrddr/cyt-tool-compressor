mod fixtures;

use cyt_tool_compressor::adapters::{self, PruneSelection};
use cyt_tool_compressor::types::{InjectMode, Protocol, TransformOptions, TransformStatus};

#[test]
fn anthropic_inject_from_fixture() {
    let fix = fixtures::load_fixture("anthropic_inject_system_tools.json");
    let pruned = PruneSelection {
        pruned_tools: fix.pruned_tools,
        status: TransformStatus::Applied,
        error: None,
    };
    let options = TransformOptions {
        inject_mode: InjectMode::UserMessage,
        ..Default::default()
    };
    let out = adapters::transform_with_pruned(
        Protocol::AnthropicMessage,
        &fix.body,
        &options,
        pruned,
        fix.query,
        3,
        1,
    );
    let tools = out.body["tools"].as_array().unwrap();
    assert_eq!(tools[0]["name"], "Read");
    assert!(
        out.body["messages"][0]["content"]
            .as_str()
            .unwrap()
            .contains("<agent-tools")
    );
}

#[test]
fn openai_preserves_tool_search_from_fixture() {
    let fix = fixtures::load_fixture("openai_preserve_tool_search.json");
    let pruned = PruneSelection {
        pruned_tools: fix.pruned_tools,
        status: TransformStatus::Applied,
        error: None,
    };
    let options = TransformOptions {
        inject_mode: InjectMode::NativeToolsOnly,
        ..Default::default()
    };
    let out = adapters::transform_with_pruned(
        Protocol::OpenAiResponses,
        &fix.body,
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
