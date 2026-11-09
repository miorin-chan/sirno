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
It first prints the resolved *Anchor* commit and how it was chosen.
The reason column lists the ripple entry whose change produced the workitem.
It prints a one-sentence summary after the table.

`sirno tide status --since REV` compares against the commit `REV` names instead of the default Anchor.
`sirno tide status --by wave` groups the same output by wave.
`sirno tide status --by entry` selects the default review-entry grouping explicitly.
`sirno tide status --show full` reports every workitem with its field, direction, and sources.
`sirno tide status -o, --format` selects `human` or `json` output.
JSON output is one object with the Anchor, the review entries, and, in full mode, every workitem.
The command exits successfully whenever the report is derived,
because Tide suggests review rather than blocking work.
It fails when the project is outside a Git repository or the Anchor *lake* does not parse.

The MCP tool `sirno_tide_status` returns the same object as JSON output.
Its `show` argument selects `review` or `full`,
and its optional `since` argument names the Anchor revision.
