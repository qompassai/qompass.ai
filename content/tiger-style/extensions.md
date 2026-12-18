## Additions to the protocol itself

In the Model Context Protocol's own vocabulary, an extension is
an **optional addition to the specification** — a capability
beyond the core protocol that a client and a server agree to
support before anything uses it. Extensions are identified by a
unique identifier of the form `{vendor-prefix}/{extension-name}`;
the official ones live under `io.modelcontextprotocol/…`, and
SEP-2133 is the extension framework that governs how they are
proposed, named, and adopted.

The official extension list makes the category concrete:

- **Skills** (`io.modelcontextprotocol/skills`) — skills served
  over MCP, the subject of SEP-2640 and of the Skills over MCP
  chapter here.
- **Tasks** — durable handles for long-running tool calls, so a
  job can be checked on rather than held open.
- **Apps** — interactive applications served into the host.

## What an extension is not

The word is spent loosely elsewhere, so the negative space is
worth drawing. A new tool on a server is not an extension — it is
a tool. A new server is not an extension — it is a server. A
feature of one vendor's client is not an extension until it is
specified as one, under an identifier, for anyone's client and
server to negotiate. Extensions are a property of the protocol
layer — negotiated capabilities, agreed in advance — which is
why, in any honest drawing of the architecture, they belong on
the layer as badges, not on the line as a stage. One of them
being skills-over-MCP is the standing example: the served road
for skills exists because both sides agreed to the extension
first.
