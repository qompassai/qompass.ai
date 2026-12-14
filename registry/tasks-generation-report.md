# Tasks Registry — generation report

- Snapshot: `sha256:c7c9534013f2da462816e12522605a8f03793135ce2c537bd89bd2ec3cfb4c62`
- Generated at: 2026-12-14T14:15:00Z
- Census tool: export-cron-tasks 1 (cron task census export, `cron-task-census-export/1`)
- Census export sha256: `f2b6a9233eaa677647a7cc8aa8a595ad725b93cc63793afb6ff57a17ce8ae6f2`
- Census export generated at: 2026-12-14T14:15:00Z
- Adapter: build-task-snapshot-from-export.py 1 — definitions read from hatch (the census host), at the paths the census names; verbatim assertions held per definition (file sha256, frontmatter id and title, issue lists).
- Entries published: 136
- Definitions excluded by the SFW scope filter: 0
- Entries withheld (not well-formed): 0
- Prior entries removed by naming: 0

## Method

Population: every task definition in the cron task
census export of record — the scheduled-job definition
files under `~/workspace/cron.d/` on hatch (the
definition the fleet merge audit's registry census
adopted). Identity: a definition's identity is its
file (frontmatter `id` is not unique — archived
re-dispatch copies share ids); an entry's `name` is
the file name minus a trailing `.md`. Field sources:
id / title / mode / enabled / schedule / owner from
the definition's frontmatter, carried verbatim under
the adapter's assertions; the schedule is carried as
the raw scalar map as written, and `schedule_text` is
its deterministic one-line rendering; verification is
the census's own verify verdict, carried verbatim;
`version` is the derived content hash (SHA-256 over
the definition file's bytes, short form). Scope: only
definitions whose censused `content_label` is `sfw`
enter the registry; the filter is applied by the
adapter and every exclusion is named below. Malformed
entries are withheld by this generator and named
below (DESIGN §4.2).

## Definitions carrying no title (of record)

- `agentic-feature-tour__daily@10:51:00` — frontmatter carries no title (id: `agentic-feature-tour`, mode: task)
- `heartbeat__interval@30m` — frontmatter carries no title (id: `heartbeat`, mode: heartbeat)

## Frontmatter ids shared by more than one definition

- `distill-grpo-run-dispatch` — `distill-grpo-run-dispatch__runonce@2026-10-18T12:51:00`, `distill-grpo-run-dispatch__runonce@2026-10-18T13:55:00`
- `hermes-steals-dispatch` — `hermes-steals-dispatch__runonce@2026-10-18T16:51:00`, `hermes-steals-dispatch__runonce@2026-10-18T16:51:00.md.1792367544`
- `idea-builds-dispatch` — `idea-builds-dispatch__runonce@2026-10-18T19:51:00`, `idea-builds-dispatch__runonce@2026-10-18T22:51:00`
- `lumen-factory-v3-dispatch` — `lumen-factory-v3-dispatch__runonce@2026-10-18T11:15:00`, `lumen-factory-v3-dispatch__runonce@2026-10-18T13:50:00`
- `ncm-trial-check` — `ncm-trial-check__runonce@2026-10-18T20:36:00`, `ncm-trial-check__runonce@2026-10-18T22:50:00`
- `night-fanout-wake-report-20261201` — `night-fanout-wake-report-20261201__runonce@2026-12-01T08:00:00`, `night-fanout-wake-report-20261201__runonce@2026-12-01T16:00:00`, `night-fanout-wake-report-20261201__runonce@2026-12-02T08:00:00`, `night-fanout-wake-report-20261201__runonce@2026-12-02T19:00:00`, `night-fanout-wake-report-20261201__runonce@2026-12-03T19:00:00`, `night-fanout-wake-report-20261201__runonce@2026-12-04T19:00:00`, `night-fanout-wake-report-20261201__runonce@2026-12-05T19:00:00`, `night-fanout-wake-report-20261201__runonce@2026-12-06T20:00:00`
- `ntranch-morning-rollup` — `ntranch-morning-rollup__daily@07:00:00`, `ntranch-morning-rollup__daily@07:51:00`
- `phlow-build-progress-reporter` — `phlow-build-progress-reporter__interval@45m`, `phlow-build-progress-reporter__interval@45m.md.1791344668`
- `qompass-morning-rollup` — `qompass-morning-rollup__daily@07:00:00`, `qompass-morning-rollup__daily@07:51:00`
- `trials-run-dispatch` — `trials-run-dispatch__runonce@2026-10-19T08:51:00`, `trials-run-dispatch__runonce@2026-10-19T19:30:00`
- `weekly-spec-version-watch` — `weekly-spec-version-watch__weekly@Mon-09:51:00_user_current`, `weekly-spec-version-watch__weekly@Mon-09:51:00_user_current.md.1791344689`
- `workshop-reminder-aiforce-amer` — `workshop-reminder-aiforce-amer__runonce@2026-10-07T06:30:00`, `workshop-reminder-aiforce-amer__runonce@2026-10-07T06:30:00.md.1791344672`

## Exclusions (named, per DESIGN §4.2)

- None.

## Entries withheld — not well-formed (named, per DESIGN §4.2)

- None.

## Prior entries removed by naming (per DESIGN §4.2)

- None.
