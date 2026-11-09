---
desc: The proposed model that reports entry changes through Tide and entry state through checks.
name: Observer
category:
  - concept
  - proposal
belongs:
  - lake-review
prerequisite:
  - anchor-file
  - ripple
  - tide
  - structural-check
  - category
  - witness
  - diagnostics
---

An *observer* is a rule that reads *lake* or *repository* state and reports about *entries*.
This proposal gives every observer one of two channels, chosen by what it reads:

| Channel | Reads | Reports | Blocks | Home |
|---|---|---|---|---|
| Change observation | Anchor and the waterline | *Entries* to review | Never | *Tide* |
| State observation | The waterline and the *repository* | *Diagnostics* | Review mode | *Structural checks* |

A change asks a reader whether a claim still holds, so its report is advice.
A state fact is something Sirno can see, so its diagnostic follows the check boundary.
Neither channel stores findings, acknowledgments, or waivers.
An edit clears a diagnostic,
and Anchor update starts the next Tide report from the accepted waterline.
*Tide* explains why a stored review obligation does not scale.

## Change Observation

*Tide* is the change channel.
Each relation entry is a change observer:
its `meta.ripple` lists choose which neighbors of a *ripple* Tide lists.

This proposal adds evidence as a second change source.
Anchor stores an evidence fingerprint for each *entry* that *witness* blocks name.
The fingerprint hashes every *witness* block for that *entry*,
ordered by file path and position,
over each path and block body with normalized line endings.
It sits beside `artifact_fingerprint` in the entry record:

```toml
[entries.tide]
fingerprint = "sha256:..."
evidence_fingerprint = "sha256:..."
```

An *evidence ripple* exists when that fingerprint differs between Anchor and the waterline.
Evidence reaches the report in both *transform* directions:

| Direction | Cause | Tide lists |
|---|---|---|
| Internalize | An evidence ripple | The *entry* itself, because the code behind its claim moved. |
| Actualize | An entry ripple | The changed *entry*'s current *witness* locations. |

Evidence ripples do not propagate along relation edges.
*Tide workitems* keep the tuple `(ripple, field, direction, neighbor)`,
so every listed subject stays an *entry*.

## State Observation

*Structural checks* are the state channel.
State observers report *diagnostics* with stable codes.
A diagnostic is a warning in edit mode and an error in review mode,
unless its code is fixed as a warning in both modes.

Built-in state observers always run:

- **Well-formedness.**
  Parsing, *entry addresses*, and metadata shape.
  A failure stops observation, because no observer can read a malformed *lake*.
- **Structure.**
  Structural link targets, relation and intrinsic field names, and category markers.
- **Witness integrity.**
  *Witness* blocks that name missing *entries*, and unmatched delimiters.
- **Grounding.**
  An *entry* with no ground gets a retirement diagnostic.
  *Entry retirement* defines grounds.

Declared state observers are category rules.
A category *entry* lists rules its members must satisfy in `meta.check`:

```yaml
# implemented.md
meta.check: ["witnessed"]
```

```yaml
# proposal.md
meta.check: ["unwitnessed"]
```

| Rule | A member satisfies it when |
|---|---|
| `witnessed` | At least one *witness* block names it. |
| `unwitnessed` | No *witness* block names it. |

A member that breaks a rule gets a diagnostic naming the category and the rule.
`meta.check` is valid only on *entries* categorized by `category`.
The rule set grows only when a project rule needs another rule.

Category rules mirror relation policy:
the *entry* that defines a term owns the rules about that term.
Lifecycle vocabulary such as `proposal` and `implemented` stays project-defined.
Changing a rule is an edit to one *entry*,
so Tide lists the rule's neighbors like any other *ripple*.

## Open Design Space

Each question has more than one defensible answer.
The options are candidates, not a ranking.

- How does Tide present evidence ripples?
  - A separate list of *entries* whose evidence changed.
  - Merged with entry ripples, marked by cause.
- Do category rules apply to glacier *entries*?
  - Yes, like every other check.
  - As warnings only, because the upstream *lake* owns those *entries*.
- Which rules may `meta.check` name beyond `witnessed` and `unwitnessed`?
  - None until a project rule needs one.
  - Structural rules, such as requiring a `belongs` target.

## Self-Application

This *entry* is transitional.
It amends `anchor-file`, `ripple`, `tide`, `structural-check`, and `category`,
and it builds on `witness` and `diagnostics`.
It lists them as prerequisites,
so a change to any of them puts this *entry* in the Tide report today.
Once `proposal` declares `meta.check: ["unwitnessed"]`,
the first *witness* of this design flags this *entry* for folding into the *entries* it amends.
It should leave the *lake* once its design lands there.
