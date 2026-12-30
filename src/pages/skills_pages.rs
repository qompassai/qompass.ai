//! The Skills Registry — `/solutions/skills` and its per-skill pages.
//!
//! Registry tranche T2's site half (DESIGN §3.2), with the card
//! wall folded in as the index experience (2026-12-12, Owner
//! ruling "Fold the additions into T2").
//!
//! The registry is a catalogue of record for the estate's skills.
//! Two data layers, joined by name and never merged silently:
//!
//! - the census layer (`skill_registry_data`, generated from the
//!   gunsmith census snapshot): card metadata of record — name,
//!   description, provenance, token cost, verification status,
//!   and the derived content hash that is the skill's version.
//! - the card layer (`skill_card_data`, generated from the live
//!   corpus): one card per skill the registry's scope admits —
//!   category, the method / outputs /
//!   guardrails / use-case prose extracted from the skill's own
//!   SKILL.md, and the gunsmith `skill_verify` verdict from the
//!   skill-validation observe run, or the plain absence of one.
//!
//! The index is the card wall: every listed skill's card,
//! server-rendered, with a plain-JS subtree owner
//! (`public/js/skills-search.js`) filtering the rendered cards
//! under the hydration-complete contract. The per-card motif is
//! a small inline SVG whose motion is pure CSS, keyed by
//! category. A listed skill the census has not reached carries
//! a card page without census facts — the gap is stated on the
//! page, never filled in.

use crate::pages::skill_card_data::{
    category_count, skill_card, verified_count, SkillCard, SKILL_CARDS, SKILL_CARD_EXCLUDED_COUNT,
    SKILL_CATEGORIES,
};
use crate::pages::skill_registry_data::{
    skill_entry, SkillEntry, SKILL_ENTRIES, SKILL_EXCLUDED_COUNT, SKILL_GENERATED_AT, SKILL_SNAPSHOT_ID,
};
use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::hooks::use_params_map;

/// The snapshot line every registry page carries (DESIGN §3.2): a
/// reader can always tell which census a page speaks for.
#[component]
fn SnapshotNote() -> impl IntoView {
    view! {
        <p class="mcp-tools-note">
            "Registry snapshot " {SKILL_SNAPSHOT_ID} " · generated " {SKILL_GENERATED_AT}
            " · machine index: "
            <a href="/registry/skills/v1/index.json">"/registry/skills/v1/index.json"</a>
        </p>
    }
}

