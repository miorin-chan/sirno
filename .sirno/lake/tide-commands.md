---
name: Tide Commands
desc: The command and MCP tool that report Tide review entries.
category:
  - concept
belongs:
  - tide
prerequisite:
  - project-config
refines:
  - command-families
---

Tide commands report the entries worth reviewing after structural changes.
They are read-only.

`sirno tide status` reports entry addresses worth reviewing,
grouped by review entry in one table.
The reason column lists the ripple entry whose change produced the workitem.
It prints a one-sentence summary after the table.

`sirno tide status --by wave` groups the same output by wave.
`sirno tide status --by entry` selects the default review-entry grouping explicitly.
`sirno tide status --show full` reports every workitem with its field, direction, and sources.
`sirno tide status -o, --format` selects `human` or `json` output.
The command exits successfully whenever the report is derived,
because Tide suggests review rather than blocking work.

The MCP tool `sirno_tide_status` returns review entry addresses by default.
Its `show` argument selects `review` or `full`.
