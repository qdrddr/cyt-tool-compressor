use cyt_indexer::{anthropic_tool_is_mcp, split_anthropic_tools};
use serde_json::Value;

use crate::adapters::{PruneSelection, ReportMetrics, finish_report};
use crate::engine::{prune_tools, token_count_tools};
use crate::inject::{
    anthropic_root_tools_with_mcp_stubs, append_injection_anthropic, format_agent_tools,
};
use crate::query::{
    clean_messages, extract_last_assistant_message, extract_user_query, format_search_query,
};
use crate::types::{InjectMode, TransformOptions, TransformResult, TransformStatus};

fn tools_array(body: &Value) -> Vec<Value> {
    body.get("tools")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

fn count_mcp(tools: &[Value]) -> usize {
    tools.iter().filter(|t| anthropic_tool_is_mcp(t)).count()
}

pub fn transform(body: &Value, options: &TransformOptions) -> TransformResult {
    let tools = tools_array(body);
    let tools_in = tools.len();
    let mcp_in = count_mcp(&tools);
    if tools.is_empty() {
        return TransformResult {
            body: body.clone(),
            report: finish_report(
                TransformStatus::Skipped,
                None,
                ReportMetrics::counts(0, 0, 0, 0, 0),
                Some("no tools".into()),
            ),
        };
    }
    let messages = body
        .get("messages")
        .and_then(Value::as_array)
        .map(|a| a.as_slice())
        .unwrap_or(&[]);
    let cleaned = clean_messages(messages);
    let user_query = extract_user_query(&cleaned);
    let Some(user_query) = user_query else {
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
    let pruned = match prune_tools(&query, &tools, options) {
        Ok(p) => PruneSelection {
            pruned_tools: p,
            status: TransformStatus::Applied,
            error: None,
        },
        Err(e) => {
            if options.pass_through_on_error {
                return TransformResult {
                    body: body.clone(),
                    report: finish_report(
                        TransformStatus::Failed,
                        Some(query),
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
            PruneSelection {
                pruned_tools: tools.clone(),
                status: TransformStatus::Failed,
                error: Some(e),
            }
        }
    };
    transform_with_pruned(body, options, pruned, Some(query), tools_in, mcp_in)
}

#[allow(clippy::too_many_arguments)]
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

    if pruned.status == TransformStatus::Skipped {
        return TransformResult {
            body: Value::Object(out),
            report: finish_report(
                TransformStatus::Skipped,
                query,
                ReportMetrics::counts(tools_in, mcp_in, tools_in, tokens_in, tokens_in),
                pruned.error,
            ),
        };
    }

    let (_mcp_tools, system_tools) = split_anthropic_tools(&original_tools);
    out.insert(
        "tools".into(),
        Value::Array(anthropic_root_tools_with_mcp_stubs(
            &system_tools,
            &original_tools,
        )),
    );

    if options.inject_mode == InjectMode::UserMessage {
        let inject_src = crate::inject::mcp_tools_from_pruned(&pruned.pruned_tools);
        let tools_text = format_agent_tools(&inject_src, true);
        if !tools_text.is_empty() {
            append_injection_anthropic(&mut out, &tools_text);
        }
    } else {
        out.insert("tools".into(), Value::Array(pruned.pruned_tools.clone()));
    }

    let final_tools = tools_array(&Value::Object(out.clone()));
    let tokens_out = token_count_tools(&final_tools);
    TransformResult {
        body: Value::Object(out),
        report: finish_report(
            pruned.status,
            query,
            ReportMetrics::counts(tools_in, mcp_in, final_tools.len(), tokens_in, tokens_out),
            pruned.error,
        ),
    }
}
