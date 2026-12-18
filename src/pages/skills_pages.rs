//! The Skills Registry — `/solutions/skills`, its category pages and
//! one page per skill.
//!
//! Three generated data layers, joined by name:
//!
//! - `skill_registry_data`: facts of record from the gunsmith census
//!   snapshot (name, description, token cost, verdict, tree hash);
//! - `skill_card_data`: prose taken from each skill's own SKILL.md;
//! - `skill_profile_data`: categories, steps, audit facts and demo.
//!
//! The generator refuses to write them unless all three cover exactly
//! the same skills. The index is fully server-rendered;
//! `public/js/skills-search.js` only filters the rendered cards.

use crate::pages::skill_card_data::{category_count, skill_card, SkillCard, SKILL_CARDS};
use crate::pages::skill_profile_data::{
    skill_profile, Adapt, Demo, Evidence, SkillProfile, Source, SKILL_CATEGORIES, SKILL_PROFILES,
};
use crate::pages::skill_registry_data::{
    skill_entry, SkillEntry, SKILL_EXCLUDED_COUNT, SKILL_GENERATED_AT, SKILL_SNAPSHOT_ID,
};
use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::hooks::use_params_map;

/// The snapshot line every registry page carries (DESIGN §3.2): a
/// reader can always tell which census a page speaks for.
#[component]
fn SnapshotNote() -> impl IntoView {
    view! {
        <p class="mcp-tools-note skill-snapshot">
            "Registry snapshot " {SKILL_SNAPSHOT_ID} " · generated " {SKILL_GENERATED_AT}
            " · machine index: "
            <a href="/registry/skills/v1/index.json">"/registry/skills/v1/index.json"</a>
        </p>
    }
}

/// The motion a category's drawing uses (the `motif-*` CSS classes).
fn motif_kind(category: &str) -> &'static str {
    match category {
        "tiger-style-languages" | "code-frameworks" => "lang",
        "animation-grammar" | "animation-production" | "ui-motion" => "anim",
        "character-art-rigging" | "mesh-3d-pipeline" => "char",
        "game-engines-makers" | "game-titles" | "studio-pipeline" => "game",
        "mcp-fleet" | "agent-ops" | "diver-nvim" => "mcp",
        "fathom-re" => "re",
        "media-generation" => "media",
        "measurement-gates" | "security-crypto" => "verify",
        "publishing-release" | "systems-admin" | "firebase-platform" | "salesforce" => "eng",
        _ => "research",
    }
}

/// The animated motif for one category: a small SVG vignette of what
/// the category's skills do. Motion lives in CSS; the per-skill
/// `delay` (a generated hash of the slug) desynchronises neighbours.
#[component]
fn SkillMotif(category: &'static str, delay: &'static str) -> impl IntoView {
    let style = format!("--motif-delay:{delay}");
    let kind = motif_kind(category);
    let inner = match kind {
        "lang" => view! {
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
            class=format!("skill-motif motif-{kind}")
            viewBox="0 0 48 36"
            style=style
            aria-hidden="true"
        >
            {inner}
        </svg>
    }
}

fn category_name(key: &str) -> &'static str {
    SKILL_CATEGORIES.iter().find(|c| c.0 == key).map_or("", |c| c.1)
}

fn category_href(key: &str) -> String {
    format!("/solutions/skills/category/{key}")
}

fn reviewed_count() -> usize {
    SKILL_PROFILES.iter().filter(|p| p.review.is_some()).count()
}

fn demo_count() -> usize {
    SKILL_PROFILES.iter().filter(|p| p.demo.is_some()).count()
}

/// Audit status and demo, readable at a glance on every card.
#[component]
fn StatusLine(profile: &'static SkillProfile) -> impl IntoView {
    view! {
        <p class="skill-eval">
            {profile.review.map_or_else(
                || view! { <span class="eval-badge eval-none">"Unaudited"</span> }.into_any(),
                |r| view! { <span class="eval-badge eval-ok">"Reviewed " {r.date}</span> }.into_any(),
            )}
            <span class="eval-detail">{if profile.demo.is_some() { "Has a demo" } else { "No demo" }}</span>
        </p>
    }
}

/// The method, outputs and guardrails taken from the skill's own
/// SKILL.md by the generator.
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
        </dl>
    }
}

