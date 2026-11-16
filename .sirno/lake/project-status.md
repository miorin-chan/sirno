---
desc: The operational health dashboard for summarizing current Sirno project state.
name: Project Status
category:
  - concept
belongs:
  - project-config
prerequisite:
  - project-config
  - cli-interface
  - mcp-interface
  - lake
  - mist
---

`sirno status` (and MCP `sirno_status`) summarizes the configured project as a read-only dashboard:
config path, reservoir path, entry count, structural relation count,
selected-mode lake check, and default mist projection state.

Status inspects only the working tree; Tide (`sirno tide status`) is separate because it reads Git.
Both CLI and MCP accept `show: summary | normal | full` (`summary` by default)
and `mode: edit | review` (`review` by default).
Summary returns `ok`, paths, counts, blocker counts, and a concise message;
normal adds check policy and default mist status;
full adds structural link policy and selected-mode check output.

Failed lake checks include diagnostics at every detail level so a failing status always explains itself.
CLI human output prints check diagnostics unless `--quiet` is set,
always retains overall blocker counts, and appends a concrete next-step suggestion when blocked.
