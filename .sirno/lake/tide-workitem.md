---
name: Tide Workitem
desc: One entry the Tide report suggests reviewing after a change.
category:
  - concept
  - implemented
belongs:
  - tide
prerequisite:
  - tide
---

A *tide workitem* is one dependency review suggestion.
Its identity is the tuple `(ripple, field, direction, neighbor)`.
Sirno does not create a separate workitem id.

`ripple` names the changed *entry* that produced the workitem.
`field` names the structural link relation.
`direction` is `to`, `from`, or `clique`.
`neighbor` names the *entry* worth reviewing.

The same tuple can be produced through the waterline, Anchor, or both.
Full status output shows one workitem with its source list,
such as `lake`, `anchor`, or both.
The source list explains why the workitem exists without changing its identity.

Entry addresses and link relation names cannot contain commas,
so text output renders a workitem as `ripple,field,direction,neighbor` without ambiguity.
