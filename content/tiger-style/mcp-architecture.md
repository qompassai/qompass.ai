## Three participants, and no fourth

The Model Context Protocol's architecture overview names exactly
three participants:

- The **Host** — the AI application that coordinates and manages
  one or multiple MCP clients. The host holds the run: it creates
  the clients, holds the user's consent, and decides what may be
  touched.
- The **Client** — one connection to one server. A host that talks
  to five servers holds five clients.
- The **Server** — a program that provides context to MCP clients:
  the tools, data, and prompt templates it offers.

Any diagram of MCP with a fourth role in the chain — a broker, a
gateway, an "adapter layer" between client and server — is
drawing something the architecture does not have. Translation and
wrapping live inside servers (see Adapters in Servers); the
client speaks the protocol to the box, and only the protocol.

## Two layers, three primitives

The protocol itself has two layers: a data layer (JSON-RPC
messages, lifecycle, and the primitives) and a transport layer
(how those messages move). Servers offer three core primitives,
each with the same shape — list, get, call:

- **Tools** — functions the model can invoke (`tools/list`,
  `tools/call`).
- **Resources** — data the host can read (`resources/list`,
  `resources/read`). Skills served over MCP ride on this
  primitive; it is the protocol's reading desk.
- **Prompts** — prompt templates a server offers for reuse
  (`prompts/list`, `prompts/get`).

Everything an agent does with the outside world during a job —
calling tools, reading resources, using prompts — happens over
this one layer, repeatedly, for the whole job. MCP is not a step
in the workflow. It is the ground the working part of the
workflow stands on.
