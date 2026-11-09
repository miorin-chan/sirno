---
desc: The Git revision that Tide compares the lake against, resolved when a report runs.
name: Anchor
category:
  - implemented
  - concept
belongs:
  - lake-review
prerequisite:
  - lake
  - project-config
refines:
  - versioning
---

Anchor is the baseline revision of a Sirno Lake review.
It names the Git commit whose *lake* Tide compares against the waterline,
the current *lake* on disk.

Sirno resolves Anchor each time a report runs and stores nothing.
Git owns history, branching, restore, retention, and destructive history operations,
so a rebase, squash, or garbage collection cannot leave Anchor dangling.

## Resolution

Anchor resolves in this order:

| Source | Anchor |
|---|---|
| `--since REV` | The commit `REV` names. |
| Default branch | The merge-base of `HEAD` and `origin/HEAD`. |
| No default branch | `HEAD`. |
| No commit yet | An empty *lake*, so every *entry* is added. |

The merge-base default covers a whole branch together with uncommitted work.
On the default branch itself, it covers unpushed commits and uncommitted work.

## Reading The Anchor Lake

Sirno reads the configured *lake* path from the Anchor commit
and parses it the way it parses the waterline,
with the meta registry discovered at that commit.
Generated footer regions are stripped from both sides before comparison.
An Anchor *lake* that does not parse is a command error,
and a different `--since` revision is the repair.

The Anchor *lake* is never written back to the repository.
Upstream pins and *misty lake* manifests keep their own stored states,
because Git cannot supply them.

## Related Design Entries

- *Tide* defines how Anchor differences become review work.
- *Versioning* defines the boundary between Git history and Sirno review.
- *Upstream File* defines upstream dependency pins.
