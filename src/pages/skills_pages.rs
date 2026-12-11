//! The Skills Registry — `/solutions/skills` and one page per
//! skill at `/solutions/skills/<name>` (registry tranche T2's site
//! half; DESIGN §3.2).
//!
//! The registry is a catalogue of record for the estate's skills:
//! card metadata only — name, description, provenance, token cost,
//! verification status, and the derived content hash that is the
//! skill's version. Skill bodies are never republished here; the
//! registry serves discovery, not the corpus. Data is generated
//! from the census snapshot (`skill_registry_data`, by
//! `scripts/generate-skill-registry.py`); the scope filter —
//! SFW-labelled skills only — is applied at generation, and the
//! exclusions are named in the generation report.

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

/// The skills index — `/solutions/skills`: every registered skill,
/// with the reading rules stated once. The prerenderer scrapes
/// this page's table for the per-skill routes.
#[component]
pub fn SkillsIndex() -> impl IntoView {
    view! {
        <Title text="Skills Registry - Qompass AI" />
        <section class="page">
            <p class="page-bearing">"CHART — THE FLEET, BY CRAFT"</p>
            <h1>"Skills Registry"</h1>
            <p class="page-lede">
                "Every skill in the estate's SFW scope, as a catalogue of record: "
                "what each skill is for, what it costs to load, and whether its "
                "card verifies. The registry is generated from a census of the "
                "skill trees — it publishes card metadata only, never a skill's "
                "body. A skill's version is its content hash: a content change "
                "is a version change, mechanically, and the hash on the card is "
                "the hash of the tree it names. Skills outside the SFW scope do "
                "not enter this registry; the filter is applied at generation "
                "and every exclusion is named in the generation report ("
                {SKILL_EXCLUDED_COUNT} " directories excluded in this snapshot)."
            </p>
            <figure class="bench mcp-bench">
                <figcaption class="bench-title">
                    "Skills — the estate, with cost and verification"
                </figcaption>
                <div class="bench-scroll">
                    <table class="bench-table">
                        <thead>
                            <tr>
                                <th>"Skill"</th>
                                <th>"Description"</th>
                                <th>"Token cost"</th>
                                <th>"Verification"</th>
                            </tr>
                        </thead>
                        <tbody>
                            {SKILL_ENTRIES
                                .iter()
                                .map(|e| {
                                    view! {
                                        <tr>
                                            <td>
                                                <a href=format!("/solutions/skills/{}", e.name)>
                                                    {e.name}
                                                </a>
                                            </td>
                                            <td>{e.description}</td>
                                            <td>{e.token_total}</td>
                                            <td>{e.status}</td>
                                        </tr>
                                    }
                                })
                                .collect_view()}
                        </tbody>
                    </table>
                </div>
                <figcaption class="bench-note">
                    "Token cost is the estate counter (ceil(chars/4)) over the skill's "
                    "SKILL.md body plus its references inventory — what loading the "
                    "skill costs a session. Verification is gunsmith's skill_verify "
                    "verdict from the census export this registry is generated "
                    "from; a skill whose card does not verify is withheld from "
                    "the registry and named in the generation report."
                </figcaption>
            </figure>
            <SnapshotNote />
            <p>
                "Each skill's name links to its card: its provenance, the "
                "itemised token cost, and its full content hash."
            </p>
        </section>
    }
}

/// One skill's card: provenance, cost itemisation, and the content
/// hash — the frontmatter data, never the body (DESIGN §3.2).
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

/// `/solutions/skills/:name` — the card for the named skill, or the
/// off-chart page for a name the registry does not carry.
#[component]
pub fn SkillDispatch() -> impl IntoView {
    let params = use_params_map();
    let name = params.with(|map| map.get("name")).unwrap_or_default();
    match skill_entry(&name) {
        Some(entry) => view! { <SkillPage entry=entry /> }.into_any(),
        None => view! {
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
}
