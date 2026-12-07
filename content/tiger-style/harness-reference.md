# Tiger Style Harness Guide

**Status:** Guide of record, Harness Programme Phase 2 (2026-12-07). Load as reference before building, auditing, or strengthening any estate harness.
**Evidence base:** Phase 1 research — `RESEARCH.md` (synthesis) and `research/{github,arxiv,huggingface,gitlab,codeberg,internal-census}.md`. Citations below are `file §section`. Where Phase 1 was NOT-REACHED, this guide says so and does not pretend otherwise.
**Scope:** All estate systems — Qompass AI (SFW) and NTRanch (NSFW) — subject to the Bloch label rule in §11. No NSFW-derived source was found in Phase 1 (`RESEARCH.md §5`); therefore no NSFW-derived mechanism enters any home under this guide, and none is invented as an example.

---

## 0. What a harness is

A harness is the scaffolding that runs a system under controlled conditions and judges the result **without trusting the system's self-report**.

Three consequences follow from that definition, and they govern everything below:

1. **The verdict comes from somewhere the system cannot write to.** State read through a separate channel, the artefact's own bytes, a recorded oracle, a compiler, a device register — never the system's transcript, claim, or exit code alone.
2. **The harness is itself a measured variable.** A verdict that does not pin and report the harness alongside the system is unsupported: strengthening only SWE-bench's test suites moved its top agent 78.80% → 62.20% (SWE-ABS, `research/arxiv.md §9`; `RESEARCH.md §0.2`), and swapping only the judge reorders rankings (Han & Kim, `research/arxiv.md §12`).
3. **A harness earns trust the same way a system does: by controls.** A clean result without a planted control in the same session is UNVERIFIED, not PASS (estate verifier clause; convergence 2, `RESEARCH.md §2`).

**The form ladder, in one paragraph.** A harness artefact lives on a ladder: **prose → structured data → snippet → script → service**. Escalate one rung only on demonstrated failure of the current rung — never on anticipation, fashion, or symmetry. The ladder is asymmetric: inputs may sit low (a prose task description is often the honest input), but **verdicts ride high, always** — a verdict is structured data at minimum, produced by a script or service wherever the claim matters. Structured out, always. (§2 gives the full law.)

---

## 1. Taxonomy — three species

Every estate harness is one of three species. Name the species before building; the species decides the ground truth, the cadence (§8), and the template family (§9 / TEMPLATE-SPEC.md).

### 1.1 Runtime harness

**Definition.** Scaffolding that *contains* a running system while it works: it bounds the run (budgets, step caps, authorisation), records the trajectory as an event log, and makes the run replayable and interruptible. The harness is present *during* the work, not after it.

**Estate exemplars.** phlow (bounded planner→coder→reviewer loop, per-role + global tool-call budgets, `phlowgard decide()` as a separate authorisation gate, Gauntlet battery — `research/internal-census.md §1`); the diver in-editor harness (deny-all-default `policy.decide`, event-driven supervision with deadlines — `research/internal-census.md §11e`); the Versemend in-game `gate.lua` (200,000-instruction budget enforced by count hook, including inside player coroutines — `research/internal-census.md §9c`).

**External shape.** mini-swe-agent (minimal loop, linear history, scorer deliberately external — `research/github.md §1.1`); OpenHands (event-sourced log, replay from the log not the self-report — `research/github.md §1.2`); AutoHarness (constrain by construction; illegal-action rate is a harness metric — `research/arxiv.md §1`).

**Build it when:** the system acts over multiple steps in a world that can be harmed, looped in, or spent against — agents, editor assistants, in-game player code. If the system produces one artefact in one shot, you do not need a runtime harness; you need an evaluation or gate harness.

### 1.2 Evaluation harness

**Definition.** Scaffolding that runs a system against a *suite* of cases and scores the results against ground truth held outside the system, producing a distribution of per-case verdicts (not one number). The system is not contained; it is *measured*.

**Estate exemplars.** Route-5 replay (recorded corpus is the oracle; byte-exact deterministic checkpoints; noise floor from an identity run — `research/internal-census.md §3`); the Manuscript witness harness (mechanical fact ledger reproducing corpus ground truth 24/24 before any model run — `research/internal-census.md §1`); veval (11 measured checks, GATE label earned per check against a banked Owner-verdict corpus — `research/internal-census.md §7`); skill-trust (Wilson lower bound as the honest small-n verdict — `research/internal-census.md §11b`).

**External shape.** lm-eval (task-as-data, three-verb interface — `research/github.md §2.1`); Inspect AI (Dataset/Solver/Scorer, one structured `.eval` log per run — `research/github.md §2.2`); HELM (cost as a scored metric — `research/github.md §2.5`).

**Build it when:** the claim is comparative or quantitative — "better than", "same as the incumbent", "agrees with human verdicts on N cases" — and the suite can be pinned, versioned, and re-run. If there is no suite and no ground truth, there is no evaluation; there is a demo.

### 1.3 Gate harness

**Definition.** Scaffolding that renders a binary-ish admission decision — may this artefact / change / intake proceed? — fail-closed, at a boundary: before first load, before delivery, before merge, before enrolment. A gate's verdict set is small (PASS / FAIL / SKIP / NOT_MEASURABLE / HELD-UNTESTED) and its default on any doubt is *block*.

