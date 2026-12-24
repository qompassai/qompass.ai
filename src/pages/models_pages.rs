//! The Model Registry — `/models` and its per-model card pages.
//!
//! The registry of record is `registry/models-registry.json`
//! (format `qompass-model-index/1`); everything on these pages is
//! generated from it by `scripts/generate-model-registry.py` into
//! `model_registry_data`, the same inputs that produce the
//! machine index at `/registry/models/v1/index.json` — so the
//! human pages, the JSON endpoints, and rose's resolution source
//! are one artefact and cannot disagree.
//!
//! Card rendering follows DESIGN §2: identity; provenance (the HF
//! original link; the estate upload link OR the named gap "no
//! estate upload"); papers OR the named gap "no applicable paper
//! of record"; per-file SHA-256 + size with the verification
//! procedure of §2.3; evals — for each test in the card's class
//! table (DESIGN §5 Decision 2) a row carrying the recorded
//! score(s) with provenance, or the literal state UNTESTED where
//! no row exists; deployments listed. Missing optional fields
//! render as named gaps, never absent sections.

use crate::pages::model_registry_data::{
    model_entry, ModelEntry, MODEL_ENTRIES, MODEL_GENERATED_AT, MODEL_SNAPSHOT_ID,
};
use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::hooks::use_params_map;

/// The snapshot line every registry page carries: a reader can
/// always tell which registry state a page speaks for.
#[component]
fn SnapshotNote() -> impl IntoView {
    view! {
        <p class="mcp-tools-note">
            "Registry snapshot " {MODEL_SNAPSHOT_ID} " · generated " {MODEL_GENERATED_AT}
            " · machine index: "
            <a href="/registry/models/v1/index.json">"/registry/models/v1/index.json"</a>
        </p>
    }
}

/// The industry-standard tests a card's eval section is expected
/// to fill, per model class (DESIGN §5 Decision 2, ruled
/// 2026-12-20). A test with no recorded row renders UNTESTED.
fn class_tests(class: &str) -> &'static [&'static str] {
    match class {
        "llm-chat" => &["MMLU", "ARC-Challenge", "HellaSwag", "GSM8K", "IFEval"],
        "llm-reasoning" => &["MMLU", "ARC-Challenge", "HellaSwag", "GSM8K", "MATH", "IFEval"],
        "llm-code" => &["HumanEval", "MBPP", "SWE-bench", "LiveCodeBench"],
        "embedding" => &["MTEB"],
        "tts" => &["Owner ear verdict", "WER"],
        "stt" => &["WER (LibriSpeech test-clean)", "CER (LibriSpeech test-other)"],
        "speech-enhancement" => &["SI-SDR", "PESQ-WB", "STOI"],
        "image-gen" => &["Owner eye verdict", "FID", "CLIPScore"],
        "video-gen" => &["Owner eye verdict", "FVD"],
        "vision" => &["MMMU", "DocVQA"],
        _ => &[],
    }
}

/// The recorded eval rows whose test name carries `test` — the
/// join between the class table and the card's own rows.
fn matching_evals<'a>(entry: &'a ModelEntry, test: &str) -> Vec<&'a crate::pages::model_registry_data::ModelEval> {
    let needle = test.to_lowercase();
    entry.evals.iter().filter(|e| e.test.to_lowercase().contains(&needle)).collect()
}

/// The provenance badge: publisher-stated and estate-run scores
/// never render in the same visual weight (DESIGN §2.5 rule 1).
#[component]
fn ProvenanceBadge(provenance: &'static str) -> impl IntoView {
    let class =
        if provenance == "estate-run" { "model-prov model-prov-estate" } else { "model-prov model-prov-publisher" };
    view! { <span class=class>{provenance}</span> }
}

