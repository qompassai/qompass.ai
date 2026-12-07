# Tiger Style Harness Guide

## 0. What a harness is

A harness is the scaffolding that runs a system under controlled conditions and judges the result **without trusting the system's self-report**.

Three consequences follow from that definition, and they govern everything below:

1. **The verdict comes from somewhere the system cannot write to.** State read through a separate channel, the artefact's own bytes, a recorded oracle, a compiler, a device register — never the system's transcript, claim, or exit code alone.
2. **The harness is itself a measured variable.** A verdict that does not pin and report the harness alongside the system is unsupported: strengthening only SWE-bench's test suites moved its top agent 78.80% → 62.20% (SWE-ABS, `research/arxiv.md §9`; `RESEARCH.md §0.2`), and swapping only the judge reorders rankings (Han & Kim, `research/arxiv.md §12`).
3. **A harness earns trust the same way a system does: by controls.** A clean result without a planted control in the same session is UNVERIFIED, not PASS (estate verifier clause; convergence 2, `RESEARCH.md §2`).

**The form ladder, in one paragraph.** A harness artefact lives on a ladder: **prose → structured data → snippet → script → service**. Escalate one rung only on demonstrated failure of the current rung — never on anticipation, fashion, or symmetry. The ladder is asymmetric: inputs may sit low (a prose task description is often the honest input), but **verdicts ride high, always** — a verdict is structured data at minimum, produced by a script or service wherever the claim matters. Structured out, always. (§2 gives the full law.)

## 1. Taxonomy — three species

Every estate harness is one of three species. Name the species before building; the species decides the ground truth, the cadence (§8), and the template family (§9 / TEMPLATE-SPEC.md).

### 1.1 Runtime harness

**Definition.** Scaffolding that *contains* a running system while it works: it bounds the run (budgets, step caps, authorisation), records the trajectory as an event log, and makes the run replayable and interruptible. The harness is present *during* the work, not after it.

**Build it when:** the system acts over multiple steps in a world that can be harmed, looped in, or spent against — agents, editor assistants, in-game player code. If the system produces one artefact in one shot, you do not need a runtime harness; you need an evaluation or gate harness.

### 1.2 Evaluation harness

**Definition.** Scaffolding that runs a system against a *suite* of cases and scores the results against ground truth held outside the system, producing a distribution of per-case verdicts (not one number). The system is not contained; it is *measured*.

**Build it when:** the claim is comparative or quantitative — "better than", "same as the incumbent", "agrees with human verdicts on N cases" — and the suite can be pinned, versioned, and re-run. If there is no suite and no ground truth, there is no evaluation; there is a demo.

### 1.3 Gate harness

**Definition.** Scaffolding that renders a binary-ish admission decision — may this artefact / change / intake proceed? — fail-closed, at a boundary: before first load, before delivery, before merge, before enrolment. A gate's verdict set is small (PASS / FAIL / SKIP / NOT_MEASURABLE / HELD-UNTESTED) and its default on any doubt is *block*.

**Build it when:** an artefact crosses a trust or quality boundary and the cost of a false PASS exceeds the cost of the gate. A gate that cannot block anything is a report, not a gate — name it an evaluation instead.

### 1.4 Species are roles, not boxes

