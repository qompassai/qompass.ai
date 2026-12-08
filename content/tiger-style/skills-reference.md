# Skill Trust — outcome evidence, maturity, and ranking (D-1068)

One job: make the estate's skill catalog carry what Zep Agent Skills
(arXiv:2611.01386v1, §5.4) carries and ours did not — a recorded,
verification-labelled outcome history per skill, a trust number that
stays honest at small n, and retrieval ranking that uses those outcomes
instead of keyword relevance alone. Tool: `~/workspace/bin/skill-trust.py`
(stdlib Python 3.12+). Canonical outcome log: `outcomes.jsonl` beside
this file. Design record: `~/workspace/zep-deltas-20261107/REPORT.md`.

## The schema (for new skills, and existing skills at next revision)

Add one block under the existing `metadata:` mapping in SKILL.md
frontmatter. No other frontmatter change.

```yaml
metadata:
  evidence:
    strength: independent        # none | self-reported | reviewer | independent
    supporting-families: 1       # count of strongly verified attempt families
    maturity: provisional        # provisional | corroborated | established
```

Field contracts:

- **strength** — the verification strength of the evidence the skill's
  admission rests on, set from the *verifier's identity*, never from a
  claim: `independent` = a deterministic gate (test suite, clippy/lint
  gate, checksum/read-back) or the Owner's own verdict; `reviewer` = a
  separate reviewer (another agent/model, or Pax gating a worker's
  output); `self-reported` = the executing agent's own report, unchecked;
  `none` = asserted, no evidence. An agent recording its own work can
  claim at most `self-reported` for it.
