---
name: Tide
desc: The read-only review report that lists entries near each change since Anchor.
category:
  - concept
belongs:
  - lake
  - anchor
prerequisite:
  - anchor
  - ripple
  - structural-edge-policy
refines:
  - versioning
---

Tide is the dependency-review report of a *lake* change.
It compares the *waterline*, the current *lake*, against *Anchor*, a Git revision,
and lists the neighboring *entries* a reviewer should read before committing the change.
It is a local refinement of *versioning*.

Every changed *entry* is a *ripple*.
Each *ripple* produces one *wave* of *tide workitems*
through the structural relation entries' tide policies.
A *tide workitem* is identified by the tuple `(ripple, field, direction, neighbor)`
with no separate workitem id,
and carries the source list (`lake`, `anchor`, or both) that produced it.
The *tide* is the union of all workitems across every *wave*.

```mermaid
flowchart LR
    waterline([waterline])
    anchor([anchor])
    ripple([ripple])
    wave([wave])
    tide([tide])
    waterline --> ripple
    anchor --> ripple
    ripple --> wave --> tide
```

Tide is advisory.
Sirno derives the report on demand and stores nothing.
A reviewer reads the listed *entries* with judgment
and fixes the ones the change made stale.
Tide never blocks project status or a commit.
By default, Anchor is the merge-base with the default branch,
so the report covers every change a branch would merge.

Tide stays advisory because the obligation it could enforce does not scale.
One edit to a well-linked *entry* lists tens of neighbors,
and a gate that asks for each one to be acknowledged
turns review into bookkeeping instead of reading.
Checks enforce structure;
people and agents decide which neighbors still hold.

`sirno tide status` (and MCP `sirno_tide_status`) prints the resolved Anchor commit first,
groups review entries by `--by entry` (default) or `--by wave`,
accepts `--show review | full` and `--since REV`,
and exits zero whenever the report is derived.

## Related Design Entries

Tide is the subsystem boundary:

- *Ripple* defines entry-level lake deltas.
- *Structural Link Policy* defines which edges produce workitems.

The *repository witnesses* for this entry should show command dispatch
and workitem derivation from structural relation policy.
