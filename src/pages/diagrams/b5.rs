//! Batch 5 concept diagrams for solution pages. Owned ids are listed
//!
//! in `IDS`; the registry in `diagrams.rs` delegates here. Follow
//! the authoring contract in that module's header: `gfx-*` classes
//! only, text at 10.5px or larger at viewBox scale, motion only via
//! the stylesheet's reduced-motion-gated classes, and every figure
//! must read correctly as a static diagram.

use leptos::prelude::*;

/// The diagram ids this module owns.
pub const IDS: &[&str] = &["moonwalk-dap", "phlow-coordination", "telco-answer-keys"];

/// The bare `<svg>` for one of this module's ids, or `None`.
pub fn diagram(id: &'static str) -> Option<AnyView> {
    match id {
        "moonwalk-dap" => Some(moonwalk_dap()),
        "phlow-coordination" => Some(phlow_coordination()),
        "telco-answer-keys" => Some(telco_answer_keys()),
        _ => None,
    }
}

/// The Telco Quizzes page's references: the cryptography the
/// answer-key envelopes use, and the code authorities the quiz sets
/// study. Returned as (title, url, note) triples for the dedicated
///
/// page component, which the coordinator wires. Every URL was
/// curl-verified live (final 200) at authoring time, 2026-10-18.
pub fn telco_references() -> Vec<(&'static str, &'static str, &'static str)> {
    vec![
        (
            "Web Crypto API — W3C Recommendation",
            "https://www.w3.org/TR/WebCryptoAPI/",
            "The browser API (crypto.subtle) the page uses to derive the key with PBKDF2 and decrypt each answer-key envelope locally with AES-GCM.",
        ),
        (
            "NIST SP 800-38D — Galois/Counter Mode (GCM) and GMAC",
            "https://csrc.nist.gov/pubs/sp/800/38/d/final",
            "The NIST specification of AES-GCM, the authenticated-encryption mode sealing every answer-key envelope.",
        ),
        (
            "NFPA 70 — National Electrical Code (NEC), NFPA catalog entry",
            "https://www.nfpa.org/codes-and-standards/nfpa-70-standard-development/70",
            "NFPA's own page for NFPA 70, the National Electrical Code the NEC quiz sets study; the code text itself is sold by NFPA, so this is the code's catalog entry.",
        ),
        (
            "Washington RCW 19.28 — Electricians and Electrical Installations",
            "https://app.leg.wa.gov/rcw/default.aspx?cite=19.28",
            "The Washington statute the RCW 19.28 quiz set studies, from the Washington State Legislature's official code site.",
        ),
        (
            "Washington WAC 296-46B — Electrical Safety Standards, Administration, and Installation",
            "https://app.leg.wa.gov/wac/default.aspx?cite=296-46B",
            "The Washington administrative code chapter the WAC 296-46B quiz set studies, from the Washington State Legislature's official code site.",
        ),
    ]
}

