# Skills Registry — generation report

- Snapshot: `sha256:f46cdb137107648bc9ca9409a1c9881918f2e26d8e93c323e899dea43096c00f`
- Generated at: 2026-12-10T21:26:00Z
- Census tool: gunsmith 0.5.0 (gunsmith census export, `gunsmith-census-export/1`)
- Census export sha256: `942bfbf16265ae1d3209f218dd454247611ac8ccbe9212214d4e519d6b456e2d`
- Census export generated at: 2026-12-10T21:25:00Z
- Adapter: build-skill-snapshot-from-export.py 1 — trees staged from primo (the census host), at the paths the census names; verbatim assertions held per skill (name, description byte length, issue lists).
- Entries published: 197
- Directories excluded by the SFW scope filter: 60
- Entries withheld (not well-formed): 41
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
whose frontmatter `content_label` is `sfw` enter the
registry; the filter is applied by the adapter and every
exclusion is named below. Malformed entries are withheld
by this generator and named below (DESIGN §4.2).

## Supersession

This snapshot supersedes `sha256:56ce996ab4431204d72227581cebb2b5c189b358352273c747895425b4ffd1f0` (generated 2026-12-10T19:20:57Z) whole, per DESIGN §4.3 — census basis changed (prior: gunsmith snapshot sha256:56ce996ab4431204d72227581cebb2b5c189b358352273c747895425b4ffd1f0; this snapshot: gunsmith census export sha256:f46cdb137107648bc9ca9409a1c9881918f2e26d8e93c323e899dea43096c00f). 0 prior entries do not appear in this snapshot and are removed by naming below; retained entries carry their content-version history forward (history is keyed by content hash, so a version first seen under the prior census keeps its first-seen date).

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
- `local-face-state-measurement` — no content_label in frontmatter (home: custom-skills)
- `local-finish-tranches` — content_label: nsfw (home: custom-skills)
- `local-fleet-parametric-builds` — content_label: nsfw (home: custom-skills)
- `local-frame-exact-long-loop` — content_label: nsfw-pure (home: custom-skills)
- `local-full-cadence-scenes` — content_label: nsfw-pure (home: custom-skills)
- `local-game-intake` — no content_label in frontmatter (home: custom-skills)
- `local-hands-on` — content_label: nsfw (home: custom-skills)
- `local-held-cel-animation` — content_label: nsfw-pure (home: custom-skills)
- `local-held-composition-2d` — content_label: nsfw-pure (home: custom-skills)
- `local-house-style-3d-ensemble` — content_label: nsfw-pure (home: custom-skills)
- `local-hypno-technique` — no content_label in frontmatter (home: custom-skills)
- `local-image-chain-sequences` — content_label: nsfw-pure (home: custom-skills)
- `local-img-video-mesh-pipeline` — no content_label in frontmatter (home: custom-skills)
- `local-kotama-style` — content_label: nsfw (home: custom-skills)
- `local-long-cycle-full-cadence` — content_label: nsfw-pure (home: custom-skills)
- `local-lovense-api` — no content_label in frontmatter (home: custom-skills)
- `local-manga-pages` — no content_label in frontmatter (home: custom-skills)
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
- `local-video-corpus-acquisition` — no content_label in frontmatter (home: custom-skills)
- `local-voice-pipeline` — content_label: nsfw (home: custom-skills)
- `local-voiced-long-form-scenes` — content_label: nsfw-pure (home: custom-skills)
- `local-wan-native-parity` — content_label: nsfw (home: custom-skills)

## Entries withheld — not well-formed (named, per DESIGN §4.2)

- `firebase-ai-logic-basics` — name firebase-ai-logic-basics != directory local-firebase-ai-logic-basics
- `firebase-basics` — name firebase-basics != directory local-firebase-basics
- `firebase-firestore` — name firebase-firestore != directory local-firebase-firestore
- `firebase-security-rules-auditor` — name firebase-security-rules-auditor != directory local-firebase-security-rules-auditor
- `firestore-rules-creation` — name firestore-rules-creation != directory local-firestore-rules-creation
- `local-assetripper-rung` — description exceeds 1024 chars (1304)
- `local-bundle-native-reader` — description exceeds 1024 chars (1746)
- `local-constructed-adapter-toolbench` — description exceeds 1024 chars (1101)
- `local-face-plausibility-gate` — description exceeds 1024 chars (1123)
- `local-improve-ui-motion` — description exceeds 1024 chars (1214)
- `local-primo-dispatch` — name local-primo-dispatch != directory local_primo_dispatch
- `local-review-ui-motion` — description exceeds 1024 chars (1049)
- `local-tiger-style-apex` — description exceeds 1024 chars (1155)
- `local-tiger-style-astro` — description exceeds 1024 chars (1189)
- `local-tiger-style-cuda` — description exceeds 1024 chars (1097)
- `local-tiger-style-dockerfile` — description exceeds 1024 chars (1027)
- `local-tiger-style-ffmpeg` — description exceeds 1024 chars (1400)
- `local-tiger-style-gdscript` — description exceeds 1024 chars (1084)
- `local-tiger-style-glsl` — description exceeds 1024 chars (1307)
- `local-tiger-style-graphql` — description exceeds 1024 chars (1134)
- `local-tiger-style-hcl` — description exceeds 1024 chars (1041)
- `local-tiger-style-hlsl` — description exceeds 1024 chars (1383)
- `local-tiger-style-html` — description exceeds 1024 chars (1110)
- `local-tiger-style-json` — description exceeds 1024 chars (1053)
- `local-tiger-style-mdx` — description exceeds 1024 chars (1119)
- `local-tiger-style-opengl` — description exceeds 1024 chars (1542)
- `local-tiger-style-proto` — description exceeds 1024 chars (1035)
- `local-tiger-style-rego` — description exceeds 1024 chars (1036)
- `local-tiger-style-ron` — description exceeds 1024 chars (1133)
- `local-tiger-style-slang` — description exceeds 1024 chars (1183)
- `local-tiger-style-slint` — description exceeds 1024 chars (1094)
- `local-tiger-style-soql` — description exceeds 1024 chars (1030)
- `local-tiger-style-spirv` — description exceeds 1024 chars (1328)
- `local-tiger-style-starlark` — description exceeds 1024 chars (1163)
- `local-tiger-style-swift` — description exceeds 1024 chars (1273)
- `local-tiger-style-triton` — description exceeds 1024 chars (1165)
- `local-tiger-style-vimdoc` — description exceeds 1024 chars (1040)
- `local-tiger-style-visualforce` — description exceeds 1024 chars (1166)
- `local-verify-current-state` — name local-verify-current-state != directory local_verify_current_state
- `local-video-census` — description exceeds 1024 chars (1069)
- `local_mcp_publish_verify` — name is not Agent Skills charset: local_mcp_publish_verify

## Prior entries removed by naming (per DESIGN §4.2)

- None.
