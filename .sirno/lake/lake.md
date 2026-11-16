---
name: Sirno Lake
desc: The configured directory of compact named design entries.
category:
  - concept
belongs:
  - form
prerequisite:
  - form
---

The Sirno Lake is the configured set of Markdown *entries*.
It is the `lake` form in a Sirno-managed project:
canonical, addressable design knowledge that repository material can actualize or witness.

The tracked reservoir directory stores authored lake content.
Its default path is `.sirno/lake` next to `Sirno.toml`.
It holds the tracked Markdown *entries* and lake-owned *entry artifacts*
that Tide, query, upstream crystallization, and Git treat as canonical.
A *mist* selects entries from that reservoir and renders them into a *misty lake* workspace
for local reading, generated navigation, and editing.
Intake writes accepted mist ripples back into the reservoir before a commit accepts them.

The *lake* is a human-readable intermediate representation:
text first, structured enough for tools,
and compact enough for humans and agents to inspect locally.
Git versions the reservoir and Sirno control files,
and Tide compares the lake against Anchor, a Git revision.

Each *entry* has enough prose to be useful on its own,
while participating in a small explicit graph through metadata:
classification, belonging, prerequisites, refinement, and *witnesses*.

Read these entries when changing the lake model:

| Area | Entry | Local claim |
|---|---|---|
| entry shape | `entry` | Markdown files, metadata, prose, and addressable design objects. |
| projection | `misty-lake` | Selection, rendered workspaces, generated navigation, and intake. |
| namespaces | `lake-namespace` | Domain prefixes, folder-backed lakelets, and domain ownership. |
| upstreams | `upstream` | Git-backed upstream declarations, lockfile pins, and glaciers. |
| status | `project-status` | Project health dashboard across lake checks and mist state. |
| review | `structural-check` | Structural validation, footer freshness, and witness checks. |
| history | `tide` | Anchor baselines and dependency review reports. |

`sirno lake init` creates `Sirno.toml` and the default seed entries.
`sirno lake move PATH` updates `[lake].path` and moves the reservoir directory,
creating missing destination parents, refusing existing destinations,
and staging moves into nested subdirectories through a sibling temporary directory.

`[lake].ignore` lists paths relative to the reservoir root that Sirno skips,
covering each path and its descendants so adjacent tool state such as `.obsidian`
stays outside the parsed *entry* set.

The *lake* should avoid becoming either a glossary or a backlog.
An *entry* should name durable project knowledge:
why a commitment exists,
how it connects to broader design,
and where implementation evidence should be found when that evidence exists.

The *repository witnesses* for this entry show the entry directory root,
check settings, report shape, and write path that treat the reservoir as parsed lake storage.
