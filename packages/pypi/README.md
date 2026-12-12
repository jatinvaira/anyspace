# anyspace-cli

**Local-first, bring-your-own-server remote workspace controller for Windows and Linux.**

- Website: [anyspace.vaira.cc](https://anyspace.vaira.cc)
- Repository: [github.com/jatinvaira/anyspace](https://github.com/jatinvaira/anyspace)

## Install

```bash
pip install anyspace-cli
# or
pipx install anyspace-cli
# or
uvx --from anyspace-cli anyspace
```

## Usage

```bash
# Start the local control agent on 127.0.0.1:9477
anyspace

# Run preflight diagnostics for a workspace
anyspace diagnose <workspace-name>

# Run in MCP stdio mode for AI coding assistants
anyspace mcp-stdio
```