/// The animated motif for one category: a small SVG vignette of what
/// the category's skills do. Motion lives in CSS; the per-skill
/// `delay` (a generated hash of the slug) desynchronises neighbours.
#[component]
fn SkillMotif(category: &'static str, delay: &'static str) -> impl IntoView {
    let style = format!("--motif-delay:{delay}");
    let inner = match category {
        key if key.starts_with("lang-") => view! {
            <rect class="m-line m-a" x="6" y="7" width="27" height="3" rx="1.5" />
            <rect class="m-line m-b" x="6" y="15" width="19" height="3" rx="1.5" />
            <rect class="m-line m-c" x="6" y="23" width="23" height="3" rx="1.5" />
            <rect class="m-caret" x="35" y="6" width="2.5" height="20" rx="1" />
        }
        .into_any(),
        "anim" => view! {
            <path class="m-path" d="M6 29 Q 24 5 42 29" />
            <circle class="m-key" cx="6" cy="29" r="2.6" />
            <circle class="m-key" cx="42" cy="29" r="2.6" />
            <circle class="m-dot" cx="6" cy="29" r="3.4" />
        }
        .into_any(),
        "char" => view! {
            <g class="m-wire">
                <polygon points="24,4 41,18 24,32 7,18" />
                <polyline points="7,18 24,18 41,18" />
                <polyline points="24,4 24,32" />
            </g>
            <circle class="m-joint" cx="24" cy="18" r="2.6" />
            <circle class="m-joint" cx="24" cy="4" r="2" />
            <circle class="m-joint" cx="24" cy="32" r="2" />
        }
        .into_any(),
        "game" => view! {
            <rect class="m-track" x="6" y="14" width="36" height="5" rx="2.5" />
            <rect class="m-fill" x="6" y="14" width="36" height="5" rx="2.5" />
            <polygon
                class="m-star"
                points="24,22 25.8,26.2 30.4,26.6 27,29.4 28.1,33.9 24,31.4 19.9,33.9 21,29.4 17.6,26.6 22.2,26.2"
            />
        }
        .into_any(),
        "mcp" => view! {
            <line class="m-link" x1="13" y1="25" x2="24" y2="10" />
            <line class="m-link" x1="24" y1="10" x2="36" y2="25" />
            <line class="m-link" x1="13" y1="25" x2="36" y2="25" />
            <circle class="m-node m-a" cx="24" cy="10" r="3.6" />
            <circle class="m-node m-b" cx="13" cy="25" r="3.6" />
            <circle class="m-node m-c" cx="36" cy="25" r="3.6" />
        }
        .into_any(),
        "re" => view! {
            <circle class="m-ring m-a" cx="24" cy="18" r="6" />
            <circle class="m-ring m-b" cx="24" cy="18" r="11" />
            <circle class="m-ring m-c" cx="24" cy="18" r="16" />
            <circle class="m-blip" cx="31" cy="11" r="2.4" />
        }
        .into_any(),
        "media" => view! {
            <rect class="m-bar m-a" x="8" y="12" width="4" height="12" rx="2" />
            <rect class="m-bar m-b" x="16" y="12" width="4" height="12" rx="2" />
            <rect class="m-bar m-c" x="24" y="12" width="4" height="12" rx="2" />
            <rect class="m-bar m-d" x="32" y="12" width="4" height="12" rx="2" />
            <rect class="m-bar m-e" x="40" y="12" width="4" height="12" rx="2" />
        }
        .into_any(),
        "design" => view! {
            <rect class="m-frame" x="7" y="6" width="22" height="24" rx="2" />
            <rect class="m-slide" x="19" y="6" width="22" height="24" rx="2" />
        }
        .into_any(),
        "verify" => view! {
            <rect class="m-post" x="9" y="8" width="3" height="20" />
            <rect class="m-post" x="36" y="8" width="3" height="20" />
            <path class="m-check" d="M14 19 L 21.5 26 L 34 11" />
        }
        .into_any(),
        "eng" => view! {
            <circle class="m-gear" cx="24" cy="18" r="10" />
            <circle class="m-hub" cx="24" cy="18" r="3.2" />
            <circle class="m-orbit-dot" cx="24" cy="4" r="2.2" />
        }
        .into_any(),
        _ => view! {
            <rect class="m-line m-a" x="6" y="9" width="24" height="3" rx="1.5" />
            <rect class="m-line m-b" x="6" y="17" width="18" height="3" rx="1.5" />
            <circle class="m-lens" cx="33" cy="21" r="6.5" />
            <line class="m-lens-arm" x1="37.5" y1="25.5" x2="42" y2="30" />
        }
        .into_any(),
    };
    view! {
        <svg
            class=format!("skill-motif motif-{category}")
            viewBox="0 0 48 36"
            style=style
            aria-hidden="true"
        >
            {inner}
        </svg>
    }
}

/// The eval block: the gunsmith `skill_verify` verdict from the
/// skill-validation observe run where one is recorded, or the
/// plain absence of one. Numbers come only from the verify
/// artefact — never from the skill's own prose.
#[component]
fn CardEval(card: &'static SkillCard) -> impl IntoView {
    if card.eval_state == "verified" {
        let badge_class = if card.eval_verdict == "well-formed" { "eval-badge eval-ok" } else { "eval-badge eval-bad" };
        let resolved = if card.eval_unresolved == 0 {
            "all resolved".to_string()
        } else {
            format!("{} unresolved", card.eval_unresolved)
        };
        view! {
            <p class="skill-eval">
                <span class=badge_class>"gunsmith verify · " {card.eval_verdict}</span>
                <span class="eval-detail">
                    "run " {card.eval_run} " · " {card.eval_issues} " issues · " {card.eval_tools}
                    " tools referenced, " {resolved}
                </span>
            </p>
        }
        .into_any()
    } else {
        view! {
            <p class="skill-eval">
                <span class="eval-badge eval-none">"no eval recorded"</span>
                <span class="eval-detail">"not yet through a gunsmith verify run"</span>
            </p>
        }
        .into_any()
    }
}

