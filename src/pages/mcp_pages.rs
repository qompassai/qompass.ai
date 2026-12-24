//! Per-server pages — `/solutions/mcp/<slug>` — one for every server
//! in the MCP estate table: its standing, the exact client config
//! where a launch command exists, and its tool list.
//!
//! The data mirrors the internal census (`SERVERS.md`, verified
//! 2026-10-20) and the commissioning packages for the servers the
//! census predates (broadside, tackle, atelier). Vongola, restored
//! 2026-10-20, is the exception the other way: the census omitted
//! it when this page was first built (the census has since been
//! corrected), so its launch, tools, and descriptions are read
//! verbatim from the server's own source (crates/vongola-mcp in
//! its repo). A server with no launch command says so in plain
//! words — no invented configs. Tool names are the census lists;
//! descriptions are included only where the census or the
//! commissioning package states them (fathom's full documentation
//! lives in `fathom_doc`). Each page closes with a "Spec
//! compliance" section: the canonical MCP checklist from the
//! 2026-10-20 Inspector sweep, with this server's status per row
//! (data in `compliance_data`, generated from the sweep evidence).
//!
//! The facts table also carries the server's publication links
//! (`MCP_LINKS`, verified firsthand 2026-12-01): version of record,
//! DOI, crates.io package, and the MCP Registry listing with the
//! version the listing actually carries — a missing link renders
//! as its named gap, never a silent omission. Each page carries
//! one concept diagram (batch 7 in `diagrams`), drawn from the
//! same record this file keeps.

use crate::pages::compass_services::{mcp_display_name, McpServer, McpServers, MCP_SERVERS};
use crate::pages::compliance_data::{compliance_for, status_word, ChecklistRow, CHECKLIST_ROWS};
use crate::pages::fathom_doc::FathomDoc;
use crate::pages::mcp_card_data::{mcp_card_data, MCP_CARD_DATA};
use crate::pages::registry_data::{registry_entry, RegistryEntry, REGISTRY_GENERATED_AT, REGISTRY_SNAPSHOT_ID};
use crate::pages::skill_registry_data::{skill_entry, SKILL_SNAPSHOT_ID};
use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::hooks::use_params_map;

/// One tool on a server's page.
pub struct McpTool {
    pub name: &'static str,
    pub desc: &'static str,
}

const fn tool(name: &'static str) -> McpTool {
    McpTool { name, desc: "" }
}

const fn tool_d(name: &'static str, desc: &'static str) -> McpTool {
    McpTool { name, desc }
}

