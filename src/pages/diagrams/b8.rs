//! Batch 8 concept diagrams — the `/standards` discipline chapters.
//!
//! One diagram per discipline chapter (the two chapters that are not
//! languages: Harnesses and MCP Servers), rendered inside the
//! chapter body. Owned ids are listed in `IDS`; the registry in
//! `diagrams.rs` delegates here.
//! Follow the authoring contract in that module's header: `gfx-*`
//! classes only, text at 10.5px or larger at viewBox scale, motion
//! only via the stylesheet's reduced-motion-gated classes, and
//! every figure must still read perfectly as a static diagram.
//!
//! Each diagram teaches its chapter's own model, traced from the
//! guide the chapter carries — never decoration. The harness
//! diagram draws the Harness Guide's §0–§3 anatomy: the system
//! works, the harness (runner / suite / scorer, ground truth held
//! outside) judges, the system's own claim is not a verdict path,
//! and a planted control vouches for the verdict. The MCP diagram
//! draws the Tiger Style MCP guide's contract: one server, one
//! domain, complete schemas, annotations from birth, a bounded
//! surface, and the execution/protocol error split.

use leptos::prelude::*;

/// The diagram ids this module owns.
pub const IDS: &[&str] = &["standards-harness", "standards-mcp"];

/// The bare `<svg>` for one of this module's ids, or `None`.
pub fn diagram(id: &'static str) -> Option<AnyView> {
    match id {
        "standards-harness" => Some(harness()),
        "standards-mcp" => Some(mcp()),
        _ => None,
    }
}

/// The diagram for one Standards chapter, by guide slug, or `None`.
pub fn for_slug(slug: &str) -> Option<AnyView> {
    match slug {
        "harness" => Some(harness()),
        "mcp" => Some(mcp()),
        _ => None,
    }
}

/// The caption for one Standards chapter's diagram, or "" when none.
pub fn caption(slug: &str) -> &'static str {
    match slug {
        "harness" => {
            "The harness anatomy: the system works, the harness judges — from state the \
             system cannot write to, with a planted control proving the instrument was alive."
        }
        "mcp" => {
            "The MCP server contract: one domain, a bounded and fully schematised tool \
             surface, honest errors — gated per release against the client matrix."
        }
        _ => "",
    }
}

