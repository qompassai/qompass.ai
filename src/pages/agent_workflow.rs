//! How an agent works, drawn to the architecture it names.
//!
//! One job travels one line from task to result, inside a frame
//! that is the harness, over a layer that is MCP. The shape is the
//! corrected model of the spec check recorded in this lane's
//! programme home (`SPEC-CHECK-20261217.md`, 2026-12-17): the
//! harness is the frame the line runs inside, not a station;
//! skills are one step with two doors — skill directories the
//! host already has, or the same skills served over MCP — and a
//! skill travels one road or the other, never both in a row; MCP
//! is the layer under the whole working stretch, and the served
//! door dips into it, because skills over MCP ride on it;
//! adapters are not a stage — they are drawn at their seams,
//! inside the server boxes that need one, at the editor's
//! protocols, across the faces of a shared core, and on the
//! model itself; extensions are badges on the layer, optional
//! additions to the protocol that both sides agree to first —
//! and the served door is one of them, tagged as such. This
//! section replaces the bearing compass that stood here until
//! 2026-12-17, and the eight-station line that first replaced
//! the compass, which drew all of the above as stops in a row.
//!
//! The discipline mirrors the instrument it replaces: the
//! prerender is the complete static guarantee — the frame's
//! caption, every stop's caption, the layer's badges and note,
//! and all four adapter placements printed in place, readable
//! with JavaScript off — and hydration only ever enhances it.
//! One signal, `stage`, drives the live presentation: the
//! packet's position (written to the `--wf-*` custom properties,
//! never read back), the lit stop, and the readout well. The
//! well is a visual echo of the active stop's own caption, so
//! it is `aria-hidden`; the captions in the stop list are the
//! text of record. A visitor who chooses a stop takes the helm
//! and the advance stops for good; hovering or focusing pauses
//! it. Under `prefers-reduced-motion` the section never goes
//! live at all: no interval starts, the packet and well stay
//! hidden, and the static drawing with every caption in place
//! is what stands.

use leptos::prelude::*;

/// One stop on the line.
///
/// Its number and name as the instrument marks them, the plain
/// title of the moment, the caption that explains it to a
/// first-time visitor, where the packet rests while the job is
/// at this stop (percent along the line's main axis), the
/// packet's cross-axis rest on the wide layout (`top`), the
/// packet's cross-axis rest on the phone layout (`off`), and
/// the rail the stop rides: the main line, or the served rail
/// that dips into the MCP layer.
pub struct Stage {
    pub num: &'static str,
    pub name: &'static str,
    pub title: &'static str,
    pub caption: &'static str,
    pub pos: &'static str,
    pub top: &'static str,
    pub off: &'static str,
    pub served: bool,
}

/// The five stops, in the order a job meets them.
///
/// Task and result are the end events. Between them the job
/// loads its skills — one step, two doors, at one point on the
/// line — and goes to work on the servers. The harness, the
/// MCP layer, extensions, and the adapters are not stops; they
/// are the frame, the layer, the badges, and the seams, drawn
/// where they belong (see the module header).
pub const STAGES: [Stage; 5] = [
    Stage {
        num: "01",
        name: "TASK",
        title: "A task arrives",
        caption: "Someone hands over a job in plain words — answer this, fix that, \
            build the other thing. Everything else on this line exists to get \
            that one job done.",
        pos: "7%",
        top: "1.05rem",
        off: "1.05rem",
        served: false,
    },
    Stage {
        num: "02",
        name: "SKILLS",
        title: "The agent loads skills",
        caption: "Skills are written know-how — the checked, step-by-step way to \
            do a kind of work. The agent loads the ones the task calls for \
            instead of improvising — a little at a time: first the name and \
            the summary, the full text only when the task matches.",
        pos: "30%",
        top: "1.05rem",
        off: "1.05rem",
        served: false,
    },
    Stage {
        num: "03",
        name: "SKILLS OVER MCP",
        title: "Skills can arrive over MCP",
        caption: "The same skills can also arrive over MCP: a server or registry \
            serves them, and the agent fetches the current version and checks \
            it byte for byte before loading. A second road to the same \
            know-how — a skill travels one road or the other, never both in \
            a row.",
        pos: "30%",
        top: "7.6rem",
        off: "calc(38% + 1.05rem)",
        served: true,
    },
    Stage {
        num: "04",
        name: "SERVERS",
        title: "The agent goes to work",
        caption: "Underneath the work, MCP is the one protocol between the agent \
            and everything it uses: servers offer tools, data and prompt \
            templates in a single language, and the agent uses them all \
            through the job — skills served over MCP ride on it too.",
        pos: "66%",
        top: "1.05rem",
        off: "1.05rem",
        served: false,
    },
    Stage {
        num: "05",
        name: "RESULT",
        title: "The result comes back",
        caption: "The finished work returns along the same line: the answer or \
            the artefact, checked, with a record of what was done. Then the \
            line is clear for the next task.",
        pos: "93%",
        top: "1.05rem",
        off: "1.05rem",
        served: false,
    },
];

