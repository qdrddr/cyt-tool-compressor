#[must_use]
pub fn format_search_query(user_query: &str, assistant_message: Option<&str>) -> String {
    let base = format!("User_Asks: {user_query}");
    match assistant_message.filter(|s| !s.trim().is_empty()) {
        Some(reply) => format!("{base}; Assistant_Says: {reply}"),
        None => base,
    }
}
