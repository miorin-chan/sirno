---
name: Project Self-Application
desc: The use of Sirno's own model to describe Sirno itself.
category:
  - concept
belongs:
  - sirno
prerequisite:
  - sirno
---

Sirno describes its own design through its own model.

This repository is a Sirno-managed project whose design subject is Sirno itself.
That creates a recursive reading:
Sirno is the tool being described,
and Sirno is also the tool used to organize the description.

The *lake* makes Sirno's design addressable in small *entries*.
A materialized introduction *entry* gives the *lake* a first narrative route.
A materialized methodology *entry* gives the *lake* a working guide.
Tide reports the review neighborhood of each change since Anchor.
Repository artifacts can witness *entries* through `mosaika`.

This self-application exercises the design under its own constraints.
When implementation work changes the model,
that change can be internalized into the *lake* before any narrative route is revised.

The *lake* should name the objects the project expects future work to cite:
*forms*, *entries*, *structural links*, *transforms*, metadata,
checks, *generated footers*, *witnesses*, the *reservoir*, and control files.
Those names become the handles used by code work, documentation work, and review.

Sirno does not just document the project;
it lets the project document its own documentation method.

Repository *witnesses* make self-application stronger.
When code actualizes *entry* parsing, *generated footer* handling, or *structural checks*,
that code can be placed inside a *witness* block for the relevant *entry address*.
Then Sirno can answer both sides of a design question:
what does this *entry* mean,
and where is it witnessed?

Continuous integration verifies this repository on each push and pull request:
Rust formatting, unit tests, strict Clippy, default mist rendering,
clean `sirno status --mode review`, and a clean tracked Git worktree.

The reader-facing speaking positions and italics convention live in `perspective-and-terms`.
