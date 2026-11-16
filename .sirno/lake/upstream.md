---
name: Upstream
desc: The subsystem for Git-backed upstream lakes, lockfile pins, and crystallized glaciers.
category:
  - concept
belongs:
  - lake
prerequisite:
  - project-config
  - lake-namespace
---

Upstream declares Git-backed Sirno projects, pins them to exact Git commits,
and crystallizes their entries into glaciers in the current lake.

## Declarations and Cache

`Sirno.toml` declares each upstream under `[upstreams.<domain>]`:
an explicit local domain atom, a Git source, one ref selector (`branch`, `tag`, or `rev`),
an optional project root (`.` by default), an optional manifest path (`Sirno.toml` by default),
and an optional upstream mist name.
Local repository sources are read from committed Git objects, ignoring dirty worktree state.

Upstream fetches share bare Git mirrors under `~/.sirno`.
Sirno passes `safe.bareRepository=all` to Git on mirror reads
so operations succeed regardless of host `safe.bareRepository` defaults.

## Lockfile Pins (`.sirno/upstream.toml`)

`.sirno/upstream.toml` tracks crystallized upstream pins under `.sirno/` when pins exist.
Each `[upstreams.<domain>]` table records the configured source, project root, manifest path,
optional mist name, resolved lake path, and exact crystallized `commit` SHA.
Branch and tag upstreams stay pinned to that commit until explicit `upstream update`.
Sirno writes the lockfile atomically through a sibling temporary file.

## Crystallization and Glaciers

Crystallization reads the pinned upstream commit, applies the optional upstream mist filter
(always retaining intrinsic and structural metadata definitions needed by selected entries),
strips generated footers, and writes entries into `lake/<domain>/...` as `<domain>.<entry>`
with artifacts under `.artifacts/<domain>.<entry>/...`.
Upstream metadata field definitions and internal structural targets rebase through `<domain>.`.

A domain becomes a *glacier* once `.sirno/upstream.toml` records its pin.
Project-owned local lakelet files block initial crystallization into the same domain.
Glacier entries parse with the metadata registry discovered inside their own domain,
and ordinary entry and artifact mutation commands refuse to modify glacier content.
`sirno upstream add` declares and crystallizes an upstream in one step,
`sirno upstream crystallize` materializes declared upstreams (`--locked` restricts to existing pins
and cached mirrors), `sirno upstream update` refreshes pins and glaciers,
`sirno upstream remove` deletes a declaration and its glacier,
and `sirno upstream status` reports missing caches, missing glaciers, and glacier file drift.
