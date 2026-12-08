## Provenance before use

A trained adapter — a LoRA or any other fine-tuned delta on a base
model — is admitted to the estate the way a model artefact is:
nothing about it is taken on trust, and the evidence travels with
the weights. Every adapter build produces a provenance record
(`estate-lora/1`) whose fields are pinned before training starts:

- the artefact of record: base-weights manifest hash, and the
  canon pins of every governing reference the dataset derives from;
- the dataset manifest: every file hash-listed, the manifest
  itself hashed, the freeze verified by re-hashing;
- the trainer: an exact commit, and the full training
  configuration, in the record;
- the resulting weights hash and the gate outcome, added by the
  lane that runs the gate.

The record is **issued or withheld on the gate numbers alone**.
When the identity gate has not run — or has run and failed — the
provenance record reads NOT ISSUED, however good the samples look.
A checkpoint without an issued record is evidence in a seat, not
an instrument.

## Datasets freeze by hash

Training data is frozen before the first run and the freeze is
mechanical: an assembly script copies only admitted sources, every
file is hash-verified against its pin at copy time, captions
verify under the assembler's method, and the manifest's own hash
is the frozen value quoted in the record. Corrections found by
inspection — a wrong facing convention, construction geometry
hiding the subject, captions describing poses the frames do not
show — are made before training, and the dataset is re-frozen
under a new manifest hash; the superseded hash stays in the
record, struck by its successor, never silently replaced.

## Clean-room training discipline

The trainer is pinned by commit and import-tested against its own
entry point before the first launch — a seat that cannot start
its trainer has failed at launch, and the record says so, with the
root cause, rather than reporting a training that never ran.
Where the run sheet's named trainer proves unable to train the
base — checked firsthand in its own configuration tables, not
assumed — the deviation is recorded with its evidence and the
second route is taken under the design's own two-trainer framing:
a build that only works under one trainer is a finding, not a
foundation. Deviations from the estate's environment doctrine
(a venv where a flake is the standard) are named in the record
under the doctrine's own deviation rule.

## The identity bar

An identity adapter exists to reproduce one identity. Whether it
does is a measurement, not an impression, and the measurement is
fixed before the candidates exist — a **pre-registered separation
bar**: across a battery of same-identity and cross-identity pairs,
the worst same-identity distance must beat the best cross-identity
distance (max(same) < min(cross)), and planted cross pairs —
known-different identities dressed as positives — must be
rejected. The battery is run by an instrument whose own licence
and provenance are on record; a card metadata field is not a
licence, and instruments are compared on firsthand licence
evidence before they are compared on scores.

## The bar, and what the field did with it

In December 2026 the estate ran the bar to a conclusion, and the
conclusion is negative — recorded here because honesty about it
is the standard:

- Every off-the-shelf contender, permissive and research-fenced
  alike, failed the bar on the estate's material.
- An estate fine-tune arm — three variants, trained on estate
  data only, judged on held-out identities never trained on —
  failed it too. The closest variant missed by a margin of
  −0.046; the failure was specific, not generic: one confusable
  identity pair collapsed in every variant.
- The named cure was tried: retraining on a 21-identity
  multi-medium dataset moved the held-out margin the wrong way,
  to −0.162. More identities of the same pattern is a falsified
  cure, and the record says so.
- The research-licensed instrument therefore stands as the
  internal measuring stage, fenced to measurement only — and
  **no universal identity threshold is proposed from it**: its
  measured same-identity and cross-identity ranges overlap
  (0.220–0.530 against 0.369–0.584), so any single threshold
  would be a number the evidence does not support.

What replaced the universal bar is per-production enrolment
calibration: enrol the production's own cast, derive the
threshold on that enrolment set, and never carry a threshold
across productions or to unenrolled identities.

## The gate that is still open

The estate's first clean-room identity adapter completed its
training run in December 2026. Its probe — a frozen spec of
stills and clips with swap tests and inertness controls, against
the ≥90% / zero-swap bar — has not yet returned a measured
verdict. Until it does, that adapter's provenance record stands
withheld, and this chapter's claim is the discipline, not the
result: the bar is stated in advance, the failures are on the
record, and no adapter is an instrument until its numbers say so.
