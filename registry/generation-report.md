# Registry generation report

- Snapshot id: `sha256:56ce996ab4431204d72227581cebb2b5c189b358352273c747895425b4ffd1f0`
- Generated at: 2026-12-09T21:30:00Z
- Census tool: gunsmith 0.3.0
- Tool classes: toolclass 0.1.0, ruleset 1 (classifier document sha256 5a9f4fd157fde62284e3665915e00fb369536659a66843fc218644e9642a2c98; merged per the toolclass crate's CONSUMPTION.md)
- Entries published: 20

## Appearance gates (§4.2)

- Namespace scope filter (ai.qompass/*): PASS for all entries.
- server.json structural validation: PASS for all entries (mcp-publisher is not installed on this host; the staging programme's mcp-publisher validation is carried in each entry's checks).
- Removal guard: PASS — removals named: vongola.
- Card verdict and currency do NOT gate appearance; they are displayed.
- Census members withheld at snapshot build: 26 (named in the section below; §4.2 — failures are named, never silently dropped).

## Withheld census members (§4.2)

- ache: server.json name 'io.github.NTRanch/ache' is outside the registry namespace ai.qompass/* — withheld by the Bloch scope filter (DESIGN §5.4)
- ardor: server.json name 'io.github.NTRanch/ardor' is outside the registry namespace ai.qompass/* — withheld by the Bloch scope filter (DESIGN §5.4)
- beckett: no server.json of record in the census — nothing verbatim to serve (§4.2 appearance gate)
- bespoke: server.json name 'io.github.NTRanch/bespoke' is outside the registry namespace ai.qompass/* — withheld by the Bloch scope filter (DESIGN §5.4)
- boudoir: server.json name 'io.github.NTRanch/boudoir' is outside the registry namespace ai.qompass/* — withheld by the Bloch scope filter (DESIGN §5.4)
- brightwork: no server.json of record in the census — nothing verbatim to serve (§4.2 appearance gate)
- buccaneer: no server.json of record in the census — nothing verbatim to serve (§4.2 appearance gate)
- build: no server.json of record in the census — nothing verbatim to serve (§4.2 appearance gate)
- bunker: no server.json of record in the census — nothing verbatim to serve (§4.2 appearance gate)
- gguf-radar: no server.json of record in the census — nothing verbatim to serve (§4.2 appearance gate)
- ghost: no server.json of record in the census — nothing verbatim to serve (§4.2 appearance gate)
- lua-scip: no server.json of record in the census — nothing verbatim to serve (§4.2 appearance gate)
- maglia: no server.json of record in the census — nothing verbatim to serve (§4.2 appearance gate)
- mesmer: no server.json of record in the census — nothing verbatim to serve (§4.2 appearance gate)
- model-gate: no server.json of record in the census — nothing verbatim to serve (§4.2 appearance gate)
- moonwalk: no server.json of record in the census — nothing verbatim to serve (§4.2 appearance gate)
- netorare: server.json name 'io.github.NTRanch/netorare' is outside the registry namespace ai.qompass/* — withheld by the Bloch scope filter (DESIGN §5.4)
- pratique: server.json name 'io.github.qompassai/pratique' is outside the registry namespace ai.qompass/* — withheld by the Bloch scope filter (DESIGN §5.4)
- rose: no server.json of record in the census — nothing verbatim to serve (§4.2 appearance gate)
- sam3rs: no server.json of record in the census — nothing verbatim to serve (§4.2 appearance gate)
- signet: no server.json of record in the census — nothing verbatim to serve (§4.2 appearance gate)
- soundings: no server.json of record in the census — nothing verbatim to serve (§4.2 appearance gate)
- tessitura: no server.json of record in the census — nothing verbatim to serve (§4.2 appearance gate)
- torogao: server.json name 'io.github.NTRanch/torogao' is outside the registry namespace ai.qompass/* — withheld by the Bloch scope filter (DESIGN §5.4)
- torori: server.json name 'io.github.NTRanch/torori' is outside the registry namespace ai.qompass/* — withheld by the Bloch scope filter (DESIGN §5.4)
- wannier: server.json name 'io.github.qompassai/wannier' is outside the registry namespace ai.qompass/* — withheld by the Bloch scope filter (DESIGN §5.4)

## Install withholdings (§3.5 — named, with the missing piece)

- ai.qompass/bacchetta — linux bundle: withheld (no linux-x64 mcpb package in server.json)
- ai.qompass/bacchetta — windows bundle: withheld (no windows-x64 mcpb package in server.json)
- ai.qompass/bloch — linux bundle: withheld (no linux-x64 mcpb package in server.json)
- ai.qompass/bloch — windows bundle: withheld (no windows-x64 mcpb package in server.json)
- ai.qompass/broadside — linux bundle: withheld (package identifier does not resolve at generation time (asset not live))
- ai.qompass/broadside — windows bundle: withheld (no windows-x64 mcpb package in server.json)
- ai.qompass/broadside — linux terminal (cargo): withheld (no cargo package in server.json)
- ai.qompass/broadside — termux terminal (cargo): withheld (no cargo package in server.json)
- ai.qompass/eigenstyle — linux bundle: withheld (package identifier does not resolve at generation time (asset not live))
- ai.qompass/eigenstyle — windows bundle: withheld (no windows-x64 mcpb package in server.json)
- ai.qompass/eigenstyle — linux terminal (cargo): withheld (no cargo package in server.json)
- ai.qompass/eigenstyle — termux terminal (cargo): withheld (no cargo package in server.json)
- ai.qompass/fathom — windows bundle: withheld (no windows-x64 mcpb package in server.json)
- ai.qompass/fathom — linux terminal (cargo): withheld (no cargo package in server.json)
- ai.qompass/fathom — termux terminal (cargo): withheld (no cargo package in server.json)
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
- ai.qompass/meister — linux terminal (cargo): withheld (no cargo package in server.json)
- ai.qompass/meister — termux terminal (cargo): withheld (no cargo package in server.json)
- ai.qompass/phaedrus — windows bundle: withheld (no windows-x64 mcpb package in server.json)
- ai.qompass/phaedrus — linux terminal (cargo): withheld (no cargo package in server.json)
- ai.qompass/phaedrus — termux terminal (cargo): withheld (no cargo package in server.json)
- ai.qompass/phlow — linux bundle: withheld (no linux-x64 mcpb package in server.json)
- ai.qompass/phlow — windows bundle: withheld (no windows-x64 mcpb package in server.json)
- ai.qompass/qonfig — linux bundle: withheld (no linux-x64 mcpb package in server.json)
- ai.qompass/qonfig — windows bundle: withheld (no windows-x64 mcpb package in server.json)
- ai.qompass/qonfig — linux terminal (cargo): withheld (cargo identifier does not resolve at generation time)
- ai.qompass/qonfig — termux terminal (cargo): withheld (cargo identifier does not resolve at generation time)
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

Note: Bundle terminal route awaits the TI installer artefact (DESIGN §6 TI); only the cargo terminal route is generated in T1.

## Per-platform package matrix (§3.5)

| Member | Linux bundle | Windows bundle | Linux terminal | Termux terminal |
|---|---|---|---|---|
| ai.qompass/bacchetta | — | — | command | command |
| ai.qompass/bloch | — | — | command | command |
| ai.qompass/broadside | — | — | — | — |
| ai.qompass/eigenstyle | — | — | — | — |
| ai.qompass/fathom | button | — | — | — |
| ai.qompass/gunsmith | — | — | — | — |
| ai.qompass/lumen | — | — | command | command |
| ai.qompass/lupin | — | — | command | command |
| ai.qompass/meister | — | — | — | — |
| ai.qompass/phaedrus | button | — | — | — |
| ai.qompass/phlow | — | — | command | command |
| ai.qompass/qonfig | — | — | — | — |
| ai.qompass/qxet | — | — | — | — |
| ai.qompass/seahawk | — | — | command | command |
| ai.qompass/sinfonia | — | — | — | — |
| ai.qompass/slipway | — | — | command | command |
| ai.qompass/spina | — | — | — | — |
| ai.qompass/tackle | — | — | command | command |
| ai.qompass/theodolite | — | — | command | command |
| ai.qompass/twilight | — | — | — | — |

## Manifest-diff audit (A3)

- ai.qompass/bacchetta: added — new entry in this snapshot
- ai.qompass/bloch: version-bump, surface-change, package-change (flagged for human review) — 1.0.0 -> 0.5.0
- ai.qompass/eigenstyle: added — new entry in this snapshot
- ai.qompass/fathom: added — new entry in this snapshot
- ai.qompass/gunsmith: added — new entry in this snapshot
- ai.qompass/lumen: added — new entry in this snapshot
- ai.qompass/lupin: version-bump, surface-change, package-change (flagged for human review) — 1.0.0 -> 0.1.1
- ai.qompass/meister: added — new entry in this snapshot
- ai.qompass/phaedrus: added — new entry in this snapshot
- ai.qompass/phlow: added — new entry in this snapshot
- ai.qompass/qonfig: added — new entry in this snapshot
- ai.qompass/qxet: added — new entry in this snapshot
- ai.qompass/seahawk: version-bump, surface-change, package-change (flagged for human review) — 1.0.0 -> 1.2.0
- ai.qompass/sinfonia: added — new entry in this snapshot
- ai.qompass/slipway: added — new entry in this snapshot
- ai.qompass/spina: added — new entry in this snapshot
- ai.qompass/tackle: added — new entry in this snapshot
- ai.qompass/theodolite: added — new entry in this snapshot
- ai.qompass/twilight: added — new entry in this snapshot

## Server Cards (ext-server-card, SEP-2127 shape)

- ai.qompass/bacchetta: no card — no remote endpoint in server.json (stdio member) — no card generated
- ai.qompass/bloch: no card — no remote endpoint in server.json (stdio member) — no card generated
- ai.qompass/broadside: no card — no remote endpoint in server.json (stdio member) — no card generated
- ai.qompass/eigenstyle: no card — no remote endpoint in server.json (stdio member) — no card generated
- ai.qompass/fathom: no card — no remote endpoint in server.json (stdio member) — no card generated
- ai.qompass/gunsmith: no card — no remote endpoint in server.json (stdio member) — no card generated
- ai.qompass/lumen: no card — no remote endpoint in server.json (stdio member) — no card generated
- ai.qompass/lupin: no card — no remote endpoint in server.json (stdio member) — no card generated
- ai.qompass/meister: no card — no remote endpoint in server.json (stdio member) — no card generated
- ai.qompass/phaedrus: no card — no remote endpoint in server.json (stdio member) — no card generated
- ai.qompass/phlow: no card — no remote endpoint in server.json (stdio member) — no card generated
- ai.qompass/qonfig: no card — no remote endpoint in server.json (stdio member) — no card generated
- ai.qompass/qxet: no card — no remote endpoint in server.json (stdio member) — no card generated
- ai.qompass/seahawk: no card — no remote endpoint in server.json (stdio member) — no card generated
- ai.qompass/sinfonia: no card — no remote endpoint in server.json (stdio member) — no card generated
- ai.qompass/slipway: no card — no remote endpoint in server.json (stdio member) — no card generated
- ai.qompass/spina: no card — no remote endpoint in server.json (stdio member) — no card generated
- ai.qompass/tackle: no card — no remote endpoint in server.json (stdio member) — no card generated
- ai.qompass/theodolite: no card — no remote endpoint in server.json (stdio member) — no card generated
- ai.qompass/twilight: no card — no remote endpoint in server.json (stdio member) — no card generated

## Change feed (A1)

- /registry/changes.atom carries 28 entr(ies) for this snapshot.
