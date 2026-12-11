use serde_json::{Map, Value, json};

fn last_user_index(messages: &[Value]) -> Option<usize> {
    messages
        .iter()
        .enumerate()
        .rev()
        .find_map(|(i, m)| (m.get("role").and_then(Value::as_str) == Some("user")).then_some(i))
}

pub fn append_injection_anthropic(body: &mut Map<String, Value>, text: &str) {
    if text.trim().is_empty() {
        return;
    }
    let messages = body.entry("messages").or_insert_with(|| json!([]));
    let Some(arr) = messages.as_array_mut() else {
        return;
    };
    let idx = last_user_index(arr).unwrap_or_else(|| {
        arr.push(json!({"role": "user", "content": ""}));
        arr.len() - 1
    });
    let msg = &mut arr[idx];
    let content = msg.get_mut("content");
    match content {
        Some(Value::String(s)) => {
            if !s.ends_with('\n') && !s.is_empty() {
                s.push('\n');
            }
            s.push_str(text);
        }
        Some(Value::Array(blocks)) => {
            blocks.push(json!({"type": "text", "text": text}));
        }
        _ => {
            msg["content"] = json!([{"type": "text", "text": text}]);
        }
    }
}

fn last_user_input_index(input: &[Value]) -> Option<usize> {
    input.iter().enumerate().rev().find_map(|(i, item)| {
        let is_user = item.get("type").and_then(Value::as_str) == Some("message")
            && item.get("role").and_then(Value::as_str) == Some("user");
        is_user.then_some(i)
    })
}

pub fn append_injection_openai_input(body: &mut Map<String, Value>, text: &str) {
    if text.trim().is_empty() {
        return;
    }
    let input = body.entry("input").or_insert_with(|| json!([]));
    let Some(arr) = input.as_array_mut() else {
        return;
    };
    let idx = last_user_input_index(arr).unwrap_or_else(|| {
        arr.push(json!({
            "type": "message",
            "role": "user",
            "content": [{"type": "input_text", "text": text}],
        }));
        arr.len() - 1
    });
    let msg = &mut arr[idx];
    let content = msg.get_mut("content");
    match content {
        Some(Value::Array(blocks)) => {
            blocks.push(json!({"type": "input_text", "text": text}));
        }
        _ => {
            msg["content"] = json!([{"type": "input_text", "text": text}]);
        }
    }
}
