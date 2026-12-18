## The role that holds the run

In the Model Context Protocol's architecture, the **host** is the
AI application that coordinates and manages one or multiple MCP
clients. Every other participant is something the host holds: it
creates the clients, one per server; it carries the user's
consent; it decides which servers exist for a run and what the
agent inside it may touch. Nothing in the protocol runs outside
a host, because the host is the thing doing the running.

That is why the host is drawn as a frame and not a step. A
workflow line can show a job arriving, skills loading, and tools
being called; the host is present at every one of those moments,
because it seated the agent before the first of them and
supervises until the last.

## The estate's harness is the host, working

Our word for the host's working form is the harness, and the
correspondence is exact. A harness starts the agent's session
under permissions set by the operator — what it may and may not
touch — supervises the whole run, and judges the result without
trusting the system's self-report: our harness runtime, phlow,
enforces its verification gate on the host side, under an
operator-reviewed configuration with fixed approved checks.
Read-only defaults, containment, and bounded runs are the
host's duties discharged as engineering rather than as hope.

This chapter is the role as the specification defines it, with
our practice labelled as ours. The Tiger Style for building
harnesses — planted controls, verdicts from outside, every run
bounded — is the Harnesses chapter in this section.