**Estate exemplars.** model_gate + gguf-radar (static analysis, artefacts never loaded by the gate; SUSPICIOUS blocks, fail-closed — `research/internal-census.md §11a`); media-QA gate (19 checks over the finished file's bytes; SKIP ≠ PASS — `research/internal-census.md §5`); theodolite's cured protocol (a zero counts as VERIFIED only with a same-session planted-error control — `research/internal-census.md §10`); boudoir catalogue checks (`template_validate` / `template_enrol`, closed Bloch label set — `research/internal-census.md §11c`).

**External shape.** SWE-bench's FAIL_TO_PASS ∧ PASS_TO_PASS (`research/github.md §3.1`); F-Droid's independent rebuilder publishing per-APK JSON verdicts (`research/gitlab.md §5.1`); glee's closed assertion vocabulary over typed evidence (`research/gitlab.md §4.1`).

**Build it when:** an artefact crosses a trust or quality boundary and the cost of a false PASS exceeds the cost of the gate. A gate that cannot block anything is a report, not a gate — name it an evaluation instead.

### 1.4 Species are roles, not boxes

One codebase may play two roles (phlow is a runtime harness whose Gauntlet is an evaluation harness; fathom's test batteries are gates inside a service — `research/internal-census.md §6`). The guide's rules apply *per role*: the part that judges admission obeys gate law even if it lives inside a runtime.

---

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

- **Prose → structured data:** a verdict was misread, miscounted, or quoted two ways from the same prose; or a second consumer needs the same fact mechanically. *Estate case:* boudoir's version/count surfaces disagreeing across four surfaces (162 / 195 / 213 / 215) because counts lived in prose — "quote only with surface + date" is the symptom (`research/internal-census.md §11c`).
- **Structured data → snippet:** cases cannot be expressed as data without duplicating logic per case, or setup needs computation (parameterised instance generation — AndroidWorld's reset-minted goals, `research/arxiv.md §6`).
- **Snippet/data → script:** the same judgement has been made by hand three times, or a hand-made judgement was wrong (KT3 G11's hand-surface instrument defects, `research/internal-census.md §4`), or the verdict must be reproducible by someone who was not in the room.
- **Script → service:** two or more independent consumers need the same live state or sessions concurrently, or the script's startup cost dominates its work, or state must persist across runs under the harness's own custody (theodolite owning pinned LSP sessions; boudoir serving a catalogue). "It might be nice as a service" is not a trigger.
- **Any rung → next, general form:** the guards' own evidence table marking most guards HELD-UNTESTED *is* a demonstrated failure of the prose rung for those guards — that is the trigger §7 acts on.

### 2.2 The asymmetry rule

**Inputs may sit low; verdicts ride high.** A task may be a paragraph of prose. A suite should be structured data. A verdict is *never* prose-only: every verdict that anyone will cite is a structured record conforming to the shared verdict schema (TEMPLATE-SPEC.md §2), emitted by the highest-rung component involved, with a human-readable rendering derived from it — never the reverse. Prose records (RECORD.md) *narrate* verdicts; they do not *carry* them. Where the census found "structured at the bottom, prose at the top" (phlow, Route-5 — `research/internal-census.md §§1,3`), the prose top is acceptable only because the structured bottom exists and is banked.

### 2.3 De-escalation and the one-command rule

A harness that only works inside one CI system is a liability (`RESEARCH.md §2.10`): every script/service harness must run locally in one command, and CI — if any — re-runs that same command (Codeberg's constraint lesson, `research/codeberg.md §6`-synthesis in `RESEARCH.md §1`; GitLab CI as thin substrate, `research/gitlab.md §2`). If a service harness cannot be driven by a local script for a gate run, it is over-built (§9).

---

## 3. Construction rules

Numbered, imperative. Each rule carries its rationale and its Phase 1 evidence anchor. "Anchor" means: the case that proves the rule, not decoration.

### Contracts and structure

**R1. Separate runner, suite, and scorer — name all three interfaces before writing any of them.**
Rationale: separability is what survives pressure; conflating any two is the rot predictor.
Anchor: lm-eval's three-verb interface and Inspect AI's Dataset/Solver/Scorer (`research/github.md §§2.1–2.2`); HF's five-repo separation — suite dataset / runner library / scorer code / results dataset / viewer (`research/huggingface.md §7`); mini-swe-agent's refusal to contain a scorer at all (`research/github.md §1.1`).

**R2. State environment preconditions in the harness, and check them before producing any verdict.**
Rationale: a verdict produced in the wrong environment is worse than no verdict — it looks like evidence.
Anchor: F-Droid's verifier-image discipline and wrapper refusing dirty trees (`research/gitlab.md §5`); rose_bench's flock + GPU name/UUID/residency hygiene voiding contaminated runs (`research/internal-census.md §2`); Route-5's `flock -w 1800`, exit 3 on timeout (`research/internal-census.md §3`).

**R3. Make the suite data, versioned independently of the runner.**
Rationale: suite identity is (id, config, split, revision); a suite that changes when the runner changes cannot support comparisons.
Anchor: HF suite-identity rule and few-shot exemplars as a named split, not prompt folklore (`research/huggingface.md §§3,7`); phlow Gauntlet's frozen task set with per-task docs (`research/internal-census.md §1`).

### Bounded work

**R4. Bound every run: wall budget, step/call budget, and a loop-breaker — and record which bound ended the run.**
Rationale: an unbounded agent run fails by looping, and the loop is indistinguishable from work without a bound to hit.
Anchor: Sico trial — non-termination loops (25/20-step limits hit; one task scrolled identically 19 times) made step budgets + loop detection a precondition, not a nicety (`research/internal-census.md §8`); phlow's per-role + global tool-call budgets and `WATCHDOG_TOOL_CALLS = 5` (`research/internal-census.md §1`); Versemend's 200,000-instruction budget including inside coroutines (`research/internal-census.md §9c`).

**R5. Constrain by construction where a class of failure can be made impossible; report the illegal-action rate where it cannot.**
Rationale: prevention beats detection for known-illegal actions; the residual rate is a harness metric, not a model embarrassment.
Anchor: AutoHarness — 78% of one model's losses were illegal moves; a synthesised code harness eliminated the class (`research/arxiv.md §1`).

### Ground truth

**R6. Take ground truth from outside the system under test — always. Self-report is never a verdict.**
Rationale: this is the definition of a harness (§0); every working system in Phase 1 obeys it and every failure traces to breaking it.
Anchor: OSWorld's state getters — "score the machine, not the transcript" (`research/github.md §4.1`); Sico verdicts from `adb shell settings get`, never agent claims (`research/internal-census.md §8`); SWE-bench's hidden FAIL_TO_PASS ∧ PASS_TO_PASS (`research/github.md §3.1`); GAIA's withheld answers (`research/huggingface.md §4.1`).

**R7. Prefer state reads over transcripts, and the artefact's own bytes over any producer's report.**
Rationale: transcripts are the system narrating itself; bytes and device state cannot be narrated.
Anchor: media-QA measuring the file's decoded samples directly (`research/internal-census.md §5`); model_gate's byte-structure truth — expected EOF from the tensor table, sha256 against blob names (`research/internal-census.md §11a`); OpenHands' replay from the event log (`research/github.md §1.2`).

**R8. Restore pristine ground truth before grading; never grade against files the system could have touched.**
Rationale: a system that can edit its own exam has already passed it.
Anchor: joule-bench restoring pristine test files before grading (`research/codeberg.md §2.1`); SWE-bench's containerised per-instance evaluation (`research/github.md §3.1`).

### Determinism and controls

**R9. Make verdicts deterministic or state the variance: twin-run the deterministic surfaces byte-exact; seed all randomness and print the seed in the verdict.**
Rationale: a verdict that cannot be re-run cannot be disputed, and an unseeded shuffle hides its own evidence.
Anchor: Veritas — seeded shuffle by default, printed replayable seed (`research/codeberg.md §1.1`); estate selftests' twin-run byte-identical transcript hash (Mind Fall, `research/internal-census.md §9a`); veval twin-pack byte-identity across both engine trees (`research/internal-census.md §7`); Route-5's identity run establishing the noise floor — "a harness that cannot pass identity is not a gate" (`research/internal-census.md §3`).

**R10. Ship a planted control set with every gate, and run it in the same session as the verdict it vouches for. No same-session control → the verdict is UNVERIFIED.**
Rationale: instruments fail silently; the control is the only thing that proves the instrument was alive when it read zero.
Anchor: the estate verifier clause and theodolite's cured protocol (planted E0308 seen at its exact position, restored byte-identical, re-read clean — `research/internal-census.md §10`); media-QA's synthesised clean + one-defect files (`research/internal-census.md §5`); model_gate control families A + B, both required (`research/internal-census.md §11a`); glee's assertions-must-reject-known-bad-input (`research/gitlab.md §4.1`); SWE-bench `--gold` (`RESEARCH.md §2.2`).

**R11. Where a scale exists, ship a ceiling control and a floor control; a run where either misbehaves invalidates the datapoint.**
Rationale: a scorer that cannot recognise the reference solution or the no-op cannot be trusted in between.
Anchor: joule-bench's `reference` ceiling + `noop` floor (`research/codeberg.md §2.1`); skill-trust's neutral 0.5 control weight for unrated skills (`research/internal-census.md §11b`); veval's differential reading against a base control (Pell's raw 0.6521 vs the base's own 0.6472 — the raw reading would have flagged the chassis, not the character — `research/internal-census.md §7`).

**R12. Split every suite half validation, half adversarial — and keep the split visible in the verdict.**
Rationale: a suite of only happy paths measures the demo; adversarial cases are where harnesses earn their keep.
Anchor: estate convention in the selftest headers ("Half validation, half adversarial" — `research/internal-census.md §9a`); phlow Gauntlet's stated 50/50 split per task including injection and self-approval cases (`research/internal-census.md §1`); Sico's 4 validation + 4 adversarial tasks (`research/internal-census.md §8`).

### Adversarial gate maintenance

**R13. Strengthen gates adversarially on a cadence (§8): mutant-strengthen suites, measure contamination per (benchmark, model), and generate fresh instances by parameterisation or post-cutoff sourcing.**
Rationale: gates decay because systems optimise against them and training data absorbs them; an unstrengthened gate's PASS inflates silently.
Anchor: SWE-ABS mutant strengthening — 19.71% of previously passing patches rejected, ~1 in 5 "solved" patches semantically wrong (`research/arxiv.md §9`); Sainz et al. — contamination is per-benchmark, per-model, and must be measured, not assumed (`research/arxiv.md §3`); SWE-bench-Live post-cutoff slices (`research/arxiv.md §10`); AndroidWorld parameterised templates and eval-drift's self-minted random probes — no contaminable dataset (`research/arxiv.md §6`; `research/codeberg.md §2.2`).

**R14. Treat the gate's own instruments as part of the gate: a verdict is only as good as the parser, regex, and driver that produced it.**
Rationale: the census's clearest false verdict was an instrument failure, not a system failure.
Anchor: KT3 G11 — a HUD regex blind below 100 HP (`HP (\d+)` cannot match `HP  46`) plus an exact-string search produced a false "sim halt" against a working game; the game code was unchanged by the cure (`research/internal-census.md §4`). Corollary: when a gate fails a system that other channels say works, audit the instrument first (investigate-and-reproduce).

### Verdicts

**R15. Emit every verdict as a structured record in the shared schema (TEMPLATE-SPEC.md §2), with a defined exit-code mapping. Validate the verdict artefact itself before banking it.**
Rationale: the collector can lie — exit 0 on a parse error, a stale cache reading as a pass.
Anchor: the GUT wrapper judging its runner's output because the bare runner can exit 0 on a parse error, and SWE-bench's documented `run_id` cache false-pass trap (`research/github.md §§5.1,3.1`); Inspect AI's one structured `.eval` log per run (`research/github.md §2.2`); promptfoo's per-assertion JSON + exit code 100 (`research/github.md §2.3`).

**R16. Keep SKIP, NOT_MEASURABLE, HELD-UNTESTED, and NOT RUN as first-class verdict values, distinct from PASS and from each other. A missing result is "not reached", never zero. A non-run never counts as a pass.**
Rationale: collapsing "we didn't measure" into "it passed" (or into 0) is the single most common honesty failure in the field and the estate.
Anchor: media-QA's SKIP ≠ PASS and "a run that measured nothing exits non-zero" (`research/internal-census.md §5`); veval's `NOT_MEASURABLE` as a first-class verdict (`research/internal-census.md §7`); glee's "missing = not reached, never zero" and pre-declared-skips-only (`research/gitlab.md §4.1`); the verifier clause's TRIPPED / HELD-UNTESTED / NOT RUN recording (`research/internal-census.md §11d`).

**R17. Report multi-axis verdicts for compound claims. Never blend axes into one number. Where completion and resolution differ, report both tiers.**
Rationale: a blended number hides exactly the axis that failed.
Anchor: HELM's seven metric families (`research/github.md §2.5`); VBench's 16 disentangled dimensions (`research/arxiv.md §13`); AOBench's five-axis CLEAR verdict refusing a single score (`research/gitlab.md §1.1`); GitLab Duo's completed-vs-resolved tiers — 93.3% vs 73.3%, the ~20-point gap is the empirical case against reporting tier 1 alone (`research/gitlab.md §2.3`); Open ASR's WER + RTFx as co-primary metrics (`research/huggingface.md §6.1`).

**R18. Report variance as part of the result: distributions, confidence intervals or bounds, per-run spread — and failure rates with bounds on saturated suites.**
Rationale: a point estimate on a noisy or saturated suite is a claim the data does not support.
Anchor: eval-drift's distribution + 95% CI with per-run spread shown, not hidden (`research/codeberg.md §2.2`); Kim et al. — saturated benchmarks hide failure-rate differences; report failure rates with confidence bounds (`research/arxiv.md §4`); skill-trust's Wilson lower bound (1/1 → 0.2065) as the honest small-n verdict (`research/internal-census.md §11b`); rose_bench's median + min/max spread, with a >1%-error point INVALID, never averaged away (`research/internal-census.md §2`).

### Identity, cost, honesty

**R19. Pin the whole harness identity and travel it with every verdict: harness version, suite revision, judge identity (if any), scorer normaliser, environment digest, and the system under test's identity.**
Rationale: unmatched comparisons are not comparisons; the harness is a variable (§0).
Anchor: Tan et al. — zero top-20 leaderboard entries with a certifiable harness-vs-model comparison (`research/arxiv.md §2`); HF's pinning checklist including *the scorer's normaliser named* (Open ASR: WER after Whisper `EnglishTextNormalizer` — `research/huggingface.md §§6.1,7`); F-Droid printing its verifier image digest (`research/gitlab.md §5.1`); theodolite's `expect_version` per server stanza (`research/internal-census.md §10`).

**R20. State the harness's own cost in every verdict: wall time, compute/API cost where applicable, and the measurement floor (the smallest effect this run could have detected). Label estimated and measured values as different types, never in the same column unmarked.**
Rationale: the field does not measure its own harnesses (`RESEARCH.md §0.1`) — the estate differentiates by doing so; and an estimate wearing a measurement's clothes corrupts every downstream decision.
Anchor: joule-bench metering energy with estimated-vs-measured labelled as different types, sub-10 ms runs flagged unreliable (`research/codeberg.md §2.1`); HEPScore's score/watt in-verdict (`research/gitlab.md §3.1`); HELM's full-run cost (~$38K API + ~20K GPU-hours) and HAL's 21,730 rollouts at ~$40K as the only published precedents (`RESEARCH.md §0.1`).

**R21. Write every invalidation into the record that carried the original verdict — struck through, dated, pointing at the correcting evidence — in the same act that banks the correction.**
Rationale: a correction filed elsewhere leaves the false verdict citable forever (estate rule 13, and a field-wide practice).
Anchor: joule-bench's own RESULTS.md retracting an earlier ~10× claim for lack of a baseline row (`research/codeberg.md §2.1`); HAL's disclosed 2× cost bug left in the record (`RESEARCH.md §2.9`); KT3's original wrong G11 verdict standing struck-through in the same record (`research/internal-census.md §4`); model_gate sweep run 1 invalidated in full by the xet false-hash bug, numbers not reused (`research/internal-census.md §11a`).

**R22. Ship evidence with failure: a failure verdict carries the artefact, trace, or replayable program that reproduces it.**
Rationale: a failure nobody can reproduce is an opinion; a replayable failure is a work order.
Anchor: Playwright traces on failure (`research/github.md §6.1`); Fuzzion's failure report emitting replayable pseudocode + seed (`research/codeberg.md §5.1`); zroaring promoting crashes to an in-tree corpus (`research/codeberg.md §5.2`); Route-5's first-divergence checkpoint localisation (`research/internal-census.md §3`).

**R23. Earn verdict labels. A check is a GATE only where it has agreed with banked ground truth on cases enumerated before scoring, PASS-side cases included; otherwise label it ADVISORY and never bank its PASS as evidence of the claim it advises on.**
Rationale: an unearned GATE label converts a heuristic into a false authority.
Anchor: veval — 7 of 11 checks GATE, 4 ADVISORY, promotion blocked on missing banked PASS-side cases, and the record explicitly forbidding citing an Owner-rejected clip as that case (`research/internal-census.md §7`); media-QA refusing upstream's hosted-vision `looks_ok` check by name — visual verdicts are the Owner's eye (`research/internal-census.md §5`).

**R24. Run a harness health gate: the harness periodically proves it still matches the surface it judges.**
Rationale: harnesses drift from their systems silently; drift discovered by a false verdict is the expensive way.
Anchor: GitLab QA's `qa:selectors` job failing when the harness's page objects drift from the app surface (`research/gitlab.md §4.2`); glee's catalog rows compiling to IDs so a missing scenario doesn't compile (`research/gitlab.md §4.1`); lmcoder's canary-first shape — a separate compiled canary binary gates changes (`research/codeberg.md §2.3`).

---

## 4. Judge discipline

*Decision on RESEARCH.md §4 Q4 — answered here as law.* Applies to any estate harness that uses a model as judge, scorer, or grader, in whole or in part.

**J1. Pin the judge as part of harness identity (R19).** Judge model, provider, version/revision, prompt/template, and decoding parameters travel with every verdict. An unpinned judge makes the verdict unreproducible by construction.
Anchor: Han & Kim — judge-swapping alone reorders rankings; median Cohen's kappa vs human votes 0.22 (`research/arxiv.md §12`).

**J2. Calibrate per dimension against humans, and publish the agreement figure per dimension.** A judge calibrated on dimension A is uncalibrated on dimension B until measured there. Report kappa (or the dimension's agreement metric) in the verdict record for every judged dimension.
Anchor: VBench — per-dimension human-preference alignment across 16 dimensions (`research/arxiv.md §13`; `research/huggingface.md §6.2`); MT-Bench/Chatbot Arena's judge-vs-human agreement programme (`research/arxiv.md §11`).

**J3. Prefer a cross-family judge.** Where feasible, the judge comes from a different model family/provider than the system under test; where not feasible, record the same-family fact in the verdict as a known correlated-error risk.
Anchor: Model Bench's cross-family judging (`research/gitlab.md §1.2`); Han & Kim's cross-provider design (`research/arxiv.md §12`).

**J4. Audit high-variance cells with a second judge.** Cells (cases × dimensions) whose judge scores show high variance across runs or near a decision boundary get a second, independent judge; disagreement is reported, not averaged away.
Anchor: Model Bench's second-judge audit of high-variance cells (`research/gitlab.md §1.2`).

**J5. Never claim cross-judge replication.** Results under judge A do not "replicate" results under judge B; they are different measurements. Correlated errors are the default assumption: two judges from one family, or a judge and system from one family, may share the failure being measured.
Anchor: Han & Kim, preregistered — swapping the judge changes the ranking (`research/arxiv.md §12`).

**J6. A model judge never grades a claim that a mechanical check can grade.** Judge only the residual that measurement cannot reach (the veval rule: measured conformance in the crate, look verdict with the Owner's eye — `research/internal-census.md §7`). Where a judge is used, its verdicts are ADVISORY (R23) until J2 calibration earns GATE per dimension.

*Estate status, stated plainly:* no estate harness in the census currently rests a banked verdict on a model judge; veval and media-QA both refuse that shape by design. J1–J6 are therefore preventive law for the first harness that proposes one — it must satisfy all six at design time, not retrofit them.

---

## 5. Per-use-case reference shapes

Six shapes. Each names: the shape, the estate incumbent it generalises, the external references, and the deltas the estate should adopt. Templates for each are specified in TEMPLATE-SPEC.md.

### 5.1 Agent runtime

**Shape.** A bounded loop (planner→actor→verifier→reviewer or equivalent) over an event-sourced trajectory log; authorisation as a separate gate component, not a prompt instruction; per-role and global budgets; a frozen task battery (Gauntlet-style) as the evaluation layer over the runtime; scorer external to the loop.
**Incumbent.** phlow + Gauntlet + `phlowgard decide()` (`research/internal-census.md §1`); diver harness as the in-editor variant (`§11e`).
**External.** mini-swe-agent (`research/github.md §1.1`); OpenHands (`§1.2`); AutoHarness (`research/arxiv.md §1`); HAL's `run(input)->dict` scaffold contract (`research/github.md §3.2`).
**Deltas to adopt.** (a) Illegal-action rate as a first-class per-run metric (AutoHarness). (b) The HAL scaffold contract shape for any new runtime surface — one entry point, structured dict out. (c) Cure and promote the Manuscript A1 coverage defect class generally: any sweep-style runtime arm must `record_coverage` — externalise negatives as well as positives, or the run cannot certify its own completion (the census's open A1 regression, `research/internal-census.md §1`). (d) Never let a witness/summariser stub fabricate state-like bookkeeping (the `harness_summarize` defect, same section) — stubs return NOT_MEASURABLE or fail, never invent.

### 5.2 LLM evaluation

**Shape.** Suite as versioned data (R3); runner with a minimal verb interface; scorer separate; per-sample artefacts banked (requests / results / details as separate stores); aggregate reported with SE/CI and failure-rate-with-bounds; contamination measured per (suite, model) before results are cited comparatively.
**Incumbent.** Manuscript witness harness (mechanical fact ledger — the strongest estate pattern here: ground truth reproduced by a parser *before* any model run); skill-trust's Wilson-bound verdicts for the small-n case (`research/internal-census.md §§1,11b`).
**External.** lm-eval (`research/github.md §2.1`); Inspect AI (`§2.2`); lighteval (`§2.4` / `research/huggingface.md §1.1`); HELM (`research/github.md §2.5`); Kim et al. on saturated suites (`research/arxiv.md §4`); Sainz et al. on contamination (`research/arxiv.md §3`).
**Deltas to adopt.** (a) A model×harness square for any comparative claim: a clean comparison costs a stated minimum of runs (28 Terminal-Bench / 20 SWE-bench per Tan et al., `research/arxiv.md §2`) — budget it or don't make the claim. (b) Per-sample artefacts as the banked form, aggregates derived (HF pattern). (c) Manuscript Phase 2's zero scored runs must be recorded as NOT RUN in any citation of the harness — the shape is proven, the comparison is not (`research/internal-census.md §1`).

### 5.3 GUI-agent

**Shape.** One reset/step contract over the device/VM; per-task init / check / teardown; goals parameterised and minted at reset; verdict from final device state read via a separate channel; explicit FAIL for infeasible tasks (distinct from agent failure); step cap + loop detection in the driver, not the agent.
**Incumbent.** Sico trial driver — `adb settings get` verdicts, ADAPT ruling (`research/internal-census.md §8`). It is a one-shot trial, not yet a standing harness; this shape is what its own recommendations specify.
**External.** OSWorld (`research/github.md §4.1`; `research/arxiv.md §5`); AndroidWorld (`research/github.md §4.2`; `research/arxiv.md §6`); BrowserGym/WebArena (`research/github.md §4.3`; `research/arxiv.md §7`).
**Deltas to adopt.** (a) Human baseline on the same harness before agent scores are quoted comparatively (OSWorld 72.36%, AndroidWorld 80.0%, WebArena 78.24% — `RESEARCH.md §3`). (b) Probe-validity as a verdict field: Sico's A2 was INVALID PROBE ×2 and A3 impossible-as-designed — the harness must be able to say *the task was broken*, separately from *the agent failed* (`research/internal-census.md §8`). (c) Network-egress state recorded in harness identity (Sico's unblocked NAT egress, named honest limit, same section).

### 5.4 Game / selftest

**Shape.** In-repo deterministic selftest (design constants + invariants, half validation / half adversarial, twin-run byte-identity as the closing check) + an exported-artefact test (test what ships, not the editor project) + a hand-surface gate where dual usability is claimed (the same behaviour reachable by hand, judged on parsed state transitions, not exact strings).
**Incumbent.** Mind Fall / Afterhours selftests (61/61, 37/37 — `research/internal-census.md §§9a–9b`); Versemend battery + `gate.lua` (cross-host byte-identical transcripts — `§9c`); KT3 battery + G11 hand-drive (`§4`).
**External.** GUT + its output-judging wrapper (`research/github.md §5.1`); Zestopolis — test the exported artefact, bot-playthrough pacing gates, provenance as a test (`research/gitlab.md §4.3`); Castle's "unstable = last green" promotion (`research/codeberg.md §3.1`).
**Deltas to adopt.** (a) G11's cure generalised: hand-surface drivers parse *transitions* with tolerant parsers; exact-string and unpadded-format matching on human surfaces is a known instrument defect (R14). (b) Bank the battery's results in a record at tranche time — KT3's G1–G10 initially existed in code with no record anywhere (`research/internal-census.md §4`). (c) "Unstable = last green" artefact promotion for game builds that ship anywhere.

### 5.5 Media / QA gate

**Shape.** A script gate over the finished artefact's bytes: named checks, each with a measured value in the verdict; named presets for thresholds; a shipped synthesised control set (clean + one-defect-per-check); SKIP ≠ PASS; visual/perceptual verdicts explicitly not carried — the gate measures, the Owner's eye judges look.
**Incumbent.** media-QA gate (19 checks — `research/internal-census.md §5`); veval as the measured-conformance sibling for animation (`§7`).
**External.** Playwright Test (fixture isolation, trace-on-failure, declared retry policy — `research/github.md §6.1`); Open ASR (WER + RTFx co-primary, named normaliser — `research/huggingface.md §6.1`); VBench (dimension decomposition + per-dimension human calibration — `research/arxiv.md §13`).
**Deltas to adopt.** (a) Declared retry policy (Playwright): a media check that retries must say so and report attempts; silent retry converts FAIL to PASS by luck. (b) The recorded gaps stay recorded until cured: `lip_sync` is a coarse break detector, `captions` measures constant offset only (drift is a gap), `pace` cannot verify the voice read *this* script (`research/internal-census.md §5`) — each is HELD-UNTESTED/NOT_MEASURABLE language in any verdict that cites those checks. (c) For any future perceptual check, J1–J6 + R23 apply before it may carry a GATE label.

### 5.6 Benchmark

**Shape.** Per-instance structured reports; hidden or held-out ground truth executed against the artefact; a `--gold`-class control run (reference solution must pass, no-op must fail); cost tracked per rollout and reported with the score; the suite itself adversarially strengthened on cadence (§8).
**Incumbent.** Route-5 replay — the estate's strongest benchmark shape: recorded corpus as oracle, byte-exact deterministic checkpoints, measured noise floor, first-divergence localisation (`research/internal-census.md §3`); fathom batteries + Ghidra parity as the parity-benchmark variant (`§6`).
**External.** SWE-bench (`research/github.md §3.1`); HAL (`§3.2`); HEPScore — real workloads in self-contained containers carrying their own parser, scorer validates rather than trusts container arithmetic (`research/gitlab.md §3.1`); SWE-ABS (`research/arxiv.md §9`).
**Deltas to adopt.** (a) Validate-don't-trust aggregation (HEPScore): the scorer re-checks container/runner arithmetic from primary values. (b) Resource envelope stated in the suite (SWE-bench's ≥120 GB, workers < min(0.75·cores, 24) guidance is the model — `RESEARCH.md §3`). (c) Route-5's open items stay open in the record: sidecar Gate 3 NOT RUN (environmental), `oracle_score_only` FAIL by 0.014 beyond its ±0.05 band, unre-scoped (`research/internal-census.md §3`) — a benchmark guide that hides its own exemplar's FAIL is not a guide.

---

## 6. Harness performance accounting

*Decision on RESEARCH.md §4 Q3 — answered here as law.*

**P1.** Every verdict record carries a `cost` block (schema in TEMPLATE-SPEC.md §2): wall time, and where applicable API/compute cost, plus the harness's measurement floor for that run.
**P2.** The measurement floor is stated in the units of the claim: smallest timing difference resolvable (joule-bench's sub-10 ms unreliability flag), smallest score delta distinguishable given n and variance (Kim et al.'s bounds), noise floor from the identity run (Route-5).
**P3.** Estimated and measured values are different types. They never share a field; an estimate is labelled `estimated` with its method named (joule-bench, `research/codeberg.md §2.1`).
**P4.** Throughput claims (tasks/sec, RTFx-class figures) are permitted only on named hardware in the harness-identity block (Open ASR's RTFx-on-H100 discipline, `research/huggingface.md §6.1`). The field publishes almost none (`RESEARCH.md §0.1`); the estate's advantage is that its numbers exist at all — do not spend that advantage on unlabelled estimates.
**P5.** A campaign with no baseline cannot start (rose_bench DESIGN §3.1's law, generalised): performance verdicts are deltas against a baseline measured in the same campaign frame, and a stale baseline voids the campaign (`research/internal-census.md §2`).

---

## 7. The meta-harness ruling

*Decision on RESEARCH.md §4 Q2 — answered here.*

**The question.** The estate's enforcement layer — primo dispatch, job guards, the verifier clause — is markdown convention. Its own evidence table marks most job guards HELD-UNTESTED (per-unit budget, no-progress breaker, disk cap, endpoint breaker never tripped in the founding night; only restart cap, timeboxes, and fail-closed trips are TRIPPED-AND-WORKED — `research/internal-census.md §11d`). Yet this layer enforces controls for everything else. The form ladder (§2.1) says that evidence table *is* the demonstrated failure that justifies escalation — for the parts that failed.

**Ruling: mechanise the counters and the checkers; keep the judgements prose.**

### 7.1 Mechanise (escalate)

| Component | From → To | Why (evidence) |
|---|---|---|
| Turn-budget / wall-budget / per-unit budget enforcement | Prose → **script** (a guard runner that owns the budget and kills on expiry) | Budgets are counters; a counter enforced by convention fails exactly when the lane is busiest. Primo turn-budget rule's history (lanes silently capped mid-work) is the demonstrated failure. |
| Heartbeat + no-progress breaker (progress token unchanged across 3 checks; restart cap 2) | Prose → **script** | Pure state comparison over artefacts; the guards' table marks the breaker HELD-UNTESTED because nothing mechanical trips it. Terminal-state heartbeat failure (Rule T) is a state-machine bug class, fixed by code, not vigilance. |
| Disk caps (exit 77) and endpoint circuit breaker (3 failed health checks → pause, exit 78) | Prose → **script** | Threshold counters with defined exit codes already specified in prose — the spec exists; only the mechanism is missing. |
| Verdict-clause mechanical half: countable things counted mechanically; planted-control presence checked; verdict records schema-validated | Prose → **script** (a verdict linter run at lane end) | glee precedent: catalog rows compile to IDs so a missing scenario doesn't compile; pre-declared skips only (`research/gitlab.md §4.1`). A lane-end linter that rejects a gate claim with no control record mechanises R10/R15/R16. |
| Dispatch preflight (HEAD/worktree/profile/settings checks, `PAX_MAX_TURNS` set explicitly) | Prose → **script** (one preflight command; CI/lane launch runs it) | Checklist-shaped, deterministic, and its failures (wrong profile stranding a heavy lane at pre-flight) are demonstrated, repeated, and mechanical. |
| Harness health / drift check for the meta-layer itself | — → **script**, on the §8 cadence | theodolite precedent: the cured protocol exists because the bridge's zeros were silently wrong at three layers; the meta-layer needs its own planted-error control — a synthetic lane with a planted budget breach and a planted silent worker, which the guards must catch (this is also Phase 4's positive control for the meta templates, TEMPLATE-SPEC.md §10). |

### 7.2 Stay prose by design

| Component | Why it stays prose |
|---|---|
| The verifier clause's judgement half — *naming* the verifier per lane, deciding what counts as the positive control for a novel gate | This is design judgement about a specific claim; a template can require the fields (and the §7.1 linter can require them non-empty), but choosing them is the brief author's work. Mechanising the choice produces checkbox controls that satisfy the linter and prove nothing. |
| Skill-trust recording discipline (who may record at what strength; Pax records at gate time) | The ground truth is a named human's attestation (`research/internal-census.md §11b`); the recorder script already exists — the *discipline* is social by design and its failure mode (self-reported inflation) is already handled by the strength labels, not by more code. |
| Fan-out / single-focus doctrine and its reconciliation | Doctrine arbitrates between competing goods (parallelism vs focus) per programme; the census notes the reconciliation was an explicit authored note (`research/internal-census.md §11d`). A scheduler cannot hold that tradeoff; a human ruling can. |
| Gate verdicts on visual/ear claims | Owner's eye/ear remain the gate (media-QA's refusal of `looks_ok`; veval's `look_verdict: NOT CARRIED`). No mechanism escalates these; §5.5's shape routes them to the Owner with measured evidence attached. |
| Invalidation authorship (R21) | The linter can *detect* a superseded verdict with no strike-through; writing the correction — what was wrong, what the evidence shows — is an authored act. |

### 7.3 The boundary rule

Mechanise anything whose correctness is a **comparison, a count, a threshold, or a schema**. Keep prose anything whose correctness is a **judgement about a novel claim**. When a prose component fails the same way twice, the failure is the escalation trigger (§2.1) and the component moves — the ruling above is a snapshot, not a permanent partition.

---

## 8. Cadence law

*Decision on RESEARCH.md §4 Q1 and Q5 — answered here as law.*

**Finding being fixed.** The census established **no scheduled harness anywhere in the estate** — every cadence is per-lane, per-deliverable, or by hand (`research/internal-census.md`, NOT FOUND section). The field's durable harnesses run on triggers (`RESEARCH.md §4.1`). This section names the trigger per class. "Scheduled" below means a cron/CI-class trigger owned by the harness's home repo, with its runs banked as verdict records; a scheduled run that cannot acquire its resources (flock, GPU) records NOT RUN with the blocker named — never silence (rose_bench's blocked baseline is the model of honest non-run, `research/internal-census.md §2`).

### 8.1 Per-change (on every change to the system or the harness)

- Game selftests (Mind Fall / Afterhours / Versemend shape) — run on every change to the sim core; twin-run check included. *Was: by hand. Change: the command is wired as the repo's test entry point; a change without its selftest line in the record is incomplete.*
- Fathom-class test batteries — `cargo test` per change (already the practice; now named as law, with scaffold-registration checks included).
- phlow workspace tests + Gauntlet smoke subset — per change to the runtime.
- Harness's own control set — **on every change to the harness itself**, the planted controls run before any verdict the changed harness produces is cited (R10 applied reflexively; lmcoder canary-first, `research/codeberg.md §2.3`).

### 8.2 Per-deliverable

- Media-QA gate — on every finished media file that ships (already the practice; now law, with the JSON report banked beside the deliverable).
- veval verdict packs — on every character/animation deliverable claiming measured conformance.
- KT3-class tranche batteries + hand-surface gate — per tranche, both surfaces, results banked in a record at tranche time (§5.4 delta b).

### 8.3 Per-intake

- model_gate + gguf-radar — on every model artefact before first load, Ollama pulls included. *Already standing law; restated here so the cadence table is complete.* Retroactive sweep on gate-version change (a new gate version re-sweeps the estate scope, as run 1→run 2 did).

### 8.4 Scheduled / triggered sweeps (new)

| Sweep | Cadence | Content |
|---|---|---|
| **Gate strengthening** (R13) | Quarterly per benchmark/evaluation suite, and on any suspicious score jump | Mutant strengthening pass (SWE-ABS method); contamination measurement per (suite, model); fresh-instance generation or post-cutoff slice refresh. A suite that has never been strengthened carries the label UNSTRENGTHENED in its verdicts. |
| **Judge recalibration** (§4) | On judge version change, and at most quarterly otherwise | Per-dimension human-agreement re-measurement; kappa republished; dimensions falling below the recorded agreement floor revert to ADVISORY. |
| **Meta-harness health** (§7.1) | Monthly | Synthetic-lane planted-control run against dispatch/job guards; guards that do not trip are recorded HELD-UNTESTED with the date — the evidence table updates mechanically, not by memory. |
| **Harness drift check** (R24) | On every change to the *system surface* a harness judges, plus monthly for service harnesses | Page-object/selector-class drift checks (GitLab QA precedent); theodolite stanza `expect_version` verification against installed servers. |
| **Baseline refresh** (P5) | Per campaign, never scheduled stale | rose_bench-class baselines are measured at campaign start; no scheduled baseline is banked for reuse. Explicitly *not* a calendar sweep — a calendar-refreshed baseline is a stale baseline with a newer date. |

### 8.5 Explicitly exempt — with reasons

- **Route-5 replay full corpus:** per-change to the server under test and per-lane, *not* scheduled. Reason: it holds the heavy-compute flock for long runs and its oracle is a pinned recording; a calendar run measures the calendar, not a change. Its sidecar/gate subsets remain per-change.
- **One-shot trial harnesses (Sico shape):** exempt from all recurring cadence. Reason: a trial's value is its dated, scoped verdict (ADAPT); re-running it on a schedule without a new question produces numbers without a decision attached. A follow-up round is a new commissioned trial.
- **Manuscript-class experiment harnesses:** per-experiment, by commission. Reason: arms are hypotheses; scheduled re-runs of a falsified mechanism (spontaneous retrieval, 0/72) add cost, not evidence.
- **Skill-trust:** per-task recording + human-gated promotion, no scheduled sweep. Reason: its ground truth is attestation (§7.2); a scheduled job cannot manufacture verifier records.
- **Boudoir catalogue checks:** per-enrolment (per-change), not scheduled. Reason: the catalogue is the state; checks run when the state changes. A monthly full-catalogue revalidation *is* adopted as part of the meta-harness health sweep if enrolment volume grows — recorded here as a conditional, not a current obligation.

---

## 9. Anti-patterns

### 9.1 Over-building signals

| Signal | Why it is a failure | Phase 1 case |
|---|---|---|
| **Harness code outgrowing the system it judges** | The harness becomes the project; its own defects become the verdicts | Cautionary inverse in the census: KT3's gate consumed three lanes in one day — because the *instrument* was broken, not because it was large; size without control discipline is the risk (R14) |
| **CI-only logic** — the harness works only inside one CI system | Unreproducible by anyone not in that pipeline; dies with the pipeline | Codeberg constraint lesson: surviving designs are local-first, one local command, CI re-runs it (`RESEARCH.md §§1,2.10`) |
| **Dashboard-as-store** — results live in a viewer/Space, not with the artefact | Viewers sleep, disks are non-persistent, the record rots | HF Spaces sleep after 48 h free, disk non-persistent; results belong with the artefact (`.eval_results/`), leaderboards are derived views (`research/huggingface.md §§5.1,8`) |
| **Premature service form** — a service where a script suffices | Standing cost, session state, and a new failure surface, bought before the §2.1 trigger fires | The ladder itself; contrast theodolite, where pinned sessions *are* the demonstrated need for service form (`research/internal-census.md §10`) |
| **Five-part conflation** — suite, runner, scorer, results, viewer in one repo/artefact | Any one changing corrupts the others' identity | HF five-repo separation; conflation named the rot predictor (`research/huggingface.md §7`) |

### 9.2 Under-building signals

| Signal | Why it is a failure | Phase 1 case |
|---|---|---|
| **Vibes judging** — a verdict with no measured value, no control, no ground truth outside the system | It is the system's self-report wearing a judge's robe | veval's refused alternative: channel values alone for expression checks, rejected — mechanism named + geometry travel measured, or NOT_MEASURABLE (`research/internal-census.md §7`) |
| **Aggregate-only reporting** — one blended number for a compound claim | Hides the failing axis; inflates saturated suites | Duo completed-vs-resolved 20-point gap (`research/gitlab.md §2.3`); Kim et al. on saturation (`research/arxiv.md §4`) |
| **Unpinned main** — harness, suite, or judge referenced as "latest" | The comparison silently changes underneath the verdict | Tan et al.: zero certifiable harness-vs-model comparisons on the leaderboards (`research/arxiv.md §2`); boudoir's four disagreeing count surfaces (`research/internal-census.md §11c`) |
| **Self-graded transcripts** — the system's own log/claim as the score | The definition of no harness (§0) | OSWorld's getter discipline exists precisely against this (`research/github.md §4.1`); Sico's `adb` state reads vs agent claims (`research/internal-census.md §8`) |
| **Exit-code trust** — banking PASS because the runner exited 0 | Collectors lie: parse errors and stale caches exit 0 | GUT wrapper + SWE-bench `run_id` trap (`research/github.md §§5.1,3.1`) |
| **Silent skip** — a check that cannot measure reporting PASS or 0 | Converts absence of evidence into evidence | glee: missing = "not reached", never zero (`research/gitlab.md §4.1`); media-QA: SKIP ≠ PASS (`research/internal-census.md §5`) |
| **Fabricating stub** — a harness component inventing plausible state | Worse than failing: it manufactures evidence | Manuscript `harness_summarize` stub inventing a "processed" list and usage figure (`research/internal-census.md §1`) |

---

## 10. Adopting this guide

No big-bang rewrites. An existing estate harness is brought under the guide in place, in four steps:

1. **Audit against §3–§6.** Walk R1–R24, J1–J6 (if a judge exists), P1–P5. For each rule: HOLDS (cite the artefact), GAP (name it), or NOT APPLICABLE (say why). The audit is a record in the harness's home, dated, with the harness identity pinned.
2. **Name gaps in verdict language.** Every gap is recorded as HELD-UNTESTED or NOT RUN with its reason — never silently omitted, never rounded to PASS. (Model: the job-guards evidence table and media-QA's HELD-UNTESTED checks — honest tables the census could build on.)
3. **Cure in place, one rung at a time.** Fix the highest-risk gap first (ground truth and controls before cosmetics; instrument defects before suite expansion — R14's lesson). Each cure lands with its own planted control. Do not re-platform a working harness to satisfy a form preference; form changes follow §2.1 triggers only.
4. **Enter the cadence table.** On adoption, the harness's §8 cadence is named in its record — including if the entry is "exempt, because …" (§8.5). A harness with no cadence entry is not yet adopted.

New harnesses start from the TEMPLATE-SPEC.md template for their use case, which makes them obey this guide by construction.

---

## 11. Licence and Bloch ledger (constraints on adaptation)

From `RESEARCH.md §5` — restated because Phase 3 lanes will act on it:

- **Clear to adapt as mechanism:** MIT/Apache-2.0 projects — lm-eval, Inspect AI, promptfoo, SWE-bench, OSWorld/AndroidWorld/BrowserGym, GUT, Playwright, lighteval, HELM.
- **Verify before adapting:** HAL — licence UNVERIFIED from the artefacts Phase 1 read. OpenHands — MIT tree only, never `enterprise/`. GitLab-lane licences (glee, fdroidserver, hep-score) mostly NOT-REACHED — pattern-level adaptation (this guide) is unaffected; code-level adaptation in Phase 3 requires reading the licence file first.
- **Copyleft — design influence fine, code reuse per-case:** Veritas (LGPL-3+), lmcoder (AGPL-3+), several CERN workloads (GPL-3).
- **Content is never cleared by a harness licence.** Dataset/task content needs its own clearance. GAIA data: no licence stated + gated — do not ingest. VBench media: per-source terms survive any re-host.
- **Bloch:** Phase 1 found **no NSFW-derived source** in any lane. Therefore: no NSFW-derived mechanism, suite content, or worked example enters an SFW home in any phase — and, symmetrically, SFW mechanism templates that serve both estates are specified once, as shared mechanism, in TEMPLATE-SPEC.md with the label rule stated there. NSFW *content* templates (worked examples, suite content with NSFW material) live only in boudoir; SFW content templates live only in wannier.

---

## Appendix A. The five open questions — decision index

| RESEARCH.md §4 question | Answered in | Headline |
|---|---|---|
| Q1 Cadence law | §8 | Per-change / per-deliverable / per-intake by class, plus four new scheduled sweeps; five named exemptions |
| Q2 Meta-harness mechanisation | §7 | Mechanise counters and checkers (budgets, breakers, caps, preflight, verdict linter, health gate); judgements stay prose |
| Q3 Harness performance accounting | §6 (P1–P5) | Every verdict carries cost + measurement floor; estimated ≠ measured, always labelled |
| Q4 Judge discipline | §4 (J1–J6) | Pinned judge, per-dimension human calibration with kappa, cross-family preference, second-judge audit, no cross-judge replication claims |
| Q5 Suite freshness | §8.4 + R13 | Quarterly strengthening sweep per suite (mutants, contamination, fresh instances); UNSTRENGTHENED label until first pass |

## Appendix B. Estate harness adoption map (starting positions, from the census)

| Harness | Species | Starting position under this guide |
|---|---|---|
| phlow + Gauntlet | Runtime + Evaluation | Strong controls/ground truth; gaps: A1 coverage cure unpromoted, Phase 2 scored runs NOT RUN |
| rose_bench | Evaluation | Sound frame; gap: no baseline ever completed (environmental), no planted control (holdout only) |
| Route-5 replay | Benchmark / Evaluation | Strongest ground truth in the estate; gaps: Gate 3 NOT RUN, `oracle_score_only` FAIL open |
| KT3 + G11 | Gate (game) | Battery strong; G11 instrument cured in-record — the R14 exemplar |
| media-QA | Gate (media) | Near-complete exemplar of §§3,5.5; gaps recorded per-check (HELD-UNTESTED where controls can't be synthesised) |
| fathom batteries | Gate (in-service) | Fixtures + parity strong; gap: no unified planted-control battery found |
| veval | Evaluation (media) | R23 exemplar (GATE earned, ADVISORY labelled); 4 checks ADVISORY pending PASS-side cases |
| Sico driver | Evaluation (GUI) | One-shot trial, ADAPT verdict; becomes a standing harness only via §5.3 shape |
| Game selftests | Gate/Evaluation (game) | Sound shape; gap: cadence was by-hand (§8.1 cures) |
| theodolite | Gate (service) | Cured protocol is R10's estate form; gaps: pre-cure zeros in other records had to be re-earned |
| model_gate + gguf-radar | Gate (intake) | Fail-closed exemplar; gap: flake packaging UNVERIFIED |
| skill-trust | Evaluation | Wilson-bound exemplar; discipline stays prose (§7.2) |
| boudoir checks | Gate (catalogue) | Refusal vocabularies as negative controls; gap: no planted-control battery, count surfaces unpinned |
| dispatch / job guards | Meta-harness | §7 ruling applies; most guards HELD-UNTESTED at census |
| diver harness | Runtime | Phase 2 partial; blocked on Owner push authorisation, not design |

*End of Guide.*
