---
desc: The named delta between two lake states.
name: Ripple
category:
  - concept
  - implemented
belongs:
  - tide
prerequisite:
  - anchor
---

A *ripple* is the named delta between Anchor and the waterline.
Anchor is the Git revision a review compares against.
The waterline is the current lake.
Sirno reads both states from the configured lake path
and strips generated footer regions before comparison.

A *ripple* exists when an *entry* differs between those two states.
The difference may be a changed name, description, prose body, structural link,
or *entry artifact*.
Added and deleted *entries* are ripples too.
Sirno compares canonical entry fingerprints over metadata and prose,
so formatting that canonical rendering removes is not a ripple.

The term fits the *lake* model.
A *lake* is the readable body of project knowledge.
A *ripple* is a visible disturbance in that body:
small enough to inspect locally,
but meaningful because it belongs to a larger surface.

The *ripple* names reviewable difference, not semantic judgment.
Sirno can show what changed and which configured neighbors must be reviewed.
It does not decide whether the new design is correct.
The difference may be an improvement, correction, experiment, or deletion.
Use *drift* only for unwanted or degraded divergence.

A *mist ripple* is an edit made in a *misty lake* before intake.
It becomes a reservoir ripple after intake changes the canonical reservoir.
Tide reviews reservoir ripples only.

A *ripple* produces a wave of *tide workitems* through relation-defined Tide policies.
The wave is the local review surface around a single changed *entry*.
The *tide* is the review report created from all current ripples.
