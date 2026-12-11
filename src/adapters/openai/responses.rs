use std::collections::HashSet;

use serde_json::{Map, Value, json};

use crate::adapters::openai::{
    flatten_openai_tools_for_pruning, mcp_tools_from_pruned, openai_append_mcp_stubs,
    openai_tools_keep_system_only, rebuild_openai_tools_with_pruned,
};
use crate::adapters::{PruneSelection, ReportMetrics, finish_report};
use crate::engine::{prune_tools, token_count_tools};
use crate::inject::{append_injection_openai_input, format_agent_tools};
use crate::query::{
    clean_messages, extract_last_assistant_message, extract_user_query, format_search_query,
};

fn input_to_messages(input: &[Value]) -> Vec<Value> {
    let mut messages = Vec::new();
    for item in input {
        if item.get("type").and_then(Value::as_str) != Some("message") {
            continue;
        }
        let role = item.get("role").and_then(Value::as_str);
        if !matches!(role, Some("user") | Some("assistant")) {
            continue;
        }
        let content = item.get("content");
        let Some(content_arr) = content.and_then(Value::as_array) else {
            continue;
        };
        let mut blocks = Vec::new();
        for block in content_arr {
            let block_type = block.get("type").and_then(Value::as_str);
            if matches!(block_type, Some("input_text") | Some("output_text")) {
                blocks.push(json!({"type": "text", "text": block.get("text").cloned().unwrap_or(Value::Null)}));
            }
        }
        if !blocks.is_empty() {
            messages.push(json!({"role": role, "content": blocks}));
        }
    }
    messages
}

