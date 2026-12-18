## One core, several faces

This chapter is estate practice, labelled as such from the first
line: it records how our own runtime is shaped, not a published
specification. The shape is the fourth place adapters live in
our stack — not inside a server, not at a protocol seam, not on
a model, but over a core.

Phlow, the fleet's agent runtime, is one core: bounded
planner–coder–reviewer workflows over a shared safe runtime,
with operator-approved checks. That core is presented through
four faces:

- a **command line**, for scripts and operators;
- a **terminal interface**, for a human driving it directly;
- an **MCP server**, for agents in other hosts;
- an **agent-to-agent face**, speaking the A2A protocol, for
  agents in other systems.

Each face is a surface adapter: it translates between the
core's own contracts and the expectations of whoever is
driving — keystrokes and flags, terminal widgets, MCP tool
calls, A2A messages — and it holds no logic of its own worth
the name. The workflow, the permissions, and the verification
gate are the core's, identical through every face.

## Why the placement matters

The discipline is in what the faces may not do. A behaviour
that exists in one face must exist in the core, or it does not
exist at all: the moment a face grows its own logic, the faces
diverge and "the same runtime" stops being a true sentence.
Many adapters, one runtime — that is the whole entry, and it
is why the drawing shows faces laid over a single box rather
than four boxes in a row.
