//! How an agent works, as one signal line on the home page.
//!
//! One job travels one line through eight stations — task, harness,
//! skills, skills over MCP, MCP, adapters, extensions, result — and
//! each station is named and captioned at the moment the job passes
//! through it. This section replaces the bearing compass that stood
//! here until 2026-12-17 (Owner's ruling: the compass decorated but
//! did not explain; this one explains). The fleet directory the
//! compass drew on still lives in `compass_services` and still backs
//! /solutions; nothing here reads it.
//!
//! The discipline mirrors the instrument it replaces: the prerender
//! is the complete static guarantee — all eight captions printed in
//! place, readable with JavaScript off — and hydration only ever
//! enhances it. One signal, `stage`, drives everything: the packet's
//! position on the line (written to the `--wf-pos` custom property,
//! never read back), the lit station, and the readout well. The
//! well is a visual echo of the active station's own caption, so it
//! is `aria-hidden`; the captions in the station list are the text
//! of record. A visitor who chooses a station takes the helm and
//! the advance stops for good; hovering or focusing pauses it.
//! Under `prefers-reduced-motion` the section never goes live at
//! all: no interval starts, the packet and well stay hidden, and
//! the static line with every caption in place is what stands.

use leptos::prelude::*;

/// One station on the line.
///
/// Its number and name as the instrument marks them, the plain
/// title of the moment, the caption that explains it to a
/// first-time visitor, and where the packet rests while the job
/// is at this station (percent along the line).
pub struct Stage {
    pub num: &'static str,
    pub name: &'static str,
    pub title: &'static str,
    pub caption: &'static str,
    pub pos: &'static str,
}

/// The eight stations, in the order a job meets them.
pub const STAGES: [Stage; 8] = [
    Stage {
        num: "01",
        name: "TASK",
        title: "A task arrives",
        caption: "Someone hands over a job in plain words — answer this, fix that, \
            build the other thing. Everything else on this line exists to get \
            that one job done.",
        pos: "6.25%",
    },
    Stage {
        num: "02",
        name: "HARNESS",
        title: "The harness seats the agent",
        caption: "The harness is the cockpit and the guardrails: it starts the \
            agent's session, sets what the agent may and may not touch, and \
            supervises the whole run. Nothing runs without it.",
        pos: "18.75%",
    },
    Stage {
        num: "03",
        name: "SKILLS",
        title: "The agent loads skills",
        caption: "Skills are written know-how — the checked, step-by-step way to \
            do a kind of work. The agent loads the ones the task calls for \
            instead of improvising.",
        pos: "31.25%",
    },
    Stage {
        num: "04",
        name: "SKILLS OVER MCP",
        title: "Skills can arrive over MCP",
        caption: "Skills can also live in a registry and be served over MCP, so \
            an agent anywhere picks up the current, audited version — never a \
            stale copy passed hand to hand.",
        pos: "43.75%",
    },
    Stage {
        num: "05",
        name: "MCP",
        title: "MCP connects the tools",
        caption: "MCP is the one protocol between the agent and everything it \
            uses: servers offer their tools and data in a single language the \
            agent already speaks.",
        pos: "56.25%",
    },
    Stage {
        num: "06",
        name: "ADAPTERS",
        title: "Adapters make things fit",
        caption: "Some systems speak a different protocol or keep an older \
            format. An adapter translates between the two, so the agent can \
            use the system as it stands — nobody rebuilds either side.",
        pos: "68.75%",
    },
    Stage {
        num: "07",
        name: "EXTENSIONS",
        title: "Extensions add reach",
        caption: "Extensions bolt new capabilities onto the base system — a new \
            tool, a new sense, a new connection — added on, not rebuilt in.",
        pos: "81.25%",
    },
    Stage {
        num: "08",
        name: "RESULT",
        title: "The result comes back",
        caption: "The finished work returns along the same line: the answer or \
            the artefact, checked, with a record of what was done. Then the \
            line is clear for the next task.",
        pos: "93.75%",
    },
];

