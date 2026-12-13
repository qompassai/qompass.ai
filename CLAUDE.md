# CLAUDE.md — qompass.ai-fn3d

Read `AGENTS.md` first: it is the primary instruction file for this
repo. Do not assume another instruction file was auto-loaded. If
anything here conflicts with `AGENTS.md`, surface the conflict instead
of silently weakening the repo rules in `AGENTS.md`.

## Claude Code notes

- Skills discovery: Claude Code skills, if added for this repo, live
  under `.claude/skills/`. The evidence pack shows no such directory
  today, so do not assume repo-local skills exist.
- Memory: repo memory belongs under `.agents/memory/` (see
  `AGENTS.md`); check there for current state.
- Preferred verification route, per the evidence: the flake's check
  phase — `nix flake check` runs the package build and, where doCheck
  is set, the test suite; the fast dev loop is Cargo
  (`cargo leptos build --release`, which needs cargo-leptos and the
  wasm32 target).
- Remember the data-driven surfaces from `AGENTS.md`: `content/cv.toml`
  drives /about and `scripts/fetch-orcid.py` regenerates
  `src/orcid_data.rs`; do not hand-edit generated output.
