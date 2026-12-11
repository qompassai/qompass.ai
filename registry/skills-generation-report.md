# Skills Registry — generation report

- Snapshot: `sha256:ca0db01dfce071a474802670ff65756796d84730f76869ecf45874339f51d289`
- Generated at: 2026-12-11T02:25:00Z
- Census tool: gunsmith 0.5.0 (gunsmith census export, `gunsmith-census-export/1`)
- Census export sha256: `e70af640c8f4b720a44f02a5834e82f21cd3244d2d9fa83e8825be17dbf643d4`
- Census export generated at: 2026-12-11T02:24:00Z
- Adapter: build-skill-snapshot-from-export.py 1 — trees staged from primo (the census host), at the paths the census names; verbatim assertions held per skill (name, description byte length, issue lists).
- Entries published: 243
- Directories excluded by the SFW scope filter: 55
- Entries withheld (not well-formed): 0
- Prior entries removed by naming: 6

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

This snapshot supersedes `sha256:f46cdb137107648bc9ca9409a1c9881918f2e26d8e93c323e899dea43096c00f` (generated 2026-12-10T21:26:00Z) whole, per DESIGN §4.3 — census basis changed (prior: gunsmith snapshot sha256:f46cdb137107648bc9ca9409a1c9881918f2e26d8e93c323e899dea43096c00f; this snapshot: gunsmith census export sha256:ca0db01dfce071a474802670ff65756796d84730f76869ecf45874339f51d289). 6 prior entries do not appear in this snapshot and are removed by naming below; retained entries carry their content-version history forward (history is keyed by content hash, so a version first seen under the prior census keeps its first-seen date).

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

- `firebase-ai-logic-basics`
- `firebase-basics`
- `firebase-firestore`
- `firebase-security-rules-auditor`
- `firestore-rules-creation`
- `local_mcp_publish_verify`
