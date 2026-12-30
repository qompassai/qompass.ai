# Skills Registry — generation report

- Snapshot: `sha256:cc037f9d40f757cdc1497041269d3ffb414c9406de24093f1735f3b6724d057f`
- Generated at: 2026-12-30T00:52:13Z
- Census tool: gunsmith 0.16.0 (gunsmith census export, `gunsmith-census-export/1`)
- Census export sha256: `3ef39f3803c7d390644ef11eabded30447777c362c701ead064f567a34b1f22b`
- Census export generated at: 2026-12-30T00:50:42Z
- Adapter: build-skill-snapshot-from-export.py 1 — trees staged from primo (the census host), at the paths the census names; verbatim assertions held per skill (name, description byte length, issue lists).
- Entries published: 645
- Directories excluded by the SFW scope filter: 105
- Entries withheld (not well-formed): 0
- Prior entries removed by naming: 3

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

## Supersession

This snapshot supersedes `sha256:8d05e0ae7829d0836759edf936af112e1bb60cdc6a20d4001db1ef5e8dc0a3a7` (generated 2026-12-29T05:33:54Z) whole, per DESIGN §4.3 — census basis changed (prior: gunsmith snapshot sha256:8d05e0ae7829d0836759edf936af112e1bb60cdc6a20d4001db1ef5e8dc0a3a7; this snapshot: gunsmith census export sha256:cc037f9d40f757cdc1497041269d3ffb414c9406de24093f1735f3b6724d057f). 3 prior entries do not appear in this snapshot and are removed by naming below; retained entries carry their content-version history forward (history is keyed by content hash, so a version first seen under the prior census keeps its first-seen date).

## Exclusions (named, per DESIGN §4.2)

