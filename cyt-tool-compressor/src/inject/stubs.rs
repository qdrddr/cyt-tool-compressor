use cyt_indexer::{anthropic_tool_is_mcp, anthropic_tool_is_system};
use serde_json::{Value, json};

fn minimal_object() -> Value {
    json!({"type": "object", "properties": {}})
}

fn anthropic_mcp_stub(tool: &Value) -> Value {
    let name = tool.get("name").and_then(Value::as_str).unwrap_or("");
    let schema_key = if tool.get("input_schema").is_some() {
        "input_schema"
    } else {
        "inputSchema"
    };
    json!({
        schema_key: minimal_object(),
        "name": name,
    })
}

#[must_use]
pub fn anthropic_root_tools_with_mcp_stubs(
    system_tools: &[Value],
    original_tools: &[Value],
) -> Vec<Value> {
    let mut out = system_tools.to_vec();
    for tool in original_tools {
        if anthropic_tool_is_mcp(tool) {
            out.push(anthropic_mcp_stub(tool));
        }
    }
    out
}

fn openai_flat_mcp_stub(tool: &Value) -> Value {
    json!({
        "type": tool.get("type").cloned().unwrap_or_else(|| json!("function")),
        "name": tool.get("name").cloned().unwrap_or(Value::Null),
        "description": tool.get("description").cloned().unwrap_or_else(|| json!("")),
        "strict": tool.get("strict").cloned().unwrap_or(json!(false)),
        "parameters": minimal_object(),
    })
}

#[must_use]
pub fn openai_tools_keep_system_only(
    original_tools: &[Value],
    pruned_named: &[Value],
) -> Vec<Value> {
    let pruned_names: std::collections::HashSet<String> = pruned_named
        .iter()
        .filter_map(|t| t.get("name").and_then(Value::as_str))
        .map(str::to_string)
        .collect();
    let mut out = Vec::new();
    for tool in original_tools {
        if tool
            .get("name")
            .and_then(Value::as_str)
            .is_none_or(|n| n.is_empty())
        {
            out.push(tool.clone());
            continue;
        }
        if tool.get("type").and_then(Value::as_str) == Some("namespace") {
            continue;
        }
        let name = tool.get("name").and_then(Value::as_str).unwrap_or("");
        let pseudo = json!({"name": name});
        if anthropic_tool_is_system(&pseudo)
            || (!anthropic_tool_is_mcp(&pseudo) && pruned_names.contains(name))
        {
            out.push(tool.clone());
        }
    }
    out
}

#[must_use]
pub fn openai_append_mcp_stubs(system_tools: &[Value], original_tools: &[Value]) -> Vec<Value> {
    let mut out = system_tools.to_vec();
    for tool in original_tools {
        if tool.get("type").and_then(Value::as_str) == Some("namespace") {
            continue;
        }
        let name = tool.get("name").and_then(Value::as_str).unwrap_or("");
        if name.is_empty() {
            continue;
        }
        if anthropic_tool_is_mcp(&json!({"name": name})) {
            out.push(openai_flat_mcp_stub(tool));
        }
    }
    out
}

#[must_use]
pub fn mcp_tools_from_pruned(pruned: &[Value]) -> Vec<Value> {
    pruned
        .iter()
        .filter(|t| anthropic_tool_is_mcp(t))
        .cloned()
        .collect()
}

pub fn merge_openai_namespace_tool(
    original: &Value,
    pruned_by_name: &std::collections::HashMap<String, Value>,
) -> Option<Value> {
    if original.get("type").and_then(Value::as_str) != Some("namespace") {
        return None;
    }
    let namespace = original.get("name").and_then(Value::as_str)?;
    let mut stub_children = Vec::new();
    for child in original.get("tools").and_then(Value::as_array)? {
        let child_name = child.get("name").and_then(Value::as_str)?;
        let flat_name = if namespace.starts_with("mcp__") {
            format!("{namespace}__{child_name}")
        } else {
            child_name.to_string()
        };
        if pruned_by_name.contains_key(&flat_name) {
            stub_children.push(openai_flat_mcp_stub(child));
        }
    }
    Some(json!({
        "type": "namespace",
        "name": namespace,
        "description": original.get("description").cloned().unwrap_or_else(|| json!("")),
        "tools": stub_children,
    }))
}

#[must_use]
pub fn flatten_openai_tools_for_pruning(tools: &[Value]) -> Vec<Value> {
    let mut flat = Vec::new();
    for tool in tools {
        if tool.get("type").and_then(Value::as_str) == Some("namespace") {
            let namespace = tool.get("name").and_then(Value::as_str).unwrap_or("");
            for child in tool
                .get("tools")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                let child_name = child.get("name").and_then(Value::as_str).unwrap_or("");
                if child_name.is_empty() {
                    continue;
                }
                let flat_name = if namespace.starts_with("mcp__") {
                    format!("{namespace}__{child_name}")
                } else {
                    child_name.to_string()
                };
                let mut c = child.clone();
                if let Some(obj) = c.as_object_mut() {
                    obj.insert("name".into(), json!(flat_name));
                }
                flat.push(c);
            }
            continue;
        }
        let name = tool.get("name").and_then(Value::as_str).unwrap_or("");
        if !name.is_empty() {
            flat.push(tool.clone());
        }
    }
    flat
}

#[must_use]
pub fn rebuild_openai_tools_with_pruned(
    original_tools: &[Value],
    pruned_named: &[Value],
) -> Vec<Value> {
    let pruned_map: std::collections::HashMap<String, Value> = pruned_named
        .iter()
        .filter_map(|t| {
            t.get("name")
                .and_then(Value::as_str)
                .map(|n| (n.to_string(), t.clone()))
        })
        .collect();
    let mut out = Vec::new();
    for tool in original_tools {
        if tool
            .get("name")
            .and_then(Value::as_str)
            .is_none_or(|n| n.is_empty())
        {
            out.push(tool.clone());
            continue;
        }
        if tool.get("type").and_then(Value::as_str) == Some("namespace") {
            if let Some(ns) = merge_openai_namespace_tool(tool, &pruned_map)
                && ns
                    .get("tools")
                    .and_then(Value::as_array)
                    .is_some_and(|a| !a.is_empty())
            {
                out.push(ns);
            }
            continue;
        }
        let name = tool.get("name").and_then(Value::as_str).unwrap_or("");
        let pseudo = json!({"name": name});
        if anthropic_tool_is_system(&pseudo) {
            out.push(tool.clone());
        } else if anthropic_tool_is_mcp(&pseudo) && pruned_map.contains_key(name) {
            out.push(openai_flat_mcp_stub(tool));
        }
    }
    out
}
