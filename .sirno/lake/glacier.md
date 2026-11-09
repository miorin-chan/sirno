---
desc: A lakelet owned by crystallization and formed from an upstream lake.
name: Glacier
category:
  - concept
belongs:
  - lake-composition
  - lake-namespace
  - upstream
prerequisite:
  - upstream-lake
  - lakelet
  - crystallization
  - upstream-file
---

A *glacier* is a lakelet owned by crystallization and formed from an upstream lake.

A glacier occupies the declared glacier domain in the current lake.
That domain supplies the rebased entry-address prefix for imported upstream entries.

A domain becomes a glacier when `.sirno/upstream.toml` records its crystallized pin.
Crystallization owns adding, replacing, and removing glacier content.

Glacier entries parse with the meta registry discovered inside their domain.
Ordinary entry commands refuse to rename or write glacier entries
and refuse to change their artifacts.
`sirno upstream status` reports glacier drift when the files diverge from the pinned upstream.
Project-owned lakelet files block the first crystallization into a glacier domain.

The *repository witnesses* for this entry should show glacier replacement,
domain-scoped registry selection,
and the ownership guard that ordinary entry writes pass through.
