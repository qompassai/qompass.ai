## A second road to the same skill

SEP-2640, the Model Context Protocol's skills extension, defines a
convention for serving Agent Skills over MCP. Its own abstract is
exact about the scope: it "defines only the transport binding". The
skill format itself — the directory, the `SKILL.md`, the
progressive disclosure model — is delegated entirely to the Agent
Skills specification. Serving is a second route to the same
artefact, never a fork of it: a consumer that reads a skill from
disk and a consumer that fetches it over MCP hold the same skill.

## How serving works

The extension defines discovery and retrieval over MCP's existing
Resources primitive. A server or registry offers skills as
resources; a host discovers them, fetches the `SKILL.md` and any
files it needs, and loads them. Two details of the published text
govern everything else:

- **Reading is not activating.** The specification states that
  reading `SKILL.md` through `resources/read` "does not itself
  activate a skill": to load the skill, the host routes the read
  through its ordinary skill-loading path — the same progressive
  disclosure a local skill gets. The served road rejoins the local
  road at the loading step.
- **Identity is the server plus the URI.** A skill's identity
  "consists of the originating server's identity and the skill
  URI" — not a bare name. Two servers can offer skills with the
  same name without either being the other.

## Digests establish consistency, not trust

Served skills carry digests, and the specification is careful
about what a digest proves: digests "establish consistency with
the server's manifest, not trust in its content". A digest tells
the host it received exactly the bytes the server published —
checked byte for byte before loading. Whether those bytes deserve
trust is a different question, and the protocol does not answer
it.

Our answer is estate practice, and we label it as ours: the
registry that serves our skills gates what it publishes — census,
audit, and a recorded verdict per skill — so the audit a visitor
sees claimed on this site is our registry's work, not a property
SEP-2640 confers. The disk tree also remains: serving adds a
distribution route beside it, and every on-disk consumer keeps
working exactly as before.
