//! Class index pages — `/solutions/apps`, `/solutions/mcp-servers`,
//! `/solutions/packages`.
//!
//! The three classes the main nav's Solutions dropdown differentiates.
//! Each page lists its class alphabetically, in the /solutions entry
//! idiom: mark, name, blurb, the version linked to its
//! release, and the way through to the solution's own page and source.
use crate::pages::compass_services::{solutions_of_class, version_link, Class, Solution};
use leptos::prelude::*;
use leptos_meta::Title;

/// One class entry, in the fleet's article shape.
#[component]
fn ClassEntry(solution: &'static Solution) -> impl IntoView {
    let source_label = if solution.href.starts_with("https://luarocks.org/") {
        "Module on LuaRocks"
    } else if solution.href.starts_with("/solutions/") {
        "On this site"
    } else {
        "Source on GitHub"
    };
    view! {
        <article class="entry">
            {solution
                .mark()
                .map(|mark| view! { <img class="project-mark" src=mark alt=solution.name /> })}
            <h2>
                <a href=format!("/solutions/{}", solution.slug)>{solution.name}</a>
            </h2>
            {(!solution.blurb.is_empty()).then(|| view! { <p>{solution.blurb}</p> })}
            <p class="study-meta">
                {solution
                    .version
                    .is_some()
                    .then(|| view! { <span>"Version " {version_link(solution)}</span> })}
                <a href=solution.href>{source_label}</a>
                {solution
                    .crate_href()
                    .map(|href| view! { <a href=href>"crates.io"</a> })}
                {solution
                    .registry_href()
                    .map(|href| view! { <a href=href>"MCP Registry"</a> })}
            </p>
        </article>
    }
}

/// One class index page.
#[component]
fn ClassPage(class: Class, bearing: &'static str, lede: &'static str) -> impl IntoView {
    view! {
        <Title text=format!("{} - Qompass AI", class.label()) />
        <section class="page">
            <p class="page-bearing">{bearing}</p>
            <h1>{class.label()}</h1>
            <p class="page-lede">{lede}</p>
            <div class="entry-list">
                {solutions_of_class(class)
                    .into_iter()
                    .map(|s| view! { <ClassEntry solution=s /> })
                    .collect_view()}
            </div>
        </section>
    }
}

/// `/solutions/apps` — the applications.
#[component]
pub fn AppsPage() -> impl IntoView {
    view! {
        <ClassPage
            class=Class::App
            bearing="CHART — THE FLEET, BY CLASS"
            lede="The applications: servers, tools, and programs you run. Each one links to its own page — how it works, its configuration, and its controls."
        />
    }
}

/// `/solutions/mcp-servers` — the MCP Registry: the estate's MCP
/// catalogue of record, presented as a registry rather than a
/// hand-maintained server list. The member set below is the
/// MCP-class solutions; the registry's full member table — every
/// server, with the standing and drift the census found, displayed
/// as found — is the roster at /solutions/mcp, and each member's
/// page carries its registry entry (registry tranche T1 re-sources
/// both from the census snapshot; the hand-maintained roster
/// constant is retired as a data source).
#[component]
pub fn McpServersPage() -> impl IntoView {
    view! {
        <Title text="MCP Registry - Qompass AI" />
        <section class="page">
            <p class="page-bearing">"CHART — THE FLEET, BY PROTOCOL"</p>
            <h1>"MCP Registry"</h1>
            <p class="page-lede">
                "The Qompass MCP Registry: the catalogue of record for the estate's "
                "Model Context Protocol servers, generated from the fleet census — "
                "not a hand-maintained list. Where a member's published build and "
                "its current build disagree, the registry shows the disagreement: "
                "drift is displayed, never smoothed over. The full member table — "
                "twenty-six servers, with standings — is at "
                <a href="/solutions/mcp">"/solutions/mcp"</a>
                ", and the machine-readable registry is served as static documents "
                "under "
                <a href="/registry/v0.1/servers/index.json">"/registry/v0.1/servers"</a>
                ", in the official Registry's v0.1 shape. The fleet migrated to "
                "rmcp, modern-era only, in October 2026."
            </p>
            <div class="entry-list">
                {solutions_of_class(Class::Mcp)
                    .into_iter()
                    .map(|s| view! { <ClassEntry solution=s /> })
                    .collect_view()}
            </div>
        </section>
    }
}

/// `/solutions/packages` — the packages (LuaRocks).
#[component]
pub fn PackagesPage() -> impl IntoView {
    view! {
        <ClassPage
            class=Class::Package
            bearing="CHART — THE FLEET, BY CLASS"
            lede="The packages: LuaRocks modules published under phaedrusflow — the Diver ecosystem in installable pieces, plus the blaze.nvim module. Every version below is the published rock."
        />
    }
}