/// The station at `i`, folding out-of-range indices to the first.
///
/// The stage signal only ever holds a table index (it advances
/// modulo the table and is set from a station's own button), so
/// the fold is a belt over braces, never a path taken.
fn stage_at(i: usize) -> &'static Stage {
    STAGES.get(i).unwrap_or(&STAGES[0])
}

/// How long the job rests at one station before the packet moves on.
#[cfg(feature = "hydrate")]
const STEP: std::time::Duration = std::time::Duration::from_millis(3000);

/// The section: the line, its stations, and the readout well.
///
/// Every piece of state is a signal named here:
/// - `stage` — the station the job is at, always a `STAGES` index,
///   because it only advances modulo the table or is set by a
///   station's own button.
/// - `held` — the visitor has chosen a station: the advance stops
///   for good. `hovering` pauses it only while the pointer or focus
///   rests on the line.
/// - `live` — hydration has run and the visitor allows motion: the
///   packet, the fill, and the well exist only while this is set.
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

    let packet_style = move || format!("--wf-pos: {}", stage_at(stage.get()).pos);

    let stations = STAGES
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let label = format!("Stage {} of {}: {} — {}", i + 1, STAGES.len(), s.name, s.title);
            view! {
                <li class=move || {
                    match stage.get().cmp(&i) {
                        std::cmp::Ordering::Equal => "wf-station is-active",
                        std::cmp::Ordering::Greater => "wf-station is-done",
                        std::cmp::Ordering::Less => "wf-station",
                    }
                }>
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
            <div
                class=move || if live.get() { "wf is-live" } else { "wf" }
                on:mouseenter=move |_| hovering.set(true)
                on:mouseleave=move |_| hovering.set(false)
                on:focusin=move |_| hovering.set(true)
                on:focusout=move |_| hovering.set(false)
            >
                <div class="wf-track">
                    <div class="wf-line" aria-hidden="true">
                        <div class="wf-line-fill" style=packet_style></div>
                        <div class="wf-packet" style=packet_style></div>
                    </div>
                    <ol class="wf-stations">{stations}</ol>
                </div>
                <div class="wf-well" aria-hidden="true">
                    <p class="wf-well-mark">
                        {move || format!("{} · {}", stage_at(stage.get()).num, stage_at(stage.get()).name)}
                    </p>
                    <h3 class="wf-well-title">{move || stage_at(stage.get()).title}</h3>
                    <p class="wf-well-copy">{move || stage_at(stage.get()).caption}</p>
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

/// Start the advance: one station per `STEP`.
///
/// A step is skipped while the pointer or focus rests on the line,
/// and the advance ends for good once the visitor chooses a
/// station. Without `matchMedia`, or for a visitor who asked for
/// reduced motion, it never starts, `live` is never set, and the
/// static line the prerender drew is what stands.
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
        // The commissioned elements, in the order a job meets them:
        // the task first, then the harness that seats the agent,
        // skills, skills served over MCP, the MCP connection itself,
        // adapters, extensions, and the result coming back.
        assert_eq!(
            STAGES.iter().map(|s| s.name).collect::<Vec<_>>(),
            ["TASK", "HARNESS", "SKILLS", "SKILLS OVER MCP", "MCP", "ADAPTERS", "EXTENSIONS", "RESULT"]
        );
    }

    #[test]
    fn every_station_carries_its_full_explanation() {
        for (i, s) in STAGES.iter().enumerate() {
            assert_eq!(s.num, format!("{:02}", i + 1), "{}", s.name);
            assert!(!s.title.is_empty(), "{}", s.name);
            assert!(s.caption.len() > 80, "{}: caption too thin to explain", s.name);
        }
        // The packet rests at a distinct point per station.
        let mut positions: Vec<&str> = STAGES.iter().map(|s| s.pos).collect();
        positions.sort_unstable();
        positions.dedup();
        assert_eq!(positions.len(), STAGES.len());
    }

    #[test]
    fn stage_at_folds_out_of_range_to_the_first_station() {
        assert_eq!(stage_at(0).name, "TASK");
        assert_eq!(stage_at(7).name, "RESULT");
        assert_eq!(stage_at(usize::MAX).name, "TASK");
    }
}
