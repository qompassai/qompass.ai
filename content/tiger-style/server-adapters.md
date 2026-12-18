## The adapter is inside the box

The Model Context Protocol's architecture has exactly three
participants — host, client, server — and no adapter role. That
absence is a design decision, not an omission. The thing that
makes an outside system usable to an agent is **the server
itself**: a server wraps a system and offers it as tools,
resources, and prompts, and whatever translation that takes
lives inside the server, behind the protocol boundary. The
client speaks MCP to the box, and only MCP.

So when a server fronts a command-line tool, a database, or a
legacy API that speaks a different protocol or keeps an older
format, the adapter — the code that translates between the
system as it stands and the primitives the server offers — is a
component inside that server. Some servers need one; many need
none. It is never a stage every job passes through, and it is
never drawn as a stop between the agent and its tools: the agent
cannot see it, and a drawing that shows it in the chain teaches
the architecture wrong.

## Why the placement matters

Keeping the translation inside the server is what makes the
rest of the architecture hold. The system behind the server is
used as it stands — nobody rebuilds either side. The adapter can
be tested against the system it wraps, in the server's own
terms. And the protocol surface stays small: one language for
the agent, however many dialects the servers absorb privately.
Our MCP Servers chapter is the Tiger Style for writing those
servers; this chapter is the fact the style rests on — the
adapter's home is inside the box.
