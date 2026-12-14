# `qompass-task-index/1` — format specification

The machine-readable task registry of qompass.ai: a
generated snapshot of the estate's cron task census,
published as static documents. Design of record:
`~/workspace/qompass-registry-design-20261209/DESIGN.md`
(§2.2 data model, §2.3 envelope, §3.3 endpoints, §4 update
flow, §5.4 Bloch law), applied to task definitions by the
Owner's Decision 24 (2026-12-14). This document specifies
the format in full; the generator
(`scripts/generate-task-registry.py`) and its gate proofs
(`scripts/test-generate-task-registry.py`) are the
conformance suite.

## 1. Shape of the publication

The registry is a **snapshot**, never a database. One
census run produces one snapshot; a snapshot supersedes
the previous one whole (DESIGN §4.3). Nothing is edited
in place: a corrected entry is a new snapshot in which
the entry differs, with the old value preserved in the
entry's `history[]`.

Two documents are served, both static files under the
site's `public/` tree:

| Document | Path |
|---|---|
| Index | `GET /registry/tasks/v1/index.json` |
| Per-entry | `GET /registry/tasks/v1/<name>.json` |

The format is **index-first**: summary fields live in
the index; heavy fields (the schedule map, issue lists,
history) live only in the per-entry document. The
endpoints serve metadata and provenance only — never
definition bodies, and no execution verb: the registry
indexes the estate's scheduled-job definitions; it never
runs one.

The generator also consumes an intermediate **snapshot
document** (`registry/tasks-snapshot.json`, committed
with the site tree) and emits the pages' data module
(`src/pages/task_registry_data.rs`) from the same
inputs, so the data module and the endpoints can never
disagree about which census they speak for.

## 2. The census export and the envelope (§2.3)

The census of record for tasks is the scheduled-job
definition files under `~/workspace/cron.d/` on hatch —
the definition the fleet merge audit's registry census
(P0b) adopted. It is carried by a census export document,
`cron-task-census-export/1`, produced by
`scripts/export-cron-tasks.py` on the definitions' host.
The export follows the gunsmith census export's envelope
discipline (DESIGN §2.3): a `format` string, a `snapshot`
block (`generated_at`, `census_tool`, `census_version`,
`source_snapshot_id`), and `entries`, one per definition
file, each carrying a `census` block (the facts read
mechanically from the file) and a `verify` block (the
census's own verdict; its issue list is the census block's
issue list, derived from one surface, so the two are
identical by construction). `source_snapshot_id` is
`sha256:<hex>` over the canonical JSON of `{entries}` —
canonical JSON being object keys sorted recursively with
no insignificant whitespace — so the id is identical
across differing `generated_at` values: the timestamp is
envelope, not content.

Every document in the index format — the snapshot, the
index, each per-entry document — carries the same
envelope:

```json
{
  "format": "qompass-task-index/1",
  "snapshot": {
    "generated_at": "2026-12-14T00:00:00Z",
    "census_tool": "export-cron-tasks",
    "census_version": "1",
    "source_snapshot_id": "sha256:…"
  },
  "entries": [ … ]
}
```

- `format` — the string `qompass-task-index/1`.
- `snapshot.generated_at` — UTC, `YYYY-MM-DDTHH:MM:SSZ`;
  the moment the snapshot document was derived.
- `snapshot.census_tool` / `census_version` — the census
  tool that produced the census of record and its
  version, carried from the census export's envelope.
- `snapshot.source_snapshot_id` — the id of the census
  output this snapshot was derived from, in the census
  export's own form (`sha256:<hex>`). Any registry
  document can be traced to exactly one census run
  through this id. Derivation is deterministic: two
  snapshot documents derived from the same census output
  over unchanged files carry the same entries (only
  `generated_at` may differ).

The snapshot document additionally carries a `derivation`
block (adapter name, the census export's own sha256 and
generation time, the reading host, the assertions
applied) and an `excluded` list (§5). The served
documents do not carry `derivation` or `excluded`;
exclusions are published in the generation report
(`registry/tasks-generation-report.md`), which is part
of the snapshot's record.

## 3. The entry

One entry per task definition file, with every field's
source of truth named (DESIGN §2.2). A field with no
named source does not ship.

**Identity.** A definition's identity of record is its
**file**, because the frontmatter `id` is not unique —
archived re-dispatch copies share ids (118 distinct ids
over 136 files at the first census). An entry's `name`
is the file name minus a trailing `.md`; archive copies
renamed with a `.md.<epoch>` suffix keep that suffix in
their name, so every name is unique.

