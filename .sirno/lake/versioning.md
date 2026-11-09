---
desc: Git history as the only version store for Sirno Lake changes.
name: Versioning
category:
  - concept
  - implemented
belongs:
  - lake-review
  - anchor
prerequisite:
  - reservoir
  - anchor
---

Sirno delegates every version of the *lake* to Git.
Git stores commits, branches, rebases, restores, retention, and destructive history operations.
Committing a *lake* change is the act that accepts it.

The reservoir is the canonical working form.
Git tracks `.sirno/lake`, Sirno control files, and shared mist specs.
Git does not track misty-lake workspace files.
Sirno guards commits by rejecting staged misty-lake paths
and points the user toward explicit mist intake.

A version of Sirno design is therefore a Git commit that contains:

- `Sirno.toml`;
- `.sirno/lake`, including entry artifacts under `.artifacts`;
- shared mist specs;
- optional `.sirno/upstream.toml` dependency pins.

To inspect or restore an old design state,
use Git to read or check out the commit that contains it.

Tide compares the waterline against *Anchor*, a Git revision resolved when the report runs.
A ripple is an entry-level delta between the *lake* at Anchor and the waterline.

Sirno-owned control files must remain valid TOML across Git operations.
The `control-files` entry defines merge-driver policy for those files.