/// Moonwalk: one debug session.
///
/// As the project's own README architecture diagram and
/// `docs/DebuggerInit.md` describe it — a native, plugin-free DAP
/// client in the editor, the Moonwalk adapter as DAP server and
/// proxy (it loads `luadebug` into the target VM; launch parameters
/// arrive in two stages, at initialization and again in full with
/// the `initialized` event), and the Lua 5.1–5.4 / `LuaJIT` target.
/// The sequence strip is the session the benchmark harness on the
/// guide page drives.
fn moonwalk_dap() -> AnyView {
    view! {
        <svg
            class="gfx"
            viewBox="0 0 760 384"
            role="img"
            aria-label="Diagram: one Moonwalk debug session — a native plugin-free DAP client in Neovim (buffer-local mappings in Lua buffers only, state rendered with native signs, extmarks and windows) speaks the Debug Adapter Protocol to the Moonwalk adapter, which proxies the session and loads luadebug into a Lua 5.1 to 5.4 or LuaJIT target, local, Neovim-hosted or remote. The session sequence is initialize, launch or attach, setBreakpoints, configurationDone, the stopped event, stepping and inspection, then terminated."
        >
            <text class="gfx-head" x="380" y="26" text-anchor="middle">
                "ONE DAP SESSION — CLIENT · ADAPTER · LUA VM"
            </text>
            <rect class="gfx-panel" x="8" y="48" width="180" height="150" rx="6" />
            <text class="gfx-head" x="98" y="74" text-anchor="middle">
                "DAP CLIENT"
            </text>
            <text class="gfx-text" x="98" y="102" text-anchor="middle">
                "Neovim — native,"
            </text>
            <text class="gfx-text" x="98" y="124" text-anchor="middle">
                "plugin-free"
            </text>
            <text class="gfx-note" x="98" y="152" text-anchor="middle">
                "buffer-local maps,"
            </text>
            <text class="gfx-note" x="98" y="172" text-anchor="middle">
                "Lua buffers only"
            </text>
            <text class="gfx-note" x="98" y="192" text-anchor="middle">
                "signs · extmarks · windows"
            </text>
            <line class="gfx-arrow" x1="188" y1="123" x2="282" y2="123" />
            <circle class="gfx-pulse" cx="196" cy="123" r="3.5" />
            <rect class="gfx-hot" x="290" y="48" width="180" height="150" rx="6" />
            <text class="gfx-head" x="380" y="74" text-anchor="middle">
                "MOONWALK"
            </text>
            <text class="gfx-text" x="380" y="102" text-anchor="middle">
                "DAP server + proxy"
            </text>
            <text class="gfx-text" x="380" y="124" text-anchor="middle">
                "loads luadebug"
            </text>
            <text class="gfx-note" x="380" y="152" text-anchor="middle">
                "breakpoints · stepping"
            </text>
            <text class="gfx-note" x="380" y="172" text-anchor="middle">
                "scopes · evaluate"
            </text>
            <text class="gfx-note" x="380" y="192" text-anchor="middle">
                "launch + attach"
            </text>
            <line class="gfx-arrow" x1="470" y1="123" x2="564" y2="123" />
            <circle
                class="gfx-pulse"
                cx="478"
                cy="123"
                r="3.5"
                style="animation-delay:0.6s"
            />
            <rect class="gfx-panel" x="572" y="48" width="180" height="150" rx="6" />
            <text class="gfx-head" x="662" y="74" text-anchor="middle">
                "LUA TARGET"
            </text>
            <text class="gfx-text" x="662" y="102" text-anchor="middle">
                "Lua 5.1–5.4 · LuaJIT"
            </text>
            <text class="gfx-text" x="662" y="124" text-anchor="middle">
                "the debuggee VM"
            </text>
            <text class="gfx-note" x="662" y="152" text-anchor="middle">
                "local process"
            </text>
            <text class="gfx-note" x="662" y="172" text-anchor="middle">
                "Neovim process"
            </text>
            <text class="gfx-note" x="662" y="192" text-anchor="middle">
                "remote process"
            </text>
            <rect class="gfx-panel" x="8" y="222" width="744" height="104" rx="6" />
            <text class="gfx-text" x="380" y="252" text-anchor="middle">
                "initialize → launch / attach → setBreakpoints → configurationDone"
            </text>
            <text class="gfx-text" x="380" y="280" text-anchor="middle">
                "→ stopped (breakpoint · step · exception) → stackTrace · scopes · evaluate"
            </text>
            <text class="gfx-text" x="380" y="308" text-anchor="middle">
                "→ continue / next / stepIn / stepOut → terminated"
            </text>
            <text class="gfx-note" x="380" y="352" text-anchor="middle">
                "the core is editor-independent — the same session serves VS Code and any other DAP client"
            </text>
            <text class="gfx-note" x="380" y="374" text-anchor="middle">
                "parameters reach the debuggee in two stages: at initialization, then in full with the initialized event"
            </text>
        </svg>
    }
    .into_any()
}

