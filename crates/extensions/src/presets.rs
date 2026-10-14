use std::fs;
use std::path::Path;

pub fn write_cursor_preset(dir: &Path, command: &str) -> std::io::Result<()> {
    let content = format!(
        r#"{{
  "mcpServers": {{
    "anyspace": {{
      "command": "{command}",
      "args": ["mcp-stdio"]
    }}
  }}
}}"#,
        command = command
    );
    fs::write(dir.join("cursor-mcp.json"), content)
}

pub fn write_claude_preset(dir: &Path, command: &str) -> std::io::Result<()> {
    let content = format!(
        r#"{{
  "mcpServers": {{
    "anyspace": {{
      "command": "{command}",
      "args": ["mcp-stdio"]
    }}
  }}
}}"#,
        command = command
    );
    fs::write(dir.join("claude-mcp.json"), content)
}

pub fn write_antigravity_preset(dir: &Path, command: &str) -> std::io::Result<()> {
    let content = format!(
        r#"{{
  "anyspace": {{
    "transport": "stdio",
    "command": "{command}",
    "args": ["mcp-stdio"]
  }}
}}"#,
        command = command
    );
    fs::write(dir.join("antigravity-anyspace.json"), content)
}