fn root_tools(body: &Value) -> Vec<Value> {
    body.get("tools")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

pub(crate) fn tool_search_sources(body: &Value) -> Vec<(String, Vec<Value>)> {
    let mut sources = Vec::new();
    if let Some(root) = body.get("tools").and_then(Value::as_array)
        && !root.is_empty()
    {
        sources.push(("root".into(), root.clone()));
    }
    if let Some(input) = body.get("input").and_then(Value::as_array) {
        for (i, item) in input.iter().enumerate() {
            if item.get("type").and_then(Value::as_str) == Some("tool_search_output")
                && let Some(tools) = item.get("tools").and_then(Value::as_array)
                && !tools.is_empty()
            {
                sources.push((format!("tool_search_{i}"), tools.clone()));
            }
        }
    }
    sources
}

fn pruned_subset_for_source(pruned: &[Value], source_tools: &[Value]) -> Vec<Value> {
    let flat_names: HashSet<String> = flatten_openai_tools_for_pruning(source_tools)
        .iter()
        .filter_map(|t| t.get("name").and_then(Value::as_str).map(str::to_string))
        .collect();
    pruned
        .iter()
        .filter(|t| {
            t.get("name")
                .and_then(Value::as_str)
                .is_some_and(|n| flat_names.contains(n))
        })
        .cloned()
        .collect()
}

fn rewrite_source_tools(
    original: &[Value],
    pruned_subset: &[Value],
    inject_mode: InjectMode,
) -> Vec<Value> {
    let has_namespace = original
        .iter()
        .any(|t| t.get("type").and_then(Value::as_str) == Some("namespace"));
    match inject_mode {
        InjectMode::UserMessage if !has_namespace => {
            let kept = openai_tools_keep_system_only(original, pruned_subset);
            openai_append_mcp_stubs(&kept, original)
        }
        InjectMode::UserMessage | InjectMode::NativeToolsOnly => {
            rebuild_openai_tools_with_pruned(original, pruned_subset)
        }
    }
}

fn write_tools_to_source(out: &mut Map<String, Value>, source_id: &str, tools: Vec<Value>) {
    if source_id == "root" {
        out.insert("tools".into(), Value::Array(tools));
        return;
    }
    let Some(index_str) = source_id.strip_prefix("tool_search_") else {
        return;
    };
    let Ok(index) = index_str.parse::<usize>() else {
        return;
    };
    let Some(input) = out.get_mut("input").and_then(Value::as_array_mut) else {
        return;
    };
    let Some(item) = input.get_mut(index) else {
        return;
    };
    let Some(obj) = item.as_object_mut() else {
        return;
    };
    obj.insert("tools".into(), Value::Array(tools));
}

use crate::types::{InjectMode, TransformOptions, TransformResult, TransformStatus};

pub fn transform(body: &Value, options: &TransformOptions) -> TransformResult {
    let sources = tool_search_sources(body);
    let all_flat: Vec<Value> = sources
        .iter()
        .flat_map(|(_, t)| flatten_openai_tools_for_pruning(t))
        .collect();
    let tools_in = root_tools(body).len();
    let mcp_in = mcp_tools_from_pruned(&all_flat).len();
    if all_flat.is_empty() {
        return TransformResult {
            body: body.clone(),
            report: finish_report(
                TransformStatus::Skipped,
                None,
                ReportMetrics::counts(tools_in, 0, tools_in, 0, 0),
                Some("no tools".into()),
            ),
        };
    }
    let input = body
        .get("input")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let cleaned = clean_messages(&input_to_messages(&input));
    let Some(user_query) = extract_user_query(&cleaned) else {
        return TransformResult {
            body: body.clone(),
            report: finish_report(
                TransformStatus::Skipped,
                None,
                ReportMetrics::counts(
                    tools_in,
                    mcp_in,
                    tools_in,
                    token_count_tools(&root_tools(body)),
                    token_count_tools(&root_tools(body)),
                ),
                Some("no user query extracted".into()),
            ),
        };
    };
    let assistant = extract_last_assistant_message(&cleaned);
    let query = format_search_query(&user_query, assistant.as_deref());
    let pruned = match prune_tools(&query, &all_flat, options) {
        Ok(p) => PruneSelection {
            pruned_tools: p,
            status: TransformStatus::Applied,
            error: None,
        },
        Err(e) if options.pass_through_on_error => {
            return TransformResult {
                body: body.clone(),
                report: finish_report(
                    TransformStatus::Failed,
                    Some(query),
                    ReportMetrics::counts(
                        tools_in,
                        mcp_in,
                        tools_in,
                        token_count_tools(&root_tools(body)),
                        token_count_tools(&root_tools(body)),
                    ),
                    Some(e),
                ),
            };
        }
        Err(e) => PruneSelection {
            pruned_tools: all_flat,
            status: TransformStatus::Failed,
            error: Some(e),
        },
    };
    transform_with_pruned(body, options, pruned, Some(query), tools_in, mcp_in)
}

pub fn transform_with_pruned(
    body: &Value,
    options: &TransformOptions,
    pruned: PruneSelection,
    query: Option<String>,
    tools_in: usize,
    mcp_in: usize,
) -> TransformResult {
    let mut out = body.as_object().cloned().unwrap_or_default();
    let original_root = root_tools(body);
    let tokens_in = token_count_tools(&original_root);
    let sources = tool_search_sources(body);

    if pruned.status == TransformStatus::Applied || options.inject_mode == InjectMode::UserMessage {
        for (source_id, source_tools) in &sources {
            let subset = pruned_subset_for_source(&pruned.pruned_tools, source_tools);
            let rewritten = rewrite_source_tools(source_tools, &subset, options.inject_mode);
            write_tools_to_source(&mut out, source_id, rewritten);
        }
    }

    if options.inject_mode == InjectMode::UserMessage {
        let text = format_agent_tools(&mcp_tools_from_pruned(&pruned.pruned_tools), true);
        if !text.is_empty() {
            append_injection_openai_input(&mut out, &text);
        }
    }

    let final_tools = root_tools(&Value::Object(out.clone()));
    TransformResult {
        body: Value::Object(out),
        report: finish_report(
            pruned.status,
            query,
            ReportMetrics::counts(
                tools_in,
                mcp_in,
                final_tools.len(),
                tokens_in,
                token_count_tools(&final_tools),
            ),
            pruned.error,
        ),
    }
}
