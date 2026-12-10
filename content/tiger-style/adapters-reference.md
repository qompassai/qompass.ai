# Adapters — the standard in full

This reference states the adapter discipline in full: what a
provenance record must carry, how a dataset freezes, what
clean-room training demands, and the complete measured history of
the estate's identity bar — including its negative conclusion,
which is part of the standard.

## 1. The provenance record (estate-lora/1)

The record is the adapter's admission document. Its inputs are
pinned before training begins; its conclusion is added only by
the gate.

**Pinned at build time:**

- *Artefact block* — the base model identified by its weights
  manifest hash and pinned snapshot; the canon pin (sha256) of
  each governing reference the build derives from, with the
  governance note stating which reference governs which property
  (identity and dress from the keeper reference; pose, angle, and
  proportion ground truth from the canonical model).
- *Dataset manifest* — every dataset file listed and hashed; the
  manifest file's own sha256 is the frozen value.
- *Trainer* — the trainer's exact commit; the training
  configuration complete (rank, alpha, optimiser, learning-rate
  schedule, steps, batch shape, precision, seed).
- *Seat* — the build environment, and every deviation from the
  estate's environment doctrine, named with its reason.

**Added at gate time:**

- the selected checkpoint's weights hash;
- the gate outcome, in the gate's own numbers.

**Issuance rule:** the record is issued only when the identity
gate has run and passed. In every other state — gate not run,
gate failed, checkpoint missing — the record carries the words
NOT ISSUED and the reason. The first estate build's record has
carried exactly that status through a failed launch, a cure, and
a completed training run, because the gate had not yet measured;
that is the rule working, not a gap in the paperwork.

## 2. Dataset freeze discipline

1. Sources are restricted to the design's admitted set. Nothing
   enters a dataset because it was nearby.
2. Assembly is scripted. The assembler copies each file and
   verifies its sha256 against the pin at copy time; a mismatch
   stops the assembly.
3. Captions verify under the assembler's method (the hash of the
   caption text, checked against the manifest), and sidecar files
   match their manifest entries.
4. Governing references govern: where a generated view and the
   keeper reference disagree, the keeper reference is the canon
   and the view is corrected or excluded.
5. Inspection findings are cured before training, not after: in
   the first build these were a facing-convention error (the
   subject faced −Y; the azimuth convention was corrected and
   verified on test frames), construction meshes forming a
   curtain that hid the subject's face (hidden for renders, per
   the estate's proof-frame convention), and captions naming
   poses the frames did not show (corrected to what the frames
   show).
6. Any cure re-freezes the dataset. The new manifest hash
   supersedes the old in the record — in the first build,
   49db700f… → 484eaee2… — and the old hash remains legible in
   the record beside it.

## 3. Clean-room training

- **Trainer of record, verified.** The first build's run sheet
  named one trainer; its pinned source, read firsthand, had no
  configuration for the base model's task and expected a
  different weights packaging. The deviation is recorded with
  that evidence, and the build proceeded on the second trainer
  under the design's two-trainer framing. A trainer claim is
  checked against the trainer's own tables before it is relied
  on.
- **Import-test before launch.** The first launch failed in
  under a minute: the seat's environment lacked a package the
  trainer imports unconditionally at startup, and the install
  had never been import-tested against the trainer's entry
  point. Zero steps ran. The cure was to install the trainer's
  full declared requirement set, import-test the entry chain,
  and relaunch. The failure, its confirmed root cause, and the
  cure are all in the record — the discipline is that a failed
  launch is reported as a failed launch, with evidence, not
  absorbed into a later success.
- **Deviations are named, not hidden.** A learning-rate schedule
  realised without its named warmup (the trainer's scheduler has
  no warmup parameter), an environment built as a venv where the
  doctrine's standard is a flake — each is written into the
  record at the point it is taken.
- **GPU discipline.** Training waits for a genuine idle window on
  the shared machine, acquires its slot under the estate's
  launcher discipline, and verifies the device by name before
  the first step.

## 4. The identity instrument — licence before scores

The bar needs a measuring instrument, and the instrument is
itself admitted under evidence rules:

- Licence evidence is read firsthand — the licence file, the
  model zoo's own terms page — never inferred from a model
  card's metadata field. In the December tournament, the
  field's strongest instrument proved to carry
  non-commercial-research-only weights; the cleanest permissive
  release (detector and recogniser both under Apache-2.0 /
  MIT, weight hashes matching the publisher's) scored worse.
  A contested licence claim is recorded as contested.
- Intake discipline applies to instruments as to models:
  weights hashed at intake, upstream-published hashes matched
  where they exist, provenance recorded in the seat.
- A research-licensed instrument may serve as an internal
  measuring stage under a fence — internal measurement only,
  never shipped, never a product path, never redistributed —
  and the fence's terms travel with every output it produces.

## 5. The tournament (2026-12-03) — the bar fails the field

The bar was pre-registered before any contender ran: across the
battery, max(same-identity distance) < min(cross-identity
distance), with planted cross pairs required to be rejected.

- **Off the shelf:** no contender cleared it — not the permissive
  field, not the fenced research standard.
- **Fine-tune arm:** a permissively licensed backbone (Apache-2.0
  code and weights, so derived weights inherit a clean grant
  plus estate-data provenance), trained on estate identities
  only, judged on two identities held out entirely. Three
  variants: a frozen-backbone projection head (margin −0.046,
  the closest), the same with medium augmentation (−0.116 —
  augmentation blurred the identity clusters), and an
  end-to-end unfrozen variant (−0.636 — it overfit the trained
  identities and distorted the held-out space). The held-out
  positives proved the features carry transferable identity
  signal; the persistent blocker was one specific cross-identity
  confusion, present in every variant.
- **End state:** the fenced instrument stands as the callable
  measuring stage, with its limits stated on its face: measured
  same-identity range 0.220–0.530, cross-identity 0.369–0.584 —
  overlapping, so no universal threshold is proposed, and a
  downstream specification bound of mean ≤ 0.10 / worst ≤ 0.20
  is recorded as unattainable with any instrument measured,
  for re-derivation on the artefact it will serve.

## 6. The retrain (2026-12-03) — the named cure fails too

The tournament's own follow-on — enlarge the training set to a
multi-medium census of 21 identities (200 files, every file
hash-verified against its pin at assembly) and retrain the
closest recipe, same held-out pair — was commissioned and run
the same evening. **It failed, and worse:** the held-out margin
moved from −0.046 to −0.162, and the held-out identities' own
same-identity distances widened. The diagnosis is recorded, not
just the number: a head trained to separate the identities it
knows spends its geometry on them, and an unseen identity lands
on her nearest trained neighbour.

What the enlarged set did prove: enrolled identities separate
enormously (one identity's same-identity distances ≤ 0.0035
against a nearest cross at 0.129; training cross-minimum 0.845).
The operative model is therefore **per-production enrolment
calibration** — enrol the production's cast, derive the
threshold on that enrolment set, treat cross-production scores
as advisory — and the universal-threshold framing stands
falsified for this material. A future battery needs a different
held-out pair; that is recorded too.

## 7. The first build's gate — open

The first clean-room identity adapter completed training on
2026-12-04. Its gate probe was frozen before the checkpoint
existed: 24 stills and 6 clips, swap tests, base-model and
inertness controls, a fixed seed base — against the bar of
≥90% identity holds with zero swaps. As of this chapter's
writing the probe has not returned a measured verdict, so the
build's estate-lora/1 provenance record remains NOT ISSUED and
gap G-10 remains open. The chapter will be revised when the
numbers land — by addition to this record, with the outcome
stated either way.