/// One card on the index or on a category page.
#[component]
fn SkillCardView(card: &'static SkillCard) -> impl IntoView {
    let entry = skill_entry(card.name);
    let profile = skill_profile(card.name);
    let cats = profile.map_or_else(String::new, |p| {
        std::iter::once(p.category).chain(p.secondary.iter().copied()).collect::<Vec<_>>().join(" ")
    });
    let audit = if profile.is_some_and(|p| p.review.is_some()) { "reviewed" } else { "unaudited" };
    let demo = if profile.is_some_and(|p| p.demo.is_some()) { "yes" } else { "no" };
    view! {
        <article class="skill-card" data-cat=cats data-audit=audit data-demo=demo data-search=card.search>
            <header class="skill-card-head">
                <SkillMotif category=card.category delay=card.delay />
                <div class="skill-headings">
                    <h3>{card.title}</h3>
                    <p class="skill-name">
                        <a href=format!("/solutions/skills/{}", card.name)>{card.name}</a>
                    </p>
                </div>
                <a class="skill-cat" href=category_href(card.category)>
                    {card.category_name}
                </a>
            </header>
            <p class="skill-purpose">{card.purpose}</p>
            <footer class="skill-card-foot">
                {profile.map(|p| view! { <StatusLine profile=p /> })}
                {entry
                    .map(|e| {
                        view! {
                            <p class="skill-metrics">
                                {e.token_total} " tokens · " {e.status} " · version " {e.version}
                            </p>
                        }
                    })}
            </footer>
        </article>
    }
}

