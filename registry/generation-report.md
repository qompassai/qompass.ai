# Registry generation report

- Snapshot id: `sha256:9b0a9d1958226deec66b3efbb414c0b4f24e6749ea5235a9ae99644b6b2d7213`
- Generated at: 2026-12-11T04:26:06Z
- Census tool: gunsmith 0.5.0
- Entries published: 26

## Appearance gates (§4.2)

- Namespace scope filter (ai.qompass/*): PASS for all entries.
- server.json structural validation: PASS for all entries (mcp-publisher is not installed on this host; the staging programme's mcp-publisher validation is carried in each entry's checks).
- Removal guard: PASS — removals named: none.
- Card verdict and currency do NOT gate appearance; they are displayed.
- Census members withheld at snapshot build: 24 (named in the section below; §4.2 — failures are named, never silently dropped).

## Withheld census members (§4.2)

- ache: server.json name 'io.github.NTRanch/ache' is outside the registry namespace ai.qompass/* — withheld by the Bloch scope filter (DESIGN §5.4)
- ardor: server.json name 'io.github.NTRanch/ardor' is outside the registry namespace ai.qompass/* — withheld by the Bloch scope filter (DESIGN §5.4)
- beckett: no server.json of record in the census — nothing verbatim to serve (§4.2 appearance gate)
- bespoke: server.json name 'io.github.NTRanch/bespoke' is outside the registry namespace ai.qompass/* — withheld by the Bloch scope filter (DESIGN §5.4)
- boudoir: server.json name 'io.github.NTRanch/boudoir' is outside the registry namespace ai.qompass/* — withheld by the Bloch scope filter (DESIGN §5.4)
- bunker: no server.json of record in the census — nothing verbatim to serve (§4.2 appearance gate)
- duenna: server.json name 'io.github.NTRanch/duenna' is outside the registry namespace ai.qompass/* — withheld by the Bloch scope filter (DESIGN §5.4)
- gguf-radar: no server.json of record in the census — nothing verbatim to serve (§4.2 appearance gate)
- itchpack: server.json name 'io.github.NTRanch/itchpack' is outside the registry namespace ai.qompass/* — withheld by the Bloch scope filter (DESIGN §5.4)
- lua-scip: no server.json of record in the census — nothing verbatim to serve (§4.2 appearance gate)
- maglia: no server.json of record in the census — nothing verbatim to serve (§4.2 appearance gate)
- mesmer: server.json name 'io.github.NTRanch/mesmer' is outside the registry namespace ai.qompass/* — withheld by the Bloch scope filter (DESIGN §5.4)
- model-gate: no server.json of record in the census — nothing verbatim to serve (§4.2 appearance gate)
- moonwalk: no server.json of record in the census — nothing verbatim to serve (§4.2 appearance gate)
- neemu: server.json name 'io.github.NTRanch/neemu' is outside the registry namespace ai.qompass/* — withheld by the Bloch scope filter (DESIGN §5.4)
- netorare: server.json name 'io.github.NTRanch/netorare' is outside the registry namespace ai.qompass/* — withheld by the Bloch scope filter (DESIGN §5.4)
- pratique: server.json name 'io.github.qompassai/pratique' is outside the registry namespace ai.qompass/* — withheld by the Bloch scope filter (DESIGN §5.4)
- rose: no server.json of record in the census — nothing verbatim to serve (§4.2 appearance gate)
- sam3rs: no server.json of record in the census — nothing verbatim to serve (§4.2 appearance gate)
- signet: no server.json of record in the census — nothing verbatim to serve (§4.2 appearance gate)
- tessitura: no server.json of record in the census — nothing verbatim to serve (§4.2 appearance gate)
- torogao: server.json name 'io.github.NTRanch/torogao' is outside the registry namespace ai.qompass/* — withheld by the Bloch scope filter (DESIGN §5.4)
- torori: server.json name 'io.github.NTRanch/torori' is outside the registry namespace ai.qompass/* — withheld by the Bloch scope filter (DESIGN §5.4)
- wannier: server.json name 'io.github.qompassai/wannier' is outside the registry namespace ai.qompass/* — withheld by the Bloch scope filter (DESIGN §5.4)

## Install withholdings (§3.5 — named, with the missing piece)

- ai.qompass/bacchetta — linux bundle: withheld (no linux-x64 mcpb package in server.json)
- ai.qompass/bacchetta — windows bundle: withheld (no windows-x64 mcpb package in server.json)
- ai.qompass/blender-gate — linux bundle: withheld (no linux-x64 mcpb package in server.json)
- ai.qompass/blender-gate — windows bundle: withheld (no windows-x64 mcpb package in server.json)
- ai.qompass/blender-gate — linux terminal (cargo): withheld (cargo identifier does not resolve at generation time)
- ai.qompass/blender-gate — termux terminal (cargo): withheld (cargo identifier does not resolve at generation time)
- ai.qompass/bloch — linux bundle: withheld (no linux-x64 mcpb package in server.json)
- ai.qompass/bloch — windows bundle: withheld (no windows-x64 mcpb package in server.json)
- ai.qompass/broadside — linux bundle: withheld (package identifier does not resolve at generation time (asset not live))
- ai.qompass/broadside — windows bundle: withheld (no windows-x64 mcpb package in server.json)
- ai.qompass/broadside — linux terminal (cargo): withheld (no cargo package in server.json)
- ai.qompass/broadside — termux terminal (cargo): withheld (no cargo package in server.json)
- ai.qompass/buccaneer — linux bundle: withheld (no linux-x64 mcpb package in server.json)
- ai.qompass/buccaneer — windows bundle: withheld (no windows-x64 mcpb package in server.json)
- ai.qompass/buccaneer — linux terminal (cargo): withheld (no cargo package in server.json)
- ai.qompass/buccaneer — termux terminal (cargo): withheld (no cargo package in server.json)
- ai.qompass/cartone — linux bundle: withheld (no linux-x64 mcpb package in server.json)
- ai.qompass/cartone — windows bundle: withheld (no windows-x64 mcpb package in server.json)
- ai.qompass/eigenstyle — linux bundle: withheld (package identifier does not resolve at generation time (asset not live))
- ai.qompass/eigenstyle — windows bundle: withheld (no windows-x64 mcpb package in server.json)
- ai.qompass/eigenstyle — linux terminal (cargo): withheld (no cargo package in server.json)
- ai.qompass/eigenstyle — termux terminal (cargo): withheld (no cargo package in server.json)
- ai.qompass/fathom — windows bundle: withheld (no windows-x64 mcpb package in server.json)
- ai.qompass/fathom — linux terminal (cargo): withheld (no cargo package in server.json)
- ai.qompass/fathom — termux terminal (cargo): withheld (no cargo package in server.json)
- ai.qompass/ghost — linux bundle: withheld (no linux-x64 mcpb package in server.json)
- ai.qompass/ghost — windows bundle: withheld (no windows-x64 mcpb package in server.json)
- ai.qompass/ghost — linux terminal (cargo): withheld (no cargo package in server.json)
- ai.qompass/ghost — termux terminal (cargo): withheld (no cargo package in server.json)
- ai.qompass/gunsmith — linux bundle: withheld (no linux-x64 mcpb package in server.json)
- ai.qompass/gunsmith — windows bundle: withheld (no windows-x64 mcpb package in server.json)
- ai.qompass/gunsmith — linux terminal (cargo): withheld (no cargo package in server.json)
- ai.qompass/gunsmith — termux terminal (cargo): withheld (no cargo package in server.json)
- ai.qompass/lumen — linux bundle: withheld (no linux-x64 mcpb package in server.json)
- ai.qompass/lumen — windows bundle: withheld (no windows-x64 mcpb package in server.json)
- ai.qompass/lupin — linux bundle: withheld (no linux-x64 mcpb package in server.json)
- ai.qompass/lupin — windows bundle: withheld (no windows-x64 mcpb package in server.json)
- ai.qompass/meister — linux bundle: withheld (no linux-x64 mcpb package in server.json)
- ai.qompass/meister — windows bundle: withheld (no windows-x64 mcpb package in server.json)
- ai.qompass/phaedrus — windows bundle: withheld (no windows-x64 mcpb package in server.json)
- ai.qompass/phaedrus — linux terminal (cargo): withheld (no cargo package in server.json)
- ai.qompass/phaedrus — termux terminal (cargo): withheld (no cargo package in server.json)
- ai.qompass/phlow — linux bundle: withheld (no linux-x64 mcpb package in server.json)
- ai.qompass/phlow — windows bundle: withheld (no windows-x64 mcpb package in server.json)
- ai.qompass/qonfig — linux bundle: withheld (no linux-x64 mcpb package in server.json)
- ai.qompass/qonfig — windows bundle: withheld (no windows-x64 mcpb package in server.json)
- ai.qompass/qonfig — linux terminal (cargo): withheld (cargo identifier does not resolve at generation time)
- ai.qompass/qonfig — termux terminal (cargo): withheld (cargo identifier does not resolve at generation time)
- ai.qompass/qudit — linux bundle: withheld (no linux-x64 mcpb package in server.json)
- ai.qompass/qudit — windows bundle: withheld (no windows-x64 mcpb package in server.json)
- ai.qompass/qudit — linux terminal (cargo): withheld (cargo identifier does not resolve at generation time)
- ai.qompass/qudit — termux terminal (cargo): withheld (cargo identifier does not resolve at generation time)
- ai.qompass/qxet — linux bundle: withheld (no linux-x64 mcpb package in server.json)
- ai.qompass/qxet — windows bundle: withheld (no windows-x64 mcpb package in server.json)
- ai.qompass/qxet — linux terminal (cargo): withheld (cargo identifier does not resolve at generation time)
- ai.qompass/qxet — termux terminal (cargo): withheld (cargo identifier does not resolve at generation time)
- ai.qompass/seahawk — linux bundle: withheld (no linux-x64 mcpb package in server.json)
- ai.qompass/seahawk — windows bundle: withheld (no windows-x64 mcpb package in server.json)
- ai.qompass/sinfonia — linux bundle: withheld (no linux-x64 mcpb package in server.json)
- ai.qompass/sinfonia — windows bundle: withheld (no windows-x64 mcpb package in server.json)
- ai.qompass/sinfonia — linux terminal (cargo): withheld (no cargo package in server.json)
- ai.qompass/sinfonia — termux terminal (cargo): withheld (no cargo package in server.json)
- ai.qompass/slipway — linux bundle: withheld (no linux-x64 mcpb package in server.json)
- ai.qompass/slipway — windows bundle: withheld (no windows-x64 mcpb package in server.json)
- ai.qompass/spina — linux bundle: withheld (no linux-x64 mcpb package in server.json)
- ai.qompass/spina — windows bundle: withheld (no windows-x64 mcpb package in server.json)
- ai.qompass/spina — linux terminal (cargo): withheld (cargo identifier does not resolve at generation time)
- ai.qompass/spina — termux terminal (cargo): withheld (cargo identifier does not resolve at generation time)
- ai.qompass/tackle — linux bundle: withheld (no linux-x64 mcpb package in server.json)
- ai.qompass/tackle — windows bundle: withheld (no windows-x64 mcpb package in server.json)
- ai.qompass/theodolite — linux bundle: withheld (no linux-x64 mcpb package in server.json)
- ai.qompass/theodolite — windows bundle: withheld (no windows-x64 mcpb package in server.json)
- ai.qompass/twilight — linux bundle: withheld (no linux-x64 mcpb package in server.json)
- ai.qompass/twilight — windows bundle: withheld (no windows-x64 mcpb package in server.json)
- ai.qompass/twilight — linux terminal (cargo): withheld (no cargo package in server.json)
- ai.qompass/twilight — termux terminal (cargo): withheld (no cargo package in server.json)
- ai.qompass/vongola — linux bundle: withheld (no linux-x64 mcpb package in server.json)
- ai.qompass/vongola — windows bundle: withheld (no windows-x64 mcpb package in server.json)

## Installer artefact (§6 TI)

Note: Terminal routes run the estate installer artefact (qompassai/mcp-installer v0.1.0, DESIGN §6 TI): each generated command fetches the pinned script from https://github.com/qompassai/mcp-installer/releases/download/v0.1.0, verifies its SHA-256 against the hash of record baked into the generator, and only then runs it. The v0.1.0 release upload is TI's landing act; until it is live the commands fail closed at the fetch.

- Artefact: `qompassai/mcp-installer` v0.1.0 (fetch base `https://github.com/qompassai/mcp-installer/releases/download/v0.1.0`).
- `install-mcp.sh` sha256 `0c3f8a56eed79d53f83715deb940ec102557fb86529705ad815f33511428245c`
- `install-mcp.ps1` sha256 `95bbedeaeb7eefe97066ce6f2ab629ab7fe274ee87576ac7dc26ed7728f06019`
- `install-mcp-termux.sh` sha256 `5080892ffba783a06025b2f09b838d87cac873df6e3de9905927bd4376e9739e`

## Per-platform package matrix (§3.5)

| Member | Linux bundle | Windows bundle | Linux terminal | Windows terminal | Termux terminal |
|---|---|---|---|---|---|
| ai.qompass/bacchetta | — | — | command | — | command |
| ai.qompass/blender-gate | — | — | — | — | — |
| ai.qompass/bloch | — | — | command | — | command |
| ai.qompass/broadside | — | — | — | — | — |
| ai.qompass/buccaneer | — | — | — | — | — |
| ai.qompass/cartone | — | — | command | — | command |
| ai.qompass/eigenstyle | — | — | — | — | — |
| ai.qompass/fathom | button | — | command | — | — |
| ai.qompass/ghost | — | — | — | — | — |
| ai.qompass/gunsmith | — | — | — | — | — |
| ai.qompass/lumen | — | — | command | — | command |
| ai.qompass/lupin | — | — | command | — | command |
| ai.qompass/meister | — | — | command | — | command |
| ai.qompass/phaedrus | button | — | command | — | — |
| ai.qompass/phlow | — | — | command | — | command |
| ai.qompass/qonfig | — | — | — | — | — |
| ai.qompass/qudit | — | — | — | — | — |
| ai.qompass/qxet | — | — | — | — | — |
| ai.qompass/seahawk | — | — | command | — | command |
| ai.qompass/sinfonia | — | — | — | — | — |
| ai.qompass/slipway | — | — | command | — | command |
| ai.qompass/spina | — | — | — | — | — |
| ai.qompass/tackle | — | — | command | — | command |
| ai.qompass/theodolite | — | — | command | — | command |
| ai.qompass/twilight | — | — | — | — | — |
| ai.qompass/vongola | — | — | command | — | command |

## Manifest-diff audit (A3)

- ai.qompass/bacchetta: version-bump, surface-change — 0.2.0 -> 0.3.0
- ai.qompass/blender-gate: added — new entry in this snapshot
- ai.qompass/broadside: version-bump — 1.0.0 -> 0.2.0
- ai.qompass/buccaneer: added — new entry in this snapshot
- ai.qompass/cartone: added — new entry in this snapshot
- ai.qompass/eigenstyle: surface-change — 1.0.4 -> 1.0.4
- ai.qompass/ghost: added — new entry in this snapshot
- ai.qompass/gunsmith: version-bump, surface-change — 0.2.0 -> 0.5.0
- ai.qompass/lumen: version-bump, surface-change — 0.3.0 -> 0.4.0
- ai.qompass/lupin: surface-change — 0.1.1 -> 0.1.1
- ai.qompass/meister: version-bump, surface-change, package-change (flagged for human review) — 0.5.0 -> 0.7.0
- ai.qompass/phaedrus: surface-change — 0.4.0 -> 0.4.0
- ai.qompass/qudit: added — new entry in this snapshot
- ai.qompass/seahawk: version-bump, surface-change — 1.2.0 -> 0.3.1
- ai.qompass/spina: version-bump, package-change (flagged for human review) — 0.1.0 -> 0.2.0
- ai.qompass/tackle: version-bump, package-change (flagged for human review) — 0.4.1 -> 0.5.0
- ai.qompass/theodolite: version-bump, package-change (flagged for human review) — 0.3.0 -> 0.4.0
- ai.qompass/vongola: added — new entry in this snapshot

## Server Cards (ext-server-card, SEP-2127 shape)

- ai.qompass/bacchetta: no card — no remote endpoint in server.json (stdio member) — no card generated
- ai.qompass/blender-gate: no card — no remote endpoint in server.json (stdio member) — no card generated
- ai.qompass/bloch: no card — no remote endpoint in server.json (stdio member) — no card generated
- ai.qompass/broadside: no card — no remote endpoint in server.json (stdio member) — no card generated
- ai.qompass/buccaneer: no card — no remote endpoint in server.json (stdio member) — no card generated
- ai.qompass/cartone: no card — no remote endpoint in server.json (stdio member) — no card generated
- ai.qompass/eigenstyle: no card — no remote endpoint in server.json (stdio member) — no card generated
- ai.qompass/fathom: no card — no remote endpoint in server.json (stdio member) — no card generated
- ai.qompass/ghost: no card — no remote endpoint in server.json (stdio member) — no card generated
- ai.qompass/gunsmith: no card — no remote endpoint in server.json (stdio member) — no card generated
- ai.qompass/lumen: no card — no remote endpoint in server.json (stdio member) — no card generated
- ai.qompass/lupin: no card — no remote endpoint in server.json (stdio member) — no card generated
- ai.qompass/meister: no card — no remote endpoint in server.json (stdio member) — no card generated
- ai.qompass/phaedrus: no card — no remote endpoint in server.json (stdio member) — no card generated
- ai.qompass/phlow: no card — no remote endpoint in server.json (stdio member) — no card generated
- ai.qompass/qonfig: no card — no remote endpoint in server.json (stdio member) — no card generated
- ai.qompass/qudit: no card — no remote endpoint in server.json (stdio member) — no card generated
- ai.qompass/qxet: no card — no remote endpoint in server.json (stdio member) — no card generated
- ai.qompass/seahawk: no card — no remote endpoint in server.json (stdio member) — no card generated
- ai.qompass/sinfonia: no card — no remote endpoint in server.json (stdio member) — no card generated
- ai.qompass/slipway: no card — no remote endpoint in server.json (stdio member) — no card generated
- ai.qompass/spina: no card — no remote endpoint in server.json (stdio member) — no card generated
- ai.qompass/tackle: no card — no remote endpoint in server.json (stdio member) — no card generated
- ai.qompass/theodolite: no card — no remote endpoint in server.json (stdio member) — no card generated
- ai.qompass/twilight: no card — no remote endpoint in server.json (stdio member) — no card generated
- ai.qompass/vongola: no card — no remote endpoint in server.json (stdio member) — no card generated

## Change feed (A1)

- /registry/changes.atom carries 29 entr(ies) for this snapshot.
