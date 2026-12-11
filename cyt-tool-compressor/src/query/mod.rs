//! Message cleaning and search-query extraction (CYT proxy parity).

mod clean;
mod search_query;

pub use clean::{clean_messages, extract_last_assistant_message, extract_user_query};
pub use search_query::format_search_query;
