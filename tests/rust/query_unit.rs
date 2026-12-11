use cyt_tool_compressor::query::{clean_messages, extract_user_query, format_search_query};
use serde_json::json;

#[test]
fn clean_messages_drops_system_reminder() {
    let messages = vec![json!({
        "role": "user",
        "content": [
            {"type": "text", "text": "<system-reminder>\nnoise\n</system-reminder>"},
            {"type": "text", "text": "real task"},
            {"type": "redacted_thinking", "data": "x"},
        ],
    })];
    let cleaned = clean_messages(&messages);
    assert_eq!(cleaned.len(), 1);
    assert_eq!(cleaned[0]["content"], "real task");
}

#[test]
fn extract_user_query_skips_malformed_retry() {
    let messages = vec![
        json!({"role": "user", "content": [{"type": "text", "text": "update src/file.py"}]}),
        json!({
            "role": "user",
            "content": [{
                "type": "text",
                "text": "Your tool call was malformed and could not be parsed. Please retry.",
            }],
        }),
    ];
    let cleaned = clean_messages(&messages);
    assert_eq!(
        extract_user_query(&cleaned).as_deref(),
        Some("update src/file.py")
    );
}

#[test]
fn format_search_query_includes_assistant() {
    let q = format_search_query("find cats", Some("I will search"));
    assert!(q.contains("User_Asks"));
    assert!(q.contains("find cats"));
}
