# Skills Registry — generation report

- Snapshot: `sha256:56ce996ab4431204d72227581cebb2b5c189b358352273c747895425b4ffd1f0`
- Generated at: 2026-12-10T19:20:57Z
- Census tool: gunsmith 0.3.0 (gunsmith census export, `gunsmith-census-export/1`)
- Census export sha256: `c11b1a7b6d3aa31cd39614e23506d1ca3ae9e690e4452425a9703f030288ab40`
- Census export generated at: 2026-12-09T21:30:00Z
- Adapter: build-skill-snapshot-from-export.py 1 — trees staged from primo (the census host), at the paths the census names; verbatim assertions held per skill (name, description byte length, issue lists).
- Entries published: 4
- Directories excluded by the SFW scope filter: 10
- Entries withheld (not well-formed): 0
- Prior entries removed by naming: 36

## Method

Population: every skill in the gunsmith census export of
record (DESIGN §2.2 — gunsmith's census scope is the
registry's scope). Field sources: name / description /
provenance from the censused SKILL.md frontmatter, carried
verbatim under the adapter's assertions; verification is
gunsmith `skill_verify`'s verdict, carried verbatim;
`version` is the derived content hash (Owner-ruled
`registry-skill-version`), the canonical whole-tree hash
in its local form; `token_cost` is the estate counter
(ceil(chars/4)) over the SKILL.md body plus the
`references/` inventory, itemised. Scope: only skills
whose frontmatter `content_label` is `sfw` enter the
registry; the filter is applied by the adapter and every
exclusion is named below. Malformed entries are withheld
by this generator and named below (DESIGN §4.2).

## Supersession

This snapshot supersedes `7158624e3ac4b8e28f5fc594585ceb7b9da9de1c17bde8dd5b5943d5c3548adc` (generated 2026-12-10T05:28:24Z) whole, per DESIGN §4.3 — census basis changed (prior: generate-skill-registry.py 1 (local structural census; re-sources from the gunsmith census export when registry T2 lands) snapshot 7158624e3ac4b8e28f5fc594585ceb7b9da9de1c17bde8dd5b5943d5c3548adc; this snapshot: gunsmith census export sha256:56ce996ab4431204d72227581cebb2b5c189b358352273c747895425b4ffd1f0). 36 prior entries do not appear in this snapshot and are removed by naming below; retained entries carry their content-version history forward (history is keyed by content hash, so a version first seen under the prior census keeps its first-seen date).

## Exclusions (named, per DESIGN §4.2)

- `ache-haptics` — no content_label in frontmatter (home: repo:ache)
- `ardor-name-clearance` — no content_label in frontmatter (home: custom-skills)
- `bloch` — no content_label in frontmatter (home: repo:bloch)
- `meister-build-and-gate` — no content_label in frontmatter (home: repo:meister)
- `meister-genre-packs` — no content_label in frontmatter (home: repo:meister)
- `meister-lane-law` — no content_label in frontmatter (home: repo:meister)
- `meister-tool-surface` — no content_label in frontmatter (home: repo:meister)
- `spina-census` — no content_label in frontmatter (home: repo:spina)
- `spina-transcode` — no content_label in frontmatter (home: repo:spina)
- `spina-verify` — no content_label in frontmatter (home: repo:spina)

## Entries withheld — not well-formed (named, per DESIGN §4.2)

- None.

## Prior entries removed by naming (per DESIGN §4.2)

- `local-bacchetta`
- `local-bloch`
- `local-bunker`
- `local-crates-publish`
- `local-cubism-inochi2d-authoring`
- `local-desperado`
- `local-eigenstyle`
- `local-environments`
- `local-fathom`
- `local-fathom-dyn-census`
- `local-gguf-radar`
- `local-hotel-tales-grammar`
- `local-leptos`
- `local-level-construction`
- `local-lumen`
- `local-lupin-phaedrus`
- `local-meister`
- `local-model-gate`
- `local-opentoonz-host`
- `local-periscope`
- `local-pratique`
- `local-repo-standard`
- `local-rose`
- `local-rotoscope-route`
- `local-sam3rs`
- `local-seahawk`
- `local-signet`
- `local-slipway`
- `local-spina`
- `local-tackle`
- `local-theodolite`
- `local-twilight`
- `local-versemend`
- `local-vongola`
- `local-wannier`
- `local-weighted-mesh-puppet`