/// Phlow: the multi-agent coordination decision on a task claim, as
/// the study page specifies the `flow_attention_decide` rule — the
/// project's own protocol design. A snapshot-hash mismatch rejects
///
/// the claim; an empty focus set proceeds in parallel; a shared top
/// target serializes with the lexicographically smaller agent id as
/// holder; anything else proceeds in parallel.
fn phlow_coordination() -> AnyView {
    view! {
        <svg
            class="gfx"
            viewBox="0 0 760 456"
            role="img"
            aria-label="Diagram: phlow's coordination decision on a task claim. If the agent's snapshot hash does not match the shared frame, the claim is rejected. If the focus set is empty, the agent proceeds in parallel. If another agent shares the same top target, the agents serialize and the holder is the lexicographically smaller agent id. Otherwise the agent proceeds in parallel."
        >
            <text class="gfx-head" x="380" y="24" text-anchor="middle">
                "ONE CLAIM, ONE DECISION — EVERY AGENT COMPUTES THE SAME RULE"
            </text>
            <rect class="gfx-panel" x="205" y="36" width="350" height="40" rx="6" />
            <text class="gfx-head" x="380" y="61" text-anchor="middle">
                "AGENT CLAIMS A TASK"
            </text>
            <line class="gfx-arrow" x1="380" y1="76" x2="380" y2="100" />
            <circle class="gfx-pulse-y" cx="380" cy="80" r="3.5" />
            <rect class="gfx-panel" x="190" y="102" width="380" height="56" rx="6" />
            <text class="gfx-head" x="380" y="126" text-anchor="middle">
                "SNAPSHOT HASH MATCHES?"
            </text>
            <text class="gfx-note" x="380" y="146" text-anchor="middle">
                "the shared saliency frame, identified by its SHA-256"
            </text>
            <line class="gfx-arrow" x1="570" y1="130" x2="596" y2="130" />
            <text class="gfx-note" x="583" y="120" text-anchor="middle">
                "no"
            </text>
            <rect class="gfx-hot" x="596" y="102" width="156" height="56" rx="6" />
            <text class="gfx-head" x="674" y="126" text-anchor="middle">
                "REJECT"
            </text>
            <text class="gfx-note" x="674" y="146" text-anchor="middle">
                "stale frame"
            </text>
            <line class="gfx-arrow" x1="380" y1="158" x2="380" y2="182" />
            <circle
                class="gfx-pulse-y"
                cx="380"
                cy="162"
                r="3.5"
                style="animation-delay:0.5s"
            />
            <text class="gfx-note" x="394" y="174">
                "yes"
            </text>
            <rect class="gfx-panel" x="190" y="184" width="380" height="56" rx="6" />
            <text class="gfx-head" x="380" y="208" text-anchor="middle">
                "FOCUS SET EMPTY?"
            </text>
            <text class="gfx-note" x="380" y="228" text-anchor="middle">
                "no targets claimed yet in this frame"
            </text>
            <line class="gfx-arrow" x1="164" y1="212" x2="190" y2="212" />
            <text class="gfx-note" x="177" y="202" text-anchor="middle">
                "yes"
            </text>
            <rect class="gfx-chip" x="8" y="184" width="156" height="56" rx="6" />
            <text class="gfx-head" x="86" y="208" text-anchor="middle">
                "PARALLEL"
            </text>
            <text class="gfx-note" x="86" y="228" text-anchor="middle">
                "proceed at once"
            </text>
            <line class="gfx-arrow" x1="380" y1="240" x2="380" y2="264" />
            <circle
                class="gfx-pulse-y"
                cx="380"
                cy="244"
                r="3.5"
                style="animation-delay:1s"
            />
            <text class="gfx-note" x="394" y="256">
                "no"
            </text>
            <rect class="gfx-panel" x="190" y="266" width="380" height="56" rx="6" />
            <text class="gfx-head" x="380" y="290" text-anchor="middle">
                "SAME TOP TARGET?"
            </text>
            <text class="gfx-note" x="380" y="310" text-anchor="middle">
                "another agent's top focus element is the same target"
            </text>
            <line class="gfx-arrow" x1="570" y1="294" x2="596" y2="294" />
            <text class="gfx-note" x="583" y="284" text-anchor="middle">
                "no"
            </text>
            <rect class="gfx-chip" x="596" y="266" width="156" height="56" rx="6" />
            <text class="gfx-head" x="674" y="290" text-anchor="middle">
                "PARALLEL"
            </text>
            <text class="gfx-note" x="674" y="310" text-anchor="middle">
                "different targets"
            </text>
            <line class="gfx-arrow" x1="380" y1="322" x2="380" y2="346" />
            <circle
                class="gfx-pulse-y"
                cx="380"
                cy="326"
                r="3.5"
                style="animation-delay:1.5s"
            />
            <text class="gfx-note" x="394" y="338">
                "yes"
            </text>
            <rect class="gfx-hot" x="190" y="348" width="380" height="64" rx="6" />
            <text class="gfx-head" x="380" y="374" text-anchor="middle">
                "SERIALIZE"
            </text>
            <text class="gfx-note" x="380" y="396" text-anchor="middle">
                "holder = lexicographically smaller agent id"
            </text>
            <text class="gfx-note" x="380" y="440" text-anchor="middle">
                "the deferred run ends with the holder named · decided after planning, within one shared frame"
            </text>
        </svg>
    }
    .into_any()
}