- `ai-mcp-mcp-skill-over-mcp-async-census-fathom-pgmmv-data` — content_label: nsfw (home: custom-skills)
- `ai-mcp-mcp-skill-over-mcp-async-decrypt-fathom-pgmmv` — content_label: nsfw (home: custom-skills)
- `ai-mcp-mcp-skill-over-mcp-async-drive-torogao` — content_label: nsfw (home: custom-skills)
- `ai-mcp-mcp-skill-over-mcp-async-enrol-boudoir-templates` — content_label: nsfw (home: custom-skills)
- `ai-mcp-mcp-skill-over-mcp-async-extract-fathom-srpg-studio` — content_label: nsfw (home: custom-skills)
- `ai-mcp-mcp-skill-over-mcp-async-operate-ache` — content_label: nsfw (home: custom-skills)
- `ai-mcp-mcp-skill-over-mcp-async-operate-ardor` — content_label: nsfw (home: custom-skills)
- `ai-mcp-mcp-skill-over-mcp-async-operate-mesmer` — content_label: nsfw (home: custom-skills)
- `ai-mcp-mcp-skill-over-mcp-async-operate-neemu` — content_label: nsfw (home: custom-skills)
- `ai-mcp-mcp-skill-over-mcp-async-operate-netorare` — content_label: nsfw (home: custom-skills)
- `bespoke-registry-operate` — content_label: nsfw (home: custom-skills)
- `build-frame-part-sprite-mods` — content_label: nsfw (home: custom-skills)
- `daddy-style-discipline-apply` — content_label: nsfw (home: custom-skills)
- `dev-anim-torogao-batch-sampler` — content_label: nsfw (home: custom-skills)
- `dev-anim-torogao-cine-vocab` — content_label: nsfw (home: custom-skills)
- `dev-anim-torogao-crowd` — content_label: nsfw (home: custom-skills)
- `dev-anim-torogao-face-conductor` — content_label: nsfw (home: custom-skills)
- `dev-anim-torogao-pbd-deform` — content_label: nsfw (home: custom-skills)
- `dev-slint-tiger-style-apply-tiger-style` — no content_label under metadata: in frontmatter (home: custom-skills)
- `dev-vulkan-torogao-compute-simulation` — content_label: nsfw (home: custom-skills)
- `dev-vulkan-torogao-scene-tooling` — content_label: nsfw (home: custom-skills)
- `game-corpus-admit-ntr` — content_label: nsfw (home: custom-skills)
- `game-corpus-build-doujin` — content_label: nsfw (home: custom-skills)
- `game-corpus-night-school-study` — content_label: nsfw (home: custom-skills)
- `game-corpus-smutbase-census` — content_label: nsfw (home: custom-skills)
- `game-design-clear-ardor-name` — content_label: nsfw (home: custom-skills)
- `game-design-plan-with-phorge` — content_label: nsfw (home: custom-skills)
- `game-design-write-nsfw-dialogue` — content_label: nsfw (home: custom-skills)
- `game-engine-iterate-wan-parity` — content_label: nsfw (home: custom-skills)
- `game-engine-operate-torogao-editor` — content_label: nsfw (home: custom-skills)
- `game-lang-localize-shipped-title` — content_label: nsfw (home: custom-skills)
- `game-lang-translate-image-text` — content_label: nsfw (home: custom-skills)
- `game-mechanics-apply-adult-patterns` — content_label: nsfw (home: custom-skills)
- `game-mechanics-design-kink-systems` — content_label: nsfw (home: custom-skills)
- `game-mechanics-rebuild-nsfw-mechanics` — content_label: nsfw (home: custom-skills)
- `game-motion-extract-grammar-atlas` — content_label: nsfw (home: custom-skills)
- `game-motion-use-pattern-cards` — content_label: nsfw-pure (home: custom-skills)
- `game-nsfw-2d-author-cel-character-animation` — content_label: nsfw (home: custom-skills)
- `game-nsfw-3d-author-scenes` — content_label: nsfw (home: custom-skills)
- `game-nsfw-3d-blender-cel-shading` — content_label: nsfw (home: custom-skills)
- `game-nsfw-animation-produce-anime-scenes` — content_label: nsfw (home: custom-skills)
- `game-nsfw-authoring-author-moondeep-animation` — content_label: nsfw (home: custom-skills)
- `game-nsfw-character-bind-cup-grade` — content_label: nsfw (home: custom-skills)
- `game-nsfw-character-build-fleet-parametric` — content_label: nsfw (home: custom-skills)
- `game-nsfw-character-build-mature-avatars` — content_label: nsfw (home: custom-skills)
- `game-nsfw-character-extract-nsfw-personality` — content_label: nsfw (home: custom-skills)
- `game-nsfw-character-produce-kotama-style` — content_label: nsfw (home: custom-skills)
- `game-nsfw-character-run-finish-tranche` — content_label: nsfw (home: custom-skills)
- `game-nsfw-direction-reframe` — content_label: nsfw (home: custom-skills)
- `game-nsfw-face-author-ahegao-scenes` — content_label: nsfw-pure (home: custom-skills)
- `game-nsfw-face-specify-nsfw-face-states` — content_label: nsfw (home: custom-skills)
- `game-nsfw-grammar-author-cinematic-locked-3d` — content_label: nsfw-pure (home: custom-skills)
- `game-nsfw-grammar-author-dialogue-ensemble-scenes` — content_label: nsfw-pure (home: custom-skills)
- `game-nsfw-grammar-author-drawn-pose-cadence` — content_label: nsfw-pure (home: custom-skills)
- `game-nsfw-grammar-author-emissive-3d` — content_label: nsfw-pure (home: custom-skills)
- `game-nsfw-grammar-author-frame-exact-long-loop` — content_label: nsfw-pure (home: custom-skills)
- `game-nsfw-grammar-author-full-cadence-scenes` — content_label: nsfw-pure (home: custom-skills)
- `game-nsfw-grammar-author-held-cel-animation` — content_label: nsfw-pure (home: custom-skills)
- `game-nsfw-grammar-author-held-composition-2d` — content_label: nsfw-pure (home: custom-skills)
- `game-nsfw-grammar-author-house-style-3d-ensemble` — content_label: nsfw-pure (home: custom-skills)
- `game-nsfw-grammar-author-image-chain-sequences` — content_label: nsfw-pure (home: custom-skills)
- `game-nsfw-grammar-author-long-cycle-full-cadence` — content_label: nsfw-pure (home: custom-skills)
- `game-nsfw-grammar-author-multi-animator-3d-set` — content_label: nsfw-pure (home: custom-skills)
- `game-nsfw-grammar-author-pixel-art-micro-loops` — content_label: nsfw-pure (home: custom-skills)
- `game-nsfw-grammar-author-pixel-staging` — content_label: nsfw-pure (home: custom-skills)
- `game-nsfw-grammar-author-seamless-micro-loops` — content_label: nsfw-pure (home: custom-skills)
- `game-nsfw-grammar-author-short-cycle-vignettes` — content_label: nsfw-pure (home: custom-skills)
- `game-nsfw-grammar-author-smooth-3d-interpolation` — content_label: nsfw-pure (home: custom-skills)
- `game-nsfw-grammar-author-tweened-panel-motion` — content_label: nsfw-pure (home: custom-skills)
- `game-nsfw-grammar-author-tweened-puppet-loops` — content_label: nsfw-pure (home: custom-skills)
- `game-nsfw-grammar-author-voiced-long-form-scenes` — content_label: nsfw-pure (home: custom-skills)
- `game-nsfw-image-generate-anime-avatars` — content_label: nsfw (home: custom-skills)
- `game-nsfw-image-generate-nsfw-content` — content_label: nsfw (home: custom-skills)
- `game-nsfw-image-matte-harness` — content_label: nsfw (home: custom-skills)
- `game-nsfw-library-govern-opennsfw` — content_label: nsfw (home: custom-skills)
- `game-nsfw-library-operate-torori-catalogue` — content_label: nsfw (home: custom-skills)
- `game-nsfw-mechanism-design-audio-mechanisms` — content_label: nsfw (home: custom-skills)
- `game-nsfw-music-run-demucs-oracle` — content_label: nsfw (home: custom-skills)
- `game-nsfw-production-enforce-corrections` — content_label: nsfw (home: custom-skills)
- `game-nsfw-release-check-compliance` — content_label: nsfw (home: custom-skills)
- `game-nsfw-scene-author-breast-play` — content_label: nsfw-pure (home: custom-skills)
- `game-nsfw-scene-author-climax-beat` — content_label: nsfw-pure (home: custom-skills)
- `game-nsfw-scene-author-formats` — content_label: nsfw (home: custom-skills)
- `game-nsfw-scene-author-nsfw-intimate-scenes` — content_label: nsfw-pure (home: custom-skills)
- `game-nsfw-scene-build-nsfw-hypnosis-scenes` — content_label: nsfw-pure (home: custom-skills)
- `game-nsfw-scene-judge-two-body` — content_label: nsfw (home: custom-skills)
- `game-nsfw-scene-pace-dual-track-arousal` — content_label: nsfw-pure (home: custom-skills)
- `game-nsfw-scene-score-audio-renders` — content_label: nsfw (home: custom-skills)
- `game-nsfw-sfx-voice-ftune` — content_label: nsfw (home: custom-skills)
- `game-nsfw-voice-author-hypno-technique` — content_label: nsfw (home: custom-skills)
- `game-nsfw-voice-build-voice-pipeline` — content_label: nsfw (home: custom-skills)
- `game-nsfw-voice-stage-nsfw-vocalization` — content_label: nsfw (home: custom-skills)
- `game-production-remake-a-game` — content_label: nsfw (home: custom-skills)
- `game-re-credit-held-sfx-ledger-handle` — content_label: nsfw (home: custom-skills)
- `game-re-gametoml-cure` — content_label: nsfw (home: custom-skills)
- `game-re-port-mechanism-core` — content_label: nsfw (home: custom-skills)
- `game-re-vanim-callsite-census` — content_label: nsfw (home: custom-skills)
- `game-title-build-hands-on` — content_label: nsfw (home: custom-skills)
- `game-title-build-moondeep` — content_label: nsfw (home: custom-skills)
- `game-title-build-moondeep-plate-packages` — content_label: nsfw (home: custom-skills)
- `game-title-develop-strobe` — content_label: nsfw (home: custom-skills)
- `game-title-integrate-lovense-api` — content_label: nsfw (home: custom-skills)
- `game-title-screen-strobe-assets` — content_label: nsfw (home: custom-skills)
- `game-title-strobe-publish` — content_label: nsfw (home: custom-skills)
- `models-lora-extract` — content_label: nsfw (home: custom-skills)

