//! Thin MCP adapter and client config presets.

mod mcp;
mod presets;
mod skills;

pub use mcp::McpAdapter;
pub use presets::{write_antigravity_preset, write_claude_preset, write_cursor_preset};
pub use skills::list_skills;