/// The page data for one server: how to launch it (if it can be
/// launched), what its tools are, and the honest standing prose.
pub struct McpDetail {
    pub slug: &'static str,
    pub launch: Option<(&'static str, &'static [&'static str])>,
    pub no_launch: Option<&'static str>,
    pub tools: &'static [McpTool],
    pub tools_note: Option<&'static str>,
    pub note: &'static str,
}

const fn detail(
    slug: &'static str,
    launch: Option<(&'static str, &'static [&'static str])>,
    no_launch: Option<&'static str>,
    tools: &'static [McpTool],
    tools_note: Option<&'static str>,
    note: &'static str,
) -> McpDetail {
    McpDetail { slug, launch, no_launch, tools, tools_note, note }
}

pub const MCP_DETAILS: &[McpDetail] = &[
    detail(
        "atelier",
        None,
        Some(
            "Atelier was folded into Lumen on 2026-10-27, before the standalone server \
             shipped: its image lane lives on as part of lumen 1.0.0. There is no atelier \
             binary and no launch command — this page keeps the design on record.",
        ),
        &[
            tool_d("atelier_status", "Server, active lane profile, backend, and queue state"),
            tool_d("atelier_models", "The admitted model roster for the implemented lanes"),
            tool_d("atelier_txt2img", "Text-to-image through the pinned SDXL workflow (iris)"),
            tool_d("atelier_img2img", "Image-to-image from one admitted source image (iris)"),
        ],
        Some("The S1 tool surface, as designed in the S1 brief. S1 implements the image lane (iris) only; the video lane (vera) and music lane (aria) are S2 and S3."),
        "One Rust MCP server, two config-selected lane profiles: qompass (SFW, Qompass roots) \
         and ntranch (adult work for Strobe, NTRanch roots) — a caller cannot switch profiles \
         per request, and every output is stamped with its profile. ComfyUI runs behind a \
         backend trait, started on demand on the A6000, loopback only, and stopped after the \
         job; atelier never touches rose. S1 acceptance is the Strobe generation test: three \
         catalogued scenes regenerated through atelier_img2img under the ntranch profile. \
         That fold has now happened: the generation module is part of lumen 1.0.0 \
         (2026-10-27), and this page remains as the design record.",
    ),
    detail(
        "bacchetta",
        None,
        Some(
            "Bacchetta runs as a stdio MCP server from its cargo package (bacchetta 0.1.0; the \
             bare bacchetta binary serves MCP over stdio, and bacchetta mdm-serve runs the MDM \
             check-in server). This page does not reproduce a client config it has not \
             verified against the current release; the repo carries the launch.",
        ),
        &[
            tool("bacchetta_device_list"),
            tool("bacchetta_device_get"),
            tool("bacchetta_device_register"),
            tool("bacchetta_device_diagnostics"),
            tool("bacchetta_package_list"),
            tool("bacchetta_package_install"),
            tool("bacchetta_package_update"),
            tool("bacchetta_device_reboot"),
            tool("bacchetta_mdm_enrollment_profile"),
            tool("bacchetta_mdm_queue"),
            tool("bacchetta_mdm_send_push"),
            tool("bacchetta_gate_check"),
        ],
        Some("Twelve tools in six role-shaped groups (inventory, diagnostics, packages, power, mdm, gate), read from the server's own README and catalog (src/catalog.rs), 2026-12-01. Reads are ungated; register and every mutation are operator-gated."),
        "Qompass AI's remote device provisioning server — the boatswain for the \
         household fleet: one surface that inventories devices, collects their \
         diagnostics, and, only ever through an operator-approved gate, installs \
         and updates packages and reboots them, across Android, Windows, and iOS. \
         Every mutation passes through gate::decide, a pure function that checks \
         first that the target device declares the capability the action needs, \
         then that the call carries an operator approval; denials are typed and \
         return before any backend is touched, and bacchetta_gate_check exposes the \
         same verdict without performing the action. iOS is served by a real \
         MDM — check-in endpoint, command queue, SCEP device identity, APNs \
         push. Stage 1's server-side build is landed and gated (STAGE1.md); its \
         completion gate, the two round-trips on a real iPhone, stays open \
         behind the Owner's certificate steps.",
    ),
    detail(
        "blender-gate",
        None,
        Some(
            "Blender-gate runs as a stdio MCP server from its repository, driving a live \
             Blender instance through its add-on over loopback. This page does not \
             reproduce a client config it has not verified against the current \
             release; the repo carries the launch.",
        ),
        &[
            tool("bridge_status"),
            tool("blend_file_summary"),
            tool("list_objects"),
            tool("object_summary"),
            tool("collection_summary"),
            tool("viewport_screenshot"),
            tool("viewport_navigate"),
            tool("render_thumbnail"),
            tool("render_viewport"),
            tool("api_docs_search"),
            tool("session_open"),
            tool("session_close"),
            tool("lock_acquire"),
            tool("lock_release"),
            tool("lock_status"),
            tool("execute_code"),
            tool("blend_open"),
            tool("blend_save"),
            tool("scene_spec_export"),
            tool("scene_spec_apply")
        ],
        Some("The served tool table, read from the server's own src/tools.rs (2026-11-23): read tools, session and lock tools, and the gated execute_code."),
        "A clean-room Rust MCP server for a live Blender instance — the estate's answer \
         to the Blender Lab MCP, with the guard layer designed in rather than wrapped on \
         afterwards: policy, a decide() gate, and audit on the execution path, a \
         single-writer session lock, and lane stamps on every session. The headless \
         batch and census route stays with the estate's other Blender tooling; \
         blender-gate is the live route.",
    ),
    detail(
        "bloch",
        None,
        Some(
            "Bloch runs as a stdio MCP server from its repository (cargo build, then the \
             bloch binary). This page does not reproduce a client config it has not \
             verified against the current release; the repo carries the launch.",
        ),
        &[
            tool("idea_lookup"),
            tool("idea_register"),
            tool("lessons_search"),
            tool("memory_get"),
            tool("memory_promote"),
            tool("memory_propose"),
            tool("memory_search"),
            tool("roadmap_rollup"),
            tool("roadmap_state"),
            tool("tracker_rollup"),
            tool("tracker_state"),
        ],
        Some("The 0.4.0 surface, verified from the migration gate evidence (2026-10-27): tools array 7,589 canonical chars, byte-identical across the rmcp migration."),
        "The estate's learning record: roadmaps with stable IDs, an idea register, and \
         the lesson loop every other server files into — memory_propose is the only write \
         channel (inbox only, fencing- and lease-checked), memory_promote is a gated \
         Owner/Pax act, and lessons carry their lane labels from birth. Bloch is also \
         the fleet's lesson home under the lane law: an unclassified NTRanch-origin \
         lesson defaults to nsfw and never crosses to a Qompass repo on its own.",
    ),
    detail(
        "broadside",
        None,
        Some(
            "Broadside runs as a stdio MCP server from its repository (the 1.0.0 build \
             is on the MCP Registry). This page does not reproduce a client config it \
             has not verified against the current release; the repo carries the launch.",
        ),
        &[
            tool_d("broadside_status", "Site tree state, dist freshness, last deployed hash"),
            tool_d("broadside_live_check", "Fetch the public pages and the published JWKS; compare status and content hashes"),
            tool_d("broadside_build", "Build the site tree into dist, with a build receipt"),
            tool_d("broadside_verify", "The gate battery: tests, data freshness, citation verification, the JWKS against the signed key record"),
            tool_d("broadside_deploy", "Deploy one dist hash, only against a passing verify receipt for that hash"),
        ],
        Some("The tool surface from the broadside program (P1–P3), as designed; this page has not re-verified it tool-by-tool against the 1.0.0 build."),
        "This website's own pipeline as an MCP server: build, verify, and deploy qompass.ai, \
         with an append-only receipt log that vongola reads (vongola stays read-only; broadside \
         holds the deploy key). The design includes a honeypot: canary endpoints and \
         credentials, injection quarantine in the fetch pipeline, and hash-chained evidence \
         packets — and no hack-back. Broadside also carries the estate's JWKS duty: it \
         publishes the Agent Card JWKS at /.well-known/jwks.json in the site dist as a \
         signed-manifest artifact, placed at build from the signed key record, and \
         broadside_verify fails the build if the published document does not match that \
         record — a swapped key file is a failed build, never a quiet edit. Signing itself \
         stays with the Owner's Ed25519 key; its private half never enters broadside or the \
         site host.",
    ),
    detail(
        "buccaneer",
        None,
        Some(
            "Buccaneer is deferred: the tool surface below is source-verified, but no built \
             binary exists yet, so there is nothing to launch. It joins the runnable set when \
             the v1 gate lands.",
        ),
        &[tool("buccaneer_scan_start"), tool("buccaneer_findings_list"), tool("buccaneer_run_record")],
        Some("Source-verified from the server's MCP module; not yet live-probed."),
        "A security-assessment engine: rose-first LLM backend, a deterministic allow/deny gate \
         over declared scope, fathom chaining for evidence, SARIF output, and no telemetry or \
         egress beyond the target and the model. Skill packs declare vulnerability or \
         conformance objectives. Slice 1 is closed out; the Stage 6 decision is pending.",
    ),
    detail(
        "bunker",
        None,
        Some(
            "Bunker's MCP server (Stage C) is under construction; there is no launch command \
             yet. The pilot action is a gated artifact_delete under the signed-authority \
             protocol; the tool names land with the build.",
        ),
        &[],
        None,
        "The executor end of the signed-authority chain: OpenAPPA/flowguard labels decide the \
         flow (a block is final), a human signs one canonical manifest per action, and the \
         executor verifies the signature, checks revocation freshness, consumes the nonce, \
         and re-runs the decision at dispatch time. Consequential actions — delete, publish, \
         send — exist only inside that envelope.",
    ),
    detail(
        "cartone",
        None,
        Some(
            "Cartone runs as a stdio MCP server from its repository (cargo package \
             cartone 0.1.0). This page does not reproduce a client config it has not \
             verified against the current release; the repo carries the launch.",
        ),
        &[
            tool("submit_job"),
            tool("get_job"),
            tool("list_jobs"),
            tool("cancel_job"),
            tool("list_routes"),
            tool("ledger_summary")
        ],
        Some("The served surface, read from the server's catalog table (src/catalog.rs) and dispatch (src/server.rs), 2026-11-23."),
        "The generation broker: clients submit jobs over image, video, and TTS routes; \
         cartone queues them, passes them through its decide() gate, and keeps a \
         per-job cost ledger — ledger_summary is the fleet's spend record for \
         generated media.",
    ),
    detail(
        "eigenstyle",
        None,
        Some(
            "Eigenstyle is distributed as an MCPB bundle through the official MCP Registry \
             (ai.qompass/eigenstyle 0.1.1) rather than as a locally launched binary; no local \
             launch command is published. Install it from the registry record linked above.",
        ),
        &[
            tool("check_draft"),
            tool("get_exemplars"),
            tool("get_profile"),
            tool("ingest_sample"),
            tool("list_corpus"),
            tool("recompute_fingerprint"),
            tool("specs"),
        ],
        Some("Source-verified 2026-10-20; the server is now 1.0.0, landed on GitHub main and published on crates.io as eigenstyle 1.0.0."),
        "Voice and style fingerprinting: an exemplar bank and a measured fingerprint of the \
         owner's writing, checked against drafts before they go out. Published on the MCP \
         Registry as a bundle; the estate's own binary build is deferred.",
    ),
    detail(
        "fathom",
        Some(("/home/phaedrus/.GH/Qompass/fathom/target/release/fathom", &["serve"])),
        None,
        &[],
        None,
        "Reverse engineering as an MCP server: artifact census, native analysis over headless \
         Ghidra, managed and JavaScript analysis, IL2CPP work, and evidence bundles sealed by \
         digest. Fathom's full tool documentation — live, building, and planned — is on this \
         page, below the config.",
    ),
    detail(
        "ghidra-bridge",
        Some(("/usr/bin/bridge-mcp-ghidra", &[])),
        None,
        &[],
        Some(
            "The bridge forwards the GhidraMCP plugin's tool surface — 279 documented tools in \
             the v6.0.0 census — from inside a running Ghidra GUI. The full census is tracked, \
             tool by tool, in fathom's parity documentation.",
        ),
        "An upstream stdio bridge, declared in Diver: it fronts the GhidraMCP plugin's HTTP \
         surface (127.0.0.1:8089) inside a running Ghidra GUI, so it is not launchable \
         headless — the config starts the bridge, and the bridge answers when a Ghidra GUI \
         with the plugin is up. Not a Qompass product; listed because the estate declares and \
         uses it. On record: the bridge itself has no authentication — it inherits the \
         loopback trust of the GUI it fronts.",
    ),
    detail(
        "ghost",
        None,
        Some(
            "Ghost runs as ghostd on the Ghost mail host, serving MCP over stdio with \
             an A2A line channel beside it. This page does not reproduce a client \
             config it has not verified against the host; the repo carries the launch.",
        ),
        &[],
        Some(
            "Twenty-one ghost_* tools in two classes \u{2014} eleven observe, ten action \u{2014} \
             read from the server's own --describe surface (census of record, \
             2026-12-19). Observe tools are read-only; action tools run only behind \
             the guard.",
        ),
        "The control plane for the Ghost host (dovecot / postfix / rspamd): observe \
         freely, act under the guard. Every action-class tool runs only behind a \
         valid operator approval bound to the action's digest, or an in-scope \
         Owner-flipped autonomy window \u{2014} and some actions are never \
         autonomy-eligible in v1. The census card verdict is error: the card \
         carries no invocation facts, so the live surface stands unprobed there.",
    ),
    detail(
        "glass-face",
        None,
        Some(
            "Glass-face is not installed on the census host \u{2014} its install state \
             directory is empty \u{2014} so there is no verified launch to reproduce; the \
             repo carries the install.",
        ),
        &[],
        Some(
            "The surface, per the server's repo: server status, doctor probes, and a \
             runtime render/compute capability report with the per-platform backend \
             matrix \u{2014} MCP (modern era only), A2A, TUI, and GUI faces over one \
             observation core.",
        ),
        "Fleet faces for Qompass AI Glass \u{2014} the hbbs/hbbr rendezvous and relay \
         server: status, doctor probes, and a capability report that says what the \
         runtime can actually render and compute, per platform. Four faces (MCP, \
         A2A, TUI, GUI) read from one observation core, so every face reports the \
         same host.",
    ),
    detail(
        "gunsmith",
        None,
        Some(
            "Gunsmith runs as a stdio MCP server from its cargo package (gunsmith \
             0.5.0). This page does not reproduce a client config it has not \
             verified against the current release; the repo carries the launch.",
        ),
        &[],
        Some(
            "Thirteen tools, per the census: the /opt fleet census, agent-card \
             verification against each server's live tools/list, card regeneration \
             from the live surface, and the skills census. The census card verdict \
             for gunsmith itself: agree.",
        ),
        "The fleet's skill and agent-card manager \u{2014} the server that keeps the \
         fleet's capability manifests truthful: it censuses the /opt fleet, \
         verifies each member's agent card against its live tools/list, \
         regenerates cards from the live surface, and censuses skills. It is \
         also the estate's skills server of record, serving skills over MCP \
         (SEP-2640).",
    ),
    detail(
        "lumen",
        Some(("/home/phaedrus/.GH/Qompass/lumen/target/debug/lumen", &[])),
        None,
        &[
            tool("bevy_discover"),
            tool("sprite_info"),
            tool("style_apply"),
            tool("style_list"),
            tool("validate_atlas"),
            tool("vrm_grade"),
            tool("vrm_inspect"),
        ],
        Some("Live-probed 2026-10-20 against the debug build (7 tools). The server is now 1.0.0 — 15 tools, atelier folded in, rmcp modern-era only; the added image-lane tools are recorded in the repo, and this list is the probed 2026-10-20 surface."),
        "The sprite-to-3D character factory: ingest a 2D sprite, lock the character's \
         identity, project it onto the canonical rigged base with a blendshape expression \
         set, edit body and appearance parametrically, and export glTF/GLB to Blender, \
         Unity, Unreal, and Godot. Fathom chains into lumen (apply_style_via_lumen). Launch \
         quirk: no subcommand starts the MCP stdio server; subcommands are the pipeline CLI.",
    ),
    detail(
        "lupin",
        Some(("/home/hatch/workspace/revenue-alignment-20261019/server/target/release/lupin", &[])),
        None,
        &[
            tool("opportunity_list"),
            tool("opportunity_get"),
            tool("opportunity_submit"),
            tool("capability_list"),
            tool("capability_match"),
            tool("pipeline_summary"),
        ],
        Some("Live-probed 2026-10-20."),
        "Revenue alignment: a scanned opportunity pipeline (scan, align, validate, refine, \
         queue) with the Qompass (SFW) and NTRanch lanes hard-separated server-side — only \
         the operator changes a lane. Phaedrus files research findings into lupin as drafts.",
    ),
    detail(
        "maglia",
        None,
        Some(
            "There is no MCP launch: maglia-coord is a coordination server, not an \
             MCP stdio server. This entry is the roster's discovery record for the \
             platform.",
        ),
        &[],
        Some("No MCP tool surface \u{2014} the coordination plane distributes keys and policy and never sees traffic."),
        "The estate's own multi-node post-quantum VPN: a kernel WireGuard data \
         plane, a Rosenpass hybrid key plane (Classic McEliece + ML-KEM-768), \
         and an estate-built coordination plane (maglia-coord) that distributes \
         keys and policy but never sees traffic.",
    ),
    detail(
        "meister",
        None,
        Some(
            "Meister runs as a stdio MCP server from its repository. This page does not \
             reproduce a client config it has not verified against the current \
             release; the repo carries the launch.",
        ),
        &[
            tool("meister_project_create"),
            tool("meister_project_inspect"),
            tool("meister_project_list"),
            tool("meister_cast_add"),
            tool("meister_cast_lock"),
            tool("meister_canon_check"),
            tool("meister_scene_define"),
            tool("meister_system_define"),
            tool("meister_scene_validate"),
            tool("meister_dialogue_author"),
            tool("meister_dialogue_get"),
            tool("meister_reaction_set"),
            tool("meister_story_define"),
            tool("meister_level_compose"),
            tool("meister_playtest_generate"),
            tool("meister_rating_record"),
            tool("meister_accessibility_check"),
            tool("meister_content_summary"),
            tool("meister_asset_intake"),
            tool("meister_asset_route"),
            tool("meister_asset_chain_get"),
            tool("meister_verdict_record"),
            tool("meister_playtest_define"),
            tool("meister_replay_check"),
            tool("meister_defect_record"),
            tool("meister_emit"),
            tool("meister_channel_list"),
            tool("meister_release_prepare"),
            tool("meister_preflight_run"),
            tool("meister_account_register"),
            tool("meister_account_inspect"),
            tool("meister_account_verify"),
            tool("meister_lane_check")
        ],
        Some("The served surface, read from the server's catalog table (src/catalog.rs), 2026-11-23."),
        "The Qompass SFW game maker: authoring and project state for SFW games — \
         projects, cast, canon, scenes, systems, dialogue, levels, playtests, and \
         release preparation — with a live lane gate on the content path.",
    ),
    detail(
        "ontrack",
        None,
        Some(
            "OnTrack runs as a stdio MCP server from its cargo package (ontrack \
             0.2.0). This page does not reproduce a client config it has not \
             verified against the current release; the repo carries the launch.",
        ),
        &[],
        Some(
            "Six tools, per the census: stop-list parsing, geocoding, distance \
             matrices, route optimization, and route CSV export, with a live MCP \
             Apps status board. Card verdict in the census: agree.",
        ),
        "Route optimization over MCP: stops in, an optimized route out. OnTrack \
         parses a stop list, geocodes the stops, builds the distance matrix, \
         optimizes the route, and exports the route CSV.",
    ),
    detail(
        "overrule",
        None,
        Some(
            "Overrule serves its MCP tools over stdio from its Python package \
             (overrule.server, run against a built store; the repo's README \
             carries the exact invocation). This page does not reproduce a client \
             config it has not verified against the current release; the repo \
             carries the launch.",
        ),
        &[
            tool_d("decision_context", "The current decision on a topic, what it overruled, what contradicts it, and where it came from"),
            tool_d("impact_of_change", "The decisions, lessons, and tasks in the blast radius of touching a component"),
            tool_d("blocked_work", "Which open tasks are blocked, and by which decisions or incidents"),
            tool_d("lessons_for", "Which lessons apply to a component, and which incident taught each one"),
            tool_d("brief", "All of the above for one topic, in a single call: the agent's pre-flight briefing"),
        ],
        Some("The five tools, read from the server's own README (2026-12-01). Read-only serving is enforced twice: the MCP server exposes only read-only domain tools, and it opens the store with the graph engine's read-only mode."),
        "Project memory for coding agents. Overrule turns a software project's \
         decisions, lessons, tasks, incidents, and their provenance — ingested \
         from its Markdown corpus — into a Relate graph, and gives coding agents \
         read-only MCP tools that answer the questions a flat file store cannot: \
         why is it done this way, what does changing this invalidate, and which \
         hard-won lesson applies here? A decision stands until it is overruled, \
         and that is not a metaphor: SUPERSEDES is a first-class relationship, so \
         the graph remembers every ruling, the ruling that replaced it, the \
         incident that forced the change, and the lesson that now guards it. The \
         tools are parameterized graph traversals; the same queries back the CLI \
         fallback. The server is Python (mcp 2.3.0, relate-db 1.4.0), served over \
         stdio.",
    ),
    detail(
        "periscope",
        Some(("/home/phaedrus/.local/bin/periscope", &[])),
        None,
        &[
            tool("attention_alignment"),
            tool("attention_decide"),
            tool("attention_focus"),
            tool("attention_publish"),
            tool("broker_status"),
            tool("get_definition"),
            tool("get_diagnostics"),
            tool("get_document_symbols"),
            tool("get_hover"),
            tool("get_references"),
            tool("list_dap"),
            tool("list_formatters"),
            tool("list_linters"),
            tool("list_servers"),
            tool("run_format"),
            tool("run_lint"),
        ],
        Some("Live-probed 2026-10-20."),
        "The Neovim broker: editor state, language-server and debug-adapter brokering, and \
         the MATE shared-attention protocol. The attention_* family is shared with phlow — \
         one protocol, two servers. Declared in Diver.",
    ),
    detail(
        "phaedrus",
        Some(("/home/hatch/workspace/research-feed-20261019/server/target/release/phaedrus", &[])),
        None,
        &[
            tool("finding_list"),
            tool("finding_get"),
            tool("research_submit"),
            tool("watchlist_list"),
            tool("capability_context"),
            tool("revenue_candidate_draft"),
            tool("feed_summary"),
        ],
        Some("Live-probed 2026-10-20."),
        "The research feed: findings from watched systems, filed with evidence, drafted into \
         revenue candidates for lupin. Read-mostly by design — it observes and drafts; it \
         does not act.",
    ),
    detail(
        "phlow",
        Some(("/home/phaedrus/.local/bin/phlow", &["serve"])),
        None,
        &[
            tool("flow_run"),
            tool("flow_status"),
            tool("flow_check"),
            tool("flow_attention_alignment"),
            tool("flow_attention_decide"),
            tool("flow_attention_focus"),
            tool("flow_attention_publish"),
        ],
        Some("Live-probed 2026-10-20. The server answers to the name “flow”."),
        "The agent runtime: bounded planner, coder, validation, and reviewer workflows over \
         one safe core shared by the CLI, TUI, and MCP surfaces, with operator-approved \
         checks. Note for clients: phlow requires full initialize parameters (protocol \
         version, capabilities, client info); an empty initialize gets no answer.",
    ),
    detail(
        "qonfig",
        None,
        Some(
            "The census live probe failed (spawn qonfig: no such file), so the \
             surface is unverified and this page reproduces no launch; the repo \
             carries it.",
        ),
        &[],
        Some(
            "The designed surface, per the repo: parse, validate, plan, and apply \
             link/clean/create/shell dotfile configs (YAML, JSON, JSONC), with \
             MCP and A2A faces and a 3D TUI. Unverified \u{2014} the census probe could \
             not spawn the binary.",
        ),
        "A dotfile manager: parse, validate, plan, and apply link, clean, \
         create, and shell configs across YAML, JSON, and JSONC, with MCP and \
         A2A faces and a 3D TUI.",
    ),
    detail(
        "qudit",
        None,
        Some(
            "Qudit runs as a stdio MCP server from its cargo package (qudit \
             0.1.0); the same binary serves an A2A face (a2a-serve) over loopback \
             HTTP. This page does not reproduce a client config it has not \
             verified against the current release; the repo carries the launch.",
        ),
        &[],
        Some(
            "Six tools, per the census: the parts catalog, laptop repairability \
             lookup, build-script validation against the compatibility engine, \
             and build-sheet generation. Card verdict in the census: disagree \
             (7 diffs) \u{2014} the card and the live surface differ, and the census \
             records where.",
        ),
        "The PC/laptop builder: a parts catalog and a laptop repairability \
         lookup, build-script validation against the compatibility engine, and \
         build-sheet generation.",
    ),
    detail(
        "qxet",
        None,
        Some(
            "The census live probe failed (spawn qxet-serve: no such file), so \
             the surface is unverified and this page reproduces no launch; the \
             repo carries it.",
        ),
        &[],
        Some(
            "The designed surface, per the repo: FastCDC chunking into a \
             SHA-256-addressed, deduplicated chunk store with hash-verified, \
             fail-closed reads \u{2014} MCP (modern era only) with an A2A face; the \
             qxet CLI surface is preserved whole in qxet-cli. Unverified \u{2014} the \
             census probe could not spawn qxet-serve.",
        ),
        "A content-addressed store for large binary artifacts: FastCDC \
         chunking, deduplicated SHA-256-addressed chunks, and hash-verified \
         reads that fail closed \u{2014} a hash mismatch is a refusal, not a warning.",
    ),
    detail(
        "pratique",
        None,
        Some(
            "Pratique runs as a stdio MCP server from its cargo package (pratique \
             0.2.0): `pratique serve` is the default command, with exactly one rule \
             pack loaded per process (--pack, or the PRATIQUE_PACK / config \
             resolution the README documents). This page does not reproduce a \
             client config it has not verified against the current release; the \
             repo carries the launch.",
        ),
        &[
            tool_d("pratique_check_text", "A text subject against the pack's text checks: per-check verdicts with modes, would_deny, reason codes, and matched rule terms"),
            tool_d("pratique_check_asset", "An asset subject against the pack's asset checks; with purpose upload it is the upload gate"),
            tool_d("pratique_gate_status", "Pack identity, check wiring and modes, and rule provenance with per-file SHA-256"),
        ],
        Some("The three-tool surface, read from the server's own README (2026-12-01). The two check tools are idempotent — the decision is pure; the audit append is bookkeeping — and pratique_gate_status is read-only."),
        "An enforcement gate for rule packs. One pratique process loads exactly \
         one rule pack; a pure decide() core evaluates text and asset subjects \
         against the pack's checks, and every decision is written to the pack's \
         own append-only audit log. The engine contains no lane- or \
         content-specific logic — everything rule-like is pack data, and packs \
         are lane-separated. decide() is pure: no I/O, no clock, no hidden state, \
         so the same pack and the same subject always return the same verdict. \
         Subjects over 1,048,576 bytes are an explicit error, never a silent \
         truncation, and a pack that is missing, malformed, or carries an empty \
         rule file fails at startup — nothing ever runs on a silent empty \
         ruleset. The MCP surface is modern-era only (2026-07-28), framed by an \
         era guard in front of the rmcp SDK; the same core backs the CLI checks, \
         and the upload gate returns its deny as an exit code an upload path can \
         branch on. Uploads never fail open.",
    ),
    detail(
        "seahawk",
        None,
        Some(
            "Seahawk is a lab broker: it runs on Qompass infrastructure in front of the \
             applications it drives — today a live Unreal Editor and a pinned Blender \
             session — under token auth. It is not distributed as a bundle, \
             and this page does not publish a client config for it.",
        ),
        &[
            tool("gui_act_verified"),
            tool("gui_ground"),
            tool("gui_observe"),
        ],
        Some("Seahawk's own surface is pack-composed: the broker core (status, surface, op log), the brokered Unreal toolset calls (reached through its curated, decide()-gated surface — the downstream census counted 830 tools across 52 toolsets), the blender.* tools brokered from the pinned Blender session's stroke-data addon, per-application gui.<app> observe/actuate tools for registered applications, code.feedback from the estate's language tooling, and the three broker-level gui_* computer-use tools above, gated and benchmarked in the S5 round (2026-10-28)."),
        "The estate's born-modern automation broker for game engines and creative \
         GUIs: it drives applications through their own scripting and automation \
         interfaces, behind token auth, a curated tool surface, execute- and \
         actuate-class tools default-deny through a deterministic decide() gate, \
         and an append-only operation log. It began as the broker for Unreal \
         Engine 5.8's built-in MCP server; the same gated surface now drives \
         Blender — a brokered stroke-data provider on a pinned 5.3.0 session, \
         with per-application observe/actuate computer use — and registration \
         extends it to other engines and GUIs of the same class. Lab-only; the \
         broker cannot firewall an application's own raw ports — lab discipline \
         is the recorded mitigation.",
    ),
    detail(
        "sinfonia",
        None,
        Some(
            "Sinfonia runs as a stdio MCP server from its cargo package \
             (sinfonia 0.2.0). This page does not reproduce a client config it \
             has not verified against the current release; the repo carries \
             the launch.",
        ),
        &[],
        Some(
            "Seven tools, per the census: device capabilities, the frame-return \
             codec ladder, validated session requests, and deterministic host \
             admission. Card verdict in the census: disagree (13 diffs).",
        ),
        "The contract core for the estate's wireless GPU platform \u{2014} a symphony \
         of GPUs: device capabilities, validated session requests, and \
         deterministic host admission for API-remoted rendering (Mesa \
         Venus/Zink), scoped CUDA shims, and NVENC/Quick Sync frame return.",
    ),
    detail(
        "slipway",
        None,
        Some(
            "Slipway runs as a stdio MCP server from its repository or the crates.io \
             slipway-mcp package. This page does not reproduce a client config it has \
             not verified against the current release; the repo carries the launch.",
        ),
        &[
            tool("slipway_build"),
            tool("slipway_bundle_check"),
            tool("slipway_certify"),
            tool("slipway_device_close"),
            tool("slipway_device_open"),
            tool("slipway_device_verify"),
            tool("slipway_drive_app"),
            tool("slipway_inspect"),
        ],
        Some("Tool names read from the server source (2026-10-28); the published record is crates.io slipway-mcp 1.1.1, and the registry entry ai.qompass/slipway lists 1.1.1."),
        "Release certification as an MCP server: build a release bundle, check it, \
         and certify it against the channel gates (Google Play, F-Droid, itch) with \
         device verification. The \
         light-show Play AAB vs F-Droid APK comparison is its L2 consumer. Four \
         certifications (light-show and ONTrack, Play and F-Droid) remain honestly \
         not_certified, blocked on owner-side items recorded in the repo.",
    ),
    detail(
        "spina",
        None,
        Some(
            "The census live probe failed (spawn spina: no such file), so the \
             surface is unverified and this page reproduces no launch; the repo \
             carries it.",
        ),
        &[],
        Some(
            "The designed surface, per the repo: census, transcode, and verify \
             of Spine skeletons and animations into the estate rig format and \
             torogao-motion-clip/2 \u{2014} MCP (modern era only) with an A2A face; \
             the CLI surface (census/transcode/verify/oracle/selftest) is \
             preserved whole. Unverified \u{2014} the census probe could not spawn \
             the binary.",
        ),
        "A clean-room Spine skeleton/animation transcoder: Spine in, the \
         estate rig format and torogao-motion-clip/2 out.",
    ),
    detail(
        "tackle",
        None,
        Some(
            "Tackle runs as a stdio MCP server from its repository (crate tackle-mcp \
             0.4.1; the Registry lists 0.4.1). This page does not reproduce a client \
             config it has not verified against the current release; the repo \
             carries the launch.",
        ),
        &[
            tool_d("tackle_editor_state", "Editor connection state; a clear “no editor connected” when the session is absent"),
            tool_d("tackle_scene_hierarchy", "The connected editor's scene hierarchy"),
        ],
        Some("The designed U0 tool surface from the spike brief."),
        "The game-editor broker: a Rust MCP server and a C# editor package joined by a \
         capability-file handshake on loopback (127.0.0.1:9770), with idempotency and undo \
         participation designed in from the study of godot-ai and unity-mcp. Unity first, \
         Godot later. Lumen consumes tackle; tackle never hosts lumen's work.",
    ),
    detail(
        "theodolite",
        None,
        Some(
            "Theodolite runs as a stdio MCP server from its repository, with a bridge \
             config (bridge.toml) naming the language servers it pins. This page does \
             not reproduce a client config it has not verified against the current \
             release; the repo carries the launch and the example config.",
        ),
        &[
            tool("code_actions"),
            tool("declaration"),
            tool("definition"),
            tool("diagnostics"),
            tool("document_symbols"),
            tool("hover"),
            tool("implementation"),
            tool("references"),
            tool("session_status"),
            tool("type_definition"),
            tool("workspace_symbols"),
        ],
        Some("The read surface, from the server's README (2026-10-28): diagnostics are push-accumulated and merged with provenance. Mutating actions (code_action_apply, rename, edit) exist only behind the server's mutation allowlist and are not part of the read surface listed here."),
        "Periscope's read-only complement: periscope brokers LSP through a live \
         Neovim running the Diver config; theodolite serves editor-free contexts — \
         CI, brokers like seahawk, and headless gates — from pinned language \
         servers. Read-only by design in its first version: it has no format or \
         lint tool, deliberately.",
    ),
    detail(
        "twilight",
        Some(("/home/phaedrus/twilight/result/bin/twilight", &[])),
        None,
        &[tool("engine_detect"), tool("engine_health"), tool("twilight_info")],
        Some("Live-probed 2026-10-20. All three A1 tools are read-only."),
        "The front desk for local inference engines: it detects which engine answers on a \
         host by API signature (never by open port), reports engine health, and identifies \
         itself. Stage A1 of the studio-parity program; the catalog, completion, and Create \
         stages follow. Rose is the default engine. Config is fail-closed TOML \
         ($TWILIGHT_CONFIG or ~/.config/twilight/twilight.toml — the ~ home is \
         %USERPROFILE% on Windows 11).",
    ),
    detail(
        "volta",
        None,
        Some(
            "Volta is at design stage: no repository exists yet, so there is nothing to \
             launch and no tool surface to list. The design is complete; the build follows \
             the bunker pilot.",
        ),
        &[],
        None,
        "The key service for the signed-authority chain: it serves the action-signing \
         subkey with tiered revocation freshness, so executors like bunker can verify a \
         signed manifest against a key whose revocation state is at most a minute old for \
         the most consequential classes.",
    ),
    detail(
        "vongola",
        Some(("/home/phaedrus/workspace/repos/vongola/target/debug/vongola-mcp", &[])),
        None,
        &[
            tool_d("cert_status", "Per-SNI certificate subject, issuer, notAfter, and days remaining; flags anything inside 30 days."),
            tool_d("log_counters", "Emitted log lines by level and source (vongola, pingora, other), plus lines dropped by the bounded log pipeline."),
            tool_d("routes_list", "Configured routes with their upstreams, chains, and SNI names."),
            tool_d("tls_stats", "TLS handshakes by negotiated group (PQ hybrids by name, classical groups), classical-fallback rate, and handshake failures by class."),
            tool_d("upstream_health", "Per-upstream health (up/down/unknown) and upstream latency summary from the daemon's histogram."),
        ],
        Some("All five tools are read-only. The server answers to the name “vongola-mcp”, version 0.1.0; a debug build is what exists locally."),
        "The operator's window into a running vongola daemon — the estate's TLS \
         gateway. The daemon's instrumentation (TLS handshakes by negotiated group, \
         certificate expiry, upstream health, log volume) is served to an \
         operator-local stdio client; the server opens no listener and carries no \
         write tools. Its only outbound traffic is loopback reads of the daemon's \
         admin surfaces, and when the daemon is unreachable the tools answer with a \
         structured unavailable error — never cached or invented values. It is also \
         the designated reader of broadside's append-only receipt log, so the site \
         pipeline is observed by a server that cannot act on it. The binary is its \
         own crate in the vongola workspace, so a default vongola build is \
         unchanged. Usage: vongola-mcp [--config PATH], default ./vongola.yaml.",
    ),
];

/// The publication links for one server: its version of record,
/// DOI, crates.io package, and MCP Registry listing — verified
/// firsthand on 2026-12-01 (registry and crates.io APIs, doi.org
/// resolution, and the Zenodo cure record in the estate's files).
/// A field that is `None` is a named gap, never a silent omission:
/// the page renders the note in place of the link, and the note
/// says what closes the gap. Registry honesty rule: `registry_listed`
/// is the version the Registry's latest listing actually carries —
/// for ten of the `ai.qompass/*` servers that is a November 2026
/// publication under the earlier version line, and the corrected
/// republication at each server's version of record is staged and
/// pending (the 2026-12-01 dns publish was blocked before it ran);
/// the site never states the version of record as the Registry's.
pub struct McpLinks {
    pub slug: &'static str,
    /// The version of record (the repo's `server.json`), if one exists.
    pub version: Option<&'static str>,
    /// Why there is no version of record, when `version` is `None`.
    pub version_note: Option<&'static str>,
    /// Why there is no public source link, when the roster has none.
    pub source_note: Option<&'static str>,
    /// The active DOI, if a Zenodo record exists for a release.
    pub doi: Option<&'static str>,
    /// What the DOI stamps — or, when `doi` is `None`, the gap.
    pub doi_note: &'static str,
    /// The estate-owned crates.io package: (crate name, newest version).
    pub crates: Option<(&'static str, &'static str)>,
    /// Why there is no crates.io link, when `crates` is `None`.
    pub crates_note: Option<&'static str>,
    /// The MCP Registry's latest listed version, if listed.
    pub registry_listed: Option<&'static str>,
    /// The listing's standing — or, when unlisted, the gap.
    pub registry_note: Option<&'static str>,
}

const fn links(
    slug: &'static str,
    version: Option<&'static str>,
    version_note: Option<&'static str>,
    source_note: Option<&'static str>,
    doi: Option<&'static str>,
    doi_note: &'static str,
    crates: Option<(&'static str, &'static str)>,
    crates_note: Option<&'static str>,
    registry_listed: Option<&'static str>,
    registry_note: Option<&'static str>,
) -> McpLinks {
    McpLinks {
        slug,
        version,
        version_note,
        source_note,
        doi,
        doi_note,
        crates,
        crates_note,
        registry_listed,
        registry_note,
    }
}

/// The staged-republication note the ten `ai.qompass/*` servers share.
macro_rules! staged_note {
    ($v:literal) => {
        Some(concat!(
            "Listing from the November 2026 publication line; a corrected republication ",
            "at the version of record (",
            $v,
            ") is staged and pending."
        ))
    };
}

pub const MCP_LINKS: &[McpLinks] = &[
    links(
        "atelier",
        None,
        Some("No server.json — the standalone server was retired before it shipped."),
        None,
        None,
        "No DOI — no GitHub release exists for Zenodo to stamp; this page is the design record.",
        None,
        Some("Never published — the crates.io crate named “atelier” is another project."),
        None,
        Some("Not listed — folded into Lumen on 2026-10-27."),
    ),
    links(
        "bacchetta",
        Some("0.1.0"),
        None,
        None,
        Some("10.5281/zenodo.24731494"),
        "stamps the v0.1.3 GitHub release",
        Some(("bacchetta", "0.1.0")),
        None,
        Some("0.1.3"),
        None,
    ),
    links(
        "blender-gate",
        None,
        Some("No server.json published."),
        Some("Not public — the repository is not published on GitHub."),
        None,
        "No DOI — no public release exists to stamp.",
        None,
        Some("Not published to crates.io."),
        None,
        Some("Not listed on the MCP Registry."),
    ),
    links(
        "bloch",
        Some("0.5.0"),
        None,
        None,
        Some("10.5281/zenodo.24517495"),
        "stamps the v1.0.4 GitHub release",
        Some(("blochs", "1.1.0")),
        None,
        Some("1.0.4"),
        staged_note!("0.5.0"),
    ),
    links(
        "broadside",
        Some("0.1.0"),
        None,
        None,
        Some("10.5281/zenodo.24518283"),
        "stamps the v1.0.0 GitHub release",
        Some(("broadside-mcp", "1.0.2")),
        None,
        Some("1.0.0"),
        Some(
            "The listing stamps the v1.0.0 release line; the server's version of \
             record (server.json) is 0.1.0.",
        ),
    ),
    links(
        "buccaneer",
        None,
        Some("No server.json published."),
        None,
        Some("10.5281/zenodo.24730293"),
        "stamps the v0.1.0 GitHub release",
        Some(("buccaneer", "0.1.0")),
        None,
        None,
        Some("Not yet listed on the MCP Registry."),
    ),
    links(
        "bunker",
        None,
        Some("No server.json — the Stage C server is under construction."),
        None,
        Some("10.5281/zenodo.24518624"),
        "stamps the v1.00 release of the bunker product (the Nix cache server)",
        None,
        Some(
            "The MCP server is not published as a crate — the crates.io crate named \
             “bunker” is another project.",
        ),
        None,
        Some("Not listed — the server is under construction."),
    ),
    links(
        "cartone",
        Some("0.1.0"),
        None,
        None,
        Some("10.5281/zenodo.24518286"),
        "stamps the v0.1.0 release",
        Some(("cartone", "0.1.0")),
        None,
        Some("0.1.0"),
        None,
    ),
    links(
        "eigenstyle",
        Some("1.0.4"),
        None,
        None,
        Some("10.5281/zenodo.24517545"),
        "stamps the v1.0.4 release",
        Some(("eigenstyle", "1.0.4")),
        None,
        Some("1.0.4"),
        None,
    ),
    links(
        "fathom",
        Some("0.2.0"),
        None,
        None,
        Some("10.5281/zenodo.23874785"),
        "stamps the v1.0.0 GitHub release",
        None,
        Some(
            "Ships as an MCPB bundle from its GitHub release — the crates.io crate \
             named “fathom” is YesLogic's font library, unrelated.",
        ),
        Some("1.0.0"),
        staged_note!("0.2.0"),
    ),
    links(
        "ghidra-bridge",
        None,
        Some("Upstream — no Qompass version of record."),
        Some("Upstream — the GhidraMCP project, not a Qompass repository."),
        None,
        "No Qompass DOI — upstream project.",
        None,
        Some("Not a Qompass crate."),
        None,
        Some("Not listed under ai.qompass — upstream project."),
    ),
    links(
        "ghost",
        Some("0.1.0"),
        None,
        None,
        None,
        "No DOI verified \u{2014} the firsthand verification pass this table carries (2026-12-01) predates this entry; no Zenodo record is stated until one is verified.",
        None,
        Some("No crates.io publication verified \u{2014} the 2026-12-01 verification pass predates this entry."),
        None,
        Some("Not listed on the MCP Registry."),
    ),
    links(
        "glass-face",
        Some("0.1.0"),
        None,
        None,
        None,
        "No DOI verified \u{2014} the firsthand verification pass this table carries (2026-12-01) predates this entry; no Zenodo record is stated until one is verified.",
        None,
        Some("No crates.io publication verified \u{2014} the 2026-12-01 verification pass predates this entry."),
        None,
        Some("Not listed on the MCP Registry."),
    ),
    links(
        "gunsmith",
        Some("0.5.0"),
        None,
        None,
        None,
        "No DOI verified \u{2014} the firsthand verification pass this table carries (2026-12-01) predates this entry; no Zenodo record is stated until one is verified.",
        None,
        Some("No crates.io publication verified \u{2014} the 2026-12-01 verification pass predates this entry."),
        None,
        Some("Not listed on the MCP Registry."),
    ),
    links(
        "lumen",
        Some("0.2.0"),
        None,
        None,
        Some("10.5281/zenodo.24511915"),
        "stamps the v2.1.1 GitHub release",
        Some(("lumen-mcp", "2.1.1")),
        None,
        Some("2.1.1"),
        staged_note!("0.2.0"),
    ),
    links(
        "lupin",
        Some("0.1.1"),
        None,
        None,
        Some("10.5281/zenodo.24729987"),
        "stamps the v1.1.1 release",
        Some(("lupin-mcp", "1.1.1")),
        None,
        Some("1.1.1"),
        staged_note!("0.1.1"),
    ),
    links(
        "maglia",
        Some("0.1.0"),
        None,
        None,
        None,
        "No DOI verified \u{2014} the firsthand verification pass this table carries (2026-12-01) predates this entry; no Zenodo record is stated until one is verified.",
        None,
        Some("No crates.io publication verified \u{2014} the 2026-12-01 verification pass predates this entry."),
        None,
        Some("Not listed on the MCP Registry."),
    ),
    links(
        "meister",
        Some("0.7.0"),
        None,
        None,
        Some("10.5281/zenodo.24730088"),
        "stamps the v0.6.1 release — the latest GitHub release",
        Some(("meister", "0.7.0")),
        None,
        Some("0.6.1"),
        staged_note!("0.7.0"),
    ),
    links(
        "ontrack",
        Some("0.2.0"),
        None,
        None,
        None,
        "No DOI verified \u{2014} the firsthand verification pass this table carries (2026-12-01) predates this entry; no Zenodo record is stated until one is verified.",
        None,
        Some("No crates.io publication verified \u{2014} the 2026-12-01 verification pass predates this entry."),
        None,
        Some("Not listed on the MCP Registry."),
    ),
    links(
        "overrule",
        None,
        Some("No server.json — the version of record is the Python package version (0.1.0) in the repo's pyproject."),
        None,
        Some("10.5281/zenodo.24730165"),
        "stamps the v0.1.0 GitHub release",
        None,
        Some("Not a crates.io package — the server is Python; the PyPI package named “overrule” is another project."),
        None,
        Some("Not listed on the MCP Registry."),
    ),
    links(
        "periscope",
        Some("0.1.1"),
        None,
        None,
        Some("10.5281/zenodo.24731476"),
        "stamps the v1.1.1 release",
        Some(("periscope-mcp", "1.1.1")),
        None,
        Some("1.1.1"),
        staged_note!("0.1.1"),
    ),
    links(
        "phaedrus",
        Some("0.4.0"),
        None,
        None,
        Some("10.5281/zenodo.24518423"),
        "stamps the v1.0.0 release",
        Some(("phaedrus", "1.0.0")),
        None,
        Some("1.0.0"),
        Some(
            "The listing stamps the v1.0.0 release line; the server's version of \
             record (server.json) is 0.4.0.",
        ),
    ),
    links(
        "phlow",
        Some("0.1.2"),
        None,
        None,
        Some("10.5281/zenodo.24517563"),
        "stamps the v1.0.0 release — a record for the v1.1.2 release was re-fired \
         on 2026-12-01 and is not yet observed",
        Some(("phlow-mcp", "1.1.2")),
        None,
        Some("1.1.2"),
        staged_note!("0.1.2"),
    ),
    links(
        "qonfig",
        Some("0.2.0"),
        None,
        None,
        None,
        "No DOI verified \u{2014} the firsthand verification pass this table carries (2026-12-01) predates this entry; no Zenodo record is stated until one is verified.",
        None,
        Some("No crates.io publication verified \u{2014} the 2026-12-01 verification pass predates this entry."),
        None,
        Some("Not listed on the MCP Registry."),
    ),
    links(
        "qudit",
        Some("0.1.0"),
        None,
        None,
        None,
        "No DOI verified \u{2014} the firsthand verification pass this table carries (2026-12-01) predates this entry; no Zenodo record is stated until one is verified.",
        None,
        Some("No crates.io publication verified \u{2014} the 2026-12-01 verification pass predates this entry."),
        None,
        Some("Not listed on the MCP Registry."),
    ),
    links(
        "qxet",
        Some("0.2.0"),
        None,
        None,
        None,
        "No DOI verified \u{2014} the firsthand verification pass this table carries (2026-12-01) predates this entry; no Zenodo record is stated until one is verified.",
        None,
        Some("No crates.io publication verified \u{2014} the 2026-12-01 verification pass predates this entry."),
        None,
        Some("Not listed on the MCP Registry."),
    ),
    links(
        "pratique",
        None,
        Some("No server.json — the version of record is the crate and release line (0.2.0)."),
        None,
        Some("10.5281/zenodo.24730288"),
        "stamps the v0.2.0 GitHub release",
        Some(("pratique", "0.2.0")),
        None,
        None,
        Some("Not listed on the MCP Registry."),
    ),
    links(
        "seahawk",
        Some("0.3.1"),
        None,
        None,
        Some("10.5281/zenodo.24518428"),
        "stamps the v1.0.3 release",
        Some(("seahawk", "1.3.1")),
        None,
        Some("1.3.1"),
        Some(
            "The listing follows the seahawk crate line's numbering (crate 1.3.1); \
             the server's version of record (server.json) is 0.3.1.",
        ),
    ),
    links(
        "sinfonia",
        Some("0.2.0"),
        None,
        None,
        None,
        "No DOI verified \u{2014} the firsthand verification pass this table carries (2026-12-01) predates this entry; no Zenodo record is stated until one is verified.",
        None,
        Some("No crates.io publication verified \u{2014} the 2026-12-01 verification pass predates this entry."),
        None,
        Some("Not listed on the MCP Registry."),
    ),
    links(
        "slipway",
        Some("0.2.0"),
        None,
        None,
        Some("10.5281/zenodo.24732411"),
        "stamps the v1.1.1 release",
        Some(("slipway-mcp", "1.1.1")),
        None,
        Some("1.1.1"),
        staged_note!("0.2.0"),
    ),
    links(
        "spina",
        Some("0.2.0"),
        None,
        None,
        None,
        "No DOI verified \u{2014} the firsthand verification pass this table carries (2026-12-01) predates this entry; no Zenodo record is stated until one is verified.",
        None,
        Some("No crates.io publication verified \u{2014} the 2026-12-01 verification pass predates this entry."),
        None,
        Some("Not listed on the MCP Registry."),
    ),
    links(
        "tackle",
        Some("0.4.1"),
        None,
        None,
        Some("10.5281/zenodo.24732413"),
        "stamps the v0.4.1 release",
        Some(("tackle-mcp", "0.4.1")),
        None,
        Some("0.4.1"),
        None,
    ),
    links(
        "theodolite",
        Some("0.3.0"),
        None,
        None,
        Some("10.5281/zenodo.24732415"),
        "stamps the v1.1.0 release",
        Some(("theodolite", "1.1.0")),
        None,
        Some("1.1.0"),
        staged_note!("0.3.0"),
    ),
    links(
        "twilight",
        None,
        Some("No version of record — the repository carries no version yet; a version ruling is pending."),
        None,
        None,
        "No DOI — no public release exists for Zenodo to stamp.",
        None,
        Some(
            "Not published — the crates.io crate named “twilight” is the \
             twilight-rs Discord library, unrelated.",
        ),
        None,
        Some("Not listed on the MCP Registry."),
    ),
    links(
        "volta",
        None,
        Some("No server.json — the MCP surface is at design stage."),
        None,
        Some("10.5281/zenodo.24518907"),
        "stamps the v2025-08-20 release of the key server",
        None,
        Some(
            "The key server is not published as an estate crate — the crates.io \
             crate named “volta” is another project.",
        ),
        None,
        Some("Not listed — the MCP surface is at design stage."),
    ),
    links(
        "vongola",
        Some("0.1.1"),
        None,
        None,
        Some("10.5281/zenodo.24517585"),
        "stamps the v1.0.1 release — no record yet for the v1.1.1 release",
        Some(("vongola-mcp", "1.1.1")),
        None,
        Some("1.1.1"),
        staged_note!("0.1.1"),
    ),
];

/// The publication links for one roster slug, if the roster carries it.
pub fn mcp_links(slug: &str) -> Option<&'static McpLinks> {
    MCP_LINKS.iter().find(|l| l.slug == slug)
}

/// The page data for one roster name, if the roster carries it.
pub fn mcp_detail(slug: &str) -> Option<&'static McpDetail> {
    MCP_DETAILS.iter().find(|d| d.slug == slug)
}

/// The roster slug for a server name ("ghidra bridge" → "ghidra-bridge").
pub fn mcp_slug(name: &str) -> String {
    name.replace(' ', "-")
}

/// The roster entry for a slug, if any.
pub fn mcp_server(slug: &str) -> Option<&'static McpServer> {
    MCP_SERVERS.iter().find(|s| mcp_slug(s.name) == slug)
}

/// The full `mcpServers` JSON for one launchable server.
fn config_json(name: &str, command: &str, args: &[&str]) -> String {
    let args = args.iter().map(|a| format!("\"{a}\"")).collect::<Vec<_>>().join(", ");
    format!(
        "{{\n  \"mcpServers\": {{\n    \"{name}\": {{\n      \"command\": \"{command}\",\n      \"args\": [{args}]\n    }}\n  }}\n}}"
    )
}

/// The "Spec compliance" section closing each page: every row of
/// the canonical checklist, grouped by section, with this server's
/// status from the Inspector sweep evidence. A server the sweep
/// could not probe reads "Not probed" on every row — never an
/// invented pass.
#[component]
#[allow(clippy::unit_arg, reason = "the empty fragment is the deliberate no-record rendering")]
fn ComplianceSection(slug: &'static str) -> impl IntoView {
    let Some(comp) = compliance_for(slug) else {
        return view! { <></> }.into_any();
    };
    let codes: Vec<char> = comp.statuses.chars().collect();
    let mut groups: Vec<(&'static str, Vec<(usize, &'static ChecklistRow)>)> = Vec::new();
    for (i, row) in CHECKLIST_ROWS.iter().enumerate() {
        if let Some((section, rows)) = groups.last_mut()
            && *section == row.section
        {
            rows.push((i, row));
            continue;
        }
        groups.push((row.section, vec![(i, row)]));
    }
    view! {
        <h2>"Spec compliance"</h2>
        <p>{comp.standing}</p>
        <p class="mcp-tools-note">
            "Every row of the estate's canonical MCP checklist (Inspector sweep, 2026-10-20), "
            "with this server's status: Pass, Partial, Gap, Not applicable, or Not probed — "
            "a Not probed row is one the sweep's evidence neither passes nor fails."
        </p>
        {groups
            .into_iter()
            .map(|(section, rows)| {
                view! {
                    <h3>{section}</h3>
                    <figure class="bench">
                        <div class="bench-scroll">
                            <table class="bench-table">
                                <thead>
                                    <tr>
                                        <th>"#"</th>
                                        <th>"Requirement"</th>
                                        <th>"Era"</th>
                                        <th>"Level"</th>
                                        <th>"Status"</th>
                                        <th>"Spec"</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {rows
                                        .into_iter()
                                        .map(|(i, row)| {
                                            let code = codes.get(i).copied().unwrap_or('U');
                                            view! {
                                                <tr>
                                                    <td>{row.id}</td>
                                                    <td>{row.requirement}</td>
                                                    <td>{row.era}</td>
                                                    <td>{row.level}</td>
                                                    <td>{status_word(code)}</td>
                                                    <td>
                                                        <a href=row.spec_url>{row.spec_label}</a>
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
            })
            .collect_view()}
    }
    .into_any()
}

/// The registry section of a per-server page (registry tranche T1):
/// the entry's snapshot facts — version, currency and card verdict
/// displayed as the census found them (drift and disagreement are
/// shown, never suppressed) — plus the §3.5 install surface: a
/// platform's button or terminal command exists only where that
/// platform's package of record exists with its hash and resolved
/// at generation time. Terminal commands run the estate installer
/// artefact (tranche TI): the pinned, hash-pinned
/// qompassai/mcp-installer script, verified before it executes.
/// Servers the snapshot does not carry render no section at all.
#[component]
fn RegistrySection(entry: &'static RegistryEntry) -> impl IntoView {
    let slug = entry.slug;
    view! {
        <h2>"Registry"</h2>
        <p class="mcp-tools-note">
            "Registry snapshot " {REGISTRY_SNAPSHOT_ID} " · generated " {REGISTRY_GENERATED_AT}
            " · machine records: "
            <a href=format!("/registry/v0.1/servers/{slug}/server.json")>"server.json (verbatim)"</a>
            " · "
            <a href=format!("/registry/v0.1/servers/{slug}/entry.json")>"entry.json"</a>
            " · "
            <a href=format!("/registry/v0.1/servers/{slug}/versions")>"versions"</a>
        </p>
        <figure class="bench mcp-facts">
            <div class="bench-scroll">
                <table class="bench-table">
                    <tbody>
                        <tr>
                            <td>"Registry name"</td>
                            <td>{entry.name}</td>
                        </tr>
                        <tr>
                            <td>"Published version"</td>
                            <td>{entry.version}</td>
                        </tr>
                        <tr>
                            <td>"Currency"</td>
                            <td>{entry.currency_status}</td>
                        </tr>
                        <tr>
                            <td>"Card verdict"</td>
                            <td>{entry.card_verdict.unwrap_or("Not checked")}</td>
                        </tr>
                        {entry
                            .tool_count
                            .map(|n| {
                                view! {
                                    <tr>
                                        <td>"Tools"</td>
                                        <td>{n}</td>
                                    </tr>
                                }
                            })}
                    </tbody>
                </table>
            </div>
        </figure>
        {entry
            .linux_button_url
            .map(|url| {
                let sha = entry.linux_button_sha256.unwrap_or("");
                view! {
                    <h3>"Install — Linux bundle"</h3>
                    <p>
                        <a class="install-button" href=url>"Install (Linux .mcpb)"</a>
                    </p>
                    <p class="mcp-tools-note">
                        "SHA-256 of record: " <code>{sha}</code>
                        " — verify the download against this hash before opening the bundle."
                    </p>
                }
            })}
        {entry
            .linux_bundle_command
            .map(|cmd| {
                view! {
                    <h3>"Install — Linux terminal (bundle)"</h3>
                    <p class="mcp-tools-note">
                        "One command: it fetches the estate installer "
                        "(qompassai/mcp-installer, pinned and hash-verified before it runs), "
                        "and the installer verifies the bundle's SHA-256 before installing "
                        "it under your per-user root. It prints the client configuration "
                        "snippet — pasting it into your client is your act; nothing here "
                        "writes into any client."
                    </p>
                    <pre class="mcp-config">
                        <code>{cmd}</code>
                    </pre>
                }
            })}
        {entry
            .windows_button_url
            .map(|url| {
                let sha = entry.windows_button_sha256.unwrap_or("");
                view! {
                    <h3>"Install — Windows bundle"</h3>
                    <p>
                        <a class="install-button" href=url>"Install (Windows .mcpb)"</a>
                    </p>
                    <p class="mcp-tools-note">
                        "SHA-256 of record: " <code>{sha}</code>
                        " — verify the download against this hash before opening the bundle."
                    </p>
                }
            })}
        {entry
            .windows_bundle_command
            .map(|cmd| {
                view! {
                    <h3>"Install — Windows terminal (bundle, PowerShell)"</h3>
                    <p class="mcp-tools-note">
                        "One command, same contract as the Linux route: the pinned "
                        "installer is hash-verified before it runs, verifies the bundle's "
                        "SHA-256 in turn, installs per-user under %LOCALAPPDATA%, and "
                        "prints the configuration snippet for you to paste yourself."
                    </p>
                    <pre class="mcp-config">
                        <code>{cmd}</code>
                    </pre>
                }
            })}
        {entry
            .linux_command
            .map(|cmd| {
                view! {
                    <h3>"Install — Linux terminal (cargo)"</h3>
                    <pre class="mcp-config">
                        <code>{cmd}</code>
                    </pre>
                }
            })}
        {entry
            .termux_command
            .map(|cmd| {
                view! {
                    <h3>"Install — Android (Termux, cargo)"</h3>
                    <p class="mcp-tools-note">
                        "Android support means Termux: a per-user, rootless terminal. "
                        "There is no native app-client install for MCP servers, and no "
                        "button on this page pretends otherwise. This route builds from "
                        "source under the Termux prefix — heavyweight, and labelled as such."
                    </p>
                    <pre class="mcp-config">
                        <code>{cmd}</code>
                    </pre>
                }
            })}
    }
}

/// One scored check row on the Security tab: name, result
/// ("pass" / "fail" / "not-checked"), and the basis the census
/// or the standard states for it.
struct SecCheck {
    name: String,
    result: &'static str,
    basis: String,
}

fn sec_check(name: &str, result: &'static str, basis: String) -> SecCheck {
    SecCheck { name: name.to_string(), result, basis }
}

fn result_word(result: &str) -> &'static str {
    match result {
        "pass" => "Pass",
        "fail" => "Fail",
        _ => "Not yet checked",
    }
}

/// The card standard's security score (wannier `cells/mcp-card`
/// SPEC §3): floor(100 × pass ÷ (pass + fail + not yet checked))
/// over the scored families A–F. Unrun checks earn no credit;
/// the score is displayed with its counts, never alone. Pure —
/// the same check rows always give the same score.
fn security_score(checks: &[SecCheck]) -> (u32, u32, u32, u32) {
    let pass = checks.iter().filter(|c| c.result == "pass").count() as u32;
    let fail = checks.iter().filter(|c| c.result == "fail").count() as u32;
    let unchecked = checks.iter().filter(|c| c.result == "not-checked").count() as u32;
    let total = pass + fail + unchecked;
    let score = if total == 0 { 0 } else { 100 * pass / total };
    (score, pass, fail, unchecked)
}

/// The Security tab of the card (SPEC §3): the voluntary-
/// standards shelf of RATINGS.md (2026-12-09) §4, posted
/// check-by-check — estate verification, SLSA provenance,
/// OpenSSF Scorecard per-check, OSV in CVSS bands, CycloneDX
/// contents, OpenSSF Best Practices criteria — plus the
/// security score the 2026-12-24 ruling computes from those
/// same rows (the ruling supersedes the no-composite half of
/// the 2026-12-09 ratings rule; the evidence posting stands).
/// A family whose census leg has not run contributes exactly
/// one not-yet-checked check — never a silent pass. NIST SSDF
/// producer practices are registry-level and excluded from
/// the score (§4.5); NIST AI RMF and ISO/IEC 42001 carry no
/// per-entry adaptation (§4.7) and the tab says so.
#[component]
fn SecurityPanel(slug: &'static str) -> impl IntoView {
    let card = mcp_card_data(slug);
    let in_census = registry_entry(slug).is_some();

    // A. Estate verification — the census checks of record, verbatim.
    let family_a: Vec<SecCheck> = match card {
        Some(c) if !c.checks.is_empty() => c
            .checks
            .iter()
            .map(|(n, r, b)| {
                sec_check(
                    n,
                    match *r {
                        "pass" => "pass",
                        "fail" => "fail",
                        _ => "not-checked",
                    },
                    b.to_string(),
                )
            })
            .collect(),
        _ => vec![sec_check(
            "Census verification checks",
            "not-checked",
            "This server is not carried in the MCP registry census snapshot, so no verification checks of record exist for it.".to_string(),
        )],
    };

    // B. Provenance & signing (SLSA, RATINGS.md §4.1).
    let family_b: Vec<SecCheck> = vec![
        match card.and_then(|c| c.server_json_sha256) {
            Some(hash) => sec_check(
                "Package hash of record",
                "pass",
                format!("SHA-256 of the member's server.json in the census snapshot: {hash}"),
            ),
            None => sec_check(
                "Package hash of record",
                "not-checked",
                "The census snapshot carries no server.json hash for this server.".to_string(),
            ),
        },
        sec_check(
            "Release signature verified",
            "not-checked",
            "The census signature-verification leg (RATINGS.md §4.1) has not run for this entry; the census verifies signatures, it does not sign.".to_string(),
        ),
        if in_census {
            sec_check(
                "SLSA build level",
                "pass",
                "L1 — provenance exists in the form of the build record + pinned hash (RATINGS.md §4.1). A higher level is posted only when the pipeline's provenance meets it, never aspirationally.".to_string(),
            )
        } else {
            sec_check(
                "SLSA build level",
                "not-checked",
                "No census record exists for this server, so no build level is attested for it.".to_string(),
            )
        },
    ];

    // C–F. One not-yet-checked check per unrun census leg.
    let family_c = vec![sec_check(
        "OpenSSF Scorecard per-check run",
        "not-checked",
        "The Scorecard census leg (RATINGS.md §4.2) has not run for this entry. When it runs, Scorecard's per-check rows post here verbatim — its aggregate is never posted.".to_string(),
    )];
    let family_d = vec![sec_check(
        "OSV dependency scan",
        "not-checked",
        "The OSV scan leg (RATINGS.md §4.3) has not run for this entry: unscanned, not clean. A clean scan posts as a dated negative with findings in CVSS bands.".to_string(),
    )];
    let family_e = vec![sec_check(
        "CycloneDX contents document",
        "not-checked",
        "No CycloneDX contents document of record has been verified for this entry (RATINGS.md §4.4).".to_string(),
    )];
    let family_f = vec![sec_check(
        "Best Practices criteria census",
        "not-checked",
        "The OpenSSF Best Practices criteria have not been census-computed for this entry (RATINGS.md §4.6); formal programme enrolment is a separate Owner decision.".to_string(),
    )];

    let families: Vec<(&'static str, Vec<SecCheck>)> = vec![
        ("Estate verification", family_a),
        ("Provenance & signing (SLSA)", family_b),
        ("Repository posture (OpenSSF Scorecard)", family_c),
        ("Dependency vulnerabilities (OSV)", family_d),
        ("Contents (CycloneDX)", family_e),
        ("Best Practices criteria (OpenSSF)", family_f),
    ];
    let all: Vec<SecCheck> = families
        .iter()
        .flat_map(|(_, checks)| checks.iter().map(|c| sec_check(&c.name, c.result, c.basis.clone())))
        .collect();
    let (score, pass, fail, unchecked) = security_score(&all);
    let checked_at = card.and_then(|c| c.checks_at);
    view! {
        <h2>"Security"</h2>
        <p class="mcp-score">
            {format!("Security score: {score}/100 ({pass} pass · {fail} fail · {unchecked} not yet checked)")}
        </p>
        <p class="mcp-tools-note">
            "Computed from the checks below by the card standard's formula — "
            "floor(100 × pass ÷ (pass + fail + not yet checked)); not-applicable checks are excluded, "
            "and a family whose census leg has not run contributes one not-yet-checked check. "
            "The per-check evidence is the record; the score never travels without its counts."
            {checked_at.map(|at| format!(" Census checks of record ran at {at}."))}
        </p>
        {families
            .into_iter()
            .map(|(title, checks)| {
                view! {
                    <h3>{title}</h3>
                    <figure class="bench">
                        <div class="bench-scroll">
                            <table class="bench-table">
                                <thead>
                                    <tr>
                                        <th>"Check"</th>
                                        <th>"Result"</th>
                                        <th>"Basis"</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {checks
                                        .into_iter()
                                        .map(|c| {
                                            view! {
                                                <tr>
                                                    <td>{c.name}</td>
                                                    <td>{result_word(c.result)}</td>
                                                    <td>{c.basis}</td>
                                                </tr>
                                            }
                                        })
                                        .collect_view()}
                                </tbody>
                            </table>
                        </div>
                    </figure>
                }
            })
            .collect_view()}
        <h3>"Producer practices (NIST SSDF)"</h3>
        <p>
            "Producer pipeline: estate. NIST SSDF SP 800-218 practices are mapped at registry "
            "level, not per entry — SSDF has no per-artefact score and this family is excluded "
            "from the score (RATINGS.md §4.5)."
        </p>
        <p class="mcp-tools-note">
            "NIST AI RMF and ISO/IEC 42001 carry no per-entry adaptation (RATINGS.md §4.7): "
            "the first is an unscored organisational framework; the second certifies an "
            "organisation's management system, and posting it against an entry would misstate "
            "what the certificate means. Their absence here is a decision, not an omission."
        </p>
    }
}

/// The Versions tab of the card: the version of record and the
/// census currency, as found — published, installed, and latest
/// released are three different facts and the tab shows each
/// the registry actually carries, with drift left visible. The
/// recorded version history is the registry's own `versions`
/// record, linked where the snapshot carries the server; an
/// empty history says so. The tab also carries the card's DOI
/// element (SPEC §6): the concept DOI, preferred for citation,
/// and the version DOI of record, each linking doi.org —
/// rendered only where the DOI census verified the record
/// resolving at Zenodo.
#[component]
fn VersionsPanel(slug: &'static str) -> impl IntoView {
    let entry = registry_entry(slug);
    let links = mcp_links(slug);
    let card = mcp_card_data(slug);
    let has_currency =
        card.map(|c| c.published.is_some() || c.installed.is_some() || c.latest_released.is_some()).unwrap_or(false);
    let doi = card.filter(|c| c.doi_state == Some("resolves"));
    view! {
        <h2>"Versions"</h2>
        {has_currency
            .then(|| {
                let card = card.unwrap();
                view! {
                    <figure class="bench mcp-facts">
                        <div class="bench-scroll">
                            <table class="bench-table">
                                <tbody>
                                    {card
                                        .published
                                        .map(|v| {
                                            view! {
                                                <tr>
                                                    <td>"Published"</td>
                                                    <td>{v}</td>
                                                </tr>
                                            }
                                        })}
                                    {card
                                        .installed
                                        .map(|v| {
                                            view! {
                                                <tr>
                                                    <td>"Installed"</td>
                                                    <td>{v}</td>
                                                </tr>
                                            }
                                        })}
                                    {card
                                        .latest_released
                                        .map(|v| {
                                            view! {
                                                <tr>
                                                    <td>"Latest released"</td>
                                                    <td>{v}</td>
                                                </tr>
                                            }
                                        })}
                                </tbody>
                            </table>
                        </div>
                    </figure>
                }
            })}
        {(!has_currency)
            .then(|| {
                links.map(|l| {
                    view! {
                        <p>
                            {l
                                .version
                                .map_or_else(
                                    || l.version_note.unwrap_or("").to_string(),
                                    |v| format!("Version of record (server.json): {v}"),
                                )}
                        </p>
                    }
                })
            })}
        {entry.map(|_| {
            let n = card.map(|c| c.history_count).unwrap_or(0);
            view! {
                <p class="mcp-tools-note">
                    {if n == 0 {
                        "The registry's recorded version history for this server is empty — the published version above is the only version it carries."
                            .to_string()
                    } else {
                        format!("The registry's recorded version history carries {n} earlier version(s).")
                    }}
                    " Machine record: "
                    <a href=format!("/registry/v0.1/servers/{slug}/versions")>"versions"</a>
                </p>
            }
        })}
        {doi.map(|c| {
            view! {
                <h3>"DOI"</h3>
                {c
                    .concept_doi
                    .map(|d| {
                        view! {
                            <p>
                                "Concept DOI (cite this): "
                                <a href=format!("https://doi.org/{d}")>{d}</a>
                            </p>
                        }
                    })}
                {c
                    .version_doi
                    .map(|d| {
                        view! {
                            <p>
                                "Version DOI of record: "
                                <a href=format!("https://doi.org/{d}")>{d}</a>
                                {links
                                    .map(|l| format!(" — {}", l.doi_note))}
                            </p>
                        }
                    })}
                <p class="mcp-tools-note">
                    "Verified resolving in the DOI census (registry/doi-census.json, via Zenodo's API). "
                    "The publisher identity of record is the About page's identity section "
                    <a href="/about#identity">"/about#identity"</a>
                    ", sourced from content/cv.toml — the same source this card's DOI furniture syncs with."
                </p>
            }
        })}
    }
}

/// The Skills tab of the card: the skills aligned to this
/// server in the Skills Registry — served over MCP (skills
/// over MCP, SEP-2640) by gunsmith, the serving registry of
/// record — each linked to its registry page and its machine
/// record. The alignment is generated data (`mcp_card_data`),
/// derived from the skills' own names under the estate naming
/// convention (see the generator's report); a server with no
/// aligned skill says so plainly.
#[component]
fn SkillsPanel(slug: &'static str, display: String) -> impl IntoView {
    let skills: &[&'static str] = mcp_card_data(slug).map(|c| c.skills).unwrap_or(&[]);
    view! {
        <h2>"Skills"</h2>
        <p class="mcp-tools-note">
            "Skills aligned to " {display} " in the Skills Registry (snapshot "
            {SKILL_SNAPSHOT_ID}
            ") — served over MCP under skills over MCP (SEP-2640) by gunsmith, the serving registry of record."
        </p>
        {skills
            .is_empty()
            .then(|| view! { <p>"No skills in the Skills Registry are aligned to this server yet."</p> })}
        {(!skills.is_empty())
            .then(|| {
                view! {
                    <figure class="bench">
                        <div class="bench-scroll">
                            <table class="bench-table">
                                <thead>
                                    <tr>
                                        <th>"Skill"</th>
                                        <th>"What it does"</th>
                                        <th>"Record"</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {skills
                                        .iter()
                                        .copied()
                                        .map(|name| {
                                            let desc = skill_entry(name).map(|e| e.description).unwrap_or("");
                                            view! {
                                                <tr>
                                                    <td>
                                                        <a href=format!("/solutions/skills/{name}")>{name}</a>
                                                    </td>
                                                    <td>{desc}</td>
                                                    <td>
                                                        <a href=format!("/registry/skills/v1/{name}.json")>"JSON"</a>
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
            })}
    }
}

/// One server's page — the unified MCP card (the wannier
/// `cells/mcp-card` standard): a header block with the server's
/// badges, then six tabs — Overview · Tools · Versions ·
/// Security · Playground · Skills. No price tab exists in the
/// standard. The Playground tab is a placeholder: present in
/// the tab bar, labelled not-yet-functional, with no controls —
/// nothing on it pretends to work. The Skills tab lists the
/// skills aligned to this server in the Skills Registry
/// (skills over MCP, SEP-2640; data in `mcp_card_data`,
/// generated from the registry snapshots), each linked to its
/// registry page; a server with no aligned skills says so
/// plainly.
#[component]
fn McpPage(server: &'static McpServer, detail: &'static McpDetail) -> impl IntoView {
    let name = server.name;
    let display = mcp_display_name(name);
    let display_skills = display.clone();
    let display_playground = display.clone();
    let links = mcp_links(detail.slug);
    let entry = registry_entry(detail.slug);
    let card = mcp_card_data(detail.slug);
    let version_badge = entry.map(|e| e.version).or_else(|| links.and_then(|l| l.version));
    let tool_count =
        entry.and_then(|e| e.tool_count).or_else(|| (!detail.tools.is_empty()).then_some(detail.tools.len() as u32));
    let transport_badge =
        card.and_then(|c| c.transport).map(|t| if t == "stdio" { "Local · stdio".to_string() } else { t.to_string() });
    view! {
        <Title text=format!("{display} MCP - Qompass AI") />
        <section class="page mcp-page">
            <p class="page-bearing">"CHART — THE FLEET / MCP SERVERS"</p>
            <h1>{display}</h1>
            <p class="page-lede">{server.role}</p>
            <p class="mcp-badges">
                <span class="mcp-badge">{server.status}</span>
                {version_badge
                    .map(|v| view! { <span class="mcp-badge">{format!("v{v}")}</span> })}
                {transport_badge.map(|t| view! { <span class="mcp-badge">{t}</span> })}
                {tool_count
                    .map(|n| view! { <span class="mcp-badge">{format!("{n} tools")}</span> })}
            </p>
            <div class="mcp-tabs">
                <input type="radio" name="mcp-tab" id="mcp-tab-overview" checked="checked" />
                <label for="mcp-tab-overview">"Overview"</label>
                <input type="radio" name="mcp-tab" id="mcp-tab-tools" />
                <label for="mcp-tab-tools">"Tools"</label>
                <input type="radio" name="mcp-tab" id="mcp-tab-versions" />
                <label for="mcp-tab-versions">"Versions"</label>
                <input type="radio" name="mcp-tab" id="mcp-tab-security" />
                <label for="mcp-tab-security">"Security"</label>
                <input type="radio" name="mcp-tab" id="mcp-tab-playground" />
                <label for="mcp-tab-playground">"Playground"</label>
                <input type="radio" name="mcp-tab" id="mcp-tab-skills" />
                <label for="mcp-tab-skills">"Skills"</label>
                <div class="mcp-panel mcp-panel-overview">
            <figure class="bench mcp-facts">
                <div class="bench-scroll">
                    <table class="bench-table">
                        <tbody>
                            <tr>
                                <td>"Status"</td>
                                <td>{server.status}</td>
                            </tr>
                            <tr>
                                <td>"Standing"</td>
                                <td>{server.detail}</td>
                            </tr>
                            {links.map(|l| {
                                view! {
                                    <tr>
                                        <td>"Version"</td>
                                        <td>
                                            {l.version.map_or_else(
                                                || l.version_note.unwrap_or("").to_string(),
                                                |v| format!("{v} — version of record (server.json)"),
                                            )}
                                        </td>
                                    </tr>
                                }
                            })}
                            {server
                                .href
                                .map(|href| {
                                    view! {
                                        <tr>
                                            <td>"Source"</td>
                                            <td>
                                                <a href=href>"GitHub"</a>
                                            </td>
                                        </tr>
                                    }
                                    .into_any()
                                })
                                .or_else(|| {
                                    links.and_then(|l| l.source_note).map(|note| {
                                        view! {
                                            <tr>
                                                <td>"Source"</td>
                                                <td>{note}</td>
                                            </tr>
                                        }
                                        .into_any()
                                    })
                                })}
                            {links.map(|l| {
                                view! {
                                    <tr>
                                        <td>"DOI"</td>
                                        <td>
                                            {l.doi
                                                .map(|doi| {
                                                    view! {
                                                        <span>
                                                            <a href=format!("https://doi.org/{doi}")>
                                                                {doi}
                                                            </a>
                                                            {" — "}
                                                            {l.doi_note}
                                                        </span>
                                                    }
                                                    .into_any()
                                                })
                                                .unwrap_or_else(|| {
                                                    view! { <span>{l.doi_note}</span> }.into_any()
                                                })}
                                        </td>
                                    </tr>
                                }
                            })}
                            {links.map(|l| {
                                view! {
                                    <tr>
                                        <td>"crates.io"</td>
                                        <td>
                                            {l.crates
                                                .map(|(crate_name, crate_version)| {
                                                    view! {
                                                        <a
                                                            href=format!(
                                                                "https://crates.io/crates/{crate_name}",
                                                            )
                                                        >
                                                            {format!("{crate_name} {crate_version}")}
                                                        </a>
                                                    }
                                                    .into_any()
                                                })
                                                .unwrap_or_else(|| {
                                                    view! { <span>{l.crates_note.unwrap_or("")}</span> }
                                                        .into_any()
                                                })}
                                        </td>
                                    </tr>
                                }
                            })}
                            {server
                                .registry
                                .map(|href| {
                                    view! {
                                        <tr>
                                            <td>"Registry"</td>
                                            <td>
                                                <a href=href>"MCP Registry"</a>
                                                {links
                                                    .and_then(|l| l.registry_listed)
                                                    .map(|listed| {
                                                        format!(" — lists {listed} (latest)")
                                                    })}
                                                {links
                                                    .and_then(|l| l.registry_note)
                                                    .map(|note| format!(". {note}"))}
                                            </td>
                                        </tr>
                                    }
                                    .into_any()
                                })
                                .or_else(|| {
                                    links.and_then(|l| l.registry_note).map(|note| {
                                        view! {
                                            <tr>
                                                <td>"Registry"</td>
                                                <td>{note}</td>
                                            </tr>
                                        }
                                        .into_any()
                                    })
                                })}
                        </tbody>
                    </table>
                </div>
            </figure>
            {crate::pages::diagrams::mcp_diagram(detail.slug).map(|svg| {
                view! {
                    <figure class="study-graphic">
                        {svg}
                        <figcaption class="study-graphic-caption">
                            {crate::pages::diagrams::mcp_caption(detail.slug)}
                        </figcaption>
                    </figure>
                }
            })}
            {registry_entry(detail.slug).map(|entry| view! { <RegistrySection entry=entry /> })}
                    <h2>"What it does"</h2>
            <p>{detail.note}</p>
            <h2>"Quickstart"</h2>
            {detail
                .launch
                .map(|(command, args)| {
                    let json = config_json(name, command, args);
                    view! {
                        <pre class="mcp-config">
                            <code>{json}</code>
                        </pre>
                    }
                    .into_any()
                })
                .or_else(|| {
                    detail.no_launch.map(|text| {
                        view! { <p>{text}</p> }.into_any()
                    })
                })}
            <ComplianceSection slug=detail.slug />
                </div>
                <div class="mcp-panel mcp-panel-tools">
            {(detail.slug == "fathom")
                .then(|| {
                    view! { <FathomDoc /> }
                })}
            {(detail.slug != "fathom" && !detail.tools.is_empty())
                .then(|| {
                    view! {
                        <h2>"Tools"</h2>
                        {detail
                            .tools_note
                            .map(|note| view! { <p class="mcp-tools-note">{note}</p> })}
                        <figure class="bench">
                            <div class="bench-scroll">
                                <table class="bench-table">
                                    <thead>
                                        <tr>
                                            <th>"Tool"</th>
                                            <th>"What it does"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {detail
                                            .tools
                                            .iter()
                                            .map(|t| {
                                                view! {
                                                    <tr>
                                                        <td>
                                                            <code>{t.name}</code>
                                                        </td>
                                                        <td>{t.desc}</td>
                                                    </tr>
                                                }
                                            })
                                            .collect_view()}
                                    </tbody>
                                </table>
                            </div>
                        </figure>
                    }
                })}
            {(detail.slug == "ghidra-bridge")
                .then(|| {
                    view! {
                        <p>
                            "The parity census lives with "
                            <a href="/solutions/mcp/fathom">"fathom's tool documentation"</a>
                            "."
                        </p>
                    }
                })}
                </div>
                <div class="mcp-panel mcp-panel-versions">
                    <VersionsPanel slug=detail.slug />
                </div>
                <div class="mcp-panel mcp-panel-security">
                    <SecurityPanel slug=detail.slug />
                </div>
                <div class="mcp-panel mcp-panel-playground">
                    <h2>"Playground"</h2>
                    <p class="mcp-playground-note">
                        <strong>"Coming soon — not functional yet."</strong>
                        " This tab will host an in-browser playground for trying "
                        {display_playground}
                        "'s tools. Nothing here connects to a server today: "
                        "the tab carries no controls, and no tool call is made from this page."
                    </p>
                </div>
                <div class="mcp-panel mcp-panel-skills">
                    <SkillsPanel slug=detail.slug display=display_skills />
                </div>
            </div>
            <p class="mcp-back">
                <a href="/solutions/mcp">"← MCP servers"</a>
            </p>
        </section>
    }
}

/// The dispatch: `/solutions/mcp/:name` renders that server's page, or
/// the standard fallback for a name the roster does not carry.
#[component]
pub fn McpDispatch() -> impl IntoView {
    let params = use_params_map();
    let slug = params.with(|map| map.get("name")).unwrap_or_default();
    match (mcp_server(&slug), mcp_detail(&slug)) {
        (Some(server), Some(detail)) => view! { <McpPage server=server detail=detail /> }.into_any(),
        _ => view! {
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
    fn security_score_is_the_card_formula() {
        let mk = |r: &'static str| sec_check("c", r, String::new());
        // validation half: known rows, known scores
        assert_eq!(security_score(&[mk("pass"), mk("pass")]), (100, 2, 0, 0));
        assert_eq!(security_score(&[mk("pass"), mk("fail")]), (50, 1, 1, 0));
        assert_eq!(security_score(&[]), (0, 0, 0, 0));
        // adversarial half: unrun checks earn no credit
        assert_eq!(security_score(&[mk("pass"), mk("not-checked")]), (50, 1, 0, 1));
        assert_eq!(security_score(&[mk("not-checked")]), (0, 0, 0, 1));
        assert_eq!(security_score(&[mk("fail"), mk("not-checked")]), (0, 0, 1, 1));
    }

    #[test]
    fn every_roster_server_has_card_data_and_resolvable_skills() {
        assert_eq!(MCP_CARD_DATA.len(), MCP_SERVERS.len());
        for s in MCP_SERVERS {
            let slug = mcp_slug(s.name);
            let card = mcp_card_data(&slug).unwrap_or_else(|| panic!("{slug}: no card data"));
            for name in card.skills {
                assert!(skill_entry(name).is_some(), "{slug}: aligned skill {name} is not a published registry entry");
            }
            if card.doi_state == Some("resolves") {
                assert!(card.version_doi.is_some(), "{slug}: resolving state without a version DOI");
                assert!(card.concept_doi.is_some(), "{slug}: resolving state without a concept DOI");
            }
        }
    }

    #[test]
    fn every_roster_server_has_a_detail_page() {
        assert_eq!(MCP_DETAILS.len(), MCP_SERVERS.len());
        for s in MCP_SERVERS {
            let slug = mcp_slug(s.name);
            assert!(mcp_detail(&slug).is_some(), "{}", s.name);
            assert!(mcp_server(&slug).is_some(), "{}", s.name);
        }
    }

    #[test]
    fn every_roster_server_has_links_and_a_diagram() {
        assert_eq!(MCP_LINKS.len(), MCP_SERVERS.len());
        for s in MCP_SERVERS {
            let slug = mcp_slug(s.name);
            let l = mcp_links(&slug).unwrap_or_else(|| panic!("{}", s.name));
            assert!(!l.doi_note.is_empty(), "{}", s.name);
            if let Some(doi) = l.doi {
                assert!(doi.starts_with("10.5281/zenodo."), "{}: {doi}", s.name);
            }
            if l.version.is_none() {
                assert!(l.version_note.is_some(), "{}", s.name);
            }
            if l.crates.is_none() {
                assert!(l.crates_note.is_some(), "{}", s.name);
            }
            if l.registry_listed.is_none() {
                assert!(l.registry_note.is_some(), "{}", s.name);
            }
            assert!(crate::pages::diagrams::mcp_has_diagram(&slug), "{}", s.name);
            assert!(!crate::pages::diagrams::mcp_caption(&slug).is_empty(), "{}", s.name);
            assert!(crate::pages::diagrams::known(&format!("mcp-{slug}")), "{}", s.name);
        }
    }

    #[test]
    fn launchable_servers_carry_tools_or_a_tools_note() {
        for d in MCP_DETAILS {
            if d.launch.is_some() && d.slug != "fathom" {
                assert!(!d.tools.is_empty() || d.tools_note.is_some(), "{}", d.slug);
            }
            if d.launch.is_none() {
                assert!(d.no_launch.is_some(), "{}", d.slug);
            }
        }
    }

    #[test]
    fn config_json_is_the_launch_verbatim() {
        let json = config_json("fathom", "/x/fathom", &["serve"]);
        assert!(json.contains("\"command\": \"/x/fathom\""), "{json}");
        assert!(json.contains("\"args\": [\"serve\"]"), "{json}");
    }

    #[test]
    fn every_roster_server_has_a_compliance_record() {
        use crate::pages::compliance_data::COMPLIANCE;
        assert_eq!(COMPLIANCE.len(), MCP_SERVERS.len());
        for s in MCP_SERVERS {
            let slug = mcp_slug(s.name);
            let comp = compliance_for(&slug).unwrap_or_else(|| panic!("{}", s.name));
            assert_eq!(comp.statuses.chars().count(), CHECKLIST_ROWS.len(), "{}", s.name);
            assert!(comp.statuses.chars().all(|c| "PHGNU".contains(c)), "{}", s.name);
            assert!(!comp.standing.is_empty(), "{}", s.name);
        }
    }

    #[test]
    fn compliance_statuses_match_the_sweep_evidence() {
        fn status(slug: &str, row_id: &str) -> char {
            let comp = compliance_for(slug).expect(slug);
            let idx = CHECKLIST_ROWS.iter().position(|r| r.id == row_id).expect(row_id);
            comp.statuses.chars().nth(idx).expect(row_id)
        }
        // Modern-era lifecycle: the dual-era three pass discover,
        // the legacy-only servers gap it.
        for slug in ["phlow", "lumen", "twilight"] {
            assert_eq!(status(slug, "1.1"), 'P', "{slug}");
        }
        for slug in ["fathom", "periscope", "lupin", "phaedrus", "vongola"] {
            assert_eq!(status(slug, "1.1"), 'G', "{slug}");
        }
        // Servers the sweep could not probe are never marked passing.
        for slug in [
            "atelier",
            "bloch",
            "broadside",
            "buccaneer",
            "bunker",
            "seahawk",
            "slipway",
            "tackle",
            "theodolite",
            "volta",
            "ghidra-bridge",
        ] {
            assert_eq!(status(slug, "1.1"), 'U', "{slug}");
            assert_eq!(status(slug, "4.1"), 'U', "{slug}");
        }
        // Packaging rows read from each published server's server.json.
        for slug in ["eigenstyle", "fathom", "lumen", "lupin", "periscope", "phaedrus", "phlow"] {
            assert_eq!(status(slug, "9.1"), 'P', "{slug}");
        }
    }
}

/// The MCP Registry's member table — `/solutions/mcp`: the estate
/// table itself, with the reading rules stated once. Every
/// per-server page links back here, and the prerenderer scrapes
/// this page's table for the per-server routes.
#[component]
pub fn McpIndex() -> impl IntoView {
    view! {
        <Title text="MCP Registry - Qompass AI" />
        <section class="page">
            <p class="page-bearing">"CHART — THE FLEET, BY PROTOCOL"</p>
            <h1>"MCP Registry"</h1>
            <p class="page-lede">
                "The registry's member table: every Model Context Protocol server "
                "in the estate, with its standing, generated from the fleet census. "
                "Presentation follows the estate's evidence rule — the Elson S. Floyd "
                "Standard for MCP Presentation and Records: every claim carries its "
                "basis, grades attach to releases rather than servers, and a server "
                "the evidence could not probe reads “Not probed”, never a quiet pass. "
                "In October 2026 the fleet migrated to rmcp and the modern protocol "
                "era only (2026-07-28); the registry bundles named “Published” are "
                "the published builds, and each server's page says where its code "
                "has moved since."
            </p>
            <McpServers />
            <p class="mcp-tools-note">
                "Registry snapshot " {REGISTRY_SNAPSHOT_ID} " · generated " {REGISTRY_GENERATED_AT}
                " · machine index: "
                <a href="/registry/v0.1/servers/index.json">"/registry/v0.1/servers"</a>
                " · change feed: "
                <a href="/registry/changes.atom">"/registry/changes.atom"</a>
            </p>
            <p>
                "Each server's name links to its page: its standing, the exact client "
                "config where a verified launch command exists — and plain words "
                "where none does — its tool list, and its spec-compliance record."
            </p>
        </section>
    }
}