/// The frame's caption: the harness, drawn as the frame because
/// it runs the whole run (spec check, §4).
const HARNESS_CAPTION: &str = "The harness runs the whole show: it seats the \
    agent, sets what it may and may not touch, and supervises every step \
    until the result comes back. Nothing runs outside it.";

/// The note under the server boxes: adapters inside servers,
/// where the translation actually lives (spec check, §4).
const ADAPTER_CAPTION: &str = "Some servers wrap systems that speak a \
    different protocol or keep an older format. Inside those servers, an \
    adapter translates — so the agent can use the system as it stands, \
    and still only ever speaks MCP.";

/// The caption beside the layer's badges: extensions are a
/// property of the protocol, not a stage (spec check, §4).
const EXTENSIONS_CAPTION: &str = "Extensions are optional extras to the \
    protocol itself — skills served over MCP, long-running tasks, \
    interactive apps — that the agent's side and the server agree to \
    support before anything uses them.";

/// The editor seam: one editor, two standard protocols, and
/// every language toolchain and debugger behind them.
const EDITOR_ADAPTER_CAPTION: &str = "The editor's seams work the same way. \
    LSP puts every language toolchain behind one protocol, and DAP does \
    the same for debuggers, so one editor drives tools it knows nothing \
    about natively. Diver — the editor this fleet is built in — stands \
    on those two seams.";

/// The shared-core seam: phlow's faces over one runtime.
const SURFACE_ADAPTER_CAPTION: &str = "One runtime can wear several faces. \
    Phlow's single core is presented through a command line, a terminal \
    interface, an MCP server, and an agent-to-agent face — surface \
    adapters over one core, so the work is identical whichever face you \
    meet it through.";

/// The model seam: a `LoRA` adapter on a frozen base model.
const MODEL_ADAPTER_CAPTION: &str = "An adapter can sit on the model \
    itself. A LoRA adapter is a small set of weights loaded onto a base \
    model that stays frozen; it steers the model's behaviour for a task \
    or a domain, and swapping the adapter — never the model — changes \
    how the same model works.";

/// The rails the static drawing cannot draw with boxes.
///
/// The skills fork (down into the layer and back) and the drop
/// from the servers stop to the server boxes, in the track's
/// own percent space — one group for the wide line, one for
/// the phone's vertical line. Strokes are styled from the
/// stylesheet.
const RAILS: &str = r#"<g class="wf-rails-wide"><path d="M 24 5 L 30 36 L 38 5"/><path d="M 66 5 L 66 69"/></g><g class="wf-rails-phone"><path d="M 5 26 L 44 47 L 5 64"/></g>"#;

/// The stop at `i`, folding out-of-range indices to the first.
///
/// The stage signal only ever holds a table index (it advances
/// modulo the table and is set from a stop's own button), so
/// the fold is a belt over braces, never a path taken.
fn stage_at(i: usize) -> &'static Stage {
    STAGES.get(i).unwrap_or(&STAGES[0])
}

/// How long the job rests at one stop before the packet moves on.
#[cfg(feature = "hydrate")]
const STEP: std::time::Duration = std::time::Duration::from_millis(3000);

