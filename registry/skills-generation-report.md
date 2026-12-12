# Skills Registry — generation report

- Snapshot: `sha256:9b0a9d1958226deec66b3efbb414c0b4f24e6749ea5235a9ae99644b6b2d7213`
- Generated at: 2026-12-11T04:26:06Z
- Census tool: gunsmith 0.5.0 (gunsmith census export, `gunsmith-census-export/1`)
- Census export sha256: `5c4ec9aa3cc8ee466e88012cd5deaf5fdd39066344309d69e16f7f61b43daf3c`
- Census export generated at: 2026-12-11T04:26:06Z
- Adapter: build-skill-snapshot-from-export.py 1 — trees staged from primo (the census host), at the paths the census names; verbatim assertions held per skill (name, description byte length, issue lists).
- Entries published: 243
- Directories excluded by the SFW scope filter: 55
- Entries withheld (not well-formed): 0
- Prior entries removed by naming: 1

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

This snapshot supersedes `sha256:ca0db01dfce071a474802670ff65756796d84730f76869ecf45874339f51d289` (generated 2026-12-11T02:25:00Z) whole, per DESIGN §4.3 — census basis changed (prior: gunsmith snapshot sha256:ca0db01dfce071a474802670ff65756796d84730f76869ecf45874339f51d289; this snapshot: gunsmith census export sha256:9b0a9d1958226deec66b3efbb414c0b4f24e6749ea5235a9ae99644b6b2d7213). 1 prior entries do not appear in this snapshot and are removed by naming below; retained entries carry their content-version history forward (history is keyed by content hash, so a version first seen under the prior census keeps its first-seen date).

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

- `local-matt-voice`

## Card layer (folded presentation layer, 2026-12-12)

Population: the live skill corpus (307 skill directories with a SKILL.md). Listing rule: a skill is listed iff its SKILL.md frontmatter carries `content_label: sfw` — 248 listed, 59 excluded (28 nsfw, 21 nsfw-pure, 10 unlabelled, 0 other). Card fields are derived mechanically from each skill's own SKILL.md (frontmatter + named body sections) — never hand-written per skill; a field whose source section does not exist falls back to a plain "not recorded" sentence.

Eval coverage: the gunsmith `skill_verify` verdicts of the skill-validation observe run of 2026-12-11 — 213 of 248 listed skills carry a verdict; the other 35 print "no eval recorded". Verdicts are carried verbatim, including a malformed verdict where the run recorded one.

Categories: Language & Style Guides 75, Animation & Motion 19, Characters, Rigging & 3D 12, Game Production 17, MCP & Agent Tooling 43, Reverse Engineering & Extraction 14, Media, Audio & Video 7, Design & UX 6, Verification & Gates 12, Engineering & Infrastructure 30, Research & Knowledge 13.

## Card-layer exclusions (named)

