---
desc: The operation that materializes upstream lakes as glaciers.
name: Crystallization
category:
  - concept
belongs:
  - upstream
prerequisite:
  - upstream-lake
  - upstream-file
---

*Crystallization* materializes declared upstream lakes into glaciers in the current lake.

For each selected upstream,
Sirno resolves the locked Git commit,
reads the upstream project manifest,
resolves that manifest's configured lake,
and writes its entries as a glacier under the declared domain.
For example, upstream entry `design` under domain `core` becomes `core.design`
and is written to `lake/core/design.md`.

Glacier artifacts are written under `.artifacts/<domain>.<entry-address>/...`.
Intrinsic and structural metadata fields from the upstream lake are rebased through the glacier domain.
For example,
upstream field `name` becomes `core.name` when the upstream is crystallized under `core`.
Structural metadata targets inside the upstream lake are rebased through the glacier domain.
Generated footer regions are stripped during import
and regenerated for the current lake view.
Unknown leading-dot roots stay reserved and are not imported as entry domains.
The glacier domain must be empty or already owned by crystallization.
A domain becomes owned once `.sirno/upstream.toml` records its crystallized pin.
Project-owned local lakelet files block the first crystallization into the same domain.

Crystallization is the only writer of glacier content.
Glacier entries carry no ownership marker;
the recorded pin is the ownership record.