/// The harness diagram.
///
/// A system under test on the left, the harness as the hot panel in
/// the middle (runner, suite, scorer), the structured verdict
/// record on the right. The system's own claim travels a dashed
/// path underneath, crossed out — it is not a verdict path. A
/// planted-control chip feeds the harness from below, and the
/// badge carries the verifier clause.
fn harness() -> AnyView {
    view! {
        <svg
            class="gfx"
            viewBox="0 0 760 404"
            role="img"
            aria-label="Diagram: a system under test does the work and claims success, but the verdict record is produced by the harness — a runner bounding the run, a suite of cases held as data, and a scorer whose ground truth lives outside the system. The system's own claim travels a dashed path that is crossed out: it is not a verdict path. A planted control feeds the harness, and a clean result without one is unverified, not pass."
        >
            <text class="gfx-head" x="380" y="26" text-anchor="middle">
                "JUDGED FROM OUTSIDE — NEVER FROM THE TRANSCRIPT"
            </text>
            <rect class="gfx-panel" x="8" y="48" width="180" height="176" rx="6" />
            <text class="gfx-head" x="98" y="74" text-anchor="middle">
                "SYSTEM UNDER TEST"
            </text>
            <text class="gfx-text" x="98" y="102" text-anchor="middle">
                "does the work"
            </text>
            <text class="gfx-text" x="98" y="126" text-anchor="middle">
                "writes a transcript"
            </text>
            <text class="gfx-text" x="98" y="150" text-anchor="middle">
                "claims success"
            </text>
            <text class="gfx-note" x="98" y="182" text-anchor="middle">
                "its transcript is a claim,"
            </text>
            <text class="gfx-note" x="98" y="200" text-anchor="middle">
                "not the measurement"
            </text>
            <rect class="gfx-hot" x="236" y="48" width="288" height="176" rx="6" />
            <text class="gfx-head" x="380" y="74" text-anchor="middle">
                "THE HARNESS"
            </text>
            <rect class="gfx-chip" x="252" y="86" width="256" height="38" rx="4" />
            <text class="gfx-text" x="264" y="103">
                "RUNNER"
            </text>
            <text class="gfx-note" x="264" y="118">
                "budgets · step caps · replay"
            </text>
            <rect class="gfx-chip" x="252" y="132" width="256" height="38" rx="4" />
            <text class="gfx-text" x="264" y="149">
                "SUITE"
            </text>
            <text class="gfx-note" x="264" y="164">
                "cases as data · half adversarial"
            </text>
            <rect class="gfx-chip" x="252" y="178" width="256" height="38" rx="4" />
            <text class="gfx-text" x="264" y="195">
                "SCORER"
            </text>
            <text class="gfx-note" x="264" y="210">
                "ground truth held outside"
            </text>
            <rect class="gfx-panel" x="572" y="48" width="180" height="176" rx="6" />
            <text class="gfx-head" x="662" y="74" text-anchor="middle">
                "VERDICT RECORD"
            </text>
            <text class="gfx-text" x="662" y="102" text-anchor="middle">
                "one structured record"
            </text>
            <text class="gfx-text" x="662" y="126" text-anchor="middle">
                "PASS · FAIL · SKIP"
            </text>
            <text class="gfx-text" x="662" y="150" text-anchor="middle">
                "HELD-UNTESTED · NOT RUN"
            </text>
            <text class="gfx-note" x="662" y="182" text-anchor="middle">
                "harness identity pinned"
            </text>
            <text class="gfx-note" x="662" y="200" text-anchor="middle">
                "cost + floor stated"
            </text>
            <line class="gfx-arrow" x1="196" y1="110" x2="228" y2="110" />
            <circle class="gfx-pulse" cx="202" cy="110" r="3.5" />
            <text class="gfx-note" x="212" y="96" text-anchor="middle">
                "trajectory"
            </text>
            <line class="gfx-arrow" x1="532" y1="110" x2="564" y2="110" />
            <circle class="gfx-pulse" cx="538" cy="110" r="3.5" />
            <text class="gfx-note" x="548" y="96" text-anchor="middle">
                "evidence"
            </text>
            <rect class="gfx-chip" x="252" y="240" width="256" height="26" rx="4" />
            <text class="gfx-text" x="380" y="257" text-anchor="middle">
                "PLANTED CONTROL — MUST TRIP"
            </text>
            <line class="gfx-arrow gfx-dash" x1="380" y1="240" x2="380" y2="226" />
            <path
                class="gfx-arrow gfx-dash"
                d="M98 224 V292 H662 V228"
                fill="none"
            />
            <line x1="551" y1="283" x2="569" y2="301" stroke="var(--brass)" stroke-width="2" />
            <line x1="569" y1="283" x2="551" y2="301" stroke="var(--brass)" stroke-width="2" />
            <text class="gfx-note" x="280" y="284" text-anchor="middle">
                "the system's own claim — not a verdict path"
            </text>
            <rect class="gfx-badge" x="110" y="316" width="540" height="28" rx="6" />
            <text class="gfx-badge-text" x="380" y="335" text-anchor="middle">
                "A CLEAN RESULT WITHOUT ITS CONTROL IS UNVERIFIED — NOT PASS"
            </text>
            <text class="gfx-note" x="380" y="370" text-anchor="middle">
                "The verdict is read from state the system cannot write to — the artefact's"
            </text>
            <text class="gfx-note" x="380" y="392" text-anchor="middle">
                "own bytes, a recorded oracle, a device register — never its self-report."
            </text>
        </svg>
    }
    .into_any()
}

