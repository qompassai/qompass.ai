# Skills Registry — generation report

- Snapshot: `sha256:389a897903f827745f4e2187db7aba5c6991b31fa435b8373826f3b265252a47`
- Generated at: 2026-12-14T03:23:07Z
- Census tool: gunsmith 0.7.0 (gunsmith census export, `gunsmith-census-export/1`)
- Census export sha256: `5c4ec9aa3cc8ee466e88012cd5deaf5fdd39066344309d69e16f7f61b43daf3c`
- Census export generated at: 2026-12-11T04:26:06Z
- Adapter: build-skill-snapshot-from-export.py 1 — trees staged from primo (the census host), at the paths the census names; verbatim assertions held per skill (name, description byte length, issue lists).
- Entries published: 276
- Directories excluded by the SFW scope filter: 55
- Entries withheld (not well-formed): 0
- Prior entries removed by naming: 0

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
whose frontmatter `metadata.content_label` is `sfw` enter the
registry; the filter is applied by the adapter and every
exclusion is named below. Malformed entries are withheld
by this generator and named below (DESIGN §4.2).

## Exclusions (named, per DESIGN §4.2)

- `local-ache` — content_label: nsfw (home: custom-skills)
- `local-animation-grammar-atlas` — no content_label in frontmatter (home: custom-skills)
- `local-ardor` — content_label: nsfw (home: custom-skills)
- `local-boudoir-templates` — content_label: nsfw (home: custom-skills)
- `local-cinematic-locked-3d` — content_label: nsfw-pure (home: custom-skills)
- `local-cups-measurement` — content_label: nsfw (home: custom-skills)
- `local-daddy-style` — content_label: nsfw (home: custom-skills)
- `local-dialogue-ensemble-scenes` — content_label: nsfw-pure (home: custom-skills)
- `local-doujin-corpus` — no content_label in frontmatter (home: custom-skills)
- `local-drawn-pose-cadence` — content_label: nsfw-pure (home: custom-skills)
- `local-emissive-3d` — content_label: nsfw-pure (home: custom-skills)
- `local-finish-tranches` — content_label: nsfw (home: custom-skills)
- `local-fleet-parametric-builds` — content_label: nsfw (home: custom-skills)
- `local-frame-exact-long-loop` — content_label: nsfw-pure (home: custom-skills)
- `local-full-cadence-scenes` — content_label: nsfw-pure (home: custom-skills)
- `local-hands-on` — content_label: nsfw (home: custom-skills)
- `local-held-cel-animation` — content_label: nsfw-pure (home: custom-skills)
- `local-held-composition-2d` — content_label: nsfw-pure (home: custom-skills)
- `local-house-style-3d-ensemble` — content_label: nsfw-pure (home: custom-skills)
- `local-hypno-technique` — no content_label in frontmatter (home: custom-skills)
- `local-image-chain-sequences` — content_label: nsfw-pure (home: custom-skills)
- `local-kotama-style` — content_label: nsfw (home: custom-skills)
- `local-long-cycle-full-cadence` — content_label: nsfw-pure (home: custom-skills)
- `local-lovense-api` — no content_label in frontmatter (home: custom-skills)
- `local-mature-avatar-pipeline` — no content_label in frontmatter (home: custom-skills)
- `local-mesmer` — content_label: nsfw (home: custom-skills)
- `local-moondeep` — content_label: nsfw (home: custom-skills)
- `local-moondeep-animation` — content_label: nsfw (home: custom-skills)
- `local-multi-animator-3d-set` — content_label: nsfw-pure (home: custom-skills)
- `local-netorare` — content_label: nsfw (home: custom-skills)
- `local-night-school-study` — content_label: nsfw (home: custom-skills)
- `local-nsfw-face-states` — no content_label in frontmatter (home: custom-skills)
- `local-ntr-corpus` — content_label: nsfw (home: custom-skills)
- `local-opennsfw-library` — no content_label in frontmatter (home: custom-skills)
- `local-pattern-cards` — content_label: nsfw-pure (home: custom-skills)
- `local-phorge-pipeline` — content_label: nsfw (home: custom-skills)
- `local-pixel-art-micro-loops` — content_label: nsfw-pure (home: custom-skills)
- `local-pixel-staging` — content_label: nsfw-pure (home: custom-skills)
- `local-plate-level-packages` — content_label: nsfw (home: custom-skills)
- `local-remake-a-game` — no content_label in frontmatter (home: custom-skills)
- `local-seamless-micro-loops` — content_label: nsfw-pure (home: custom-skills)
- `local-short-cycle-vignettes` — content_label: nsfw-pure (home: custom-skills)
- `local-smooth-3d-interpolation` — content_label: nsfw-pure (home: custom-skills)
- `local-smutbase-census` — no content_label in frontmatter (home: custom-skills)
- `local-strobe-asset-intake` — no content_label in frontmatter (home: custom-skills)
- `local-strobe-game` — content_label: nsfw (home: custom-skills)
- `local-strobe-publish` — content_label: nsfw (home: custom-skills)
- `local-torogao-cli` — content_label: nsfw (home: custom-skills)
- `local-torogao-editor` — content_label: nsfw (home: custom-skills)
- `local-torori-catalogue` — content_label: nsfw (home: custom-skills)
- `local-tweened-panel-motion` — content_label: nsfw-pure (home: custom-skills)
- `local-tweened-puppet-loops` — content_label: nsfw-pure (home: custom-skills)
- `local-voice-pipeline` — content_label: nsfw (home: custom-skills)
- `local-voiced-long-form-scenes` — content_label: nsfw-pure (home: custom-skills)
- `local-wan-native-parity` — content_label: nsfw (home: custom-skills)

