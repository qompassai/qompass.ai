## Skill first, server on evidence

Skill-first, server-on-evidence : new thin capabilities start as triggerable skills, not MCP servers. A capability graduates to an MCP server only on demonstrated need for state, enforcement (a decide()-class gate), a daemon, or multi-client/registry reach. Existing servers are never dismantled into skills. Companion doctrine: trigger-scoped tool loading — deterministic config decides what tools CAN load in a session/role, the triggered skill decides what SHOULD, phlowgard still decides permission. Trigger matching is model-probabilistic and never the only gate in front of a consequential tool.

## The format

Custom skills live in `~/workspace/custom-skills/<name>/` (skill dirs carry the `local-` prefix): `SKILL.md` holds the operational core, bulky docs go in `references/`. Build them with the skill_creator skill, then verify with `muse.skill_search`. They load on demand — style guides belong in skills, not in this file. The Tiger Style family (`tiger-style-lua`, `tiger-style-typescript`, `tiger-style-cpp`, `tiger-style-c`, `tiger-style-zig`, `tiger-style-scala`, `tiger-style-nix`, `tiger-style-go`, `tiger-style-python`, `tiger-style-rust`, `tiger-style-mojo`, `tiger-style-odin`, `tiger-style-kotlin`) began as thirteen language guides and has grown to 73 skills (count verified 2026-12-01) — those languages plus many more, and tool/domain guides (Blender, Vulkan, Slint, FFmpeg, CMake, and others): when writing or reviewing code in any covered language or domain — even if it is only part of the work, or adding it would improve the project — load the matching skill's SKILL.md (and its `references/` guide for depth) before writing code.

## The wider alignment

Agentic AI Foundation convergence: Agent Skills (Anthropic), Open Responses (OpenAI), OpenEnv (HF), and OpenSandbox (Alibaba) joined MCP + A2A under the Agentic AI Foundation (announced 2026-10-22). The estate's skill format and phlow's provider layer track these specs when they next change — no preemptive migration. OpenSandbox gets a study-level read against buccaneer's Nix sandbox before any adoption (note filed in the buccaneer SPEC).

## Evidence — what a skill has earned

One job: make the estate's skill catalog carry what Zep Agent Skills
(arXiv:2611.01386v1, §5.4) carries and ours did not — a recorded,
verification-labelled outcome history per skill, a trust number that
stays honest at small n, and retrieval ranking that uses those outcomes
instead of keyword relevance alone.

### The evidence block

Add one block under the existing `metadata:` mapping in SKILL.md
frontmatter. No other frontmatter change.

```yaml
metadata:
  evidence:
    strength: independent        # none | self-reported | reviewer | independent
    supporting-families: 1       # count of strongly verified attempt families
    maturity: provisional        # provisional | corroborated | established
```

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