/// The MCP diagram.
///
/// Any conforming client on the left, the server as the hot panel
/// in the middle (its tool contract drawn inside), the one domain
/// it serves on the right. Below the panels, the error split; the
/// badge carries the annotation law.
fn mcp() -> AnyView {
    view! {
        <svg
            class="gfx"
            viewBox="0 0 760 356"
            role="img"
            aria-label="Diagram: any conforming client speaks initialize, tools/list, and tools/call to one MCP server serving one domain. Every tool carries a complete inputSchema with an explicit properties key and behaviour annotations from birth, inside a surface budget of 25 tools and 2,500 tokens. Results are bounded and paginated, with counts computed by server code. An execution failure returns an isError result; protocol errors are reserved for protocol faults. Annotations declare access — the server still enforces it."
        >
            <text class="gfx-head" x="380" y="26" text-anchor="middle">
                "ONE SERVER — ONE DOMAIN — EVERY TOOL CONTRACTED"
            </text>
            <rect class="gfx-panel" x="8" y="48" width="180" height="176" rx="6" />
            <text class="gfx-head" x="98" y="74" text-anchor="middle">
                "ANY CLIENT"
            </text>
            <text class="gfx-text" x="98" y="102" text-anchor="middle">
                "initialize"
            </text>
            <text class="gfx-text" x="98" y="126" text-anchor="middle">
                "tools/list"
            </text>
            <text class="gfx-text" x="98" y="150" text-anchor="middle">
                "tools/call"
            </text>
            <text class="gfx-note" x="98" y="182" text-anchor="middle">
                "desktop · IDE · web"
            </text>
            <text class="gfx-note" x="98" y="200" text-anchor="middle">
                "headless — none assumed"
            </text>
            <rect class="gfx-hot" x="236" y="48" width="288" height="176" rx="6" />
            <text class="gfx-head" x="380" y="74" text-anchor="middle">
                "THE SERVER — ONE DOMAIN"
            </text>
            <rect class="gfx-chip" x="252" y="88" width="256" height="40" rx="4" />
            <text class="gfx-text" x="264" y="106">
                "every tool: full inputSchema"
            </text>
            <text class="gfx-note" x="264" y="121">
                "explicit properties — {} if none"
            </text>
            <rect class="gfx-chip" x="252" y="138" width="256" height="40" rx="4" />
            <text class="gfx-text" x="264" y="156">
                "annotations from birth"
            </text>
            <text class="gfx-note" x="264" y="171">
                "readOnly · destructive · idempotent"
            </text>
            <text class="gfx-note" x="380" y="202" text-anchor="middle">
                "surface budget: 25 tools · 2,500 tokens"
            </text>
            <rect class="gfx-panel" x="572" y="48" width="180" height="176" rx="6" />
            <text class="gfx-head" x="662" y="74" text-anchor="middle">
                "THE DOMAIN"
            </text>
            <text class="gfx-text" x="662" y="102" text-anchor="middle">
                "bounded results"
            </text>
            <text class="gfx-text" x="662" y="126" text-anchor="middle">
                "paginated lists"
            </text>
            <text class="gfx-text" x="662" y="150" text-anchor="middle">
                "timeouts stated"
            </text>
            <text class="gfx-note" x="662" y="182" text-anchor="middle">
                "counts are computed"
            </text>
            <text class="gfx-note" x="662" y="200" text-anchor="middle">
                "by server code"
            </text>
            <line class="gfx-arrow" x1="196" y1="110" x2="228" y2="110" />
            <circle class="gfx-pulse" cx="202" cy="110" r="3.5" />
            <text class="gfx-note" x="212" y="96" text-anchor="middle">
                "tools/call"
            </text>
            <line class="gfx-arrow" x1="532" y1="110" x2="564" y2="110" />
            <circle class="gfx-pulse" cx="538" cy="110" r="3.5" />
            <text class="gfx-note" x="548" y="96" text-anchor="middle">
                "result"
            </text>
            <rect class="gfx-chip" x="110" y="244" width="250" height="26" rx="4" />
            <text class="gfx-text" x="235" y="261" text-anchor="middle">
                "execution fails → isError result"
            </text>
            <rect class="gfx-chip" x="400" y="244" width="250" height="26" rx="4" />
            <text class="gfx-text" x="525" y="261" text-anchor="middle">
                "protocol fault → protocol error"
            </text>
            <rect class="gfx-badge" x="110" y="286" width="540" height="28" rx="6" />
            <text class="gfx-badge-text" x="380" y="305" text-anchor="middle">
                "ANNOTATIONS DECLARE — THE SERVER STILL ENFORCES"
            </text>
            <text class="gfx-note" x="380" y="334" text-anchor="middle">
                "Gate every release on the client matrix — Inspector, rose, phlow — and record"
            </text>
            <text class="gfx-note" x="380" y="352" text-anchor="middle">
                "the EFLO evidence per release: names, schemas, access, era, basis."
            </text>
        </svg>
    }
    .into_any()
}