## Entries withheld — not well-formed (named, per DESIGN §4.2)

- None.

## Prior entries removed by naming (per DESIGN §4.2)

- None.

## Card layer (folded presentation layer, 2026-12-12)

Population: the live skill corpus (6 skill directories with a SKILL.md). Listing rule: a skill is listed iff its SKILL.md frontmatter carries `content_label: sfw` under `metadata:` — 0 listed, 6 excluded (0 nsfw, 0 nsfw-pure, 6 unlabelled, 0 other). Card fields are derived mechanically from each skill's own SKILL.md (frontmatter + named body sections) — never hand-written per skill; a field whose source section does not exist falls back to a plain "not recorded" sentence.

Eval coverage: the gunsmith `skill_verify` verdicts of the skill-validation observe run of  — 0 of 0 listed skills carry a verdict; the other 0 print "no eval recorded". Verdicts are carried verbatim, including a malformed verdict where the run recorded one.

Categories: .

## Card-layer exclusions (named)

- `ardor-name-clearance` — metadata.content_label class: unlabelled (dir: ardor-name-clearance)
- `local-mcp-apps` — metadata.content_label class: unlabelled (dir: local-mcp-apps)
- `local-mcp-extensions` — metadata.content_label class: unlabelled (dir: local-mcp-extensions)
- `local-mcp-skills` — metadata.content_label class: unlabelled (dir: local-mcp-skills)
- `local-mcp-tasks` — metadata.content_label class: unlabelled (dir: local-mcp-tasks)
- `local-section-tour-animation` — metadata.content_label class: unlabelled (dir: local-section-tour-animation)

## Layer reconciliation (by name)

- Listed on the card layer but not in the census snapshot's entry list (0): none. These carry a card (and a card page) but no census facts of record — no content hash, token cost, or census verification is shown for them until the census next reaches them.
- Excluded on the card layer but not in the census snapshot's excluded list (6): `ardor-name-clearance`, `local-mcp-apps`, `local-mcp-extensions`, `local-mcp-skills`, `local-mcp-tasks`, `local-section-tour-animation`.
- Excluded in the census snapshot but not on the card layer (55): `local-ache`, `local-animation-grammar-atlas`, `local-ardor`, `local-boudoir-templates`, `local-cinematic-locked-3d`, `local-cups-measurement`, `local-daddy-style`, `local-dialogue-ensemble-scenes`, `local-doujin-corpus`, `local-drawn-pose-cadence`, `local-emissive-3d`, `local-finish-tranches`, `local-fleet-parametric-builds`, `local-frame-exact-long-loop`, `local-full-cadence-scenes`, `local-hands-on`, `local-held-cel-animation`, `local-held-composition-2d`, `local-house-style-3d-ensemble`, `local-hypno-technique`, `local-image-chain-sequences`, `local-kotama-style`, `local-long-cycle-full-cadence`, `local-lovense-api`, `local-mature-avatar-pipeline`, `local-mesmer`, `local-moondeep`, `local-moondeep-animation`, `local-multi-animator-3d-set`, `local-netorare`, `local-night-school-study`, `local-nsfw-face-states`, `local-ntr-corpus`, `local-opennsfw-library`, `local-pattern-cards`, `local-phorge-pipeline`, `local-pixel-art-micro-loops`, `local-pixel-staging`, `local-plate-level-packages`, `local-remake-a-game`, `local-seamless-micro-loops`, `local-short-cycle-vignettes`, `local-smooth-3d-interpolation`, `local-smutbase-census`, `local-strobe-asset-intake`, `local-strobe-game`, `local-strobe-publish`, `local-torogao-cli`, `local-torogao-editor`, `local-torori-catalogue`, `local-tweened-panel-motion`, `local-tweened-puppet-loops`, `local-voice-pipeline`, `local-voiced-long-form-scenes`, `local-wan-native-parity`.