## Entries withheld — not well-formed (named, per DESIGN §4.2)

- None.

## Prior entries removed by naming (per DESIGN §4.2)

- `ai-mcp-mcp-skill-over-mcp-async-expand-fathom-scoped-monobehaviours`
- `game-re_extract_il2cpp-monobehaviour-values`
- `game-re_recover_password-encrypted-scenario`

## Card layer (folded presentation layer, 2026-12-12)

Population: the live skill corpus (731 skill directories with a SKILL.md). Listing rule: a skill is listed iff its SKILL.md frontmatter carries `content_label: sfw` under `metadata:` — 627 listed, 104 excluded (77 nsfw, 27 nsfw-pure, 0 unlabelled, 0 other). Card fields are derived mechanically from each skill's own SKILL.md (frontmatter + named body sections) — never hand-written per skill; a field whose source section does not exist falls back to a plain "not recorded" sentence.

Eval coverage: the gunsmith `skill_verify` verdicts of the skill-validation observe run of 2026-12-29 — 78 of 627 listed skills carry a verdict; the other 549 print "no eval recorded". Verdicts are carried verbatim, including a malformed verdict where the run recorded one.

Categories: Animation & Motion 76, Characters, Rigging & 3D 45, Game Production 74, MCP & Agent Tooling 119, Reverse Engineering & Extraction 95, Media, Audio & Video 18, Design & UX 33, Verification & Gates 29, Engineering & Infrastructure 27, Research & Knowledge 41.