/// The card's prose fields: method, outputs, guardrails, and use
/// cases, extracted from the skill's own SKILL.md by the
/// generator. Shared by the index card, the census-backed skill
/// page, and the card-only page.
#[component]
fn CardFields(card: &'static SkillCard) -> impl IntoView {
    view! {
        <dl class="skill-fields">
            <div>
                <dt>"Method"</dt>
                <dd>{card.method}</dd>
            </div>
            <div>
                <dt>"Outputs"</dt>
                <dd>{card.outputs}</dd>
            </div>
            <div>
                <dt>"Guardrails"</dt>
                <dd>{card.guardrails}</dd>
            </div>
            <div>
                <dt>"Use cases"</dt>
                <dd>{card.use_cases}</dd>
            </div>
        </dl>
    }
}

/// One card on the index wall. The census line appears only when
/// the census layer carries the skill; a listed skill the census
/// has not reached says so instead of wearing census numbers it
/// has not earned.
#[component]
fn SkillCardView(card: &'static SkillCard) -> impl IntoView {
    let census = skill_entry(card.name);
    view! {
        <article class="skill-card" data-cat=card.category data-search=card.search>
            <header class="skill-card-head">
                <SkillMotif category=card.category delay=card.delay />
                <div class="skill-headings">
                    <h3>{card.title}</h3>
                    <p class="skill-name">
                        <a href=format!("/solutions/skills/{}", card.name)>{card.name}</a>
                    </p>
                </div>
                <span class="skill-cat">{card.category_name}</span>
            </header>
            <p class="skill-purpose">{card.purpose}</p>
            <CardFields card=card />
            <footer class="skill-card-foot">
                <CardEval card=card />
                {census.map_or_else(
                    || {
                        view! {
                            <p class="skill-metrics">
                                "not yet in the census snapshot — no census facts of record"
                            </p>
                        }
                        .into_any()
                    },
                    |e| {
                        view! {
                            <p class="skill-metrics">
                                "census: " {e.token_total} " tokens · verification " {e.status}
                                " · version " {e.version}
                            </p>
                        }
                        .into_any()
                    },
                )}
                <p class="skill-metrics">
                    "references " {card.refs} " · scripts " {card.scripts} " · SKILL.md body "
                    {card.body_words} " words"
                </p>
            </footer>
        </article>
    }
}

