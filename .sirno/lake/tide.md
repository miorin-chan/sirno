---
name: Tide
desc: The read-only review report that lists entries near each change since Anchor.
category:
  - concept
  - implemented
belongs:
  - lake-review
  - anchor
prerequisite:
  - anchor
  - ripple
  - structural-edge-policy
refines:
  - versioning
---

Tide is the dependency-review report of an anchored *lake*.
It compares the *waterline*, the current *lake*, against Anchor, the accepted baseline,
and lists the neighboring *entries* a reviewer should read before accepting the change.
It is a local refinement of *versioning*,
parallel to Anchor.

Every changed *entry* is a *ripple*.
Each *ripple* produces one *wave* of *tide workitems*
through the structural relation entries' tide policies.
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
Tide never blocks project status or `sirno anchor update`.
Anchor update accepts the waterline,
and the next report starts from the new baseline.

Tide stays advisory because the obligation it could enforce does not scale.
One edit to a well-linked *entry* lists tens of neighbors,
and a gate that asks for each one to be acknowledged
turns review into bookkeeping instead of reading.
Checks enforce structure;
people and agents decide which neighbors still hold.

## Related Design Entries

Tide is the subsystem boundary.
These related entries are the review route through the local mechanics:

- *Ripple* defines entry-level lake deltas.
- *Tide Workitem* defines the review suggestion tuple.
- *Structural Link Policy* defines which edges produce workitems.
- *Tide Commands* defines CLI and MCP command spelling and behavior.

The *repository witnesses* for this entry should show command dispatch
and workitem derivation from structural relation policy.