- **Recording discipline (Owner ruling, 2026-11-22, decision walk #2 D3)** —
  rated weight comes only from `reviewer` or `independent` records. Lane
  briefs no longer ask a finishing agent to record its own outcomes as the
  default path: Pax records outcomes at gate time with `reviewer`
  verification (or `independent` where a deterministic gate or the Owner's
  verdict supplies it). A lane that does record its own work must label it
  `self-reported` at recording time — bookkeeping only, never presented as
  rated evidence at audit.
- **supporting-families** — how many distinct task attempts (families)
  with strongly verified decisive outcomes support this skill. Retries
  of one task are one family.
- **maturity** — the tier as of the last human promotion: `provisional`
  (1 family), `corroborated` (≥2 families), `established` (Wilson trust
  ≥ 0.60). This field is *declared state*: it changes only by a human
  (Pax/Owner) editing the file after an audit proposes the change.
  Admission and promotion stay human-gated — no auto-admission (D-1068
  keeps the memo's reject of Zep's auto default).

Skills without the block are not defective; they are *unrated*, and the
outcome log carries their state until their next revision adds it.

## The outcome log

One JSON object per line. Fields:

| field | contract |
|---|---|
| `ts` | ISO 8601 UTC timestamp of the use |
| `skill` | canonical id: directory name, lowercase, `_` folded to `-` |
| `outcome` | `success` \| `failure` \| `partial` \| `abandoned` |
| `verification` | `none` \| `self-reported` \| `reviewer` \| `independent` |
| `verifier` | who/what verified; **required** when verification is `reviewer` or `independent`, else null |
| `family` | task-attempt id; all retries of one attempt share it |
| `evidence` | pointer to the run/report artifact (D-713), or null |
| `seeded` | true only for records backfilled from existing reports; live records are false |

Counting rules (the scorer enforces them): a family's final record is
its outcome; only success/failure outcomes with `reviewer` or
`independent` verification count as supporting families and as *trials*;
partial, abandoned, and weakly verified records are kept as bookkeeping
(`excluded`) and move nothing.

## The statistics

- **Trust** = lower bound of the 95% Wilson score interval of the trial
  success rate. 1/1 → 0.2065; 2/2 → 0.3424; 48/50 → 0.8654; 0 trials → 0.
- **Search weight** = `(k·n/(n+1) + s) / (k + t)`, k = 2 (estate
  parameter: the prior is worth two trials), n = supporting families,
  s/t = trial successes/trials. Verified failures push it below the prior.
- **Ranking** = lexical score × search weight. Candidates with no strong
  evidence (unrated) keep the neutral weight 0.5 — today's outcome-blind
  order is the control and is preserved for them until evidence exists.

## Procedure

1. **After using a skill on a task**, the finishing agent records the
   outcome before reporting done:
   `skill-trust.py record --skill <id> --outcome <o> --verification <v>
   --family <task-id> [--verifier <who> --evidence <path>]
   [--friction <efficiency|friction|waste>]`. The optional friction
   tag (Owner ruling 2026-12-06) is bookkeeping only: it records
   "succeeded wastefully" for Pass 2 of the two-pass review and is
   never read by aggregation — it cannot affect trials, trust, or
   weight.
   Retries of the same task reuse the same `--family`. Claim
   `reviewer`/`independent` only when a named verifier actually checked
   the result, and point `--evidence` at the artifact.
2. **When choosing between skills**, run `muse.skill_search` as usual,
   save the candidate names in order to a JSON file
   (`[{"name": "..."}]` — or include numeric `"lexical"` scores if a
   future search exposes them), then `skill-trust.py rank --candidates
   <file>` and prefer the re-ranked order. Weights can reorder
   candidates; they never make an unlisted skill appear.
3. **Weekly**, the two-pass skill-review cycle (Pax-owned cron
   `skill-two-pass-review`, shape in `references/TWO-PASS-REVIEW.md`)
   runs `skill-trust.py audit`: it compares each declared evidence
   block against the log-computed tier and lists log-only skills. Act on DRIFT lines by editing the
   frontmatter (a promotion) or by recording the missing outcomes —
   never by editing the log's history.
4. **At admission of a new skill**, set its evidence block from the
   candidate record: strength from the admission evidence's verifier,
   supporting-families from the log, maturity `provisional` unless the
   computed tier already justifies more and the human gate agrees.

## Non-goals

No auto-admission, no auto-promotion, no vector retrieval, no change to
`muse.skill_search` itself (the re-ranker consumes its output). The
paper never measured this ranking; the estate adopts it on mechanism
fit, with the outcome-blind order retained as the control for unrated
skills (memo §2, item 9).

---

# Weekly two-pass review — the skill-review loop's home

**Provenance.** The canonical shape of record is
`~/workspace/custom-skills/local-memory-curation/references/TWO-PASS-REVIEW.md`
(adopted under D-1065, Owner 2026-11-06, from §8.2 of the estate's
Harness2 review). That shape names two loops — memory curation and
skill review — but when D-1065 landed, only memory curation had an
editable instruction file; the platform skill loop has none. This
file closes that gap (Owner: "fix the gap curatively", 2026-11-07):
the skill-review loop now runs as the Pax-owned weekly cron
`skill-two-pass-review`, governed by this instantiation of the shape,
with `skill-trust.py audit` (D-1068) as its instrument of record.

**Loop records.** The canonical skill tree `~/workspace/custom-skills/`,
the outcome log `../outcomes.jsonl`, and the friction/bloch records
filed since the last cycle. Inputs are what accumulated since the
last cycle — not a fresh trawl of the estate.

## Pass 1 — Drift (skill records)

- **Conflicting rules** — two skills (or a skill and a standing file)
  whose instructions cannot both be followed as written. Cite both.
- **Bloated skills** — SKILL.md material past its trigger's need:
  length, duplicated content, sections nothing routes to.
- **Broken pointers** — references to files, tools, decisions, or
  paths that moved, were renamed, or no longer exist.
- **Evidence gaps** — the audit's GAP lines: skills with recorded
  outcomes but no frontmatter evidence block, and skills whose block
  exists but whose log has outgrown it.
- **Maturity drift** — the audit's DRIFT lines: declared maturity that
  no longer matches the log-computed tier, in either direction.

A finding names the artifacts at both ends or it is not a finding.

## Pass 2 — Friction

Inputs: D-1064 friction records and bloch candidates filed in the
window, failed runs that touched skills, and the audit's excluded
bookkeeping (weakly verified outcomes that moved nothing — a pattern
of exclusions is itself a signal). **Group by cause before
proposing**; ungrouped signals are recorded as ungrouped.

### Cause taxonomy (fixed vocabulary)

Every friction signal is grouped under exactly one cause from this
fixed table before any proposal is drafted. A signal that matches
no cause is recorded as `unclassified` and routed to human review —
it is never force-fit. The deterministic attributor in the
SKILLTIDE build (`attribute2`) applies this same table over
harvested cases; its output is a draft grouping for this pass,
never a disposition.

| Cause | Routed to | Meaning |
|---|---|---|
| routing-error | skill-entry | the wrong skill (or wrong section) was engaged |
| contract-gap | skill-contract | a tool/command contract the skill relies on is missing or wrong |
| workflow-gap | skill-workflow | the procedure's order, checks, or state claims are wrong or stale |
| missing-check | skill-workflow | a verification step the procedure needs does not exist |
| script-defect | skill-script | code the skill ships is defective |
| tool-service-defect | platform-engineering | the estate tool beneath the skill failed |
| capability-gap | platform-engineering | the capability does not exist; not a skill edit |
| unclassified | human-review | no cause matched; a human groups it |

Causes routed to platform-engineering are NOT skill proposals: they
leave this cycle as tooling commissions or gap records, the way the
originals programme's fathom tooling-gap commissions already work
by hand.

### Backflow from the previous cycle

Before new proposals are made, the cycle reports, for each proposal
APPLIED in the previous cycle: **resolved** (follow-up uses under
the proposal's named watch conditions recurred without the problem,
on reviewer/independent evidence), **unresolved** (the problem
recurred on strong evidence — the proposal re-enters this cycle as
a discrepancy case), or **pending** (no strong follow-up evidence
yet; weak follow-ups are noted and decide nothing). A cycle record
with no backflow section is incomplete.

## Proposals — capped at three per cycle

Each proposal carries its cause group, evidence (signal count +
pointers), the specific change, and the expected effect. **Zero
proposals is a valid cycle outcome** (the NO_ENTRY discipline): a
review that must produce a lesson will eventually invent one. A
fourth real cause is named in the cycle record as deferred-by-cap,
with its evidence.

## Application boundary

Per the canonical shape's §8.3 tier, by file type, not confidence:

- **Auto-apply** only pointer-class fixes in skill files:
  broken-pointer repairs, reference updates after a rename,
  typo-level corrections.
- **Proposals only, never auto-applied:** evidence-block additions
  and maturity promotions (declared state is human-gated, D-1068),
  and — without exception — anything touching guardrails, permission
  boundaries, or safety policy.

## Review of the cycle's own changes

The cycle runs as a scheduled agent; its record and proposals are
delivered to the main chat, where the Pax/Owner gate is the
different-agent review the canonical shape requires. The cycle
record states this each cycle.

## Cycle record

Filed at `~/workspace/skill-reviews/cycle-<YYYY-MM-DD>.md`:

1. Passes run (drift findings count, friction signals by cause
   group).
2. Proposals (≤3), each with evidence and disposition.
3. Auto-applied fixes, listed by file.
4. NO_ENTRY lines for any pass that found nothing it could back
   with evidence.