/// The skills index — `/solutions/skills`: the card wall. Every
/// listed skill's card, grouped by category, with the reading
/// rules stated once. The prerenderer scrapes this page's card
/// links for the per-skill routes.
#[component]
pub fn SkillsIndex() -> impl IntoView {
    let total = SKILL_CARDS.len();
    let verified = verified_count();
    let eval_run = SKILL_CARDS
        .iter()
        .find(|c| c.eval_state == "verified")
        .map_or("", |c| c.eval_run);
    let census_count = SKILL_ENTRIES.len();
    let uncensused = SKILL_CARDS
        .iter()
        .filter(|c| skill_entry(c.name).is_none())
        .count();
    view! {
        <Title text="Skills Registry - Qompass AI" />
        <section class="page">
            <p class="page-bearing">"CHART — THE FLEET, BY CRAFT"</p>
            <h1>"Skills Registry"</h1>
            <p class="page-lede">
                "Every skill in this registry, as a catalogue of record: "
                "what each skill is for, how it works, what it costs to load, and "
                "whether its card verifies. A skill's version is its content "
                "hash: a content change is a version change, mechanically, and "
                "the hash on the card page is the hash of the tree it names. "
                "Skills outside the registry's scope do not enter it; the "
                "filter is applied at generation and every exclusion is named "
                "in the generation report (" {SKILL_CARD_EXCLUDED_COUNT}
                " directories excluded from the card layer, "
                {SKILL_EXCLUDED_COUNT} " from the census snapshot)."
            </p>
            <div class="prose">
                <p>
                    "The wall below lists " {total} " skills — every skill in "
                    "the corpus the registry's scope admits. Each card's method, "
                    "outputs, guardrails, and use cases are "
                    "extracted from the skill's own SKILL.md by the generator — "
                    "nothing here is hand-written per skill, so the registry "
                    "cannot drift from the corpus it describes. A card's name "
                    "links to its card page: provenance, the itemised token "
                    "cost, and the full content hash."
                </p>
                <p>
                    "The eval on each card is objective or absent. Where a card "
                    "shows a verdict, it is the gunsmith "
                    <span class="mono-inline">"skill_verify"</span> " result from the "
                    "skill-validation observe run of " {eval_run} " — format, "
                    "issues, and whether every tool the skill references "
                    "resolves to a real server. " {verified} " of " {total}
                    " listed skills carry a verdict; the rest say "
                    <em>"no eval recorded"</em>
                    " rather than wearing a number they have not earned. The "
                    "census verification on each card page is a separate "
                    "verdict, from the census export the registry snapshot "
                    "was generated from; the two are never merged."
                </p>
                <p>
                    "The census snapshot this registry speaks for carries "
                    {census_count} " entries. Listed skills not among "
                    "them: " {uncensused} ". They carry a card, and a "
                    "card page, but no census facts — no content hash, "
                    "token cost, or census verification is shown for them "
                    "until the census reaches them. They are named in "
                    "the generation report."
                </p>
            </div>
            <SnapshotNote />
            <div class="skill-search-block">
                <label class="skill-search-label" for="skill-search-input">
                    "Search skills"
                </label>
                <input
                    id="skill-search-input"
                    class="skill-search-input"
                    type="search"
                    placeholder="Search by name, category, or use case…"
                    autocomplete="off"
                    aria-label="Search the skill registry"
                />
                <div class="reg-chips" role="group" aria-label="Filter by category">
                    <button type="button" class="reg-chip is-active" data-cat="">
                        "All categories"
                    </button>
                    {SKILL_CATEGORIES
                        .iter()
                        .filter(|(key, _)| category_count(key) > 0)
                        .map(|(key, name)| {
                            view! {
                                <button type="button" class="reg-chip" data-cat=*key>
                                    {*name} " " <span class="reg-chip-count">{category_count(key)}</span>
                                </button>
                            }
                        })
                        .collect_view()}
                </div>
                <p id="skill-search-count" class="skill-search-count" aria-live="polite">
                    {total} " skills listed"
                </p>
                <p id="skill-search-empty" class="skill-search-empty" hidden=true>
                    "No skill matches that bearing. Clear the search to see the full registry."
                </p>
            </div>
            {SKILL_CATEGORIES
                .iter()
                .filter(|(key, _)| category_count(key) > 0)
                .map(|(key, name)| {
                    let cards = SKILL_CARDS
                        .iter()
                        .filter(|c| c.category == *key)
                        .map(|c| view! { <SkillCardView card=c /> })
                        .collect_view();
                    view! {
                        <section class="reg-group" data-group=*key>
                            <h2 class="reg-group-title">
                                {*name} <span class="reg-group-count">{category_count(key)}</span>
                            </h2>
                            <div class="skill-grid">{cards}</div>
                        </section>
                    }
                })
                .collect_view()}
        </section>
    }
}

/// The card sections of a skill page: category, the prose fields,
/// and the observe-run eval — shown under the census facts, the
/// two layers kept visibly separate.
#[component]
fn CardSection(card: &'static SkillCard) -> impl IntoView {
    view! {
        <h2>"The skill's card"</h2>
        <p>
            "Category: " {card.category_name}
            " — the lines below are extracted from the skill's own SKILL.md "
            "by the generator; the eval is the skill-validation observe "
            "run's verdict, separate from the census verification above."
        </p>
        <CardFields card=card />
        <CardEval card=card />
        <p class="skill-metrics">
            "references " {card.refs} " · scripts " {card.scripts} " · SKILL.md body "
            {card.body_words} " words"
        </p>
    }
}