| Field | Source of truth |
|---|---|
| `name` | the definition's file name (see identity, above) |
| `id` | frontmatter `id`, via the census — asserted equal to the file's parsed id |
| `file_name` | the census (the definition's file name, whole) |
| `home` | the census (`cron.d`) |
| `source_path` | the census (the file's path on the census host) |
| `title` | frontmatter `title`, verbatim (the estate scalar rule: folded lines joined with a single space), asserted equal to the censused value; `null` when the definition carries none — two definitions of record carry no title, and none is invented for them |
| `mode` | frontmatter `mode`, verbatim (`task`, `heartbeat`, …) |
| `enabled` | frontmatter `enabled`, verbatim; renders `true` only when the definition states `enabled: true` |
| `schedule` | frontmatter `schedule`, as the raw scalar map as written — only the keys the definition states, among `kind`, `timezone`, `at`, `every`, `time`, `dow`, `dom`; list scalars (`[Tue, Fri]`) are carried as their comma-joined items (`Tue, Fri`) |
| `schedule_text` | derived at generation: the deterministic one-line rendering of `schedule` (§4) |
| `owner` | frontmatter `owner`, verbatim — the definition's owner surface (e.g. `goal:<slug>`) where it carries one; empty when absent |
| `version` | derived: the short form (first 12 hex chars) of `content_sha256` |
| `content_sha256` | derived at census: SHA-256 over the definition file's bytes (§4) |
| `verification.status` | the census's verify verdict, verbatim (`well-formed` / `malformed`) |
| `verification.issues[]` | the census's issue list, verbatim |
| `provenance.content_label` | the definition's Bloch label as determined at census (§5) — `sfw` for every published entry |
| `provenance.label_source` | `frontmatter` (an explicit `metadata.content_label`) or `home-default` (the home rule of §5) |
| `history[]` | prior snapshots (§6) |

## 4. The content hash and the schedule rendering

Task versions are **derived content hashes**, as skill
versions are: a content change *is* a version change,
mechanically, and anyone holding the file can verify it.
No authored version field exists or is consulted. A task
definition is a single file, so `content_sha256` is
SHA-256 over the file's bytes — the single-file form of
the canonical content hash; the adapter re-reads the
file and asserts the digest before anything is derived
from it.

`schedule_text` is derived deterministically from the
stated schedule map, per kind — `runonce at <at>
(<timezone>)`; `interval every <every> from <at>
(<timezone>)`; `daily at <time> (<timezone>)`; `weekly
on <dow> at <time> (<timezone>)`; `monthly on day <dom>
at <time> (<timezone>)` — with any component the
definition does not state omitted, and any other kind
rendered as its stated key/value pairs in census order.
It is a rendering, never a source: the map is the fact
of record.

## 5. Appearance gates (DESIGN §4.2) and the label rule

An entry appears in a published snapshot only through
these gates; every failure is **named in the generation
report**, never silently dropped:

- **Scope.** Only a definition whose censused
  `content_label` is `sfw` enters the entry list. The
  label is determined at census: an explicit
  `metadata.content_label` in the definition's
  frontmatter governs when present; otherwise the home
  rule applies — cron.d on hatch is the qompassai lane's
  own task store, labelled `sfw` (the labelling the P0b
  census applied to all 136 definitions), with
  `label_source` recording which rule produced each
  entry's label. (This differs from the skill surface,
  where a skill with no label is excluded: a task
  definition's label is a census determination, not a
  frontmatter claim, so absence of an explicit label is
  not an exclusion ground — an explicit non-`sfw` label
  is.) The adapter applies the filter while building the
  snapshot and names every exclusion in the snapshot's
  `excluded` list with its reason; the generator
  independently refuses — failing the build by name —
  any entry in its input whose label is not `sfw`, so an
  out-of-scope entry can only reach the public index by
  defeating two gates, not one.
- **Well-formedness.** An entry whose verify verdict is
  not `well-formed` is withheld from the index, the
  per-entry documents, and the pages' data, and named in
  the generation report with its issues. The census
  keeps the malformed entry; the fix is commissioned
  against the census, not the registry. The verify rule:
  the frontmatter parses to a mapping, `id` is present
  and equals the filename stem before `__`, `mode` is
  present, and `schedule.kind` is present. A missing
  `title` is an issue, not a malformation — the
  definition system runs title-less definitions of
  record.
- **Removal.** A snapshot that would remove a
  previously published entry fails generation unless a
  human names the removal (`--allow-removal`). An entry
  that moved to the withheld or excluded lists is
  accounted, not removed.

## 6. Supersession and history (§4.3)

- Snapshots supersede whole. The prior snapshot document
  remains in the site tree's git history; nothing is
  edited in place.
- `history[]` is append-only across snapshots and is
  the only thing that crosses between them. It holds
  one record per distinct content version —
  `{version, snapshot_date}` — dated by the **first**
  snapshot that carried that version. Because the
  version is a content hash, history is keyed by
  content: a definition whose file is unchanged keeps a
  one-record history no matter how many snapshots pass.

## 7. The per-entry and index documents

- **Index** (`index.json`): the envelope plus `entries`,
  one summary object per published definition —
  `{name, id, title, schedule_text, version,
  content_sha256, verification (the status string)}` —
  sorted by name.
- **Per-entry** (`<name>.json`): `{format, snapshot,
  entry}` with the full entry of §3.
- **Shared-field rule:** the fields the index summary
  and the per-entry document share (`name`, `id`,
  `title`, `schedule_text`, `version`, `content_sha256`,
  and the verification status) are byte-identical
  between the two documents. The generator's gate proofs
  check this on every run's fixtures.

## 8. Consumers and the serving surface (alignment)

- The **generated data module**
  (`src/pages/task_registry_data.rs`) carries the same
  entries for the site's own use; a browsable tasks page
  is site-design work (DESIGN §3.2) and a follow-on —
  this format neither requires it nor changes shape when
  it lands.
- The **cron system itself** is untouched: the registry
  indexes definitions, it never creates, edits, or runs
  one, and a definition's registry presence has no
  effect on its scheduling.
- No NTRanch counterpart exists or is implied: the
  definition store censused here is the qompassai lane's
  own, and no shared index spans the two lanes (DESIGN
  §5.4, Bloch law).
