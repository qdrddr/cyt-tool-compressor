use serde_json::{Value, json};

const SYSTEM_REMINDER_PREFIX: &str = "<system-reminder>";

fn is_junk_text(text: &str) -> bool {
    let stripped = text.trim();
    stripped.is_empty() || stripped == " " || stripped.starts_with(SYSTEM_REMINDER_PREFIX)
}

fn clean_content_block(block: &Value) -> Option<Value> {
    let block_type = block.get("type").and_then(Value::as_str)?;
    match block_type {
        "text" => {
            let text = block.get("text").and_then(Value::as_str).unwrap_or("");
            if is_junk_text(text) {
                return None;
            }
            Some(json!({"type": "text", "text": text}))
        }
        "thinking" => block
            .get("thinking")
            .map(|t| json!({"type": "thinking", "thinking": t})),
        "tool_result" => {
            let content = block.get("content")?;
            if content.is_array() {
                return None;
            }
            let mut out = json!({"type": "tool_result", "content": content});
            if let Some(v) = block.get("is_error") {
                out["is_error"] = v.clone();
            }
            if let Some(v) = block.get("tool_use_id") {
                out["tool_use_id"] = v.clone();
            }
            Some(out)
        }
        _ => None,
    }
}

/// Filter messages for query extraction only.
#[must_use]
pub fn clean_messages(messages: &[Value]) -> Vec<Value> {
    let mut cleaned = Vec::new();
    for msg in messages {
        let role = msg.get("role").and_then(Value::as_str);
        if !matches!(role, Some("user") | Some("assistant")) {
            continue;
        }
        let content = msg.get("content");
        if let Some(text) = content.and_then(Value::as_str) {
            if is_junk_text(text) {
                continue;
            }
            cleaned.push(json!({"role": role, "content": text}));
            continue;
        }
        let Some(content_arr) = content.and_then(Value::as_array) else {
            continue;
        };
        let blocks: Vec<Value> = content_arr.iter().filter_map(clean_content_block).collect();
        if blocks.is_empty() {
            continue;
        }
        if blocks.len() == 1 && blocks[0].get("type").and_then(Value::as_str) == Some("text") {
            cleaned.push(json!({
                "role": role,
                "content": blocks[0].get("text").cloned().unwrap_or(Value::Null),
            }));
        } else {
            cleaned.push(json!({"role": role, "content": blocks}));
        }
    }
    cleaned
}

fn user_message_has_text(msg: &Value) -> bool {
    let content = msg.get("content");
    if let Some(text) = content.and_then(Value::as_str) {
        return !is_junk_text(text);
    }
    if let Some(arr) = content.and_then(Value::as_array) {
        return arr.iter().any(|b| {
            b.get("type").and_then(Value::as_str) == Some("text")
                && b.get("text")
                    .and_then(Value::as_str)
                    .is_some_and(|t| !is_junk_text(t))
        });
    }
    false
}

fn text_from_user_message(msg: &Value) -> Option<String> {
    let content = msg.get("content")?;
    if let Some(text) = content.as_str() {
        return Some(text.trim().to_string());
    }
    let arr = content.as_array()?;
    let mut parts = Vec::new();
    for block in arr {
        if block.get("type").and_then(Value::as_str) != Some("text") {
            continue;
        }
        if let Some(text) = block.get("text").and_then(Value::as_str)
            && !is_junk_text(text)
        {
            parts.push(text.trim().to_string());
        }
    }
    if parts.is_empty() {
        None
    } else {
        Some(parts.join("\n"))
    }
}

fn is_meta_user_query(text: &str) -> bool {
    let lower = text.to_lowercase();
    (lower.contains("recap") && lower.contains("words") && text.len() < 200)
        || lower.contains("stepped away")
        || lower.contains("coming back")
}

fn is_error_user_query(text: &str) -> bool {
    let lower = text.to_lowercase();
    lower.contains("malformed and could not be parsed") || lower.contains("please retry.")
}

fn is_junk_user_query(text: &str) -> bool {
    is_meta_user_query(text) || is_error_user_query(text)
}

fn query_rank(text: &str) -> (i32, usize) {
    if is_junk_user_query(text) {
        return (-1, text.len());
    }
    let mut rank = 0;
    if text.contains("src/") || text.contains(".py") || text.contains(".ts") {
        rank += 1000;
    }
    if text.len() > 80 {
        rank += 500;
    }
    (rank, text.len())
}

#[must_use]
pub fn extract_user_query(cleaned_messages: &[Value]) -> Option<String> {
    let mut candidates = Vec::new();
    for msg in cleaned_messages.iter().rev() {
        if msg.get("role").and_then(Value::as_str) != Some("user") {
            continue;
        }
        if !user_message_has_text(msg) {
            continue;
        }
        if let Some(text) = text_from_user_message(msg) {
            candidates.push(text);
        }
    }
    if candidates.is_empty() {
        return None;
    }
    let non_junk: Vec<_> = candidates
        .iter()
        .filter(|t| !is_junk_user_query(t))
        .cloned()
        .collect();
    let pool = if non_junk.is_empty() {
        &candidates
    } else {
        &non_junk
    };
    pool.iter().max_by_key(|t| query_rank(t)).cloned()
}

#[must_use]
pub fn extract_last_assistant_message(cleaned_messages: &[Value]) -> Option<String> {
    for msg in cleaned_messages.iter().rev() {
        if msg.get("role").and_then(Value::as_str) != Some("assistant") {
            continue;
        }
        let content = msg.get("content")?;
        if let Some(text) = content.as_str() {
            let trimmed = text.trim();
            if !trimmed.is_empty() {
                return Some(trimmed.to_string());
            }
            continue;
        }
        let arr = content.as_array()?;
        for block in arr.iter().rev() {
            if block.get("type").and_then(Value::as_str) == Some("text")
                && let Some(text) = block.get("text").and_then(Value::as_str)
            {
                let trimmed = text.trim();
                if !trimmed.is_empty() {
                    return Some(trimmed.to_string());
                }
            }
        }
    }
    None
}