/// The section: the frame, the line inside it, and the seams.
///
/// Every piece of state is a signal named here:
/// - `stage` — the stop the job is at, always a `STAGES` index,
///   because it only advances modulo the table or is set by a
///   stop's own button.
/// - `held` — the visitor has chosen a stop: the advance stops
///   for good. `hovering` pauses it only while the pointer or
///   focus rests on the line.
/// - `live` — hydration has run and the visitor allows motion:
///   the packet, the fill, and the well exist only while this
///   is set.
#[island]
pub fn AgentWorkflow() -> impl IntoView {
    let stage = RwSignal::new(0_usize);
    let held = RwSignal::new(false);
    let hovering = RwSignal::new(false);
    let live = RwSignal::new(false);

    Effect::new(move |_| {
        #[cfg(feature = "hydrate")]
        start_advance(stage, held, hovering, live);
    });

    let packet_style = move || {
        let s = stage_at(stage.get());
        format!("--wf-pos: {}; --wf-top: {}; --wf-off: {}", s.pos, s.top, s.off)
    };
    let fill_style = move || format!("--wf-pos: {}", stage_at(stage.get()).pos);

    let stations = STAGES
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let label = format!("Stage {} of {}: {} — {}", i + 1, STAGES.len(), s.name, s.title);
            let rail = if s.served { " wf-station--served" } else { "" };
            view! {
                <li
                    class=move || {
                        format!(
                            "wf-station{}{}",
                            match stage.get().cmp(&i) {
                                std::cmp::Ordering::Equal => " is-active",
                                std::cmp::Ordering::Greater => " is-done",
                                std::cmp::Ordering::Less => "",
                            },
                            rail,
                        )
                    }
                    style=format!("--wf-x: {}", s.pos)
                >
                    <button
                        type="button"
                        class="wf-node"
                        aria-label=label
                        on:click=move |_| {
                            held.set(true);
                            stage.set(i);
                        }
                    >
                        <span class="wf-node-dot" aria-hidden="true">
                            {s.num}
                        </span>
                        <span class="wf-node-name">{s.name}</span>
                        {s.served
                            .then(|| {
                                view! { <span class="wf-node-tag">"EXTENSION"</span> }
                            })}
                    </button>
                    <div class="wf-copy">
                        <h3 class="wf-copy-title">{s.title}</h3>
                        <p class="wf-copy-text">{s.caption}</p>
                    </div>
                </li>
            }
        })
        .collect_view();

    view! {
        <section class="workflow-band" aria-labelledby="workflow-head">
            <p class="band-label" id="workflow-head">
                "HOW AN AGENT WORKS"
            </p>
            <h2 class="band-title">"One task, all the way through"</h2>
            <p class="wf-intro">
                "An agent does not work by magic, and it does not work alone. It runs inside a harness, "
                "draws on skills, and reaches its tools through MCP — this is one job travelling the whole line."
            </p>
            <div class="wf-frame">
                <div class="wf-frame-head">
                    <span class="wf-frame-chip">"HARNESS"</span>
                    <p class="wf-frame-caption">{HARNESS_CAPTION}</p>
                </div>
                <div class="wf-model">
                    <span class="wf-inset-mark">"ADAPTER · ON THE MODEL"</span>
                    <div class="wf-model-diagram" aria-hidden="true">
                        <span class="wf-model-box">"BASE MODEL — FROZEN"</span>
                        <span class="wf-plus">"+"</span>
                        <span class="wf-lora-chip">"LoRA"</span>
                    </div>
                    <p class="wf-inset-caption">{MODEL_ADAPTER_CAPTION}</p>
                </div>
                <div
                    class=move || if live.get() { "wf is-live" } else { "wf" }
                    on:mouseenter=move |_| hovering.set(true)
                    on:mouseleave=move |_| hovering.set(false)
                    on:focusin=move |_| hovering.set(true)
                    on:focusout=move |_| hovering.set(false)
                >
                    <div class="wf-track">
                        <svg
                            class="wf-rails"
                            viewBox="0 0 100 100"
                            preserveAspectRatio="none"
                            aria-hidden="true"
                            inner_html=RAILS
                        ></svg>
                        <div class="wf-band">
                            <div class="wf-band-top">
                                <span class="wf-band-chip">"MCP"</span>
                                <div class="wf-ext">
                                    <span class="wf-ext-mark">"EXTENSIONS"</span>
                                    <ul class="wf-badges">
                                        <li>"SKILLS"</li>
                                        <li>"TASKS"</li>
                                        <li>"APPS"</li>
                                        <li>"AUTH"</li>
                                    </ul>
                                    <p class="wf-ext-caption">{EXTENSIONS_CAPTION}</p>
                                </div>
                            </div>
                            <div class="wf-band-foot">
                                <div class="wf-servers" aria-hidden="true">
                                    <div class="wf-server">
                                        <span class="wf-server-name">"FILES"</span>
                                        <span class="wf-server-sub">"tools · resources"</span>
                                    </div>
                                    <div class="wf-server">
                                        <span class="wf-server-name">"WEB SEARCH"</span>
                                        <span class="wf-server-sub">"tools"</span>
                                    </div>
                                    <div class="wf-server">
                                        <span class="wf-server-name">"LEDGER DB"</span>
                                        <span class="wf-server-sub">"a legacy API"</span>
                                        <span class="wf-server-adapter">"ADAPTER INSIDE"</span>
                                    </div>
                                </div>
                                <p class="wf-band-note">
                                    <span class="wf-note-mark">
                                        "ADAPTER · INSIDE THE SERVER"
                                    </span>
                                    {ADAPTER_CAPTION}
                                </p>
                            </div>
                        </div>
                        <div class="wf-line" aria-hidden="true">
                            <div class="wf-line-fill" style=fill_style></div>
                        </div>
                        <div class="wf-packet" style=packet_style aria-hidden="true"></div>
                        <ol class="wf-stations">{stations}</ol>
                    </div>
                    <div class="wf-well" aria-hidden="true">
                        <p class="wf-well-mark">
                            {move || {
                                format!(
                                    "{} · {}",
                                    stage_at(stage.get()).num,
                                    stage_at(stage.get()).name,
                                )
                            }}
                        </p>
                        <h3 class="wf-well-title">{move || stage_at(stage.get()).title}</h3>
                        <p class="wf-well-copy">{move || stage_at(stage.get()).caption}</p>
                    </div>
                </div>
            </div>
            <div class="wf-seams">
                <div class="wf-seam">
                    <span class="wf-inset-mark">"ADAPTER · AT THE EDITOR'S SEAMS"</span>
                    <div class="wf-seam-flow wf-seam-flow--editor" aria-hidden="true">
                        <span class="wf-seam-front">"THE EDITOR"</span>
                        <div class="wf-seam-rows">
                            <p class="wf-seam-row">
                                <span class="wf-proto">"LSP"</span>
                                " → language toolchains"
                            </p>
                            <p class="wf-seam-row">
                                <span class="wf-proto">"DAP"</span>
                                " → debuggers"
                            </p>
                        </div>
                    </div>
                    <p class="wf-inset-caption">{EDITOR_ADAPTER_CAPTION}</p>
                </div>
                <div class="wf-seam">
                    <span class="wf-inset-mark">"ADAPTER · SURFACES OVER ONE CORE"</span>
                    <div class="wf-seam-flow" aria-hidden="true">
                        <div class="wf-faces">
                            <span class="wf-face">"CLI"</span>
                            <span class="wf-face">"TUI"</span>
                            <span class="wf-face">"MCP"</span>
                            <span class="wf-face">"A2A"</span>
                        </div>
                        <div class="wf-core-box">"PHLOW CORE — ONE RUNTIME"</div>
                    </div>
                    <p class="wf-inset-caption">{SURFACE_ADAPTER_CAPTION}</p>
                </div>
            </div>
            <p class="wf-binding">
                "Every run on this line is built under " <a href="/standards">"Standards"</a>
                ", weighed in " <a href="/analysis">"Analysis"</a> ", and proven in "
                <a href="/field-notes">"Field Notes"</a> "."
            </p>
        </section>
    }
    // Type-erased at the boundary, like the section it replaces: the
    // full static type of this tree is deep enough to strain the
    // query depth once nested in the home page.
    .into_any()
}