/// The class-table eval section: one row per test in the card's
/// class table — recorded scores with provenance, date and
/// harness, or the literal state UNTESTED.
#[component]
fn ClassEvalTable(entry: &'static ModelEntry) -> impl IntoView {
    let tests = class_tests(entry.class);
    view! {
        <figure class="bench mcp-facts">
            <div class="bench-scroll">
                <table class="bench-table">
                    <tbody>
                        {tests
                            .iter()
                            .map(|test| {
                                let rows = matching_evals(entry, test);
                                if rows.is_empty() {
                                    view! {
                                        <tr>
                                            <td>{*test}</td>
                                            <td>
                                                <span class="model-untested">"UNTESTED"</span>
                                            </td>
                                        </tr>
                                    }
                                    .into_any()
                                } else {
                                    view! {
                                        <tr>
                                            <td>{*test}</td>
                                            <td>
                                                {rows
                                                    .iter()
                                                    .map(|e| {
                                                        view! {
                                                            <p>
                                                                {e.score} " — " {e.metric} " · "
                                                                <ProvenanceBadge provenance=e.provenance />
                                                                " · " {e.date} " · " {e.harness}
                                                            </p>
                                                        }
                                                    })
                                                    .collect_view()}
                                            </td>
                                        </tr>
                                    }
                                    .into_any()
                                }
                            })
                            .collect_view()}
                    </tbody>
                </table>
            </div>
        </figure>
    }
}

/// Every recorded eval row on the card, in full — the class table
/// above is the comparable view; this is the record itself.
#[component]
fn RecordedEvals(entry: &'static ModelEntry) -> impl IntoView {
    if entry.evals.is_empty() {
        view! {
            <p>
                "No eval rows are recorded for this model. Every test in its class table above "
                "therefore stands " <span class="model-untested">"UNTESTED"</span>
                " — untested is a state, not a blank, and no score is fabricated to fill it."
            </p>
        }
        .into_any()
    } else {
        view! {
            <figure class="bench mcp-facts">
                <div class="bench-scroll">
                    <table class="bench-table">
                        <tbody>
                            {entry
                                .evals
                                .iter()
                                .map(|e| {
                                    view! {
                                        <tr>
                                            <td>{e.test}</td>
                                            <td>
                                                {e.score} " — " {e.metric} <br />
                                                <ProvenanceBadge provenance=e.provenance />
                                                " · " {e.date} <br /> "harness: " {e.harness} <br />
                                                "source: " {e.source} <br /> "conditions: " {e.conditions}
                                            </td>
                                        </tr>
                                    }
                                })
                                .collect_view()}
                        </tbody>
                    </table>
                </div>
            </figure>
        }
        .into_any()
    }
}

/// One card on the index.
#[component]
fn ModelCardView(entry: &'static ModelEntry) -> impl IntoView {
    let name = entry.name;
    view! {
        <article class="skill-card">
            <header class="skill-card-head">
                <div class="skill-headings">
                    <h3>{entry.display_name}</h3>
                    <p class="skill-name">
                        <a href=format!("/models/{name}/")>{name}</a>
                    </p>
                </div>
                <span class="skill-cat">{entry.class}</span>
            </header>
            <p class="skill-purpose">
                {entry.id} " · " {entry.family} " · " {entry.architecture}
            </p>
            <p class="skill-metrics">
                "resolution: " {entry.resolution_kind}
                {(!entry.resolution_repo.is_empty())
                    .then(|| format!(" ({})", entry.resolution_repo))}
                " · " {entry.deployments.len()} " deployments · " {entry.evals.len()}
                " eval rows recorded"
            </p>
        </article>
    }
}

