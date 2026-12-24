## Standards you can cite, defaults you can defend

Agent tooling — the skills, agent definitions, configuration, and
instruction files that surround a model — has published standards behind
most of its layout and folklore behind the rest. This chapter is the
Qompass AI default layout. Every rule in it names the published
specification or vendor documentation it rests on, and the rules that
are ours alone are labelled as ours. A default you can cite is a default
you can defend in a room that does not share your habits.

## The format is the standard; the folder is a convention

A skill is a directory holding a `SKILL.md` — YAML frontmatter with a
`name` and a `description`, then the instructions — plus optional
`scripts/`, `references/`, and `assets/` directories. That much is the
Agent Skills specification (agentskills.io), and it is all the
specification mandates: it defines what goes inside a skill and
deliberately does not say where skills live. The client-implementation
guide published with the specification recommends scanning two places
per scope — the client's own directory, and `.agents/skills/` — and
describes the second as a widely adopted convention for cross-client
interoperability. Conventions that every tool reads are worth more
than mandates none of them wrote: we treat `.agents/skills/` as the
one authoring home for that reason.

## One home for skills

Author a skill once, in `.agents/skills/` in the project and
`~/.agents/skills/` for the user. OpenAI's Codex documents exactly
those paths as its repository and user scopes (with `/etc/codex/skills`
for machine-wide administration), so for Codex the convention is
native. OpenCode documents `.agents/skills/` as its agent-compatible
path, beside its own `.opencode/skills/` and the Claude-compatible
`.claude/skills/`. GitHub Copilot reads it in local sessions beside its
native `.github/skills/`; Gemini CLI and Cursor read it as well. One
folder, every reader — that is the entire argument, and it is enough.

## The Claude Code exception

Claude Code is the documented exception. Its skills documentation
lists enterprise managed settings, `~/.claude/skills/`, project
`.claude/skills/`, and plugin skills — and no `.agents/` path at all.
The default is therefore a link, never a copy: the same skills are
exposed under `.claude/skills/` as symlinks into the `.agents/skills/`
originals, so there is still exactly one source of truth. Codex
documents that it follows symlinked skill folders, and the other
readers resolve them the same way. The same shape holds for project
instructions: most tools read `AGENTS.md`, Claude Code reads
`CLAUDE.md`, and one file is kept as the source with the other as a
pointer. Duplicated instructions drift; links do not.

## Configuration stays with its tool

Each tool's configuration lives in that tool's documented home:
Codex in `~/.codex` (`config.toml`), Claude Code in `~/.claude`
(`settings.json`), OpenCode in `~/.config/opencode` (`opencode.json`),
Copilot under `.github/`. No published standard defines a shared
configuration store, and none of the vendors documents reading
another's. A versioned store of those safe subsets, kept in a
repository and restored by hand, is a sound practice — but it is
local policy, and we label it that way rather than dress it as a
standard.

## Agent definitions live with their vendor

Subagent and custom-agent definitions are documented inside the
vendor's own directory: Claude Code at `.claude/agents/`, GitHub
Copilot at `.github/agents/`, OpenCode under `.opencode/agent/`. An
`agents/` folder is a real documented shape — nested there, holding
definition files. It is not documented at a repository's top level,
with one special case: GitHub places organization-level Copilot
agents in an `agents/` folder at the root of the organization's
`.github` repository. A general top-level `agents/` directory is a
local choice, not a convention anyone else reads.

## The same layout on Windows 11

The homes above are home-relative, and on Windows 11 the home is
`%USERPROFILE%`: the user skill home is `%USERPROFILE%\.agents\skills\`,
Codex keeps its configuration in `%USERPROFILE%\.codex`, Claude Code in
`%USERPROFILE%\.claude`, and OpenCode keeps the same `.config\opencode`
folder under the profile (`%USERPROFILE%\.config\opencode`). The
machine-wide scopes move to the Windows known folders instead of `/etc`:
Codex's system configuration and admin requirements live in
`%ProgramData%\OpenAI\Codex`, Claude Code's managed settings in
`C:\ProgramData\ClaudeCode\managed-settings.json`, and OpenCode's
system directory is `%ProgramData%\opencode`. One practice changes
shape: the symlink bridge. Creating symbolic links on Windows requires
an elevated shell or Developer Mode, so where neither is available a
directory junction (`mklink /J`) is the bridge for skill folders — it
needs no elevation, and readers resolve it the same way.

## What we do not claim

Two parts of our own layout are conventions of ours, stated here so
nobody mistakes them for the published standards above: the
versioned configuration store described in the previous section, and
a memory tree kept under `.agents/` beside the skills. Neither is
described by any published specification. One published proposal does
exist for an "everything in `~/.agents/`" layout — AGENTS.md,
MCP settings, and skills in one directory (agentsstandard.com) — but
it is a third-party proposal, not the AGENTS.md format, and no major
tool implements it. The full per-tool evidence is in this chapter's
reference.