/// Start the advance: one stop per `STEP`.
///
/// A step is skipped while the pointer or focus rests on the line,
/// and the advance ends for good once the visitor chooses a
/// stop. Without `matchMedia`, or for a visitor who asked for
/// reduced motion, it never starts, `live` is never set, and the
/// static drawing the prerender drew is what stands.
#[cfg(feature = "hydrate")]
fn start_advance(stage: RwSignal<usize>, held: RwSignal<bool>, hovering: RwSignal<bool>, live: RwSignal<bool>) {
    let reduced = web_sys::window()
        .and_then(|w| w.match_media("(prefers-reduced-motion: reduce)").ok().flatten())
        .is_none_or(|m| m.matches());
    if reduced {
        return;
    }
    live.set(true);
    let step = move || {
        if held.get_untracked() || hovering.get_untracked() {
            return;
        }
        stage.update(|s| *s = (*s + 1) % STAGES.len());
    };
    if let Ok(handle) = leptos::leptos_dom::helpers::set_interval_with_handle(step, STEP) {
        on_cleanup(move || handle.clear());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_line_runs_in_workflow_order() {
        // The stops a job actually passes through: the task in,
        // the skills step (both its doors), the work on the
        // servers, and the result back. The harness, the layer,
        // extensions, and adapters are not stops — the tests
        // below hold them in their places.
        assert_eq!(
            STAGES.iter().map(|s| s.name).collect::<Vec<_>>(),
            ["TASK", "SKILLS", "SKILLS OVER MCP", "SERVERS", "RESULT"]
        );
    }

    #[test]
    fn every_stop_carries_its_full_explanation() {
        for (i, s) in STAGES.iter().enumerate() {
            assert_eq!(s.num, format!("{:02}", i + 1), "{}", s.name);
            assert!(!s.title.is_empty(), "{}", s.name);
            assert!(s.caption.len() > 80, "{}: caption too thin to explain", s.name);
        }
    }

    #[test]
    fn skills_is_one_step_with_two_doors() {
        // The local and served doors stand at one point on the
        // line, on two different rails: a skill travels one road
        // or the other, never both in a row.
        let local = &STAGES[1];
        let served = &STAGES[2];
        assert!(!local.served, "the local door rides the main line");
        assert!(served.served, "the served door rides the rail into the layer");
        assert_eq!(local.pos, served.pos, "the two doors share one point on the line");
        // And every stop rests at a distinct (point, rail) pair.
        let mut rests: Vec<(&str, bool)> = STAGES.iter().map(|s| (s.pos, s.served)).collect();
        rests.sort_unstable();
        rests.dedup();
        assert_eq!(rests.len(), STAGES.len());
    }

    #[test]
    fn the_frame_layer_and_seams_carry_the_corrected_model() {
        // The spec check's replacement texts, held verbatim where
        // the check wrote them, and the seams' captions carrying
        // their placements' facts.
        assert!(HARNESS_CAPTION.contains("runs the whole show"));
        assert!(STAGES[2].caption.contains("never both in a row"));
        assert!(STAGES[3].caption.contains("skills served over MCP ride on it too"));
        assert!(ADAPTER_CAPTION.contains("only ever speaks MCP"));
        assert!(EXTENSIONS_CAPTION.contains("optional extras to the protocol itself"));
        assert!(EDITOR_ADAPTER_CAPTION.contains("LSP") && EDITOR_ADAPTER_CAPTION.contains("DAP"));
        assert!(SURFACE_ADAPTER_CAPTION.contains("surface adapters over one core"));
        assert!(MODEL_ADAPTER_CAPTION.contains("stays frozen"));
        for caption in [
            HARNESS_CAPTION,
            ADAPTER_CAPTION,
            EXTENSIONS_CAPTION,
            EDITOR_ADAPTER_CAPTION,
            SURFACE_ADAPTER_CAPTION,
            MODEL_ADAPTER_CAPTION,
        ] {
            assert!(caption.len() > 80, "annotation caption too thin to explain");
        }
    }

    #[test]
    fn stage_at_folds_out_of_range_to_the_first_stop() {
        assert_eq!(stage_at(0).name, "TASK");
        assert_eq!(stage_at(4).name, "RESULT");
        assert_eq!(stage_at(usize::MAX).name, "TASK");
    }
}