- `local-3d-scene-authoring` — content_label class: nsfw (dir: local-3d-scene-authoring)
- `local-ache` — content_label class: nsfw (dir: local-ache)
- `local-animation-grammar-atlas` — content_label class: unlabelled (dir: local-animation-grammar-atlas)
- `local-ardor` — content_label class: nsfw (dir: local-ardor)
- `local-boudoir-templates` — content_label class: nsfw (dir: local-boudoir-templates)
- `local-cinematic-locked-3d` — content_label class: nsfw-pure (dir: local-cinematic-locked-3d)
- `local-cups-measurement` — content_label class: nsfw (dir: local-cups-measurement)
- `local-daddy-style` — content_label class: nsfw (dir: local-daddy-style)
- `local-dialogue-ensemble-scenes` — content_label class: nsfw-pure (dir: local-dialogue-ensemble-scenes)
- `local-doujin-corpus` — content_label class: unlabelled (dir: local-doujin-corpus)
- `local-drawn-pose-cadence` — content_label class: nsfw-pure (dir: local-drawn-pose-cadence)
- `local-emissive-3d` — content_label class: nsfw-pure (dir: local-emissive-3d)
- `local-finish-tranches` — content_label class: nsfw (dir: local-finish-tranches)
- `local-fleet-parametric-builds` — content_label class: nsfw (dir: local-fleet-parametric-builds)
- `local-frame-exact-long-loop` — content_label class: nsfw-pure (dir: local-frame-exact-long-loop)
- `local-full-cadence-scenes` — content_label class: nsfw-pure (dir: local-full-cadence-scenes)
- `local-game-localization` — content_label class: nsfw (dir: local-game-localization)
- `local-hands-on` — content_label class: nsfw (dir: local-hands-on)
- `local-held-cel-animation` — content_label class: nsfw-pure (dir: local-held-cel-animation)
- `local-held-composition-2d` — content_label class: nsfw-pure (dir: local-held-composition-2d)
- `local-house-style-3d-ensemble` — content_label class: nsfw-pure (dir: local-house-style-3d-ensemble)
- `local-hypno-technique` — content_label class: unlabelled (dir: local-hypno-technique)
- `local-image-chain-sequences` — content_label class: nsfw-pure (dir: local-image-chain-sequences)
- `local-image-text-translation` — content_label class: nsfw (dir: local-image-text-translation)
- `local-kotama-style` — content_label class: nsfw (dir: local-kotama-style)
- `local-long-cycle-full-cadence` — content_label class: nsfw-pure (dir: local-long-cycle-full-cadence)
- `local-lovense-api` — content_label class: unlabelled (dir: local-lovense-api)
- `local-mature-avatar-pipeline` — content_label class: unlabelled (dir: local-mature-avatar-pipeline)
- `local-mesmer` — content_label class: nsfw (dir: local-mesmer)
- `local-moondeep` — content_label class: nsfw (dir: local-moondeep)
- `local-moondeep-animation` — content_label class: nsfw (dir: local-moondeep-animation)
- `local-multi-animator-3d-set` — content_label class: nsfw-pure (dir: local-multi-animator-3d-set)
- `local-netorare` — content_label class: nsfw (dir: local-netorare)
- `local-night-school-study` — content_label class: nsfw (dir: local-night-school-study)
- `local-nsfw-face-states` — content_label class: unlabelled (dir: local-nsfw-face-states)
- `local-ntr-corpus` — content_label class: nsfw (dir: local-ntr-corpus)
- `local-opennsfw-library` — content_label class: unlabelled (dir: local-opennsfw-library)
- `local-pattern-cards` — content_label class: nsfw-pure (dir: local-pattern-cards)
- `local-phorge-pipeline` — content_label class: nsfw (dir: local-phorge-pipeline)
- `local-pixel-art-micro-loops` — content_label class: nsfw-pure (dir: local-pixel-art-micro-loops)
- `local-pixel-staging` — content_label class: nsfw-pure (dir: local-pixel-staging)
- `local-plate-level-packages` — content_label class: nsfw (dir: local-plate-level-packages)
- `local-remake-a-game` — content_label class: unlabelled (dir: local-remake-a-game)
- `local-seamless-micro-loops` — content_label class: nsfw-pure (dir: local-seamless-micro-loops)
- `local-short-cycle-vignettes` — content_label class: nsfw-pure (dir: local-short-cycle-vignettes)
- `local-smooth-3d-interpolation` — content_label class: nsfw-pure (dir: local-smooth-3d-interpolation)
- `local-smutbase-census` — content_label class: unlabelled (dir: local-smutbase-census)
- `local-strobe-asset-intake` — content_label class: unlabelled (dir: local-strobe-asset-intake)
- `local-strobe-game` — content_label class: nsfw (dir: local-strobe-game)
- `local-strobe-publish` — content_label class: nsfw (dir: local-strobe-publish)
- `local-torogao-cli` — content_label class: nsfw (dir: local-torogao-cli)
- `local-torogao-editor` — content_label class: nsfw (dir: local-torogao-editor)
- `local-torori-catalogue` — content_label class: nsfw (dir: local-torori-catalogue)
- `local-tweened-panel-motion` — content_label class: nsfw-pure (dir: local-tweened-panel-motion)
- `local-tweened-puppet-loops` — content_label class: nsfw-pure (dir: local-tweened-puppet-loops)
- `local-two-body-verdict` — content_label class: nsfw (dir: local-two-body-verdict)
- `local-voice-pipeline` — content_label class: nsfw (dir: local-voice-pipeline)
- `local-voiced-long-form-scenes` — content_label class: nsfw-pure (dir: local-voiced-long-form-scenes)
- `local-wan-native-parity` — content_label class: nsfw (dir: local-wan-native-parity)

## Layer reconciliation (by name)

- Listed on the card layer but not in the census snapshot's entry list (5): `local-clip-export`, `local-lane-action-audit`, `local-mcp-server-instructions`, `local-mcp-tool-annotations`, `local-springs-authoring`. These carry a card (and a card page) but no census facts of record — no content hash, token cost, or census verification is shown for them until the census next reaches them.
- Excluded on the card layer but not in the census snapshot's excluded list (4): `local-3d-scene-authoring`, `local-game-localization`, `local-image-text-translation`, `local-two-body-verdict`.
- Excluded in the census snapshot but not on the card layer (0): none.
