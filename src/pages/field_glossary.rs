//! The Field Notes glossary: terms and equations adapted from Matt's
//! study repository (see `content/field-notes/` and
//! `scripts/generate-field-notes-equations.cjs`).
//!
//! Each equation is a build-time SVG (no math runtime, nothing for the
//! CSP to allow), followed by a one-line plain-language reading and a
//! legend that defines every symbol in it — the generator refuses to
//! write an equation with an undefined symbol. The glyph paths the
//! equations `<use>` live once, in [`EQUATION_DEFS`].
//!
//! Every term is server-rendered by the plain [`FieldGlossary`]
//! component, outside the island: the entries are inert HTML whose
//! only island is the search box ([`GlossarySearch`]). Typing in the
//! box toggles `hidden` on the server-rendered entries, matching each
//! against the lowercased name and definition carried in its
//! `data-name` / `data-def` attributes — the `matches` rule, applied
//! to the DOM the server already sent.
use crate::field_notes_data::{equation_count, GlossaryTerm, EQUATION_DEFS, GLOSSARY};
use leptos::prelude::*;
#[cfg(feature = "hydrate")]
use wasm_bindgen::JsCast;

/// Does `term` match the lowercase `query` (by name or definition)?
/// The island's DOM filter applies this same rule to the entry's
/// `data-name` / `data-def` attributes, which carry the lowercased
/// name and definition. Kept as the rule's statement of record,
/// exercised by the test below.
#[cfg(test)]
fn matches(term: &GlossaryTerm, query: &str) -> bool {
    query.is_empty() || term.term.to_lowercase().contains(query) || term.definition.to_lowercase().contains(query)
}

fn term_entry(term: &'static GlossaryTerm) -> impl IntoView {
    view! {
        <div
            class="fn-term"
            id=term.slug
            data-name=term.term.to_lowercase()
            data-def=term.definition.to_lowercase()
        >
            <dt>
                <a class="fn-term-name" href=format!("#{}", term.slug)>
                    {term.term}
                </a>
            </dt>
            <dd>
                <p class="fn-term-def">{term.definition}</p>
                {term
                    .equations
                    .iter()
                    .map(|e| {
                        view! {
                            <figure class="fn-eq" id=e.id>
                                <div class="fn-eq-math" inner_html=e.svg></div>
                                <figcaption>
                                    <p class="fn-eq-plain">{e.plain}</p>
                                    {(!e.legend.is_empty())
                                        .then(|| {
                                            view! {
                                                <dl class="fn-eq-legend">
                                                    {e
                                                        .legend
                                                        .iter()
                                                        .map(|&(label, meaning)| {
                                                            view! {
                                                                <div>
                                                                    <dt inner_html=label></dt>
                                                                    <dd>{meaning}</dd>
                                                                </div>
                                                            }
                                                        })
                                                        .collect_view()}
                                                </dl>
                                            }
                                        })}
                                </figcaption>
                            </figure>
                        }
                    })
                    .collect_view()}
            </dd>
        </div>
    }
}

/// Apply the `matches` rule to the server-rendered entries: an
/// entry stays visible when the query is empty or appears in its
/// name or definition. Runs only in the browser; the server render
/// shows every entry, as it did before hydration existed.
#[cfg(feature = "hydrate")]
fn apply_filter(query: &str, shown: RwSignal<usize>) {
    let Ok(terms) = leptos::leptos_dom::helpers::document().query_selector_all(".fn-term") else {
        return;
    };
    let mut visible = 0_usize;
    for i in 0..terms.length() {
        let Some(node) = terms.item(i) else { continue };
        let Ok(entry) = node.dyn_into::<web_sys::Element>() else { continue };
        let name = entry.get_attribute("data-name").unwrap_or_default();
        let definition = entry.get_attribute("data-def").unwrap_or_default();
        if query.is_empty() || name.contains(query) || definition.contains(query) {
            visible += 1;
            let _ = entry.remove_attribute("hidden");
        } else {
            let _ = entry.set_attribute("hidden", "");
        }
    }
    shown.set(visible);
}

#[cfg(not(feature = "hydrate"))]
fn apply_filter(_query: &str, _shown: RwSignal<usize>) {}

/// The glossary search box: the section's one island. It renders no
/// entries — it toggles `hidden` on the entries the server rendered
/// and keeps the visible count. `total` is the term count, passed by
/// the server-rendered section so the count line reads the same
/// before and after hydration.
#[island]
pub fn GlossarySearch(total: usize) -> impl IntoView {
    let query = RwSignal::new(String::new());
    let shown = RwSignal::new(total);
    let enhanced = RwSignal::new(false);
    Effect::new(move |_| enhanced.set(true));
    view! {
        <div class="fn-gloss-search" hidden=move || !enhanced.get()>
            <label class="band-label" for="fn-gloss-q">
                "Search the glossary"
            </label>
            <input
                id="fn-gloss-q"
                class="fn-input"
                type="search"
                autocomplete="off"
                placeholder="dB, splitter, NEC 770, qubit…"
                prop:value=move || query.get()
                on:input=move |ev| {
                    let q = event_target_value(&ev).trim().to_lowercase();
                    query.set(q.clone());
                    apply_filter(&q, shown);
                }
            />
            <p class="fn-gloss-count" aria-live="polite">
                {move || format!("Showing {} of {} terms", shown.get(), total)}
            </p>
        </div>
    }
}

#[component]
pub fn FieldGlossary() -> impl IntoView {
    view! {
        <section class="study-section fn-glossary" id="glossary">
            <h2 class="band-label">"GLOSSARY"</h2>
            <p>
                {format!(
                    concat!(
                        "{} terms and {} equations from my own study notes — fiber and PON, ",
                        "electrical theory for the telecom administrator exam, the NEC articles that ",
                        "govern communications wiring, and the quantum physics I keep next to them. ",
                        "Every equation has a legend: each symbol, and its unit where it has one.",
                    ),
                    GLOSSARY.len(),
                    equation_count(),
                )}
            </p>
            <GlossarySearch total=GLOSSARY.len() />
            <div class="fn-eq-defs" aria-hidden="true" inner_html=EQUATION_DEFS></div>
            <dl class="fn-gloss">{GLOSSARY.iter().map(term_entry).collect_view()}</dl>
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::{matches, GLOSSARY};

    #[test]
    fn the_match_rule_reads_name_and_definition_only() {
        let Some(term) = GLOSSARY.first() else { return };
        assert!(matches(term, ""));
        assert!(matches(term, &term.term.to_lowercase()));
        assert!(matches(term, &term.definition.to_lowercase()));
        assert!(!matches(term, "zzz-no-such-text-zzz"));
    }
}