## Card-layer exclusions (named)

- `ai-mcp-mcp-skill-over-mcp-async-census-fathom-pgmmv-data` — metadata.content_label class: nsfw (dir: ai-mcp-mcp-skill-over-mcp-async-census-fathom-pgmmv-data)
- `ai-mcp-mcp-skill-over-mcp-async-decrypt-fathom-pgmmv` — metadata.content_label class: nsfw (dir: ai-mcp-mcp-skill-over-mcp-async-decrypt-fathom-pgmmv)
- `ai-mcp-mcp-skill-over-mcp-async-drive-torogao` — metadata.content_label class: nsfw (dir: ai-mcp-mcp-skill-over-mcp-async-drive-torogao)
- `ai-mcp-mcp-skill-over-mcp-async-enrol-boudoir-templates` — metadata.content_label class: nsfw (dir: ai-mcp-mcp-skill-over-mcp-async-enrol-boudoir-templates)
- `ai-mcp-mcp-skill-over-mcp-async-extract-fathom-srpg-studio` — metadata.content_label class: nsfw (dir: ai-mcp-mcp-skill-over-mcp-async-extract-fathom-srpg-studio)
- `ai-mcp-mcp-skill-over-mcp-async-operate-ache` — metadata.content_label class: nsfw (dir: ai-mcp-mcp-skill-over-mcp-async-operate-ache)
- `ai-mcp-mcp-skill-over-mcp-async-operate-ardor` — metadata.content_label class: nsfw (dir: ai-mcp-mcp-skill-over-mcp-async-operate-ardor)
- `ai-mcp-mcp-skill-over-mcp-async-operate-mesmer` — metadata.content_label class: nsfw (dir: ai-mcp-mcp-skill-over-mcp-async-operate-mesmer)
- `ai-mcp-mcp-skill-over-mcp-async-operate-neemu` — metadata.content_label class: nsfw (dir: ai-mcp-mcp-skill-over-mcp-async-operate-neemu)
- `ai-mcp-mcp-skill-over-mcp-async-operate-netorare` — metadata.content_label class: nsfw (dir: ai-mcp-mcp-skill-over-mcp-async-operate-netorare)
- `bespoke-registry-operate` — metadata.content_label class: nsfw (dir: bespoke-registry-operate)
- `build-frame-part-sprite-mods` — metadata.content_label class: nsfw (dir: build-frame-part-sprite-mods)
- `daddy-style-discipline-apply` — metadata.content_label class: nsfw (dir: daddy-style-discipline-apply)
- `dev-anim-torogao-batch-sampler` — metadata.content_label class: nsfw (dir: dev-anim-torogao-batch-sampler)
- `dev-anim-torogao-cine-vocab` — metadata.content_label class: nsfw (dir: dev-anim-torogao-cine-vocab)
- `dev-anim-torogao-crowd` — metadata.content_label class: nsfw (dir: dev-anim-torogao-crowd)
- `dev-anim-torogao-face-conductor` — metadata.content_label class: nsfw (dir: dev-anim-torogao-face-conductor)
- `dev-anim-torogao-pbd-deform` — metadata.content_label class: nsfw (dir: dev-anim-torogao-pbd-deform)
- `dev-vulkan-torogao-compute-simulation` — metadata.content_label class: nsfw (dir: dev-vulkan-torogao-compute-simulation)
- `dev-vulkan-torogao-scene-tooling` — metadata.content_label class: nsfw (dir: dev-vulkan-torogao-scene-tooling)
- `game-corpus-admit-ntr` — metadata.content_label class: nsfw (dir: game-corpus-admit-ntr)
- `game-corpus-build-doujin` — metadata.content_label class: nsfw (dir: game-corpus-build-doujin)
- `game-corpus-night-school-study` — metadata.content_label class: nsfw (dir: game-corpus-night-school-study)
- `game-corpus-smutbase-census` — metadata.content_label class: nsfw (dir: game-corpus-smutbase-census)
- `game-design-clear-ardor-name` — metadata.content_label class: nsfw (dir: game-design-clear-ardor-name)
- `game-design-plan-with-phorge` — metadata.content_label class: nsfw (dir: game-design-plan-with-phorge)
- `game-design-write-nsfw-dialogue` — metadata.content_label class: nsfw (dir: game-design-write-nsfw-dialogue)
- `game-engine-iterate-wan-parity` — metadata.content_label class: nsfw (dir: game-engine-iterate-wan-parity)
- `game-engine-operate-torogao-editor` — metadata.content_label class: nsfw (dir: game-engine-operate-torogao-editor)
- `game-lang-localize-shipped-title` — metadata.content_label class: nsfw (dir: game-lang-localize-shipped-title)
- `game-lang-translate-image-text` — metadata.content_label class: nsfw (dir: game-lang-translate-image-text)
- `game-mechanics-apply-adult-patterns` — metadata.content_label class: nsfw (dir: game-mechanics-apply-adult-patterns)
- `game-mechanics-design-kink-systems` — metadata.content_label class: nsfw (dir: game-mechanics-design-kink-systems)
- `game-mechanics-rebuild-nsfw-mechanics` — metadata.content_label class: nsfw (dir: game-mechanics-rebuild-nsfw-mechanics)
- `game-motion-extract-grammar-atlas` — metadata.content_label class: nsfw (dir: game-motion-extract-grammar-atlas)
- `game-motion-use-pattern-cards` — metadata.content_label class: nsfw-pure (dir: game-motion-use-pattern-cards)
- `game-nsfw-2d-author-cel-character-animation` — metadata.content_label class: nsfw (dir: game-nsfw-2d-author-cel-character-animation)
- `game-nsfw-3d-author-scenes` — metadata.content_label class: nsfw (dir: game-nsfw-3d-author-scenes)
- `game-nsfw-3d-blender-cel-shading` — metadata.content_label class: nsfw (dir: game-nsfw-3d-blender-cel-shading)
- `game-nsfw-animation-produce-anime-scenes` — metadata.content_label class: nsfw (dir: game-nsfw-animation-produce-anime-scenes)
- `game-nsfw-authoring-author-moondeep-animation` — metadata.content_label class: nsfw (dir: game-nsfw-authoring-author-moondeep-animation)
- `game-nsfw-character-bind-cup-grade` — metadata.content_label class: nsfw (dir: game-nsfw-character-bind-cup-grade)
- `game-nsfw-character-build-fleet-parametric` — metadata.content_label class: nsfw (dir: game-nsfw-character-build-fleet-parametric)
- `game-nsfw-character-build-mature-avatars` — metadata.content_label class: nsfw (dir: game-nsfw-character-build-mature-avatars)
- `game-nsfw-character-extract-nsfw-personality` — metadata.content_label class: nsfw (dir: game-nsfw-character-extract-nsfw-personality)
- `game-nsfw-character-produce-kotama-style` — metadata.content_label class: nsfw (dir: game-nsfw-character-produce-kotama-style)
- `game-nsfw-character-run-finish-tranche` — metadata.content_label class: nsfw (dir: game-nsfw-character-run-finish-tranche)
- `game-nsfw-direction-reframe` — metadata.content_label class: nsfw (dir: game-nsfw-direction-reframe)
- `game-nsfw-face-author-ahegao-scenes` — metadata.content_label class: nsfw-pure (dir: game-nsfw-face-author-ahegao-scenes)
- `game-nsfw-face-specify-nsfw-face-states` — metadata.content_label class: nsfw (dir: game-nsfw-face-specify-nsfw-face-states)
- `game-nsfw-grammar-author-cinematic-locked-3d` — metadata.content_label class: nsfw-pure (dir: game-nsfw-grammar-author-cinematic-locked-3d)
- `game-nsfw-grammar-author-dialogue-ensemble-scenes` — metadata.content_label class: nsfw-pure (dir: game-nsfw-grammar-author-dialogue-ensemble-scenes)
- `game-nsfw-grammar-author-drawn-pose-cadence` — metadata.content_label class: nsfw-pure (dir: game-nsfw-grammar-author-drawn-pose-cadence)
- `game-nsfw-grammar-author-emissive-3d` — metadata.content_label class: nsfw-pure (dir: game-nsfw-grammar-author-emissive-3d)
- `game-nsfw-grammar-author-frame-exact-long-loop` — metadata.content_label class: nsfw-pure (dir: game-nsfw-grammar-author-frame-exact-long-loop)
- `game-nsfw-grammar-author-full-cadence-scenes` — metadata.content_label class: nsfw-pure (dir: game-nsfw-grammar-author-full-cadence-scenes)
- `game-nsfw-grammar-author-held-cel-animation` — metadata.content_label class: nsfw-pure (dir: game-nsfw-grammar-author-held-cel-animation)
- `game-nsfw-grammar-author-held-composition-2d` — metadata.content_label class: nsfw-pure (dir: game-nsfw-grammar-author-held-composition-2d)
- `game-nsfw-grammar-author-house-style-3d-ensemble` — metadata.content_label class: nsfw-pure (dir: game-nsfw-grammar-author-house-style-3d-ensemble)
- `game-nsfw-grammar-author-image-chain-sequences` — metadata.content_label class: nsfw-pure (dir: game-nsfw-grammar-author-image-chain-sequences)
- `game-nsfw-grammar-author-long-cycle-full-cadence` — metadata.content_label class: nsfw-pure (dir: game-nsfw-grammar-author-long-cycle-full-cadence)
- `game-nsfw-grammar-author-multi-animator-3d-set` — metadata.content_label class: nsfw-pure (dir: game-nsfw-grammar-author-multi-animator-3d-set)
- `game-nsfw-grammar-author-pixel-art-micro-loops` — metadata.content_label class: nsfw-pure (dir: game-nsfw-grammar-author-pixel-art-micro-loops)
- `game-nsfw-grammar-author-pixel-staging` — metadata.content_label class: nsfw-pure (dir: game-nsfw-grammar-author-pixel-staging)
- `game-nsfw-grammar-author-seamless-micro-loops` — metadata.content_label class: nsfw-pure (dir: game-nsfw-grammar-author-seamless-micro-loops)
- `game-nsfw-grammar-author-short-cycle-vignettes` — metadata.content_label class: nsfw-pure (dir: game-nsfw-grammar-author-short-cycle-vignettes)
- `game-nsfw-grammar-author-smooth-3d-interpolation` — metadata.content_label class: nsfw-pure (dir: game-nsfw-grammar-author-smooth-3d-interpolation)
- `game-nsfw-grammar-author-tweened-panel-motion` — metadata.content_label class: nsfw-pure (dir: game-nsfw-grammar-author-tweened-panel-motion)
- `game-nsfw-grammar-author-tweened-puppet-loops` — metadata.content_label class: nsfw-pure (dir: game-nsfw-grammar-author-tweened-puppet-loops)
- `game-nsfw-grammar-author-voiced-long-form-scenes` — metadata.content_label class: nsfw-pure (dir: game-nsfw-grammar-author-voiced-long-form-scenes)
- `game-nsfw-image-generate-anime-avatars` — metadata.content_label class: nsfw (dir: game-nsfw-image-generate-anime-avatars)
- `game-nsfw-image-generate-nsfw-content` — metadata.content_label class: nsfw (dir: game-nsfw-image-generate-nsfw-content)
- `game-nsfw-image-matte-harness` — metadata.content_label class: nsfw (dir: game-nsfw-image-matte-harness)
- `game-nsfw-library-govern-opennsfw` — metadata.content_label class: nsfw (dir: game-nsfw-library-govern-opennsfw)
- `game-nsfw-library-operate-torori-catalogue` — metadata.content_label class: nsfw (dir: game-nsfw-library-operate-torori-catalogue)
- `game-nsfw-mechanism-design-audio-mechanisms` — metadata.content_label class: nsfw (dir: game-nsfw-mechanism-design-audio-mechanisms)
- `game-nsfw-music-run-demucs-oracle` — metadata.content_label class: nsfw (dir: game-nsfw-music-run-demucs-oracle)
- `game-nsfw-production-enforce-corrections` — metadata.content_label class: nsfw (dir: game-nsfw-production-enforce-corrections)
- `game-nsfw-release-check-compliance` — metadata.content_label class: nsfw (dir: game-nsfw-release-check-compliance)
- `game-nsfw-scene-author-breast-play` — metadata.content_label class: nsfw-pure (dir: game-nsfw-scene-author-breast-play)
- `game-nsfw-scene-author-climax-beat` — metadata.content_label class: nsfw-pure (dir: game-nsfw-scene-author-climax-beat)
- `game-nsfw-scene-author-formats` — metadata.content_label class: nsfw (dir: game-nsfw-scene-author-formats)
- `game-nsfw-scene-author-nsfw-intimate-scenes` — metadata.content_label class: nsfw-pure (dir: game-nsfw-scene-author-nsfw-intimate-scenes)
- `game-nsfw-scene-build-nsfw-hypnosis-scenes` — metadata.content_label class: nsfw-pure (dir: game-nsfw-scene-build-nsfw-hypnosis-scenes)
- `game-nsfw-scene-judge-two-body` — metadata.content_label class: nsfw (dir: game-nsfw-scene-judge-two-body)
- `game-nsfw-scene-pace-dual-track-arousal` — metadata.content_label class: nsfw-pure (dir: game-nsfw-scene-pace-dual-track-arousal)
- `game-nsfw-scene-score-audio-renders` — metadata.content_label class: nsfw (dir: game-nsfw-scene-score-audio-renders)
- `game-nsfw-sfx-voice-ftune` — metadata.content_label class: nsfw (dir: game-nsfw-sfx-voice-ftune)
- `game-nsfw-voice-author-hypno-technique` — metadata.content_label class: nsfw (dir: game-nsfw-voice-author-hypno-technique)
- `game-nsfw-voice-build-voice-pipeline` — metadata.content_label class: nsfw (dir: game-nsfw-voice-build-voice-pipeline)
- `game-nsfw-voice-stage-nsfw-vocalization` — metadata.content_label class: nsfw (dir: game-nsfw-voice-stage-nsfw-vocalization)
- `game-production-remake-a-game` — metadata.content_label class: nsfw (dir: game-production-remake-a-game)
- `game-re-credit-held-sfx-ledger-handle` — metadata.content_label class: nsfw (dir: game-re-credit-held-sfx-ledger-handle)
- `game-re-gametoml-cure` — metadata.content_label class: nsfw (dir: game-re-gametoml-cure)
- `game-re-port-mechanism-core` — metadata.content_label class: nsfw (dir: game-re-port-mechanism-core)
- `game-re-vanim-callsite-census` — metadata.content_label class: nsfw (dir: game-re-vanim-callsite-census)
- `game-title-build-hands-on` — metadata.content_label class: nsfw (dir: game-title-build-hands-on)
- `game-title-build-moondeep` — metadata.content_label class: nsfw (dir: game-title-build-moondeep)
- `game-title-build-moondeep-plate-packages` — metadata.content_label class: nsfw (dir: game-title-build-moondeep-plate-packages)
- `game-title-develop-strobe` — metadata.content_label class: nsfw (dir: game-title-develop-strobe)
- `game-title-integrate-lovense-api` — metadata.content_label class: nsfw (dir: game-title-integrate-lovense-api)
- `game-title-screen-strobe-assets` — metadata.content_label class: nsfw (dir: game-title-screen-strobe-assets)
- `game-title-strobe-publish` — metadata.content_label class: nsfw (dir: game-title-strobe-publish)
- `models-lora-extract` — metadata.content_label class: nsfw (dir: models-lora-extract)

## Layer reconciliation (by name)

- Listed on the card layer but not in the census snapshot's entry list (1): `dev-slint-tiger-style-apply-tiger-style`. These carry a card (and a card page) but no census facts of record — no content hash, token cost, or census verification is shown for them until the census next reaches them.
- Excluded on the card layer but not in the census snapshot's excluded list (0): none.
- Excluded in the census snapshot but not on the card layer (1): `dev-slint-tiger-style-apply-tiger-style`.