/// One skill's census-backed page: provenance, cost itemisation,
/// and the content hash — the frontmatter data of record
/// (DESIGN §3.2) — plus the skill's card.
#[component]
fn SkillPage(entry: &'static SkillEntry) -> impl IntoView {
    let name = entry.name;
    view! {
        <Title text=format!("{name} - Skills Registry - Qompass AI") />
        <section class="page mcp-page">
            <p class="page-bearing">"CHART — THE FLEET / SKILLS REGISTRY"</p>
            <h1>{name}</h1>
            <p class="page-lede">{entry.description}</p>
            <figure class="bench mcp-facts">
                <div class="bench-scroll">
                    <table class="bench-table">
                        <tbody>
                            <tr>
                                <td>"Version"</td>
                                <td>{entry.version} " (derived content hash, short form)"</td>
                            </tr>
                            <tr>
                                <td>"Content SHA-256"</td>
                                <td>
                                    <code>{entry.content_sha256}</code>
                                </td>
                            </tr>
                            <tr>
                                <td>"Token cost — SKILL.md body"</td>
                                <td>{entry.token_body}</td>
                            </tr>
                            <tr>
                                <td>"Token cost — references"</td>
                                <td>{entry.token_references}</td>
                            </tr>
                            <tr>
                                <td>"Token cost — total"</td>
                                <td>{entry.token_total}</td>
                            </tr>
                            <tr>
                                <td>"Verification"</td>
                                <td>{entry.status}</td>
                            </tr>
                            {(!entry.issues.is_empty())
                                .then(|| {
                                    view! {
                                        <tr>
                                            <td>"Verification issues"</td>
                                            <td>{entry.issues}</td>
                                        </tr>
                                    }
                                })}
                            {(!entry.origin_lane.is_empty())
                                .then(|| {
                                    view! {
                                        <tr>
                                            <td>"Origin lane"</td>
                                            <td>{entry.origin_lane}</td>
                                        </tr>
                                    }
                                })}
                            {(!entry.evidence_strength.is_empty())
                                .then(|| {
                                    view! {
                                        <tr>
                                            <td>"Evidence — strength"</td>
                                            <td>{entry.evidence_strength}</td>
                                        </tr>
                                    }
                                })}
                            {(!entry.evidence_supporting_families.is_empty())
                                .then(|| {
                                    view! {
                                        <tr>
                                            <td>"Evidence — supporting families"</td>
                                            <td>{entry.evidence_supporting_families}</td>
                                        </tr>
                                    }
                                })}
                            {(!entry.evidence_maturity.is_empty())
                                .then(|| {
                                    view! {
                                        <tr>
                                            <td>"Evidence — maturity"</td>
                                            <td>{entry.evidence_maturity}</td>
                                        </tr>
                                    }
                                })}
                            <tr>
                                <td>"Home"</td>
                                <td>{entry.home} " / " {entry.dir_name}</td>
                            </tr>
                        </tbody>
                    </table>
                </div>
            </figure>
            {(!entry.history.is_empty())
                .then(|| {
                    view! {
                        <h2>"Version history"</h2>
                        <ul>
                            {entry
                                .history
                                .iter()
                                .map(|rec| {
                                    let version = rec.0;
                                    let date = rec.1;
                                    view! {
                                        <li>
                                            <code>{&version[..12]}</code>
                                            " — first carried by the snapshot of "
                                            {date}
                                        </li>
                                    }
                                })
                                .collect_view()}
                        </ul>
                    }
                })}
            {skill_card(name).map(|card| view! { <CardSection card=card /> })}
            <p class="mcp-tools-note">
                "Machine record: "
                <a href=format!("/registry/skills/v1/{name}.json")>
                    {format!("/registry/skills/v1/{name}.json")}
                </a>
                " · the registry serves this card's metadata and provenance; "
                "the skill's body is not published."
            </p>
            <SnapshotNote />
            <p>
                <a href="/solutions/skills">"Back to the Skills Registry"</a>
            </p>
        </section>
    }
}

/// A listed skill the census snapshot has not reached: its card,
/// with the gap stated plainly. No census facts are shown — no
/// content hash, token cost, or census verification exists for
/// it yet, and none is invented.
#[component]
fn CardOnlyPage(card: &'static SkillCard) -> impl IntoView {
    let name = card.name;
    view! {
        <Title text=format!("{name} - Skills Registry - Qompass AI") />
        <section class="page mcp-page">
            <p class="page-bearing">"CHART — THE FLEET / SKILLS REGISTRY"</p>
            <h1>{name}</h1>
            <p class="page-lede">{card.purpose}</p>
            <p>
                "This skill is listed in the registry, but the gunsmith "
                "census snapshot this registry speaks for does not carry "
                "it — the reason is named in the generation report. No "
                "census facts are shown for it — no content hash, token "
                "cost, or census verification exists for it in this "
                "snapshot, and none is invented here. Its card, extracted "
                "from its own SKILL.md, is below."
            </p>
            <CardSection card=card />
            <SnapshotNote />
            <p>
                <a href="/solutions/skills">"Back to the Skills Registry"</a>
            </p>
        </section>
    }
}

