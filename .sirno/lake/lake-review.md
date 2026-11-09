---
desc: The review neighborhood for lake checks, baselines, and review reports.
name: Lake Review
category:
  - concept
belongs:
  - lake
prerequisite:
  - lake
  - structural-check
  - anchor
---

Lake review is the review neighborhood for treating a reservoir waterline as coherent.

It gathers the entries that decide whether the lake is ready to commit:
`structural-check` validates entry shape and structural references,
`anchor` names the Git revision a review compares against,
`tide` lists the entries near each ripple since that revision,
and `versioning` explains how Git versions the lake.

The review neighborhood owns the route through checks and baselines.
It does not replace the local contracts of Anchor, Tide, or structural validation.
Each leaf entry still owns its own command behavior, file shape, and repository witnesses.

Review these entries together when a change affects lake acceptance, generated-footer freshness,
witness checking, Tide workitems, or baseline update discipline.
