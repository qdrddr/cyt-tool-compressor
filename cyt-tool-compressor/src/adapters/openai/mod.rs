pub mod completions;
pub mod responses;

pub use crate::inject::{
    flatten_openai_tools_for_pruning, mcp_tools_from_pruned, openai_append_mcp_stubs,
    openai_tools_keep_system_only, rebuild_openai_tools_with_pruned,
};
