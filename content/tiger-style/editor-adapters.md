## One editor, every toolchain, two protocols

The editor stack solved the adapter problem with protocols, and
named the pieces plainly.

**The Language Server Protocol (LSP)** standardizes how a
development tool talks to a language server — the program that
holds a language's smarts: completion, go-to-definition,
documentation on hover, diagnostics. The protocol's own statement
of purpose is that a single language server can then be reused in
many development tools, and each tool can support many languages
with minimal effort. Before it, that work was repeated for every
tool, against every tool's private API.

**The Debug Adapter Protocol (DAP)** does the same for
debugging: it defines the abstract protocol between a development
tool and a debugger. Its documentation is candid that existing
debuggers would not adopt a new protocol directly, so an
intermediary component — a **debug adapter**, the protocol's own
word — adapts an existing debugger or runtime to DAP. One
generic debugger in the tool then drives every adapted debugger
behind it.

## The seam, stated

In both cases the shape is identical, and it is the shape this
section means by an adapter at a seam: a standard protocol in
front, heterogeneous tools behind it, each keeping its own ways.
The editor learns two protocols once and gains every toolchain
and every debugger that stands behind them.

The estate's example is diver, the editor configuration this
fleet is built in: its language support and its debugging both
stand on these two seams — LSP configurations per language
server, DAP configurations per debugger — rather than on
per-language editor code. That is our practice, labelled as
ours; the protocols themselves are the published standards
cited below.
