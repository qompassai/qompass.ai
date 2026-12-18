## The format is a directory; the loading is progressive

An agent skill, in the published Agent Skills specification, is a
directory holding a `SKILL.md` — YAML frontmatter with a `name` and a
`description`, then the instructions — plus optional `scripts/`,
`references/`, and `assets/` directories. That is the whole format,
and it is deliberately small: the specification defines what goes
inside a skill and how a host stages it into context. It defines no
network transport and no registry; where skills live is the host's
business, not the format's.

## Progressive disclosure, in three stages

The specification's loading model is progressive disclosure, and it
is the reason a host can hold hundreds of skills without drowning
the context:

1. **Metadata.** At startup the host loads only the `name` and
   `description` of every skill it has — on the order of a hundred
   tokens per skill.
2. **Instructions.** The full `SKILL.md` body is loaded when the
   skill is activated — when the task at hand matches what the
   description said the skill is for.
3. **Resources.** Files under `scripts/`, `references/`, and
   `assets/` are loaded only when the instructions actually call
   for them.

A skill is therefore not "installed into the prompt". It is
disclosed a little at a time, and most of it is never read for most
tasks. Our own chapters say the same thing in our own words: the
Skills chapter in this section is the Tiger Style for authoring
skills that behave well under this model — trigger-scoped
descriptions, bodies that earn their tokens.

## What the specification does not say

Two silences are worth stating plainly, because folklore fills
both. The specification does not say a skill is trustworthy because
it is well-formed — format validity is not a safety property. And
it does not say how a skill reaches the host: the base path is a
host loading directories it already has. Serving skills to hosts
that cannot read those directories is a separate mechanism, with
its own chapter here (Skills over MCP).
