# Agent Tooling Layout — the published evidence (read 2026-12-13)

The chapter states the Qompass AI defaults. This reference is the
evidence behind them: what each published specification and vendor
document actually says about where agent tooling lives, quoted closely
enough to check. Where the evidence runs out, this document says so —
the local conventions at the end are ours, and are labelled ours.

## The specification layer

The Agent Skills specification (agentskills.io) defines the format of
a skill and nothing about its location. A skill is a directory whose
name matches its frontmatter `name`, containing a required `SKILL.md`
(YAML frontmatter with `name` and `description`, then Markdown
instructions) and optional `scripts/`, `references/`, and `assets/`
directories. Clients discover skills by scanning directories; the
specification's own client-implementation guide recommends two scan
targets per scope — a client-specific directory (`.claude/skills/`,
`.opencode/skills/`) and `.agents/skills/` — and calls the second
"a widely adopted convention for compatibility and cross-client
interoperability."

The AGENTS.md format (agents.md) defines the project-instructions
file: Markdown, no required fields, read from the repository root
down to the working directory, nearest file wins. It defines the
file, not a directory layout.

## Per-tool reference

| Tool | Skills (documented) | Agent definitions | Configuration | Instructions file |
| --- | --- | --- | --- | --- |
| OpenAI Codex | `.agents/skills/` (project, user); `/etc/codex/skills` (admin) | — | `~/.codex/config.toml` | `AGENTS.md` |
| OpenCode | `.opencode/skills/` (native); `.claude/skills/`, `.agents/skills/` (compatible) | `.opencode/agent/` | `~/.config/opencode/opencode.json` | `AGENTS.md` |
| Claude Code | `.claude/skills/` (personal, project, enterprise, plugin) — no `.agents/` path | `.claude/agents/` | `~/.claude/settings.json` | `CLAUDE.md` |
| GitHub Copilot | `.github/skills/` (native); `.claude/skills/`, `.agents/skills/` (also read) | `.github/agents/` | `.github/` | `AGENTS.md`, `CLAUDE.md` |
| Gemini CLI | `.agents/skills/` (also `.gemini/skills/`) | — | `.gemini/` | `AGENTS.md`, `GEMINI.md` |
| Cursor | `.agents/skills/` (also `.cursor/skills/`) | — | `.cursor/` | `AGENTS.md` |

Notes on individual rows:

- **Codex** is the one tool for which `.agents/skills/` is the native
  home rather than a compatibility path. Its documentation lists
  repository scope (scanned from the working directory up to the
  repository root), user scope at `$HOME/.agents/skills`, and an
  admin scope at `/etc/codex/skills`. It documents following
  symlinked skill folders, and an optional per-skill
  `agents/openai.yaml` for UI metadata and invocation policy.
- **OpenCode** documents six skill locations with a precedence order:
  project `.opencode/skills`, global `~/.config/opencode/skills`,
  Claude-compatible `.claude/skills` (project and `~/.claude`), and
  agent-compatible `.agents/skills` (project and `~/.agents`). Custom
  agents live in `.opencode/agent/` (project) and
  `~/.config/opencode/agent/` (global), as `.md` files with
  frontmatter.
- **Claude Code** documents four skill scopes — enterprise managed
  settings, personal `~/.claude/skills/`, project `.claude/skills/`,
  and plugin skills — and no `.agents/` location. Subagents are
  Markdown files with frontmatter in `.claude/agents/` (project) and
  `~/.claude/agents/` (user). It reads `CLAUDE.md`, not `AGENTS.md`.
- **GitHub Copilot** documents custom agents in `.github/agents/`
  (repository), `~/.copilot/agents` (personal), and an organization
  profile; agent skills in `.github/skills/` natively, also reading
  `.claude/skills/` and `.agents/skills/` in local sessions. The one
  documented top-level `agents/` folder in any of these systems is
  inside an organization's special `.github` repository, for
  organization-level Copilot agents.
- **Gemini CLI** and **Cursor** both document reading
  `.agents/skills/` beside their own directories.

## The symlink practice

Because `.agents/skills/` is the single authoring home and Claude
Code reads only `.claude/skills/`, the bridge is a symlink per skill
from `.claude/skills/` to the `.agents/skills/` original. Copies are
not used: a copied skill is a second source of truth, and two sources
of truth drift. Codex documents that it supports symlinked skill
folders and follows the target when scanning; in practice the other
readers resolve them identically. The same practice joins
`AGENTS.md` and `CLAUDE.md`: one is authored, the other points at it.
On Windows 11 the bridge needs one adjustment: symbolic links
require an elevated shell or Developer Mode, so a directory junction
(`mklink /J`) stands in for folder links where neither is available;
readers resolve junctions as they resolve symlinks.

## The Windows 11 forms

The table's `~` paths are home-relative on every platform; on
Windows 11 the home is `%USERPROFILE%`, so the user-scope rows read
`%USERPROFILE%\.agents\skills\`, `%USERPROFILE%\.codex\config.toml`,
`%USERPROFILE%\.claude\settings.json`, and — OpenCode keeping its
`.config` layout under the profile —
`%USERPROFILE%\.config\opencode\opencode.json`. The machine scopes
have documented Windows homes of their own: Codex's system
`config.toml` and admin `requirements.toml` live in
`%ProgramData%\OpenAI\Codex` (the `/etc/codex` rows' counterpart);
Claude Code's enterprise managed settings are
`C:\ProgramData\ClaudeCode\managed-settings.json`; OpenCode's
system directory is `%ProgramData%\opencode`, and it also reads a
managed `Config` value from `HKLM\SOFTWARE\Policies\opencode`. The
project-scope rows (`.agents/skills/`, `.claude/skills/`,
`.opencode/`, `.github/`) are repository-relative and identical on
Windows.

## Not published standards

The following are local conventions. They are good practice; they are
not described by any published specification, and presenting them as
standards would be an error.

- **A versioned configuration store** — a folder in a repository
  holding the restorable subsets of each tool's configuration. No
  vendor documents such a store; each tool's configuration lives in
  its own home, and a store is restored by hand.
- **A memory tree under `.agents/`** — project memory kept beside the
  skills in the same directory. Our own convention, borrowed from the
  directory's role as the agent-state home; no specification
  describes it.
- **The `~/.agents/` "everything" layout** — a third-party proposal
  (agentsstandard.com) placing AGENTS.md, MCP settings, and skills
  under one `~/.agents/` directory. It is a proposal site, not the
  AGENTS.md format and not the Agent Skills specification, and as of
  this reading no major tool implements it.

## Sources

Read on 13 December 2026: the Agent Skills specification and its
client-implementation guide (agentskills.io); OpenAI's Codex skills
documentation (developers.openai.com/codex/skills); Anthropic's
Claude Code skills and sub-agent documentation (code.claude.com);
OpenCode's skills and agents documentation (opencode.ai/docs);
GitHub's Copilot custom-agents and agent-skills documentation
(docs.github.com); the AGENTS.md format (agents.md).
