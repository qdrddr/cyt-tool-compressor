//! User-turn injection and MCP tool stubs.

mod append;
mod format;
mod stubs;

pub use append::{append_injection_anthropic, append_injection_openai_input};
pub use format::format_agent_tools;
pub use stubs::{
    anthropic_root_tools_with_mcp_stubs, flatten_openai_tools_for_pruning, mcp_tools_from_pruned,
    openai_append_mcp_stubs, openai_tools_keep_system_only, rebuild_openai_tools_with_pruned,
};
