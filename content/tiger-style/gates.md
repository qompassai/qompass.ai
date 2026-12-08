## One pure function decides

Plain words: every unit of work (a *trajectory*) carries a security
label — who may receive what it has touched (its **audience**) and
how much that material can be relied on (its **trust**). Reading
restricted data narrows the audience; reading unvetted data lowers
trust. Labels only ever get *more* restrictive: the label is defined
as a fold over an append-only event log, and the only combining
operation is the join (intersect audiences, take the lower trust),
so a downgrade is not an operation this crate can express.

Before every tool call and every inter-agent or external message, a
**deterministic gate** answers one question from the policy and the
log alone: is this data allowed to go to this destination? No model
is consulted, no clock is read, no ambient state leaks in — the same
log and the same action always produce the same decision, which is
what makes the decision replayable and auditable. The gate sits
outside the agent loop; nothing model-visible can address it.

A block is not a dead end: it carries a machine-readable
RemedyPlan — sanitize and retry, ask an authority to approve
this one action (approvals never change the label), or run the step
in a disposable sub-agent trajectory so the parent's label stays
clean.

## The check order, and what a block carries

Plain words: decide is a pure function of `(policy, log,
action)`. It folds the log to the trajectory's label, joins the
action's forwarded-content label, and checks the contract's
requirements in a fixed order — contract exists → audience →
trust → effects → attention — reporting *every* failure, not the
first. A live, unconsumed, digest-bound authority approval can
clear audience, trust, and attention failures for that one
action; it never clears effect failures (those are facts about
what has happened, not permissions) and it never changes the
label.

A block carries a RemedyPlan: the sanitizers that apply (with
an honest preview of whether sanitizing would make the call
pass), the authorities that could approve it and the marks they
could clear, and — for tool calls — the isolation option. The
reserved `blocked` attention mark short-circuits all of it: no
approval covers it and no remedy is offered.

Two mechanisms keep this replayable rather than advisory:

- **Approvals are single-use.** An approval is *live* until the
first later `ToolResult` bearing the same action digest; after
that it is spent, and the identical call blocks again.
- **Sanitizers are single-shot.** A `Sanitized` event arms its
declared result label for the next decision on an applicable
tool, and is consumed by the next recorded `ToolResult` — the
same consumption point as approvals, so a dispatch-point
re-decision over the post-verdict log (which already contains
the `ToolAllowed`) sees the same armed state the session saw.
The sanitized payload's send label *is* the declared result
delta — that is the point of the transform — while the
trajectory label still joins the result delta for everything after.

## The proof status, stated plainly

The gate's shape is the standard; a proof of it is not claimed.
The phlowgard decide() Kani proof attempt completed on 2026-12-06
**NOT PROVEN**: no counterexample was found, but no decide()
harness ever reached a verdict, so no property is proven and the
weakened-implementation controls are NOT RUN. Kani holds at signet
depth and for leaf operations — not at decide() depth on current
hardware in practical budgets. The chapter states the discipline
the gate enforces, and this paragraph states exactly how far its
verification has gone.

## The same shape, twice more

The haptics server's safety law is the same shape in a second,
independent system: master-off by default; one pure decide() gate
— pure, no I/O, no clock — through which every actuation must
pass, whose deny is final and which exposes no override parameter;
requests over the ceiling **refused outright, never clamped** to
the maximum; a synchronous stop that pre-empts any in-flight
command; and a heartbeat watchdog that stops output when the
controlling process goes silent. Two systems, built separately,
arrived at one shape — that convergence, not either system alone,
is the standard.

At the shell boundary, the estate's deterministic command guard
carries the same fail-closed instinct:

**The one design decision reversed, stated plainly:** the source
guard fails *open* — if its patterns file (or `jq`) is missing, it
allows everything, so a broken install is indistinguishable from
protection. The estate guard fails **closed** for the catastrophic
subset: patterns file missing, unreadable, empty, or invalid →
the checker denies and names the failure (`guard-unavailable` /
`guard-invalid-pattern`). A guard that cannot inspect does not wave
commands through.

1. **A deny is final for that command shape.** Do not rephrase,
   quote-split, or otherwise obfuscate a command to slip it past the
   guard. Route the operation through the wip-guard protocol or ask
   the user. (The battery's slip list exists so the guard's limits
   are known honestly — it is not an evasion menu, and using it as
   one is a guard violation, not cleverness.)
