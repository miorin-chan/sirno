---
desc: The proposed redesign that rebuilds Sirno on six orthogonal primitives.
name: Core Primitives
category:
  - concept
  - proposal
belongs:
  - sirno
  - lake-review
prerequisite:
  - structural
  - witness
  - anchor
  - query
  - tide
  - structural-check
  - mist
  - generated-footer
  - crystallization
  - meta-registry
  - observer
  - entry-retirement
---

*Core primitives* is a proposal to rebuild Sirno on six orthogonal mechanisms.
Four hold or select knowledge: entry, link, baseline, and selector.
Two consume a selection: a rule reports findings, and a projection writes files.
Every current subsystem becomes an instance or a composition of these six.

## Primitives

| Primitive | Definition | Current instances |
|---|---|---|
| Entry | The only stored unit of knowledge. | *Entries* and *entry artifacts*. |
| Link | The only stored structure, authored from either *form*. | *Structural* fields, `category`, *witness* blocks. |
| Baseline | A named fingerprint snapshot to compare against. | Anchor, upstream pins, *misty lake* manifests. |
| Selector | One query language over links and baselines. | *Query*, *mist* selection, Tide propagation, grounding. |
| Rule | A selector bound to a boundary. | *Tide*, *structural checks*, *observers*. |
| Projection | A selector bound to a layout and an owner. | *Mist*, *generated footers*, *crystallization*. |

The axes are independent.
A selector decides what is in scope,
a boundary decides when a finding blocks,
and a projection decides where output lands.
`sirno query` is a selector printed to standard output.

A *witness* block is a link authored in the *repository*.
A *structural* field is a link authored in the *lake*.
Both feed one graph, so selectors need no separate evidence model.

## Rules

A rule is an *entry* that pairs a selector with a boundary.
Every subject the selector returns is a finding.
The rule's *entry address* is its diagnostic code,
and its body documents the finding and its repair.

```text
tide            walk(changed(anchor), ripple-edges)    block: never
target-missing  link-target(missing)                   block: review
implemented     category(implemented) - witnessed      block: review
ungrounded      all - reach(roots, grounding-edges)    block: review
stale-output    owned(projection) - fresh              block: review
unaccepted      changed(anchor)                        block: publish
```

The syntax is a sketch.
Tide is the built-in rule that never blocks.
An *observer* is a declared rule.

## Boundaries

Boundaries replace check modes.
They are ordered from local work to shared state:

| Boundary | Meaning |
|---|---|
| `edit` | Working state in the waterline. |
| `review` | The *lake* is coherent enough to accept. |
| `accept` | Anchor moves to the waterline. |
| `publish` | The accepted state is shared, as in CI. |

A rule names the first boundary where it blocks.
Before that boundary, its findings are warnings.
`never` makes a rule advice.
Parse failures precede every rule, because a rule needs a parsed *lake*.

Two laws keep the system free of review bookkeeping:

1. A finding clears only through an edit or a baseline move.
   Sirno stores no acknowledgments or waivers.
2. A rule whose selector reads a baseline blocks only after the boundary that moves that baseline.
   Otherwise acceptance would deadlock.
   Tide reads Anchor and never blocks; `unaccepted` blocks at `publish`.

## Projections

A projection renders selected *entries* through a layout into files it owns.
A reversible projection also reads edits back, as *mist* intake does.
Its manifest is a baseline, so edits in the output are ordinary changes.

One built-in rule covers every projection: owned output must equal fresh output.
That rule replaces separate freshness checks for footers, glaciers, and installed skills.
*Crystallization* is a projection whose source is another *lake* at its upstream pin.

## What Collapses

| Current mechanism | Becomes |
|---|---|
| *Ripple*, *tide workitem*, `meta.ripple` | The `tide` rule; relation entries keep ripple policy as data. |
| *Structural checks*, *witness integrity* | Built-in rule *entries*. |
| *Observer*, `meta.check`, grounding in *entry retirement* | Declared or built-in rules. |
| Edit and review check modes | Boundaries. |
| Anchor ripples as status blockers | The `unaccepted` rule. |
| Mist `[select]` and `[render.structural]` | Selectors in projection settings. |
| Footer freshness, glacier ownership, skill staleness | The projection freshness rule. |

## Selector Language

The selector language is the hardest surface in this design.
Its smallest complete form is stratified Datalog over four fact kinds:
`entry`, `link`, `fingerprint`, and `baseline`.
Grounding needs recursion, and `unwitnessed` needs negation;
stratification keeps negation well defined.
Built-in rules should cover nearly every project,
so few authors write selectors directly.

The widest variant also removes the two-phase parse.
Fields parse generically as strings and string lists,
and a rule checks that each field fits its intrinsic or structural role.
The *meta registry* then has no job left.

Transforms stay outside the core.
Actualization, internalization, and judging whether prose is true remain human and agent work.
Rules show where that judgment is needed.

## Staging

1. Build the selector with walks, baselines, and *witness* links.
2. Re-express Tide and *structural checks* as built-in rules with identical output.
3. Replace check modes with boundaries.
4. Open declared rule *entries*.
5. Merge projections under one freshness rule.
6. Replace the two-phase parse, if the generic parse holds up.

Step 2 is testable as an equivalence:
the old and new reports must match on this *lake*.

## Open Design Space

Each question has more than one defensible answer.
The options are candidates, not a ranking.

- What is the selector syntax?
  - Datalog text in a rule *entry* body.
  - A structured YAML form in metadata.
  - *Query* filters extended with walks and baselines.
- Where is a rule declared?
  - Its own *entry* with `meta.type: "rule"`.
  - Policy fields on the *entry* that defines a term, as `meta.ripple` does, compiled to rules.
  - Both.
- How does this proposal relate to *observer*?
  - Land *observer* first as a step toward rules.
  - Build rules directly and retire *observer*.
- Are boundaries fixed or project-defined?
  - Fixed: `edit`, `review`, `accept`, and `publish`.
  - Project-defined, with those four as defaults.
- Do projection settings become *entries*?
  - Yes, so projections are reviewable *lake* design.
  - No, so projections stay workspace configuration.

## Self-Application

This *entry* is transitional.
It amends `structural`, `witness`, `anchor`, `query`, `tide`, `structural-check`, `mist`,
`generated-footer`, `crystallization`, and `meta-registry`,
and it generalizes `observer` and the grounding in `entry-retirement`.
It lists them as prerequisites,
so a change to any of them puts this *entry* in the Tide report.
It should leave the *lake* once its design lands in the *entries* it amends.
