# `qompass-skill-index/1` — format specification

The machine-readable skill registry of qompass.ai: a
generated snapshot of gunsmith's skill census, published as
static documents. Design of record:
`~/workspace/qompass-registry-design-20261209/DESIGN.md`
(§2.2 data model, §2.3 envelope, §3.3 endpoints, §4 update
flow). This document specifies the format in full; the
generator (`scripts/generate-skill-registry.py`) and its
gate proofs (`scripts/test-generate-skill-registry.py`) are
the conformance suite.

## 1. Shape of the publication

The registry is a **snapshot**, never a database. One census
run produces one snapshot; a snapshot supersedes the
previous one whole (DESIGN §4.3). Nothing is edited in
place: a corrected entry is a new snapshot in which the
entry differs, with the old value preserved in the entry's
`history[]`.

Two documents are served, both static files under the
site's `public/` tree:

| Document | Path |
|---|---|
| Index | `GET /registry/skills/v1/index.json` |
| Per-entry | `GET /registry/skills/v1/<name>.json` |

The format is **index-first**: summary fields live in the
index; heavy fields (issue lists, provenance detail,
history) live only in the per-entry document. The endpoints
serve metadata and provenance only — never skill bodies,
and no install verb (DESIGN §3.3).

The generator also consumes an intermediate **snapshot
document** (`registry/skills-snapshot.json`, committed with
the site tree) and emits the human pages' data module
(`src/pages/skill_registry_data.rs`) from the same inputs,
so the pages and the endpoints can never disagree about
which census they speak for.

## 2. The envelope (§2.3)

Every document in the format — the snapshot, the index,
each per-entry document — carries the same envelope:

```json
{
  "format": "qompass-skill-index/1",
  "snapshot": {
    "generated_at": "2026-12-10T19:20:57Z",
    "census_tool": "gunsmith",
    "census_version": "0.3.0",
    "source_snapshot_id": "sha256:56ce996a…"
  },
  "entries": [ … ]
}
```

- `format` — the string `qompass-skill-index/1`.
- `snapshot.generated_at` — UTC, `YYYY-MM-DDTHH:MM:SSZ`;
  the moment the snapshot document was derived.
- `snapshot.census_tool` / `census_version` — the census
  tool that produced the census of record and its version,
  carried from the census export's envelope.
- `snapshot.source_snapshot_id` — the id of the census
  output this snapshot was derived from, in the census
  export's own form (`sha256:<hex>`). Any registry page or
  document can be traced to exactly one census run through
  this id. Derivation is deterministic: two snapshot
  documents derived from the same census output over
  unchanged trees carry the same entries (only
  `generated_at` may differ).

The snapshot document additionally carries a `derivation`
block (adapter name, the census export's own sha256 and
generation time, the staging host, the assertions applied)
and an `excluded` list (§5). The served documents do not
carry `derivation` or `excluded`; exclusions are published
in the generation report (`registry/skills-generation-report.md`),
which is part of the snapshot's record.

## 3. The entry

One entry per skill, with every field's source of truth
named (DESIGN §2.2). A field with no named source does not
ship.

