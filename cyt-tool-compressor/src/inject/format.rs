use serde_json::Value;

const INTRO: &str = "Pruned MCP tool definitions below-minimized JSON with relevant properties and enums only for selection. \
Name and description live on each <tool> tag; JSON carries input_schema with outer double quotes swapped by single quotes to save tokens.";

fn escape_attr(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('\'', "&apos;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn minimize_schema_json(schema: &Value) -> String {
    let raw = serde_json::to_string(schema).unwrap_or_else(|_| "{}".to_string());
    raw.replace('"', "'")
}

#[must_use]
pub fn format_agent_tools(tools: &[Value], include_tool_description: bool) -> String {
    if tools.is_empty() {
        return String::new();
    }
    let mut lines = vec![format!("<agent-tools>\n{INTRO}"), String::new()];
    for tool in tools {
        let name = tool.get("name").and_then(Value::as_str).unwrap_or("");
        if name.is_empty() {
            continue;
        }
        let desc = tool
            .get("description")
            .and_then(Value::as_str)
            .unwrap_or("");
        let schema = tool
            .get("input_schema")
            .or_else(|| tool.get("inputSchema"))
            .or_else(|| tool.get("parameters"))
            .cloned()
            .unwrap_or_else(|| serde_json::json!({}));
        if include_tool_description && !desc.is_empty() {
            lines.push(format!(
                "<tool name='{}' description='{}'>",
                escape_attr(name),
                escape_attr(desc)
            ));
        } else {
            lines.push(format!("<tool name='{}'>", escape_attr(name)));
        }
        lines.push(minimize_schema_json(&schema));
        lines.push("</tool>".to_string());
    }
    lines.push("</agent-tools>".to_string());
    lines.join("\n")
}