/// The models index — `/models`: every card in the registry.
#[component]
pub fn ModelsIndex() -> impl IntoView {
    let total = MODEL_ENTRIES.len();
    view! {
        <Title text="Model Registry - Qompass AI" />
        <section class="page">
            <p class="page-bearing">"CHART — THE FLEET, BY MODEL"</p>
            <h1>"Model Registry"</h1>
            <p class="page-lede">
                "Every model the estate runs, as a catalogue of record: provenance, the "
                "artefacts the card vouches for (with the digests a download is verified "
                "against), the papers of record, and how each model scores — as its "
                "publisher states, as the estate has run it, or honestly "
                <span class="model-untested">"UNTESTED"</span>
                ". No model weights are stored on this site; cards carry information and "
                "verifiable download links to Hugging Face only. Rose resolves a bare "
                "model name through this registry's machine index: the estate upload "
                "wins where one exists, else the original — computed at generation time, "
                "never chosen by the consumer."
            </p>
            <SnapshotNote />
            <p>{total} " models of record."</p>
            <div class="skill-grid">
                {MODEL_ENTRIES.iter().map(|e| view! { <ModelCardView entry=e /> }).collect_view()}
            </div>
        </section>
    }
}

/// One model's card page: `/models/<name>`.
#[component]
fn ModelPage(entry: &'static ModelEntry) -> impl IntoView {
    let name = entry.name;
    view! {
        <Title text=format!("{name} - Model Registry - Qompass AI") />
        <section class="page mcp-page">
            <p class="page-bearing">"CHART — THE FLEET / MODEL REGISTRY"</p>
            <h1>{name}</h1>
            <p class="page-lede">{entry.display_name}</p>

            <h2>"Identity"</h2>
            <figure class="bench mcp-facts">
                <div class="bench-scroll">
                    <table class="bench-table">
                        <tbody>
                            <tr>
                                <td>"Registry ID"</td>
                                <td>{entry.id}</td>
                            </tr>
                            <tr>
                                <td>"Family / class"</td>
                                <td>{entry.family} " / " {entry.class}</td>
                            </tr>
                            <tr>
                                <td>"Architecture"</td>
                                <td>{entry.architecture}</td>
                            </tr>
                            <tr>
                                <td>"Parameters"</td>
                                <td>
                                    {entry.parameters_total_b} " B total"
                                    {(!entry.parameters_active_b.is_empty())
                                        .then(|| format!(" · {} B active", entry.parameters_active_b))}
                                </td>
                            </tr>
                            <tr>
                                <td>"Context length"</td>
                                <td>
                                    {if entry.context_length.is_empty() {
                                        "not recorded".to_string()
                                    } else {
                                        entry.context_length.to_string()
                                    }}
                                </td>
                            </tr>
                            <tr>
                                <td>"Modalities"</td>
                                <td>{entry.modalities_in} " → " {entry.modalities_out}</td>
                            </tr>
                            {(!entry.previous_names.is_empty())
                                .then(|| {
                                    view! {
                                        <tr>
                                            <td>"Previous names"</td>
                                            <td>{entry.previous_names}</td>
                                        </tr>
                                    }
                                })}
                        </tbody>
                    </table>
                </div>
            </figure>

            <h2>"Provenance"</h2>
            <figure class="bench mcp-facts">
                <div class="bench-scroll">
                    <table class="bench-table">
                        <tbody>
                            <tr>
                                <td>"Originator"</td>
                                <td>{entry.originator}</td>
                            </tr>
                            <tr>
                                <td>"Original (Hugging Face)"</td>
                                <td>
                                    {if entry.hf_original_url.is_empty() {
                                        view! {
                                            <span>"no HF original of record"</span>
                                        }
                                            .into_any()
                                    } else {
                                        view! {
                                            <span>
                                                <a href=entry.hf_original_url>{entry.hf_original_repo}</a>
                                                " @ " <code>{entry.hf_original_revision}</code>
                                            </span>
                                        }
                                            .into_any()
                                    }}
                                </td>
                            </tr>
                            <tr>
                                <td>"Estate upload (Hugging Face)"</td>
                                <td>
                                    {if entry.hf_estate_url.is_empty() {
                                        view! { <span>"no estate upload"</span> }.into_any()
                                    } else {
                                        view! {
                                            <span>
                                                <a href=entry.hf_estate_url>{entry.hf_estate_repo}</a>
                                                " @ " <code>{entry.hf_estate_revision}</code>
                                            </span>
                                        }
                                            .into_any()
                                    }}
                                </td>
                            </tr>
                            <tr>
                                <td>"Licence"</td>
                                <td>{entry.licence}</td>
                            </tr>
                            <tr>
                                <td>"Estate intake"</td>
                                <td>
                                    {if entry.intake_verdict.is_empty() {
                                        "no intake record of record".to_string()
                                    } else {
                                        format!(
                                            "{} · {} · {} — {}",
                                            entry.intake_verdict,
                                            entry.intake_date,
                                            entry.intake_record,
                                            entry.intake_note,
                                        )
                                    }}
                                </td>
                            </tr>
                            <tr>
                                <td>"Resolution source (computed)"</td>
                                <td>
                                    {entry.resolution_kind}
                                    {(!entry.resolution_repo.is_empty())
                                        .then(|| {
                                            format!(
                                                " — {} @ {}",
                                                entry.resolution_repo,
                                                entry.resolution_revision,
                                            )
                                        })}
                                </td>
                            </tr>
                        </tbody>
                    </table>
                </div>
            </figure>

            <h2>"Papers"</h2>
            {if entry.papers.is_empty() {
                view! { <p>"no applicable paper of record"</p> }.into_any()
            } else {
                view! {
                    <ul>
                        {entry
                            .papers
                            .iter()
                            .map(|p| {
                                view! {
                                    <li>
                                        <a href=p.url>{p.title}</a> " — arXiv:" {p.arxiv_id} " (" {p.relation} ")"
                                    </li>
                                }
                            })
                            .collect_view()}
                    </ul>
                }
                    .into_any()
            }}

            <h2>"Artefacts and verifiable downloads"</h2>
            {if entry.quantizations.is_empty() {
                view! {
                    <p>
                        "No artefact rows are vouched for on this card yet — the digests of record "
                        "are owed, and none is invented here."
                    </p>
                }
                    .into_any()
            } else {
                view! {
                    <figure class="bench mcp-facts">
                        <div class="bench-scroll">
                            <table class="bench-table">
                                <tbody>
                                    {entry
                                        .quantizations
                                        .iter()
                                        .map(|f| {
                                            view! {
                                                <tr>
                                                    <td>
                                                        <code>{f.path}</code> " (" {f.format} " " {f.quant} ")"
                                                    </td>
                                                    <td>
                                                        "sha256: " <code>{f.sha256}</code> <br />
                                                        {f.size_bytes} " bytes"
                                                    </td>
                                                </tr>
                                            }
                                        })
                                        .collect_view()}
                                </tbody>
                            </table>
                        </div>
                    </figure>
                }
                    .into_any()
            }}
            <p>
                "How to verify a download: download the file from the linked HF repo at the "
                "pinned revision; run " <code>"sha256sum <file>"</code>
                " (Linux/macOS) or " <code>"Get-FileHash <file>"</code>
                " (Windows); the digest must equal the card's " <code>"sha256"</code>
                " for that file. A mismatch means the download is not the artefact the card "
                "describes — wrong revision, corruption, or substitution."
            </p>

            <h2>"Evals — class table"</h2>
            <p>
                "The industry-standard tests for this model's class. A recorded score carries "
                "its provenance — publisher-stated and estate-run never render in the same "
                "visual weight; a test with no recorded row stands "
                <span class="model-untested">"UNTESTED"</span> "."
            </p>
            <ClassEvalTable entry=entry />
            <h2>"Evals — recorded rows"</h2>
            <RecordedEvals entry=entry />

            <h2>"Deployments"</h2>
            {if entry.deployments.is_empty() {
                view! { <p>"no deployments recorded"</p> }.into_any()
            } else {
                view! {
                    <figure class="bench mcp-facts">
                        <div class="bench-scroll">
                            <table class="bench-table">
                                <tbody>
                                    {entry
                                        .deployments
                                        .iter()
                                        .map(|d| {
                                            view! {
                                                <tr>
                                                    <td>
                                                        <code>{d.rose_name}</code>
                                                    </td>
                                                    <td>{d.role} " · " {d.consumer}</td>
                                                </tr>
                                            }
                                        })
                                        .collect_view()}
                                </tbody>
                            </table>
                        </div>
                    </figure>
                }
                    .into_any()
            }}

            {(!entry.history.is_empty())
                .then(|| {
                    view! {
                        <h2>"Version history"</h2>
                        <ul>
                            {entry
                                .history
                                .iter()
                                .map(|rec| {
                                    view! {
                                        <li>
                                            <code>{rec.0}</code>
                                            " — first carried by the snapshot of " {rec.1}
                                        </li>
                                    }
                                })
                                .collect_view()}
                        </ul>
                    }
                })}

            <p class="mcp-tools-note">
                "Machine record: "
                <a href=format!("/registry/models/v1/{name}.json")>
                    {format!("/registry/models/v1/{name}.json")}
                </a>
                " · this site stores no model weights — information and verifiable "
                "download links to Hugging Face only."
            </p>
            <SnapshotNote />
            <p>
                <a href="/models">"Back to the Model Registry"</a>
            </p>
        </section>
    }
}