| Field | Source of truth |
|---|---|
| `name` | SKILL.md frontmatter, via the census — asserted equal to the censused name |
| `dir_name` | the census (directory the skill lives in) |
| `home` | the census (`custom-skills`, or `repo:<member>` for a fleet repo's `skills/` tree) |
| `description` | SKILL.md frontmatter, verbatim — parsed with the census tool's scalar rule (folded lines joined with a single space) and asserted byte-length-equal to the censused `description_len` before it is carried |
| `version` | derived: the short form (first 12 hex chars) of `content_sha256` |
| `content_sha256` | derived at generation: the canonical whole-tree hash of the skill directory (§4) |
| `token_cost.body` | derived: estate counter over the SKILL.md body |
| `token_cost.references` | derived: estate counter over the `references/` inventory |
| `token_cost.total` | `body + references` |
| `verification.status` | gunsmith `skill_verify` verdict, verbatim (`well-formed` / `malformed`) |
| `verification.issues[]` | the census's issue list, verbatim |
| `provenance.origin_lane` | SKILL.md frontmatter `origin_lane` (empty when absent) |
| `provenance.content_label` | SKILL.md frontmatter `content_label` — `sfw` for every published entry (§5) |
| `provenance.evidence` | SKILL.md frontmatter `metadata.evidence` (`strength`, `supporting-families`, `maturity`), verbatim |
| `history[]` | prior snapshots (§6) |
| `profile` | `registry/skill-profiles.json` (§3.1) |

**The estate counter** (token cost): `ceil(chars / 4)` over
character counts. The body is the SKILL.md content after
the frontmatter block, split by the census tool's rule
(the body begins immediately after the closing `---`
delimiter line's first character following it — in
practice the body retains the newline that ends the
delimiter line; counters from other splitters may differ
by one token on a boundary, which is a derivation
convention, not drift: `content_sha256` is the drift
instrument).

### 3.1 The profile (`skill-profile/1`)

Built by `scripts/build-skill-profiles.py`; the pages and the
per-entry documents both read it.

- `category` — `primary`, `secondary[]`, and `source`: `taxonomy`
  when carried from the estate skill taxonomy, `registry` when
  assigned in `registry/skill-categories.json` because the
  taxonomy does not list the skill yet.
- `steps` — up to eight shortened lines of the skill's own
  instructions.
- `audit` — `skill_md_sha256` (SKILL.md alone, unlike
  `content_sha256`), the format verdict and its date, the
  `adapt-verify` counts, `provenance`, four safety `flags`,
  `review` and `status`. Each flag found carries its file, line
  and text. It is a text scan: not found does not mean safe.
  `status` is `reviewed` only while a review in
  `registry/skill-reviews.json` names the current
  `skill_md_sha256`; otherwise it is `unaudited`.
- `demo` — a recording (at most `demo_cap_bytes`, 300 KiB, with
  its sha256), or `none` with the reason.

A skill whose files are not on the census machine has null
`provenance`, `flags` and `skill_md_sha256`.

## 4. The content hash (version of record)

Skill versions are **derived content hashes** (DECISION-RULED
`registry-skill-version`): a content change *is* a version
change, mechanically, and anyone holding the tree can
verify it. No authored `version:` frontmatter field exists
or is consulted.

Canonical form (the local form of record): SHA-256 over
the skill directory's files in byte-sorted relative-path
order; per file, the digest takes the relative path
(UTF-8), a NUL byte, the content length as 8-byte
big-endian, then the content. A symlink hashes its target
string in place of content. Empty directories do not
contribute; `.git` internals are skipped. This is the
length-prefixed, symlink-aware form the design names;
when gunsmith gains a tree hash of record it supersedes
this form, and the snapshot id changes with it (the change
is a derivation change, recorded like any other).

## 5. Appearance gates (DESIGN §4.2)

An entry appears in a published snapshot only through
these gates; every failure is **named in the generation
report**, never silently dropped:

- **Scope.** Only a skill whose frontmatter
  `content_label` is `sfw` enters the entry list. The
  adapter applies the filter while building the snapshot.
  An unlabelled skill is named in the snapshot's `excluded`
  list. A skill labelled for the other lane is counted in
  `excluded_adult` and never named, because each lane's
  skills are listed on its own registry only. A skill's census home does not
  exempt it: a fleet repo's skill without an SFW label is
  excluded exactly like any other. The generator
  independently refuses — failing the build by name — any
  entry in its input whose label is not `sfw`, so an
  out-of-scope entry can only reach the public index by
  defeating two gates, not one.
- **Well-formedness.** An entry whose `skill_verify`
  verdict is not `well-formed` is withheld from the index,
  the per-entry documents, and the pages' data, and named
  in the generation report with its issues. The census
  keeps the malformed entry; the fix is commissioned
  against the census, not the registry.
- **Profile.** Generation fails, naming the skill, when a
  published entry has no profile or category, has neither a
  demo nor a reason, or has a demo file that is missing,
  altered or over the cap.
- **Removal.** A snapshot that would remove a previously
  published entry fails generation unless a human names
  the removal (`--allow-removal`). An entry that moved to
  the withheld or excluded lists is accounted, not removed.

## 6. Supersession and history (§4.3)

- Snapshots supersede whole. The prior snapshot document
  remains in the site tree's git history; nothing is
  edited in place.
- `history[]` is append-only across snapshots and is the
  only thing that crosses between them. It holds one
  record per distinct content version —
  `{version, snapshot_date}` — dated by the **first**
  snapshot that carried that version. Because the version
  is a content hash, history is keyed by content: a skill
  whose tree is unchanged keeps a one-record history no
  matter how many snapshots pass, and a version first
  seen under an earlier census keeps its first-seen date
  when the census basis changes.

## 7. The per-entry and index documents

- **Index** (`index.json`): the envelope plus `entries`,
  one summary object per published skill —
  `{name, description, version, content_sha256,
  token_cost (the total, a number), verification (the
  status string), category (the primary key), audit
  (`reviewed` or `unaudited`), demo (a boolean)}` — sorted by name.
- **Per-entry** (`<name>.json`): `{format, snapshot,
  entry}` with the full entry of §3.
- **Shared-field rule:** the fields the index summary and
  the per-entry document share (`name`, `description`,
  `version`, `content_sha256`, and the token total /
  verification status in their respective shapes) are
  byte-identical between the two documents. The
  generator's gate proofs check this on every run's
  fixtures.

## 8. Consumers and the serving surface (alignment)

- The **human pages** (`/solutions/skills`,
  `/solutions/skills/<name>`,
  `/solutions/skills/category/<key>`) render from the same
  snapshot via the generated data module; every registry
  page carries the envelope's snapshot id and generation
  date (DESIGN §3.2).
- **`/llms.txt`** lists every skill once, with its trigger,
  the neighbours it is mistaken for and the known gaps.
  `scripts/skill_llms.py` builds it from the snapshot, the
  profiles and the hand-written `registry/llms-notes.json`.
- The **gunsmith skills-serving surface** (the MCP-side
  delivery layer: paginated list, per-skill get, bytes via
  resources) is a separate consumer-facing mechanism over
  the same census. It is an alignment interface, not a
  dependency: this format neither requires it nor changes
  shape when it lands. Both surfaces answer to the same
  census of record and the same content hash, so a skill's
  version means the same thing on both.
- **Bespoke's counterpart** (the NTRanch twin) inherits
  this format unchanged under its own name and scope, per
  the T0 gate statement — no shared index, shard, or page
  spans the two (DESIGN §5.4, Bloch law).