/// `/solutions/skills/:name` — the census-backed page for the
/// named skill, its card page if the census has not reached it,
/// or the off-chart page for a name the registry does not carry.
#[component]
pub fn SkillDispatch() -> impl IntoView {
    let params = use_params_map();
    let name = params.with(|map| map.get("name")).unwrap_or_default();
    match (skill_entry(&name), skill_card(&name)) {
        (Some(entry), _) => view! { <SkillPage entry=entry /> }.into_any(),
        (None, Some(card)) => view! { <CardOnlyPage card=card /> }.into_any(),
        (None, None) => view! {
            <section class="page">
                <h1>"Off chart"</h1>
                <p>"That bearing does not exist on this chart."</p>
            </section>
        }
        .into_any(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_entries_are_alphabetical_and_well_formed() {
        assert!(!SKILL_ENTRIES.is_empty());
        for (i, e) in SKILL_ENTRIES.iter().enumerate() {
            if i > 0 {
                assert!(SKILL_ENTRIES[i - 1].name < e.name, "{}", e.name);
            }
            assert_eq!(e.status, "well-formed", "{}", e.name);
            assert_eq!(e.token_total, e.token_body + e.token_references);
            assert_eq!(e.version.len(), 12);
            assert_eq!(e.content_sha256.len(), 64);
            assert!(e.version == &e.content_sha256[..12]);
        }
    }

    #[test]
    fn every_entry_resolves_by_name() {
        for e in SKILL_ENTRIES.iter() {
            assert_eq!(skill_entry(e.name).map(|f| f.dir_name), Some(e.dir_name));
        }
        assert!(skill_entry("no-such-skill").is_none());
    }

    #[test]
    fn card_layer_lists_the_registry_corpus() {
        // The folded card layer's population of record: every
        // in-scope skill in the corpus, generated — the
        // counts are the generator's, checked here so a stale
        // data module fails loudly rather than drifting.
        assert_eq!(SKILL_CARDS.len(), 716);
        assert_eq!(SKILL_CARD_EXCLUDED_COUNT, 105);
        assert_eq!(verified_count(), 166);
        assert_eq!(SKILL_CARDS.len() - verified_count(), 550);
        let categorised: usize = SKILL_CATEGORIES.iter().map(|(key, _)| category_count(key)).sum();
        assert_eq!(categorised, SKILL_CARDS.len());
        for (i, c) in SKILL_CARDS.iter().enumerate() {
            if i > 0 {
                assert!(SKILL_CARDS[i - 1].name < c.name, "{}", c.name);
            }
            assert!(skill_card(c.name).is_some(), "{}", c.name);
        }
    }

    #[test]
    fn census_and_card_layers_reconcile_with_named_gaps() {
        // The two layers joined by name, with every gap named:
        // - the 19 repo:Diver census entries (the Decision 33
        //   registrations, re-registered 2026-12-29) are
        //   census-only by design: their trees are not in the
        //   card layer's corpus, so they carry a census page
        //   and no card;
        // - every other census entry also carries a card;
        // - the listed skills without a census entry are the
        //   90 named in the generation report's reconciliation
        //   (2026-12-30 regeneration): the 89 skills authored
        //   after the census last reached the corpus homes
        //   (35 framework-app + 54 language-programme), plus
        //   dev-slint-tiger-style-apply-tiger-style, excluded
        //   from the census snapshot because its frontmatter
        //   carries no content label under metadata:.
        // The card layer still lists all of them.
        const DIVER19: [&str; 19] = [
            "arch-provision",
            "arch-system-update",
            "aur-malware-scan",
            "hyprland-session",
            "local-frontend-design",
            "local-internal-comms",
            "local-mcp-builder",
            "local-skill-creator",
            "love2d-audio",
            "love2d-basics",
            "love2d-distribute",
            "love2d-graphics",
            "love2d-input",
            "love2d-physics",
            "love2d-platforms",
            "love2d-scaffold",
            "mature-avatar-pipeline",
            "rosenpass-pqc-vpn",
            "sprite-sheet-animator",
        ];
        for e in SKILL_ENTRIES.iter() {
            if DIVER19.contains(&e.name) {
                assert!(skill_card(e.name).is_none(), "{}", e.name);
            } else {
                assert!(skill_card(e.name).is_some(), "{}", e.name);
            }
        }
        let uncensused: Vec<&str> = SKILL_CARDS
            .iter()
            .filter(|c| skill_entry(c.name).is_none())
            .map(|c| c.name)
            .collect();
        assert_eq!(uncensused, [
                "dev-c-cross-build-apps",
                "dev-c-fullstack-build-apps",
                "dev-c-gtk-build-apps",
                "dev-c-ncurses-build-tui-apps",
                "dev-c-redteam-attack-code",
                "dev-c-tdd-drive-development",
                "dev-c-testing-write-tests",
                "dev-cpp-android-ndk-build-apps",
                "dev-cpp-drogon-build-webapps",
                "dev-cpp-fullstack-build-apps",
                "dev-cpp-imgui-build-apps",
                "dev-cpp-qt-build-apps",
                "dev-cpp-redteam-attack-code",
                "dev-cpp-tdd-drive-development",
                "dev-cpp-testing-write-tests",
                "dev-csharp-aspnetcore-build-webapps",
                "dev-csharp-avalonia-build-apps",
                "dev-csharp-blazor-build-webapps",
                "dev-csharp-fullstack-build-apps",
                "dev-csharp-maui-build-apps",
                "dev-csharp-redteam-attack-code",
                "dev-csharp-tdd-drive-development",
                "dev-csharp-testing-write-tests",
                "dev-gdscript-fullstack-build-apps",
                "dev-gdscript-godot-build-apps",
                "dev-gdscript-redteam-attack-games",
                "dev-gdscript-tdd-drive-development",
                "dev-gdscript-testing-write-tests",
                "dev-glsl-fullstack-build-apps",
                "dev-glsl-redteam-attack-shaders",
                "dev-glsl-tdd-drive-development",
                "dev-glsl-testing-write-tests",
                "dev-go-bubbletea-build-tui-apps",
                "dev-go-fullstack-build-apps",
                "dev-go-fyne-build-apps",
                "dev-go-gin-build-webapps",
                "dev-go-redteam-attack-code",
                "dev-go-tdd-drive-development",
                "dev-go-testing-write-tests",
                "dev-go-wails-build-apps",
                "dev-lua-fullstack-build-apps",
                "dev-lua-lapis-build-webapps",
                "dev-lua-love-build-apps",
                "dev-lua-redteam-attack-code",
                "dev-lua-tdd-drive-development",
                "dev-lua-testing-write-tests",
                "dev-nix-cross-packaging",
                "dev-nix-fullstack-build-apps",
                "dev-nix-redteam-attack-code",
                "dev-nix-tdd-drive-development",
                "dev-nix-testing-write-tests",
                "dev-powershell-fullstack-build-apps",
                "dev-powershell-redteam-attack-code",
                "dev-powershell-tdd-drive-development",
                "dev-powershell-testing-write-tests",
                "dev-powershell-winforms-build-apps",
                "dev-python-django-build-webapps",
                "dev-python-fastapi-build-webapps",
                "dev-python-fullstack-build-apps",
                "dev-python-mobile-build-apps",
                "dev-python-pyside-build-apps",
                "dev-python-redteam-attack-code",
                "dev-python-tdd-drive-development",
                "dev-python-testing-write-tests",
                "dev-python-textual-build-tui-apps",
                "dev-rust-dioxus-build-apps",
                "dev-rust-egui-build-apps",
                "dev-rust-fullstack-build-apps",
                "dev-rust-leptos-build-webapps",
                "dev-rust-ratatui-build-tui-apps",
                "dev-rust-redteam-attack-code",
                "dev-rust-tauri-build-apps",
                "dev-slint-tiger-style-apply-tiger-style",
                "dev-sql-fullstack-build-apps",
                "dev-sql-redteam-attack-data",
                "dev-sql-tdd-drive-development",
                "dev-sql-testing-write-tests",
                "dev-typescript-capacitor-build-apps",
                "dev-typescript-electron-build-apps",
                "dev-typescript-fullstack-build-apps",
                "dev-typescript-ink-build-tui-apps",
                "dev-typescript-nextjs-build-webapps",
                "dev-typescript-react-native-build-apps",
                "dev-typescript-redteam-attack-code",
                "dev-typescript-tdd-drive-development",
                "dev-typescript-testing-write-tests",
                "dev-wgsl-fullstack-build-apps",
                "dev-wgsl-redteam-attack-shaders",
                "dev-wgsl-tdd-drive-development",
                "dev-wgsl-testing-write-tests",
            ]);
    }

}
