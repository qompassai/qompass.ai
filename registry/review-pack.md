# Review pack: skills subpages, labels, categories and llms.txt

Branch `claude/skills-llms-20261217`, off `claude/skills-subpages-20261217` (90e8934), against main d388aa0.
Nothing is merged or deployed.

## What changed

- 376 skills listed (364 before): 10 gained a content label, 2 had an over-long description cut. None is left out.
- 8 categories corrected; `registry/category-review.md` opens with the ones that want a ruling.
- A speed fix. The index ran 1,164 animations at once, so its filters took about 7 seconds to start, or never did.
  Cards off screen are now skipped and the wait is about 45 ms.
- `/llms.txt` carries the registry: selection rules, one entry per skill, neighbours, and needs no skill covers.

## Diffstat against main

Both instruction sets together, without this file. Binary recordings count as files only.

| Path | Files | Added | Removed |
|---|---|---|---|
| `end2end/tests/llms.spec.ts` | 1 | 38 | 0 |
| `end2end/tests/skills.spec.ts` | 1 | 161 | 0 |
| `public/js/skills-search.js` | 1 | 23 | 3 |
| `public/llms.txt` | 1 | 1430 | 246 |
| `public/registry/skills/demos/` | 196 | 0 | 0 |
| `public/registry/skills/v1/` | 377 | 35705 | 3193 |
| `public/search-index.json` | 1 | 863 | 5 |
| `registry/category-review.md` | 1 | 205 | 0 |
| `registry/llms-notes.json` | 1 | 711 | 0 |
| `registry/qompass-skill-index-1.md` | 1 | 43 | 6 |
| `registry/skill-categories.json` | 1 | 2104 | 0 |
| `registry/skill-demos.json` | 1 | 1267 | 0 |
| `registry/skill-profiles.json` | 1 | 24648 | 0 |
| `registry/skill-reviews.json` | 1 | 51 | 0 |
| `registry/skills-generation-report.md` | 1 | 687 | 80 |
| `registry/skills-snapshot.json` | 1 | 4357 | 2475 |
| `scripts/build-skill-profiles.py` | 1 | 298 | 0 |
| `scripts/build-skill-snapshot-from-export.py` | 1 | 42 | 6 |
| `scripts/generate-llms-txt.py` | 1 | 26 | 16 |
| `scripts/generate-skill-registry.py` | 1 | 308 | 376 |
| `scripts/prerender.sh` | 1 | 3 | 3 |
| `scripts/skill_llms.py` | 1 | 152 | 0 |
| `scripts/test-generate-llms-txt.py` | 1 | 16 | 7 |
| `scripts/test-generate-skill-registry.py` | 1 | 189 | 5 |
| `scripts/test_skill_llms.py` | 1 | 81 | 0 |
| `src/app.rs` | 1 | 2 | 1 |
| `src/pages/mod.rs` | 1 | 1 | 0 |
| `src/pages/skill_card_data.rs` | 1 | 3290 | 2647 |
| `src/pages/skill_profile_data.rs` | 1 | 9661 | 0 |
| `src/pages/skill_registry_data.rs` | 1 | 3465 | 938 |
| `src/pages/skills_pages.rs` | 1 | 441 | 262 |
| `style/main.css` | 1 | 76 | 28 |
| **All** | 603 | 90344 | 10297 |

## Failures that were there before

Each was run on main d388aa0 itself on 2026-12-17 and fails there the same way. The branch adds none.

| Suite | Failing | Why |
|---|---|---|
| Playwright | `site.spec.ts:386` | Expects 25 standards chapters; the page has 26. |
| Playwright | `telco-quizzes.spec.ts:124`, `:144`, `:152`, `:174` | Need a password file that is not on this machine. |
| Unit tests | `compass_services::tests::the_mcp_table_is_alphabetical_unique_and_in_vocabulary` | On main already. |
| Unit tests | `mcp_pages::tests::every_roster_server_has_a_compliance_record`, `_a_detail_page`, `_links_and_a_diagram` | On main already. |
| Clippy | `mem::forget`: `compass_services.rs:947`, `fiber_timeline.rs:561`, `field_glossary.rs:119`, `identity.rs:390`, `light_show_howto.rs:343`, `telco_quizzes.rs:345` | On main already. Warnings are 31, against 27 on main. |

