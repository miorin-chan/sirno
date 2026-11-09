---
desc: The proposed baseline model that compares the lake against a Git revision chosen at read time.
name: Revision Baseline
category:
  - concept
  - proposal
belongs:
  - lake-review
prerequisite:
  - anchor
  - anchor-file
  - anchor-commands
  - versioning
  - control-files
  - ripple
  - tide
  - tide-commands
  - entry-lifecycle
  - project-status-commands
  - repository-verification
  - finalization-discipline
  - observer
  - core-primitives
---

*Revision baseline* is a proposal to compare the *lake* against a Git revision
chosen when a report runs.
Sirno stores no baseline of its own.
The proposal replaces Anchor and `.sirno/anchor.toml`.

## Motivation

Anchor stores accepted fingerprints so that Tide has a fixed state to compare against.
Since Tide became advisory, the finalizer updates Anchor on every commit.
Each of the last 30 commits in this repository changes `.sirno/anchor.toml`.
Anchor therefore mirrors the *lake* at `HEAD`, which Git already stores.

The status blocker for Anchor ripples checks only that someone ran `sirno anchor update`.
That makes it a one-bit acknowledgment, the kind of review bookkeeping Tide no longer keeps.
Anchor also resets at every acceptance,
so no report shows the review surface of a whole branch.

## Baseline Selection

`sirno tide status --since REV` compares the waterline against the *lake* at `REV`.
The default `REV` is the merge-base of `HEAD` and the project's default branch,
so the report covers the whole branch together with uncommitted work.
When no default branch resolves, the default is `HEAD`.

The waterline is the *lake* directory as it is on disk,
including uncommitted and untracked *entries*.

## Comparison

Sirno reads the *lake* at `REV` from Git
and parses it with the meta registry recorded at that revision.
A *ripple* is an *entry* whose canonical form differs between the two parses.
Canonical comparison keeps formatting-only edits out of the report, as fingerprints do today.
*Entry artifacts* compare by content between the same two states.
Sirno writes nothing from the comparison.

Evidence uses the same comparison.
Sirno scans *witness* blocks at `REV` and in the working tree,
and an *entry* whose blocks differ is an evidence ripple.
This replaces the evidence fingerprint in *observer*.

Rebase, squash, and garbage collection cannot leave a dangling reference,
because Sirno resolves the revision at read time and never stores it.

## What Changes

| Current | Becomes |
|---|---|
| `.sirno/anchor.toml` and its merge driver | Removed. |
| `sirno anchor update` and `sirno_anchor_update` | Removed. |
| Anchor ripples in project status | Removed; status blocks only on checks and mist state. |
| The Anchor step in the finalizer | Removed; the commit accepts the *lake*. |
| The `aligned` state in *entry lifecycle* | An *entry* unchanged since the baseline revision. |
| The evidence fingerprint in *observer* | Evidence ripples computed at read time. |
| The `accept` boundary and `unaccepted` rule in *core primitives* | Removed; a commit moves the baseline. |

Two stored states remain, because Git cannot supply them:

- Upstream pins keep Git commit ids, because reproducing an upstream *lake* needs an exact commit.
- *Misty lake* manifests keep content hashes,
  because Git does not track the projection and intake needs conflict detection.

## Costs

- Tide requires a Git repository.
  Sirno already runs Git for upstream *lakes*.
- A shallow checkout lacks the merge-base.
  A Tide report in CI needs `fetch-depth: 0` or an explicit fetch of the base branch.
  Project status needs neither.
- Committing a *lake* change accepts it.
  No separate accepted state exists between edit and commit.
- Each report parses the *lake* at `REV` with its own meta registry.

## Open Design Space

Each question has more than one defensible answer.
The options are candidates, not a ranking.

- How does Sirno resolve the default branch?
  - From `origin/HEAD`.
  - From a field in `Sirno.toml`.
  - Both, with the field taking precedence.
- Does project status include a Tide summary against the default baseline?
  - Yes, as advice.
  - No, so Tide stays a separate command.
- How does Sirno read the old revision?
  - The `git` command, as upstream already does.
  - A Git library.

## Self-Application

This *entry* is transitional.
It amends `anchor`, `anchor-file`, `anchor-commands`, `versioning`, `control-files`, `ripple`, `tide`,
`tide-commands`, `entry-lifecycle`, `project-status-commands`, `repository-verification`,
and `finalization-discipline`,
and it changes the `observer` and `core-primitives` proposals.
It lists them as prerequisites,
so a change to any of them puts this *entry* in the Tide report.
It should leave the *lake* once its design lands in the *entries* it amends.
