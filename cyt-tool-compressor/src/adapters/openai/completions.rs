use serde_json::Value;

use crate::adapters::openai::{
    flatten_openai_tools_for_pruning, mcp_tools_from_pruned, openai_append_mcp_stubs,
    openai_tools_keep_system_only,
};
use crate::adapters::{PruneSelection, ReportMetrics, finish_report};
use crate::engine::{prune_tools, token_count_tools};
use crate::inject::{append_injection_anthropic, format_agent_tools};
use crate::query::{
    clean_messages, extract_last_assistant_message, extract_user_query, format_search_query,
};
use crate::types::{InjectMode, TransformOptions, TransformResult, TransformStatus};

fn messages_to_clean(body: &Value) -> Vec<Value> {
    let messages = body
        .get("messages")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    clean_messages(&messages)
}

fn tools_array(body: &Value) -> Vec<Value> {
    body.get("tools")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

pub fn transform(body: &Value, options: &TransformOptions) -> TransformResult {
    let tools = tools_array(body);
    let tools_in = tools.len();
    let flat = flatten_openai_tools_for_pruning(&tools);
    let mcp_in = crate::inject::mcp_tools_from_pruned(&flat).len();
    if flat.is_empty() {
        return TransformResult {
            body: body.clone(),
            report: finish_report(
                TransformStatus::Skipped,
                None,
                ReportMetrics::counts(
                    tools_in,
                    0,
                    tools_in,
                    token_count_tools(&tools),
                    token_count_tools(&tools),
                ),
                Some("no prunable tools".into()),
            ),
        };
    }
    let cleaned = messages_to_clean(body);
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
                    token_count_tools(&tools),
                    token_count_tools(&tools),
                ),
                Some("no user query extracted".into()),
            ),
        };
    };
    let assistant = extract_last_assistant_message(&cleaned);
    let query = format_search_query(&user_query, assistant.as_deref());
    let pruned = match prune_tools(&query, &flat, options) {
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
                    Some(query.clone()),
                    ReportMetrics::counts(
                        tools_in,
                        mcp_in,
                        tools_in,
                        token_count_tools(&tools),
                        token_count_tools(&tools),
                    ),
                    Some(e),
                ),
            };
        }
        Err(e) => PruneSelection {
            pruned_tools: flat.clone(),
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
    let original_tools = tools_array(body);
    let tokens_in = token_count_tools(&original_tools);

    if options.inject_mode == InjectMode::UserMessage {
        let kept = openai_tools_keep_system_only(&original_tools, &pruned.pruned_tools);
        let final_tools = openai_append_mcp_stubs(&kept, &original_tools);
        out.insert("tools".into(), Value::Array(final_tools));
        let mcp_for_inject = mcp_tools_from_pruned(&pruned.pruned_tools);
        let text = format_agent_tools(&mcp_for_inject, true);
        if !text.is_empty() {
            append_injection_anthropic(&mut out, &text);
        }
    } else {
        out.insert("tools".into(), Value::Array(pruned.pruned_tools.clone()));
    }

    let final_tools = tools_array(&Value::Object(out.clone()));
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
