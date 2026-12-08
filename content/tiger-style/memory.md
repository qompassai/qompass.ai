Bloch is the estate's fleet memory: codebase maps plus cross-repo
memory, operated under lane law. This chapter states the mechanism
only — never worked examples or lesson content from any lane.

## The mechanism

- **Birth metadata from birth.** Every candidate carries
  `origin_lane` + `content_label` + evidence from creation.
  Unlabelled candidates refuse by name (`unlabelled_outcome`,
  `unlabeled_candidate`, `missing_verification`,
  `missing_result`); unclassified NTRanch-origin defaults to
  the restricted side.
- **Labels are a closed set**, carried as JSON Schema enums in
  the tool definitions (1.0.3 diet landing) — the enums were
  verified against the server's own parsers, including legacy
  read aliases; no value the server accepts is excluded.
- **Hash binding (hardening, main `ce0e1cd2`).**
  `memory_propose` returns `content_sha256` (also stamped as
  the `bloch:content_sha256` marker); `memory_promote` verifies
  it and returns an `attestation` object (`sha256`,
  `proposed_sha256`, `hash_verified`, `promoter`,
  `git_identity`, `os_user`, `at_epoch`), mirrored as a
  `bloch:promote-attestation` comment in the target file.
  Refusals: `proposal_hash_missing` / `proposal_hash_mismatch`.
- **Lane wall.** Sharing is governed by CONTENT label, not
  origin: NSFW-pure never crosses to qompassai; NTRanch-origin
  crosses only when SFW (origin kept); SFW may flow into
  NTRanch. nsfw→sfw reclassification is a gated Pax/Owner act.
- **Signet arm (branch, not main).** When a CA pin
  (`BLOCH_SIGNET_CA_PUBLIC_HEX`) is configured, `memory_promote`
  requires `principal_cert` — no per-call legacy fallback.
  Signet supplies WHO (principal `bloch-promoter`); `decide()`
  supplies WHETHER. The attestation then replaces
  `git_identity`/`os_user` with `principal`, `cert_key_id`,
  `attestation_sha256`, `decide_verdict_id`,
  `signet_attestation`.
- **Owner tap scope (Owner ruling 2026-12-02 19:20 PT).**
  Per-act Owner tap is required **only** for cross-lane and
  reclassification promotions; same-lane promotions flow on
  cert + `decide()` alone. Undeterminable lane movement fails
  closed to tap-required.

## Workflow

1. Propose with complete birth metadata; keep the returned
   `content_sha256`.
2. Read every refusal by name — a refusal is the gate working,
   not an obstacle to route around.
3. Promote only through `memory_promote`; never hand-copy a
   candidate into a target repo (that bypasses hash, wall, and
   attestation in one move).
4. Reclassification: declare `reclassify_to`, expect the tap
   scope to bind, and record the ruling that authorized it.

## Gates

- Suite counts are version-stamped: 147/0 @ main `ce0e1cd2`;
  164/0 @ signet branch `62882f2`. Never quote one for the other.
- tools/list budget: 1.0.3 measured 2,154 tok on the canonical
  counter (assay form) — inside 2,500. The signet branch grows
  the surface; a diet pass is a separate, named act.

## The practised layers

Around the tool, the estate's memory is kept in three layers with
different jobs, and the discipline is knowing which layer a fact
belongs to:

- **Curated long-term memory** — the small, durable record: facts,
  rulings, and commitments that must survive every session. Kept
  tight on purpose; what no longer holds is struck through, dated,
  and pointed at the correcting evidence, in the same record that
  carried the original claim — never silently rewritten.
- **Daily notes** — the raw day-to-day detail the curated layer is
  distilled from. Volume is expected here; permanence is not.
- **Records of record** — per-programme files that carry verdicts,
  gate evidence, and provenance. When memory and a record disagree,
  the record wins: it was written at the time, under the gate.

A lesson that must serve future work is promoted through the
mechanism above into the repo it belongs to; a fact that merely
needs to be remembered tomorrow lives in the notes. Confusing the
layers — treating a note as a verdict, or a verdict as a note — is
the failure this chapter exists to prevent.
