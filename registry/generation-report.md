# Registry generation report

- Snapshot id: `017e3a021a4893ad3b9ebc82cf2e7da8a98a52d71010eeed3b56910c32e698f6`
- Generated at: 2026-12-10T05:18:24Z
- Census tool: fixture-builder (scripts/build-fixture-snapshot.py) 0
- Entries published: 5

## Appearance gates (§4.2)

- Namespace scope filter (ai.qompass/*): PASS for all entries.
- server.json structural validation: PASS for all entries (mcp-publisher is not installed on this host; the staging programme's mcp-publisher validation is carried in each entry's checks).
- Removal guard: no prior snapshot (first snapshot).
- Card verdict and currency do NOT gate appearance; they are displayed.

## Install withholdings (§3.5 — named, with the missing piece)

- ai.qompass/bloch — linux bundle: withheld (no linux-x64 mcpb package in server.json)
- ai.qompass/bloch — windows bundle: withheld (no windows-x64 mcpb package in server.json)
- ai.qompass/broadside — linux bundle: withheld (package identifier does not resolve at generation time (asset not live))
- ai.qompass/broadside — windows bundle: withheld (no windows-x64 mcpb package in server.json)
- ai.qompass/broadside — linux terminal (cargo): withheld (no cargo package in server.json)
- ai.qompass/broadside — termux terminal (cargo): withheld (no cargo package in server.json)
- ai.qompass/lupin — windows bundle: withheld (no windows-x64 mcpb package in server.json)
- ai.qompass/seahawk — linux bundle: withheld (package identifier does not resolve at generation time (asset not live))
- ai.qompass/seahawk — windows bundle: withheld (no windows-x64 mcpb package in server.json)
- ai.qompass/seahawk — linux terminal (cargo): withheld (no cargo package in server.json)
- ai.qompass/seahawk — termux terminal (cargo): withheld (no cargo package in server.json)
- ai.qompass/vongola — linux bundle: withheld (package identifier does not resolve at generation time (asset not live))
- ai.qompass/vongola — windows bundle: withheld (no windows-x64 mcpb package in server.json)
- ai.qompass/vongola — linux terminal (cargo): withheld (no cargo package in server.json)
- ai.qompass/vongola — termux terminal (cargo): withheld (no cargo package in server.json)

Note: Bundle terminal route awaits the TI installer artefact (DESIGN §6 TI); only the cargo terminal route is generated in T1.

## Per-platform package matrix (§3.5)

| Member | Linux bundle | Windows bundle | Linux terminal | Termux terminal |
|---|---|---|---|---|
| ai.qompass/bloch | — | — | command | command |
| ai.qompass/broadside | — | — | — | — |
| ai.qompass/lupin | button | — | command | command |
| ai.qompass/seahawk | — | — | — | — |
| ai.qompass/vongola | — | — | — | — |

## Manifest-diff audit (A3)

- ai.qompass/bloch: added — new entry in this snapshot
- ai.qompass/broadside: added — new entry in this snapshot
- ai.qompass/lupin: added — new entry in this snapshot
- ai.qompass/seahawk: added — new entry in this snapshot
- ai.qompass/vongola: added — new entry in this snapshot

## Server Cards (ext-server-card, SEP-2127 shape)

- ai.qompass/bloch: no card — no remote endpoint in server.json (stdio member) — no card generated
- ai.qompass/broadside: no card — no remote endpoint in server.json (stdio member) — no card generated
- ai.qompass/lupin: no card — no remote endpoint in server.json (stdio member) — no card generated
- ai.qompass/seahawk: no card — no remote endpoint in server.json (stdio member) — no card generated
- ai.qompass/vongola: no card — no remote endpoint in server.json (stdio member) — no card generated

## Change feed (A1)

- /registry/changes.atom carries 5 entr(ies) for this snapshot.