/// `/models/:name` — the named model's card page, or the
/// off-chart page for a name the registry does not carry.
#[component]
pub fn ModelDispatch() -> impl IntoView {
    let params = use_params_map();
    let name = params.with(|map| map.get("name")).unwrap_or_default();
    match model_entry(&name) {
        Some(entry) => view! { <ModelPage entry=entry /> }.into_any(),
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
    fn registry_entries_are_well_formed() {
        assert_eq!(MODEL_ENTRIES.len(), 10);
        for (i, e) in MODEL_ENTRIES.iter().enumerate() {
            if i > 0 {
                assert!(MODEL_ENTRIES[i - 1].name < e.name, "{}", e.name);
            }
            assert!(e.id.starts_with("MD-"), "{}", e.name);
            for f in e.quantizations {
                assert_eq!(f.sha256.len(), 64, "{}", e.name);
                assert!(f.size_bytes > 0, "{}", e.name);
            }
        }
    }

    #[test]
    fn every_entry_resolves_by_name() {
        for e in MODEL_ENTRIES.iter() {
            assert_eq!(model_entry(e.name).map(|f| f.id), Some(e.id));
        }
        assert!(model_entry("no-such-model").is_none());
    }

    #[test]
    fn resolution_rule_holds_in_the_generated_data() {
        // DESIGN §3.2 rule 3: estate upload wins, else original.
        let bonsai = model_entry("ternary-bonsai-2.5-27b").unwrap();
        assert_eq!(bonsai.resolution_kind, "estate-upload");
        assert_eq!(bonsai.resolution_repo, "NTRanch/Ternary-Bonsai-2.5-27B-GGUF");
        // devstral-24b was the "original" exemplar until 2026-12-24, when
        // the Owner ruled the five unvouched entries estate-uploaded; it is
        // an estate-upload exemplar now, and qwen3-8b (data-cures lane,
        // pinned to the publisher's own GGUF repo) carries "original".
        let devstral = model_entry("devstral-24b").unwrap();
        assert_eq!(devstral.resolution_kind, "estate-upload");
        assert_eq!(devstral.resolution_repo, "NTRanch/Devstral-Small-2505-GGUF");
        let qwen3_8b = model_entry("qwen3-8b").unwrap();
        assert_eq!(qwen3_8b.resolution_kind, "original");
        let dfn = model_entry("deepfilternet3").unwrap();
        assert_eq!(dfn.resolution_kind, "none");
    }

    #[test]
    fn class_tables_cover_every_seeded_class() {
        for e in MODEL_ENTRIES.iter() {
            assert!(!class_tests(e.class).is_empty(), "{} ({})", e.name, e.class);
        }
    }
}