/// The skills index — `/solutions/skills`. The prerenderer reads this
/// page's links for the per-skill and per-category routes.
#[component]
pub fn SkillsIndex() -> impl IntoView {
    let total = SKILL_CARDS.len();
    let reviewed = reviewed_count();
    let demos = demo_count();
    view! {
        <Title text="Skills Registry - Qompass AI" />
        <section class="page">
            <p class="page-bearing">"CHART — THE FLEET, BY CRAFT"</p>
            <h1>"Skills Registry"</h1>
            <p class="page-lede">
                "A skill is a written method an AI agent can follow. This registry lists "
                {total} " of them. Each has its own page showing what it does, when to use it, "
                "what it can touch on your machine, and whether anyone has reviewed it."
            </p>
            <div class="prose">
                <p>
                    "Every page is generated from the skill's own files, so it can't drift from "
                    "what the skill says. A skill's version is a hash of its contents, so any "
                    "change is a new version."
                </p>
                <p>
                    {reviewed} " of " {total} " skills have a recorded review of their current text. "
                    "The rest say " <em>"unaudited"</em>
                    ". All of them passed an automated format check, which says nothing about "
                    "whether a skill is safe or works well. " {demos}
                    " have a recorded demo, and the rest say why not. " {SKILL_EXCLUDED_COUNT}
                    " skills fall outside this registry's scope and are not listed."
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
                <div class="reg-chips" role="group" aria-label="Filter by audit status or demo">
                    <button type="button" class="reg-chip" data-flag="audit:reviewed" aria-pressed="false">
                        "Reviewed " <span class="reg-chip-count">{reviewed}</span>
                    </button>
                    <button type="button" class="reg-chip" data-flag="audit:unaudited" aria-pressed="false">
                        "Unaudited " <span class="reg-chip-count">{total - reviewed}</span>
                    </button>
                    <button type="button" class="reg-chip" data-flag="demo:yes" aria-pressed="false">
                        "Has a demo " <span class="reg-chip-count">{demos}</span>
                    </button>
                </div>
                <div class="reg-chips" role="group" aria-label="Filter by category">
                    <button type="button" class="reg-chip is-active" data-cat="" aria-pressed="true">
                        "All categories"
                    </button>
                    {SKILL_CATEGORIES
                        .iter()
                        .filter(|(key, _, _)| category_count(key) > 0)
                        .map(|(key, name, _)| {
                            view! {
                                <button type="button" class="reg-chip" data-cat=*key aria-pressed="false">
                                    {*name}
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
                .filter(|(key, _, _)| category_count(key) > 0)
                .map(|(key, name, _)| {
                    let cards = SKILL_CARDS
                        .iter()
                        .filter(|c| c.category == *key)
                        .map(|c| view! { <SkillCardView card=c /> })
                        .collect_view();
                    view! {
                        <section class="reg-group" data-group=*key>
                            <h2 class="reg-group-title">
                                <a href=category_href(key)>{*name}</a>
                                <span class="reg-group-count">{category_count(key)}</span>
                            </h2>
                            <div class="skill-grid">{cards}</div>
                        </section>
                    }
                })
                .collect_view()}
        </section>
    }
}

/// `/solutions/skills/category/:key` — the members of one category:
/// those it is the main category of, then those it also applies to.
#[component]
pub fn SkillCategoryPage() -> impl IntoView {
    let params = use_params_map();
    let key = params.with(|map| map.get("key")).unwrap_or_default();
    let Some((key, name, description)) = SKILL_CATEGORIES.iter().find(|c| c.0 == key) else {
        return view! { <OffChart /> }.into_any();
    };
    let cards = |secondary: bool| {
        SKILL_PROFILES
            .iter()
            .filter(|p| if secondary { p.secondary.contains(key) } else { p.category == *key })
            .filter_map(|p| skill_card(p.name))
            .collect::<Vec<_>>()
    };
    let (main, also) = (cards(false), cards(true));
    view! {
        <Title text=format!("{name} - Skills Registry - Qompass AI") />
        <section class="page">
            <p class="page-bearing">"CHART — THE FLEET / SKILLS REGISTRY"</p>
            <h1>{*name}</h1>
            <p class="page-lede">{*description}</p>
            {(!main.is_empty())
                .then(|| {
                    view! {
                        <section class="reg-group">
                            <h2 class="reg-group-title">
                                "Skills" <span class="reg-group-count">{main.len()}</span>
                            </h2>
                            <div class="skill-grid">
                                {main.iter().map(|c| view! { <SkillCardView card=c /> }).collect_view()}
                            </div>
                        </section>
                    }
                })}
            {(!also.is_empty())
                .then(|| {
                    view! {
                        <section class="reg-group">
                            <h2 class="reg-group-title">
                                "Also relevant" <span class="reg-group-count">{also.len()}</span>
                            </h2>
                            <div class="skill-grid">
                                {also.iter().map(|c| view! { <SkillCardView card=c /> }).collect_view()}
                            </div>
                        </section>
                    }
                })}
            <SnapshotNote />
            <p>
                <a href="/solutions/skills">"Back to the Skills Registry"</a>
            </p>
        </section>
    }
    .into_any()
}

/// The recording, loaded only when it is opened, or the reason there
/// is none.
#[component]
fn DemoSection(profile: &'static SkillProfile) -> impl IntoView {
    let recorded = |d: Demo| {
        view! {
            <figure class="skill-demo">
                <details>
                    <summary>
                        <img
                            class="skill-demo-poster"
                            src=format!("/registry/skills/demos/{}", d.poster)
                            alt="The last frame of the recording"
                            width="960"
                            height="600"
                            loading="lazy"
                        />
                        <span>"Play the recording (" {d.bytes.div_ceil(1024)} " KB)"</span>
                    </summary>
                    <img
                        src=format!("/registry/skills/demos/{}", d.file)
                        alt=format!("Terminal recording. {}", d.caption)
                        width="960"
                        height="600"
                        loading="lazy"
                    />
                </details>
                <figcaption>
                    {d.caption} " Recorded " {d.recorded} " in a sandbox with no account signed in."
                </figcaption>
            </figure>
        }
    };
    view! {
        <h2 id="demo">"Demo"</h2>
        {profile
            .demo
            .map_or_else(
                || {
                    view! {
                        <p class="skill-no-demo">
                            "There is no recording for this skill. " {profile.demo_reason}
                            {(!profile.steps.is_empty())
                                .then_some(" The instructions above are the written walkthrough.")}
                        </p>
                    }
                        .into_any()
                },
                |d| recorded(d).into_any(),
            )}
    }
}

/// One safety flag: the line that set it off, or a plain "not found".
#[component]
fn FlagRow(label: &'static str, flag: Option<Evidence>) -> impl IntoView {
    view! {
        <tr>
            <td>{label}</td>
            <td>
                {flag
                    .map_or_else(
                        || view! { "Not found" }.into_any(),
                        |e| {
                            view! {
                                "Found, " {e.count} {if e.count == 1 { " line" } else { " lines" }} ". "
                                {e.at} ": " <code>{e.text}</code>
                            }
                                .into_any()
                        },
                    )}
            </td>
        </tr>
    }
}

fn or_unstated(s: &'static str) -> &'static str {
    if s.is_empty() {
        "Not stated in the skill"
    } else {
        s
    }
}

#[component]
fn SourceRows(source: Source) -> impl IntoView {
    view! {
        <tr>
            <td>"Author"</td>
            <td>{or_unstated(source.author)}</td>
        </tr>
        <tr>
            <td>"Projects it cites"</td>
            <td>
                {if source.upstream.is_empty() { "None".to_string() } else { source.upstream.join(", ") }}
            </td>
        </tr>
        <tr>
            <td>"How it was adapted"</td>
            <td>{or_unstated(source.basis)}</td>
        </tr>
        <tr>
            <td>"Licence"</td>
            <td>{or_unstated(source.licence)}</td>
        </tr>
        <tr>
            <td>"SKILL.md SHA-256"</td>
            <td>
                <code>{source.skill_md_sha256}</code>
            </td>
        </tr>
        <FlagRow label="Uses the network" flag=source.flags.network />
        <FlagRow label="Runs commands" flag=source.flags.shell />
        <FlagRow label="Mentions credentials" flag=source.flags.credentials />
        <FlagRow label="Installs software" flag=source.flags.installs />
    }
}

/// The pinned shell the skill runs in, and whether it was checked.
#[component]
fn EnvironmentSection(rows: &'static [(&'static str, &'static str)]) -> impl IntoView {
    view! {
        <h2 id="environment">"Environment"</h2>
        <figure class="bench mcp-facts">
            <div class="bench-scroll">
                <table class="bench-table skill-audit">
                    <tbody>
                        {rows
                            .iter()
                            .map(|&(label, value)| {
                                view! {
                                    <tr>
                                        <td>{label}</td>
                                        <td>{value}</td>
                                    </tr>
                                }
                            })
                            .collect_view()}
                    </tbody>
                </table>
            </div>
        </figure>
    }
}

/// Where the skill came from, what was checked, and what was not.
#[component]
fn AuditSection(entry: &'static SkillEntry, profile: &'static SkillProfile) -> impl IntoView {
    let adapt = |a: Adapt| {
        let failed = if a.failed.is_empty() { String::new() } else { format!(" Failed: {}.", a.failed.join(", ")) };
        format!("{} passed, {} failed, {} could not be judged.{failed}", a.pass, a.fail, a.skip)
    };
    view! {
        <h2 id="audit">"Audit"</h2>
        <p>
            {profile
                .review
                .map_or_else(
                    || {
                        "Unaudited. No review of this version is on record. The checks below are automated."
                            .to_string()
                    },
                    |r| format!("Reviewed {}. {}", r.date, r.verdict),
                )}
        </p>
        <figure class="bench mcp-facts">
            <div class="bench-scroll">
                <table class="bench-table skill-audit">
                    <tbody>
                        <tr>
                            <td>"Last reviewed"</td>
                            <td>{profile.review.map_or("Never", |r| r.date)}</td>
                        </tr>
                        <tr>
                            <td>"Format check"</td>
                            <td>{entry.status} ", " {profile.format_checked}</td>
                        </tr>
                        <tr>
                            <td>"Audit of outside sources"</td>
                            <td>{profile.source_audit}</td>
                        </tr>
                        <tr>
                            <td>"Source and licence check"</td>
                            <td>{profile.adapt.map_or_else(|| "Not run".to_string(), adapt)}</td>
                        </tr>
                        {profile
                            .source
                            .map_or_else(
                                || {
                                    view! {
                                        <tr>
                                            <td>"Source, licence, file hash and safety scan"</td>
                                            <td>
                                                "Unaudited. This skill's files are not on the machine the census ran on."
                                            </td>
                                        </tr>
                                    }
                                        .into_any()
                                },
                                |s| view! { <SourceRows source=s /> }.into_any(),
                            )}
                    </tbody>
                </table>
            </div>
        </figure>
        {profile
            .source
            .is_some()
            .then(|| {
                view! {
                    <p class="mcp-tools-note">
                        "The last four rows come from a text search of the skill's SKILL.md and "
                        "scripts, showing the first matching line. \"Not found\" means the search "
                        "matched nothing, which is not proof that the skill is safe."
                    </p>
                }
            })}
    }
}

/// One skill's census-backed page: provenance, cost itemisation,
/// and the content hash — the frontmatter data of record
/// (DESIGN §3.2) — plus the skill's card.
#[component]
fn SkillPage(entry: &'static SkillEntry, card: &'static SkillCard, profile: &'static SkillProfile) -> impl IntoView {
    let name = entry.name;
    let get = format!("curl -fsS https://qompass.ai/registry/skills/v1/{name}.json");
    view! {
        <Title text=format!("{name} - Skills Registry - Qompass AI") />
        <section class="page mcp-page skill-page">
            <p class="page-bearing">"CHART — THE FLEET / SKILLS REGISTRY"</p>
            <h1>{name}</h1>
            <p class="skill-tags">
                {std::iter::once(profile.category)
                    .chain(profile.secondary.iter().copied())
                    .map(|c| {
                        view! {
                            <a class="skill-cat" href=category_href(c)>
                                {category_name(c)}
                            </a>
                        }
                    })
                    .collect_view()}
            </p>
            <p class="page-lede">{card.purpose}</p>
            <StatusLine profile=profile />
            {(entry.dir_name != entry.name)
                .then(|| view! { <p>"Also known as " {entry.dir_name} ", the name in its own files."</p> })}
            <h2>"What it does"</h2>
            <p>{entry.description}</p>
            <h2>"When to use it"</h2>
            <p>{card.use_cases}</p>
            {(!profile.chosen_for.is_empty()).then(|| view! { <p>"Choose it for " {profile.chosen_for} "."</p> })}
            {(!profile.steps.is_empty())
                .then(|| {
                    let items = profile.steps.iter().map(|s| view! { <li>{*s}</li> }).collect_view();
                    view! {
                        <h2 id="steps">"Main instructions"</h2>
                        <p>"Taken from the skill's own text and shortened."</p>
                        {if profile.numbered {
                            view! { <ol class="skill-steps">{items}</ol> }.into_any()
                        } else {
                            view! { <ul class="skill-steps">{items}</ul> }.into_any()
                        }}
                    }
                })}
            <DemoSection profile=profile />
            <EnvironmentSection rows=profile.environment />
            <AuditSection entry=entry profile=profile />
            <h2>"Get the record"</h2>
            <pre class="skill-get">
                <code>{get}</code>
            </pre>
            <p>"This fetches the facts on this page as JSON. The skill's own files are not published."</p>
            <h2>"Facts of record"</h2>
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
                            <tr>
                                <td>"Content label"</td>
                                <td>{entry.content_label}</td>
                            </tr>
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
            <h2>"More from the skill"</h2>
            <CardFields card=card />
            <SnapshotNote />
            <p>
                <a href="/solutions/skills">"Back to the Skills Registry"</a>
            </p>
        </section>
    }
}

#[component]
fn OffChart() -> impl IntoView {
    view! {
        <section class="page">
            <h1>"Off chart"</h1>
            <p>"That bearing does not exist on this chart."</p>
        </section>
    }
}

/// `/solutions/skills/:name` — the named skill's page, or the
/// off-chart page for a name the registry does not carry.
#[component]
pub fn SkillDispatch() -> impl IntoView {
    let params = use_params_map();
    let name = params.with(|map| map.get("name")).unwrap_or_default();
    match (skill_entry(&name), skill_card(&name), skill_profile(&name)) {
        (Some(entry), Some(card), Some(profile)) => {
            view! { <SkillPage entry=entry card=card profile=profile /> }.into_any()
        }
        _ => view! { <OffChart /> }.into_any(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pages::skill_profile_data::DEMO_CAP_BYTES;
    use crate::pages::skill_registry_data::SKILL_ENTRIES;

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
    fn the_three_layers_cover_the_same_skills() {
        let names: Vec<&str> = SKILL_ENTRIES.iter().map(|e| e.name).collect();
        assert_eq!(names, SKILL_CARDS.iter().map(|c| c.name).collect::<Vec<_>>());
        assert_eq!(names, SKILL_PROFILES.iter().map(|p| p.name).collect::<Vec<_>>());
    }

    #[test]
    fn every_skill_has_known_categories() {
        for p in &SKILL_PROFILES {
            assert_eq!(skill_card(p.name).map(|c| c.category), Some(p.category));
            for c in std::iter::once(&p.category).chain(p.secondary) {
                assert!(!category_name(c).is_empty(), "{}: {c}", p.name);
            }
            assert!(!p.secondary.contains(&p.category), "{}", p.name);
        }
        assert_eq!(category_name("no-such-category"), "");
    }

    #[test]
    fn every_skill_has_a_demo_within_the_cap_or_a_reason() {
        for p in &SKILL_PROFILES {
            assert_eq!(p.demo.is_some(), p.demo_reason.is_empty(), "{}", p.name);
            if let Some(d) = p.demo {
                assert!(d.bytes > 0 && d.bytes <= DEMO_CAP_BYTES, "{}", p.name);
            }
        }
    }

    #[test]
    fn unaudited_skills_never_look_reviewed() {
        for p in &SKILL_PROFILES {
            if let Some(r) = p.review {
                assert!(p.source.is_some() && r.date.len() == 10 && !r.verdict.is_empty(), "{}", p.name);
            }
        }
        assert!(reviewed_count() < SKILL_PROFILES.len());
    }
}
