---
id: workspace-config-default-instance
kind: doc
target_file: src/workspace_config.rs
line_hint: 38
author: 
created: 
title: "DEFAULT_INSTANCE"
tags: []
signature: "pub const DEFAULT_INSTANCE : & str = \"default\""
---

The instance whose name belongs in a project's `.mcp.json`.

Any other instance is somebody's second IDE or a test run, and a project file
is not theirs to claim.

**What happened without this** (09/12/2026, measured on this repository): an
IDE started as `CRAWRAD_INSTANCE=claude-dbg` opened the project and rewrote
`<project>/.mcp.json` to point at itself. The owner's own editor talks to the
`default` instance, so his MCP stopped connecting, with

```text
CrawRAD IDE is not running or MCP server is unavailable for instance '…'
```

and his client redacted the instance name, so the screen said nothing about
the cause. The file is gitignored as well, so it did not show up in
`git status`. A bridge spawned by hand with `--instance default` answered
perfectly the whole time: the server was never the problem.

A second IDE is still reachable. `CRAWRAD_INSTANCE` points the BRIDGE
wherever it is wanted, on the side where it costs nobody else anything.

# Examples

```rust
use crawrad_mcp::workspace_config::DEFAULT_INSTANCE;

// The one name a project file may carry.
assert_eq!(DEFAULT_INSTANCE, "default");
```