/// Telco Quizzes: the answer-key protection flow, as the page's own
///
/// code states it — answer-key documents are encrypted per set at
/// build time by `scripts/generate-answer-keys.mjs` (read as
/// evidence for this figure, never executed by the author), the
/// static site ships ciphertext only, and the candidate's password
/// decrypts the key locally in the browser via `WebCrypto`.
fn telco_answer_keys() -> AnyView {
    view! {
        <svg
            class="gfx"
            viewBox="0 0 760 388"
            role="img"
            aria-label="Diagram: the Telco Quizzes answer-key protection flow — quiz sets are encrypted per set at build time (PBKDF2-SHA256 key derivation, AES-256-GCM envelope), the static site ships ciphertext only, the candidate enters the set password, WebCrypto decrypts the key in the browser, and the runner checks answers locally; the password is never stored or sent."
        >
            <text class="gfx-head" x="380" y="26" text-anchor="middle">
                "ANSWER KEYS: CIPHERTEXT ONLY, DECRYPTED IN THE BROWSER"
            </text>
            <rect class="gfx-panel" x="8" y="48" width="236" height="118" rx="6" />
            <text class="gfx-head" x="126" y="74" text-anchor="middle">
                "1 · QUIZ SETS"
            </text>
            <text class="gfx-text" x="126" y="102" text-anchor="middle">
                "12 sets · 359 questions"
            </text>
            <text class="gfx-note" x="126" y="130" text-anchor="middle">
                "NEC · RCW 19.28"
            </text>
            <text class="gfx-note" x="126" y="150" text-anchor="middle">
                "WAC 296-46B · theory"
            </text>
            <line class="gfx-arrow" x1="244" y1="107" x2="262" y2="107" />
            <circle class="gfx-pulse" cx="248" cy="107" r="3.5" />
            <rect class="gfx-hot" x="262" y="48" width="236" height="118" rx="6" />
            <text class="gfx-head" x="380" y="74" text-anchor="middle">
                "2 · BUILD-TIME ENCRYPTION"
            </text>
            <text class="gfx-text" x="380" y="102" text-anchor="middle">
                "generate-answer-keys.mjs"
            </text>
            <text class="gfx-note" x="380" y="130" text-anchor="middle">
                "one password per set"
            </text>
            <text class="gfx-note" x="380" y="150" text-anchor="middle">
                "PBKDF2-SHA256 · 310,000 iter · AES-256-GCM"
            </text>
            <line class="gfx-arrow" x1="498" y1="107" x2="518" y2="107" />
            <circle
                class="gfx-pulse"
                cx="502"
                cy="107"
                r="3.5"
                style="animation-delay:0.6s"
            />
            <rect class="gfx-panel" x="518" y="48" width="236" height="118" rx="6" />
            <text class="gfx-head" x="636" y="74" text-anchor="middle">
                "3 · STATIC SITE SHIPS"
            </text>
            <text class="gfx-text" x="636" y="102" text-anchor="middle">
                "ciphertext only"
            </text>
            <text class="gfx-note" x="636" y="130" text-anchor="middle">
                "/answer-keys/<slug>.json"
            </text>
            <text class="gfx-note" x="636" y="150" text-anchor="middle">
                "no plaintext key on the site"
            </text>
            <line class="gfx-arrow" x1="636" y1="166" x2="636" y2="190" />
            <circle class="gfx-pulse-y" cx="636" cy="170" r="3.5" />
            <rect class="gfx-panel" x="518" y="192" width="236" height="118" rx="6" />
            <text class="gfx-head" x="636" y="218" text-anchor="middle">
                "4 · PASSWORD ENTRY"
            </text>
            <text class="gfx-text" x="636" y="246" text-anchor="middle">
                "candidate enters the"
            </text>
            <text class="gfx-text" x="636" y="268" text-anchor="middle">
                "set password"
            </text>
            <text class="gfx-note" x="636" y="294" text-anchor="middle">
                "that set's own password"
            </text>
            <line class="gfx-arrow" x1="498" y1="251" x2="518" y2="251" />
            <circle
                class="gfx-pulse"
                cx="514"
                cy="251"
                r="3.5"
                style="animation-delay:1.2s"
            />
            <rect class="gfx-hot" x="262" y="192" width="236" height="118" rx="6" />
            <text class="gfx-head" x="380" y="218" text-anchor="middle">
                "5 · BROWSER DECRYPTS"
            </text>
            <text class="gfx-text" x="380" y="246" text-anchor="middle">
                "WebCrypto decrypts"
            </text>
            <text class="gfx-text" x="380" y="268" text-anchor="middle">
                "locally"
            </text>
            <text class="gfx-note" x="380" y="294" text-anchor="middle">
                "key derived in the browser only"
            </text>
            <line class="gfx-arrow" x1="244" y1="251" x2="262" y2="251" />
            <circle
                class="gfx-pulse"
                cx="258"
                cy="251"
                r="3.5"
                style="animation-delay:1.8s"
            />
            <rect class="gfx-panel" x="8" y="192" width="236" height="118" rx="6" />
            <text class="gfx-head" x="126" y="218" text-anchor="middle">
                "6 · CHECKED LOCALLY"
            </text>
            <text class="gfx-text" x="126" y="246" text-anchor="middle">
                "runner checks answers"
            </text>
            <text class="gfx-text" x="126" y="268" text-anchor="middle">
                "on the page"
            </text>
            <text class="gfx-note" x="126" y="294" text-anchor="middle">
                "Hide clears the rendered key"
            </text>
            <rect class="gfx-badge" x="105" y="330" width="550" height="40" rx="6" />
            <text class="gfx-badge-text" x="380" y="355" text-anchor="middle">
                "PASSWORD IS NEVER STORED OR SENT — THE KEY NEVER LEAVES THE BROWSER"
            </text>
        </svg>
    }
    .into_any()
}