Main: 41 Playwright tests pass and 5 fail; 77 unit tests pass and 4 fail. Branch: 52 and 5; 79 and 4.

## How this site is deployed

1. `cargo leptos build --release` (README.md, "Build").
2. `scripts/prerender.sh` writes `dist/`, "the static site that gets deployed to the VPS" (its first lines). It also
   rebuilds `llms.txt`.
3. Caddy serves `/var/www/qompass.ai` (`deploy/Caddyfile`, the `root` line), and that file is the edge config's source.

The command that copies `dist/` to the server is **not written down in this repo**. Whoever deploys should use their
usual one. The Caddyfile does not need to change.

## Checks after a merge

```
git fetch origin && git log -1 --format=%H origin/main
python3 scripts/test-generate-skill-registry.py
python3 scripts/test-generate-llms-txt.py
python3 scripts/test_skill_llms.py
cargo leptos build --release && bash scripts/prerender.sh
(cd end2end && npx playwright test skills.spec.ts llms.spec.ts)
```

After a deploy:

```
curl -fsSI https://qompass.ai/llms.txt | grep -i '^content-type: text/plain'
curl -fsS https://qompass.ai/llms.txt | cmp - dist/llms.txt
curl -fsS https://qompass.ai/llms.txt | grep -c '^- \[.*/solutions/skills/[a-z0-9-]*): When to use'    # 376
curl -fsS https://qompass.ai/registry/skills/v1/index.json | python3 -c 'import json,sys; print(len(json.load(sys.stdin)["entries"]))'    # 376
curl -fsS -o /dev/null -w '%{http_code}\n' https://qompass.ai/solutions/skills/qxet-store    # 200
```

## Added by instruction set 7, 2026-12-17

Branch `claude/skills-adopt-20261217`, stacked on `claude/skills-llms-20261217`. 384 skills listed, 8 new, 106 recordings.
Each new page shows the audit of the outside work it was adapted from (`registry/skill-source-audits.json`).
The diffstat and the expected counts above describe the branch below this one.

Gates: build passes; unit tests 79 pass and the same 4 fail; Clippy the same 6 errors. Playwright 52 pass, 6 fail:
the 5 listed above, and `site.spec.ts:283`, which hit its 30 second limit in the full run and passed twice alone.

## Added by instruction set 8, 2026-12-17

Branch `claude/skills-flakes-20261217`, stacked on `claude/skills-adopt-20261217`. 389 skills listed, 5 new, 107 recordings.

- Every page has an Environment block, from `registry/skill-environments.json`: 389 flakes, 245 verified, 144 unverified with the reason.
- New skill `local-flake-input-bumps` and new category "Nix and flakes". Four more skills came from another estate lane.
- The 19 skills kept in the Diver repository now have their files read, so their pages show source, licence and safety scan.
- The flakes themselves are in the skills' own folders, not in this repository.

Gates: build passes; unit tests 79 pass and the same 4 fail; Clippy the same 6 errors; Playwright 54 pass and the same 5 fail;
414 pages fit a phone; data, pages, `llms.txt` and flakes on disk agree for all 389.

To check: `local-godot-pipeline` names the title it was proven on. Pax should say whether that name belongs on this site.

## Added by instruction set 9, 2026-12-17

Branch `claude/skills-collisions-20261217`, stacked on `claude/skills-flakes-20261217`.

- Two skills have a new registry name: `bloch` is `bloch-codebase-maps`, `local-weather-systems` is `local-weather-state-record`. The old name is on the card and found by search. The skills' own files are unchanged.
- "Animation grammar" is now "Measured animation rules". Categories say whether they are shared wording or local to this registry.
- Every `llms.txt` entry with a neighbour says what to choose it for and what it is not for. A new rule says a name found only somewhere else selects nothing here.
- `scripts/check_collisions.py` stops a regeneration that brings a collision back. A changed `llms.txt` needs `SKILL_REGISTRY_OTHER` set.

Gates: build passes; unit tests 79 pass and the same 4 fail; Clippy the same 6 errors; Playwright 55 pass and the same 5 fail; 414 pages fit a phone; data, pages, `llms.txt` and flakes agree for all 389.
