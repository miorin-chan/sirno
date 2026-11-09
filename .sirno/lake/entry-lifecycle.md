---
desc: The state model for one lake entry file.
name: Entry Lifecycle
category:
  - concept
belongs:
  - entry
prerequisite:
  - entry
  - anchor
---

An *entry lifecycle* describes how one lake Markdown *entry* moves through the editable lake.
The waterline is the current lake.
Anchor is the Git revision used for comparison.

The lifecycle has stored states and check gates.
Stored states are visible from files and metadata.
Check gates are predicates that commands require before they continue.
`sirno status`, `sirno query`, `sirno rg`, and `sirno witness`
observe entries without changing their lifecycle state.

## Creation And Editing

Creation and ordinary editing are lake operations.
They create or change the working file before a commit accepts the result.

```mermaid
stateDiagram-v2
    [*] --> absent

    absent --> working: new / init / manual file
    working --> absent: delete file
```

## Review And Anchor

Review moves a valid working file set into the reviewed state.
A new Anchor that contains the reviewed *entry* makes it aligned.
The reviewed state is a command gate,
not a flag stored on the entry file.

```mermaid
stateDiagram-v2
    working --> reviewed: check succeeds
    reviewed --> aligned: anchor moves past the change
    reviewed --> working: edit again

    aligned --> working: edit / rename
    aligned --> absent: delete file
```

## State Definitions

`absent` means no managed Markdown file exists for the *entry address* in the waterline.
`sirno new`, `sirno init`, `sirno lake init`, or manual file creation can create the file.

`working` means the waterline file exists and may differ from Anchor.
It is the normal editing state.
Direct Markdown edits, generated-link rendering, metadata updates, and renames keep the file
in working state.
A rename changes the *entry address*.
For Tide, the old path and new path are different *entries*.

`reviewed` means the working file set passed review-mode checks.
It is a gate, not a stored state.
A later edit, stale generated footer, bad structural reference, bad witness reference, parse error,
or unsupported lake file can remove this gate.

`aligned` means the canonical waterline *entry* matches the *entry* at Anchor.
Generated-link regions are lake projections and are ignored by the comparison.
An aligned entry can still be writable.
Editing it moves it back to working state.
By default, Anchor moves when the default branch absorbs a commit,
so a merged change becomes aligned.

Glacier entries move through the same states,
but only crystallization writes them.
Ordinary entry commands refuse to change a glacier entry.

## Projections And Frame Commands

`sirno mist render` changes only Sirno-owned generated footer regions in a misty lake.
`sirno render` is shorthand for the default or active mist render.
Those regions help readers navigate,
but Tide ignores them.
Authored prose and metadata are the accepted entry content.

`sirno status`, `sirno query`, `sirno rg`, and `sirno witness`
do not move an entry between lifecycle states.
They read the lake, report structure, or inspect configured repository evidence.

Frame commands affect the context around entries.
`sirno init` prompts for lake and packaged skill wrapper setup.
`sirno init --all` creates those parts together without prompts.
`sirno lake move PATH` moves the lake path.
They do not change one entry file's lifecycle state by themselves.
`sirno move entry OLD_ENTRY_ADDRESS NEW_ENTRY_ADDRESS`
follows the same lifecycle behavior as `sirno entry move`.
