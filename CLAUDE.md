# CLAUDE.md — qompass.ai

Read `AGENTS.md` first: it is the primary instruction file for this repo.
Do not assume another instruction file was auto-loaded. If anything here
conflicts with `AGENTS.md`, surface the conflict instead of silently
weakening the repo's rules.

## Claude Code notes

- Skills discovery: `.claude/skills/` is the Claude Code skills slot for
  this repo, where skills are present.
- Project memory, where present, lives under `.agents/memory/`.
- Build route named in `README.md`: refresh the ORCID snapshot with
  `scripts/fetch-orcid.py`, then `cargo leptos build --release` (needs
  cargo-leptos and the wasm32 target). `nix flake check` is the
  sandboxed alternative named in `flake.nix`.
- Do not hand-edit generated data: `src/orcid_data.rs` comes from the
  fetch script, and /about content comes from `content/cv.toml`.