One codebase may play two roles (phlow is a runtime harness whose Gauntlet is an evaluation harness; fathom's test batteries are gates inside a service — `research/internal-census.md §6`). The guide's rules apply *per role*: the part that judges admission obeys gate law even if it lives inside a runtime.

## 2. The form ladder

| Rung | Form | Who consumes it | How judgement is made | Right for |
|---|---|---|---|---|
| 1 | **Prose** (markdown) | A human or a lane agent reading instructions | Human/agent judgement against the prose | Task descriptions, trial protocols, one-shot investigations, discipline that is genuinely judgement (see §7) |
| 2 | **Structured data** (JSON/JSONL/TOML/YAML with a named schema) | A parser; a second tool; a future run | Mechanical comparison against the data | Suites, task definitions, verdicts, catalogues, configs (theodolite's server stanzas are data, not code — `research/internal-census.md §10`) |
| 3 | **Snippet** (a bounded code fragment inside a suite/task definition) | The runner that hosts it | Executed as part of a case; its output scored by the scorer | Per-case setup/check logic too specific for data (Inspect AI tasks, AndroidWorld parameterised goals) |
| 4 | **Script** (a standalone runnable, one command, local-first) | Anyone, anywhere, with one command | The script measures and emits the structured verdict | The default form for evaluation and gate harnesses (media-QA, model_gate, rose_bench, Route-5 replay) |
| 5 | **Service** (a long-lived server with an API) | Multiple clients / lanes over time | The service owns sessions/state and emits structured verdicts per call | Runtime harnesses and shared verifiers (phlow, theodolite, fathom, boudoir MCP) |

### 2.1 Escalation triggers — demonstrated failure, named per rung

Escalate **one rung**, only when the current rung has demonstrably failed, and record the failure in the harness's own record:

- **Prose → structured data:** a verdict was misread, miscounted, or quoted two ways from the same prose; or a second consumer needs the same fact mechanically.
- **Structured data → snippet:** cases cannot be expressed as data without duplicating logic per case, or setup needs computation (parameterised instance generation — AndroidWorld's reset-minted goals, `research/arxiv.md §6`).
- **Snippet/data → script:** the same judgement has been made by hand three times, or a hand-made judgement was wrong (KT3 G11's hand-surface instrument defects, `research/internal-census.md §4`), or the verdict must be reproducible by someone who was not in the room.
- **Script → service:** two or more independent consumers need the same live state or sessions concurrently, or the script's startup cost dominates its work, or state must persist across runs under the harness's own custody (theodolite owning pinned LSP sessions; boudoir serving a catalogue). "It might be nice as a service" is not a trigger.
- **Any rung → next, general form:** the guards' own evidence table marking most guards HELD-UNTESTED *is* a demonstrated failure of the prose rung for those guards — that is the trigger §7 acts on.

### 2.2 The asymmetry rule

**Inputs may sit low; verdicts ride high.** A task may be a paragraph of prose. A suite should be structured data. A verdict is *never* prose-only: every verdict that anyone will cite is a structured record conforming to the shared verdict schema (TEMPLATE-SPEC.md §2), emitted by the highest-rung component involved, with a human-readable rendering derived from it — never the reverse. Prose records (RECORD.md) *narrate* verdicts; they do not *carry* them. Where the census found "structured at the bottom, prose at the top" (phlow, Route-5 — `research/internal-census.md §§1,3`), the prose top is acceptable only because the structured bottom exists and is banked.

### 2.3 De-escalation and the one-command rule

A harness that only works inside one CI system is a liability (`RESEARCH.md §2.10`): every script/service harness must run locally in one command, and CI — if any — re-runs that same command (Codeberg's constraint lesson, `research/codeberg.md §6`-synthesis in `RESEARCH.md §1`; GitLab CI as thin substrate, `research/gitlab.md §2`). If a service harness cannot be driven by a local script for a gate run, it is over-built (§9).

## 3. Construction rules

Numbered, imperative. Each rule carries its rationale and its Phase 1 evidence anchor. "Anchor" means: the case that proves the rule, not decoration.

### Contracts and structure

**R1. Separate runner, suite, and scorer — name all three interfaces before writing any of them.**
Rationale: separability is what survives pressure; conflating any two is the rot predictor.

**R2. State environment preconditions in the harness, and check them before producing any verdict.**
Rationale: a verdict produced in the wrong environment is worse than no verdict — it looks like evidence.

**R3. Make the suite data, versioned independently of the runner.**
Rationale: suite identity is (id, config, split, revision); a suite that changes when the runner changes cannot support comparisons.

### Bounded work

**R4. Bound every run: wall budget, step/call budget, and a loop-breaker — and record which bound ended the run.**
Rationale: an unbounded agent run fails by looping, and the loop is indistinguishable from work without a bound to hit.

**R5. Constrain by construction where a class of failure can be made impossible; report the illegal-action rate where it cannot.**
Rationale: prevention beats detection for known-illegal actions; the residual rate is a harness metric, not a model embarrassment.

### Ground truth

**R6. Take ground truth from outside the system under test — always. Self-report is never a verdict.**
Rationale: this is the definition of a harness (§0); every working system in Phase 1 obeys it and every failure traces to breaking it.

**R7. Prefer state reads over transcripts, and the artefact's own bytes over any producer's report.**
Rationale: transcripts are the system narrating itself; bytes and device state cannot be narrated.

**R8. Restore pristine ground truth before grading; never grade against files the system could have touched.**
Rationale: a system that can edit its own exam has already passed it.

### Determinism and controls

**R9. Make verdicts deterministic or state the variance: twin-run the deterministic surfaces byte-exact; seed all randomness and print the seed in the verdict.**
Rationale: a verdict that cannot be re-run cannot be disputed, and an unseeded shuffle hides its own evidence.

**R10. Ship a planted control set with every gate, and run it in the same session as the verdict it vouches for. No same-session control → the verdict is UNVERIFIED.**
Rationale: instruments fail silently; the control is the only thing that proves the instrument was alive when it read zero.

**R11. Where a scale exists, ship a ceiling control and a floor control; a run where either misbehaves invalidates the datapoint.**
Rationale: a scorer that cannot recognise the reference solution or the no-op cannot be trusted in between.

**R12. Split every suite half validation, half adversarial — and keep the split visible in the verdict.**
Rationale: a suite of only happy paths measures the demo; adversarial cases are where harnesses earn their keep.

### Adversarial gate maintenance

**R13. Strengthen gates adversarially on a cadence (§8): mutant-strengthen suites, measure contamination per (benchmark, model), and generate fresh instances by parameterisation or post-cutoff sourcing.**
Rationale: gates decay because systems optimise against them and training data absorbs them; an unstrengthened gate's PASS inflates silently.

**R14. Treat the gate's own instruments as part of the gate: a verdict is only as good as the parser, regex, and driver that produced it.**
Rationale: the census's clearest false verdict was an instrument failure, not a system failure.

### Verdicts

**R15. Emit every verdict as a structured record in the shared schema (TEMPLATE-SPEC.md §2), with a defined exit-code mapping. Validate the verdict artefact itself before banking it.**
Rationale: the collector can lie — exit 0 on a parse error, a stale cache reading as a pass.

**R16. Keep SKIP, NOT_MEASURABLE, HELD-UNTESTED, and NOT RUN as first-class verdict values, distinct from PASS and from each other. A missing result is "not reached", never zero. A non-run never counts as a pass.**
Rationale: collapsing "we didn't measure" into "it passed" (or into 0) is the single most common honesty failure in the field and the estate.

**R17. Report multi-axis verdicts for compound claims. Never blend axes into one number. Where completion and resolution differ, report both tiers.**
Rationale: a blended number hides exactly the axis that failed.

**R18. Report variance as part of the result: distributions, confidence intervals or bounds, per-run spread — and failure rates with bounds on saturated suites.**
Rationale: a point estimate on a noisy or saturated suite is a claim the data does not support.

### Identity, cost, honesty

**R19. Pin the whole harness identity and travel it with every verdict: harness version, suite revision, judge identity (if any), scorer normaliser, environment digest, and the system under test's identity.**
Rationale: unmatched comparisons are not comparisons; the harness is a variable (§0).

**R20. State the harness's own cost in every verdict: wall time, compute/API cost where applicable, and the measurement floor (the smallest effect this run could have detected). Label estimated and measured values as different types, never in the same column unmarked.**
Rationale: the field does not measure its own harnesses (`RESEARCH.md §0.1`) — the estate differentiates by doing so; and an estimate wearing a measurement's clothes corrupts every downstream decision.

**R21. Write every invalidation into the record that carried the original verdict — struck through, dated, pointing at the correcting evidence — in the same act that banks the correction.**
Rationale: a correction filed elsewhere leaves the false verdict citable forever (estate rule 13, and a field-wide practice).

**R22. Ship evidence with failure: a failure verdict carries the artefact, trace, or replayable program that reproduces it.**
Rationale: a failure nobody can reproduce is an opinion; a replayable failure is a work order.

**R23. Earn verdict labels. A check is a GATE only where it has agreed with banked ground truth on cases enumerated before scoring, PASS-side cases included; otherwise label it ADVISORY and never bank its PASS as evidence of the claim it advises on.**
Rationale: an unearned GATE label converts a heuristic into a false authority.

**R24. Run a harness health gate: the harness periodically proves it still matches the surface it judges.**
Rationale: harnesses drift from their systems silently; drift discovered by a false verdict is the expensive way.

## 4. Judge discipline

*Decision on RESEARCH.md §4 Q4 — answered here as law.* Applies to any estate harness that uses a model as judge, scorer, or grader, in whole or in part.

**J1. Pin the judge as part of harness identity (R19).** Judge model, provider, version/revision, prompt/template, and decoding parameters travel with every verdict. An unpinned judge makes the verdict unreproducible by construction.

**J2. Calibrate per dimension against humans, and publish the agreement figure per dimension.** A judge calibrated on dimension A is uncalibrated on dimension B until measured there. Report kappa (or the dimension's agreement metric) in the verdict record for every judged dimension.

**J3. Prefer a cross-family judge.** Where feasible, the judge comes from a different model family/provider than the system under test; where not feasible, record the same-family fact in the verdict as a known correlated-error risk.

**J4. Audit high-variance cells with a second judge.** Cells (cases × dimensions) whose judge scores show high variance across runs or near a decision boundary get a second, independent judge; disagreement is reported, not averaged away.

**J5. Never claim cross-judge replication.** Results under judge A do not "replicate" results under judge B; they are different measurements. Correlated errors are the default assumption: two judges from one family, or a judge and system from one family, may share the failure being measured.

**J6. A model judge never grades a claim that a mechanical check can grade.** Judge only the residual that measurement cannot reach (the veval rule: measured conformance in the crate, look verdict with the Owner's eye — `research/internal-census.md §7`). Where a judge is used, its verdicts are ADVISORY (R23) until J2 calibration earns GATE per dimension.

*Estate status, stated plainly:* no estate harness in the census currently rests a banked verdict on a model judge; veval and media-QA both refuse that shape by design. J1–J6 are therefore preventive law for the first harness that proposes one — it must satisfy all six at design time, not retrofit them.

## 6. Harness performance accounting

*Decision on RESEARCH.md §4 Q3 — answered here as law.*

**P1.** Every verdict record carries a `cost` block (schema in TEMPLATE-SPEC.md §2): wall time, and where applicable API/compute cost, plus the harness's measurement floor for that run.
**P2.** The measurement floor is stated in the units of the claim: smallest timing difference resolvable (joule-bench's sub-10 ms unreliability flag), smallest score delta distinguishable given n and variance (Kim et al.'s bounds), noise floor from the identity run (Route-5).
**P3.** Estimated and measured values are different types. They never share a field; an estimate is labelled `estimated` with its method named (joule-bench, `research/codeberg.md §2.1`).
**P4.** Throughput claims (tasks/sec, RTFx-class figures) are permitted only on named hardware in the harness-identity block (Open ASR's RTFx-on-H100 discipline, `research/huggingface.md §6.1`). The field publishes almost none (`RESEARCH.md §0.1`); the estate's advantage is that its numbers exist at all — do not spend that advantage on unlabelled estimates.
**P5.** A campaign with no baseline cannot start (rose_bench DESIGN §3.1's law, generalised): performance verdicts are deltas against a baseline measured in the same campaign frame, and a stale baseline voids the campaign (`research/internal-census.md §2`).

## 7. The meta-harness ruling

**Ruling: mechanise the counters and the checkers; keep the judgements prose.**

### 7.3 The boundary rule

Mechanise anything whose correctness is a **comparison, a count, a threshold, or a schema**. Keep prose anything whose correctness is a **judgement about a novel claim**. When a prose component fails the same way twice, the failure is the escalation trigger (§2.1) and the component moves — the ruling above is a snapshot, not a permanent partition.

## 10. Adopting this guide

No big-bang rewrites. An existing estate harness is brought under the guide in place, in four steps:

1. **Audit against §3–§6.** Walk R1–R24, J1–J6 (if a judge exists), P1–P5. For each rule: HOLDS (cite the artefact), GAP (name it), or NOT APPLICABLE (say why). The audit is a record in the harness's home, dated, with the harness identity pinned.
2. **Name gaps in verdict language.** Every gap is recorded as HELD-UNTESTED or NOT RUN with its reason — never silently omitted, never rounded to PASS. (Model: the job-guards evidence table and media-QA's HELD-UNTESTED checks — honest tables the census could build on.)
3. **Cure in place, one rung at a time.** Fix the highest-risk gap first (ground truth and controls before cosmetics; instrument defects before suite expansion — R14's lesson). Each cure lands with its own planted control. Do not re-platform a working harness to satisfy a form preference; form changes follow §2.1 triggers only.
4. **Enter the cadence table.** On adoption, the harness's §8 cadence is named in its record — including if the entry is "exempt, because …" (§8.5). A harness with no cadence entry is not yet adopted.

New harnesses start from the TEMPLATE-SPEC.md template for their use case, which makes them obey this guide by construction.

