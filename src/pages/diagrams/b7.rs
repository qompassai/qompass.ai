//! Batch 7 concept diagrams — one per MCP server page
//! (`/solutions/mcp/<slug>`): how that server works. Owned ids are
//! listed in `IDS`; the registry in `diagrams.rs` delegates here.
//! Follow the authoring contract in that module's header: `gfx-*`
//! classes only, text at 10.5px or larger at viewBox scale, motion
//! only via the stylesheet's reduced-motion-gated classes, and
//! every figure must read correctly as a static diagram.
//!
//! The layout is the family idiom — caller, the server as the hot
//! panel, the thing it fronts, and the invariant on the badge —
//! because every one of these servers is an MCP front for something.
//! What differs per diagram is the mechanism drawn: each entry's
//! stages, endpoints, and invariant are traced from that server's
//! own page record in `mcp_pages` (its note and tool list), never
//! invented for the figure.

use leptos::prelude::*;

/// The diagram ids this module owns.
pub const IDS: &[&str] = &[
    "mcp-atelier",
    "mcp-bacchetta",
    "mcp-blender-gate",
    "mcp-bloch",
    "mcp-broadside",
    "mcp-buccaneer",
    "mcp-bunker",
    "mcp-cartone",
    "mcp-eigenstyle",
    "mcp-fathom",
    "mcp-ghidra-bridge",
    "mcp-ghost",
    "mcp-glass-face",
    "mcp-gunsmith",
    "mcp-lumen",
    "mcp-lupin",
    "mcp-maglia",
    "mcp-meister",
    "mcp-ontrack",
    "mcp-overrule",
    "mcp-periscope",
    "mcp-phaedrus",
    "mcp-phlow",
    "mcp-qonfig",
    "mcp-qudit",
    "mcp-qxet",
    "mcp-pratique",
    "mcp-seahawk",
    "mcp-sinfonia",
    "mcp-slipway",
    "mcp-spina",
    "mcp-tackle",
    "mcp-theodolite",
    "mcp-twilight",
    "mcp-volta",
    "mcp-vongola",
];

/// The bare `<svg>` for one of this module's ids, or `None`.
pub fn diagram(id: &'static str) -> Option<AnyView> {
    spec(id.strip_prefix("mcp-")?).map(render)
}

/// The diagram for a roster slug ("ghidra-bridge"), or `None`.
pub fn for_slug(slug: &str) -> Option<AnyView> {
    spec(slug).map(render)
}

/// Whether a diagram is registered for this roster slug — the
/// integrity check the page tests use, without building a view.
pub fn has_diagram(slug: &str) -> bool {
    spec(slug).is_some()
}

/// The caption for a roster slug's diagram, or "" when none.
pub fn caption(slug: &str) -> &'static str {
    spec(slug).map_or("", |f| f.caption)
}

/// One server's flow, as data: the caller on the left, the server's
/// own stages in the hot panel, what it fronts on the right, and
/// the invariant the badge carries.
struct Flow {
    title: &'static str,
    caller_head: &'static str,
    caller_lines: &'static [&'static str],
    server_head: &'static str,
    server_lines: &'static [&'static str],
    target_head: &'static str,
    target_lines: &'static [&'static str],
    badge: &'static str,
    notes: [&'static str; 2],
    aria: &'static str,
    caption: &'static str,
}

fn spec(slug: &str) -> Option<Flow> {
    Some(match slug {
        "atelier" => Flow {
            title: "PROFILE IN — STAMPED MEDIA OUT",
            caller_head: "MCP CLIENT",
            caller_lines: &["image · video · music", "one lane per profile"],
            server_head: "ATELIER",
            server_lines: &["profile: qompass | ntranch", "ComfyUI backend trait", "every output stamped"],
            target_head: "COMFYUI",
            target_lines: &["SDXL workflows (iris)", "A6000 · loopback only", "started on demand"],
            badge: "FOLDED INTO LUMEN 2026-10-27 — THIS PAGE IS THE DESIGN RECORD",
            notes: [
                "A caller cannot switch profiles per request: the profile is chosen at",
                "launch, and the generation module now ships inside lumen.",
            ],
            aria: "Diagram: atelier takes media requests under one launch-time lane profile (qompass or ntranch), runs them through a ComfyUI backend started on demand on the A6000 over loopback, and stamps every output with its profile. It folded into lumen on 2026-10-27.",
            caption: "Atelier's design: one server, two launch-time lane profiles, a ComfyUI backend started on demand — folded into Lumen in October 2026.",
        },
        "bacchetta" => Flow {
            title: "INVENTORY → GATE → PROVISION",
            caller_head: "OPERATOR",
            caller_lines: &["device questions", "gated action requests"],
            server_head: "BACCHETTA",
            server_lines: &["inventory + diagnostics", "decide() gate", "12 tools · 6 groups"],
            target_head: "HOUSEHOLD FLEET",
            target_lines: &["Android · Windows · iOS", "iOS by real MDM"],
            badge: "NO MUTATION WITHOUT OPERATOR APPROVAL",
            notes: [
                "Reads flow ungated; register, install, update, reboot, and MDM push",
                "pass the gate first — capability checked before approval is read.",
            ],
            aria: "Diagram: an operator asks bacchetta for device inventory and diagnostics and requests gated actions; bacchetta's pure decide() gate checks that the device declares the capability and that operator approval is present before any register, install, update, reboot, or MDM push reaches the Android, Windows, and iOS fleet.",
            caption: "Bacchetta: remote device provisioning — inventory and diagnostics for the fleet, with every mutation behind an operator-approval gate.",
        },
        "blender-gate" => Flow {
            title: "READ FREELY — EXECUTION PASSES THE GATE",
            caller_head: "AGENT CLIENT",
            caller_lines: &["scene questions", "gated code requests"],
            server_head: "BLENDER-GATE",
            server_lines: &["20 read + session tools", "single-writer lock", "decide() gate + audit"],
            target_head: "LIVE BLENDER",
            target_lines: &["add-on over loopback", "the open .blend file"],
            badge: "EXECUTE_CODE IS DEFAULT-DENY, GATED, AND AUDITED",
            notes: [
                "Reads and renders flow through the session lock; a code-execution call",
                "is decided by policy first and written to the audit log either way.",
            ],
            aria: "Diagram: an agent client asks blender-gate scene questions and gated code requests; the server serves twenty read and session tools under a single-writer lock, and routes code execution through a decide() gate with audit, into a live Blender instance over loopback.",
            caption: "Blender-gate: read tools and a session lock in front of a live Blender, with an audited default-deny gate on code execution.",
        },
        "bloch" => Flow {
            title: "PROPOSE → GATE → PROMOTE → RECALL",
            caller_head: "ESTATE SERVERS",
            caller_lines: &["agents + servers", "file lessons here"],
            server_head: "BLOCH",
            server_lines: &["roadmaps · idea register", "memory_propose (inbox)", "memory_promote gate"],
            target_head: "LEARNING RECORD",
            target_lines: &["lessons with labels", "stable roadmap IDs"],
            badge: "NOTHING ENTERS MEMORY WITHOUT THE PROMOTE GATE",
            notes: [
                "memory_propose is the only write channel, and it lands in the inbox;",
                "promotion is a gated act, and lessons carry their lane labels from birth.",
            ],
            aria: "Diagram: estate servers and agents file lessons into bloch by memory_propose, its only write channel, which lands in an inbox; a gated memory_promote act moves a lesson into the learning record of roadmaps, ideas, and labelled lessons that the fleet recalls.",
            caption: "Bloch: the estate's learning record — proposals enter through a gate, and promoted lessons are what the fleet recalls.",
        },
        "broadside" => Flow {
            title: "BUILD → VERIFY → DEPLOY, BY HASH",
            caller_head: "OPERATOR",
            caller_lines: &["this site's pipeline", "one dist hash at a time"],
            server_head: "BROADSIDE",
            server_lines: &["build + build receipt", "verify: the gate battery", "deploy one dist hash"],
            target_head: "QOMPASS.AI LIVE",
            target_lines: &["the deployed site", "signed JWKS + honeypot"],
            badge: "DEPLOY ONLY AGAINST A PASSING VERIFY RECEIPT FOR THAT HASH",
            notes: [
                "Verify checks tests, data freshness, citations, and the JWKS against",
                "the signed key record; deploy refuses any hash verify has not passed.",
            ],
            aria: "Diagram: an operator drives broadside, this website's own pipeline server: build produces a dist tree and a build receipt, verify runs the gate battery over that hash, and deploy ships only a hash with a passing verify receipt to the live qompass.ai site.",
            caption: "Broadside: this website's own pipeline — build, verify, and deploy, bound together by content hash and receipt.",
        },
        "buccaneer" => Flow {
            title: "AUTHORIZE → ASSESS → RECORD",
            caller_head: "OPERATOR",
            caller_lines: &["authorized scope only", "scan requests"],
            server_head: "BUCCANEER",
            server_lines: &["rose-first local models", "deterministic allow/deny", "findings + run record"],
            target_head: "ASSESSMENT TARGETS",
            target_lines: &["systems under test", "chains into fathom"],
            badge: "DETERMINISTIC AUTHORIZATION GATES — NO TELEMETRY",
            notes: [
                "An autonomous penetration-testing agent in Rust: local models by",
                "default, and every action passes the allow/deny gate before it runs.",
            ],
            aria: "Diagram: an operator scopes an assessment; buccaneer runs rose-first local models behind a deterministic allow/deny gate over the declared scope, produces findings and a run record in SARIF, and chains into fathom for evidence. No telemetry.",
            caption: "Buccaneer: a security-assessment engine — rose-first models behind deterministic authorization gates, with a full run record.",
        },
        "bunker" => Flow {
            title: "SIGN → VERIFY → RE-DECIDE → EXECUTE",
            caller_head: "A HUMAN SIGNER",
            caller_lines: &["one manifest", "per action"],
            server_head: "BUNKER",
            server_lines: &["labels decide the flow", "verify + revocation check", "re-decide at dispatch"],
            target_head: "CONSEQUENTIAL ACTS",
            target_lines: &["delete · publish · send", "only in the envelope"],
            badge: "A BLOCK IS FINAL — THE DECISION RE-RUNS AT DISPATCH",
            notes: [
                "OpenAPPA/flowguard labels decide whether an action may flow at all;",
                "the executor consumes the nonce and re-runs the decision at dispatch.",
            ],
            aria: "Diagram: a human signs one canonical manifest per action; bunker checks the OpenAPPA and flowguard labels, verifies the signature and revocation freshness, consumes the nonce, and re-runs the decision at dispatch before executing a consequential action such as delete, publish, or send.",
            caption: "Bunker: the executor end of the signed-authority chain — a signed manifest, verified and re-decided at dispatch.",
        },
        "cartone" => Flow {
            title: "SUBMIT → QUEUE → GATE → LEDGER",
            caller_head: "CLIENTS",
            caller_lines: &["image · video · TTS", "submit_job"],
            server_head: "CARTONE",
            server_lines: &["job queue", "decide() gate", "per-job cost ledger"],
            target_head: "GENERATION ROUTES",
            target_lines: &["image providers", "video + TTS routes"],
            badge: "EVERY JOB CARRIES ITS COST IN THE LEDGER",
            notes: [
                "Clients submit jobs and poll them by id; the broker queues each job,",
                "passes it through its gate, and writes its cost to the ledger.",
            ],
            aria: "Diagram: clients submit generation jobs to cartone over image, video, and TTS routes; cartone queues each job, passes it through its decide() gate to the route, and keeps a per-job cost ledger — the fleet's spend record for generated media.",
            caption: "Cartone: the generation broker — a job queue over image, video, and TTS routes, with a per-job cost ledger.",
        },
        "eigenstyle" => Flow {
            title: "CORPUS → FINGERPRINT → DRAFT CHECK",
            caller_head: "DRAFTER",
            caller_lines: &["an author + agents", "drafts to check"],
            server_head: "EIGENSTYLE",
            server_lines: &["exemplar bank", "measured fingerprint", "check_draft"],
            target_head: "THE VOICE PROFILE",
            target_lines: &["corpus + fingerprint", "specs for the style"],
            badge: "DRAFTS ARE CHECKED AGAINST THE MEASURED FINGERPRINT",
            notes: [
                "Samples are ingested into the corpus; the fingerprint is recomputed",
                "from measurement, and a draft is scored against it before it ships.",
            ],
            aria: "Diagram: an author or agent ingests writing samples into eigenstyle's corpus; the server maintains an exemplar bank and a measured stylometric fingerprint, and check_draft scores a new draft against that measured profile.",
            caption: "Eigenstyle: a personal voice profile as a tool — an exemplar bank, a measured fingerprint, and draft checking.",
        },
        "fathom" => Flow {
            title: "CENSUS → ANALYSIS → EVIDENCE",
            caller_head: "AGENT",
            caller_lines: &["MCP + A2A callers", "artifacts to examine"],
            server_head: "FATHOM",
            server_lines: &["artifact census", "provider engines", "fail-closed policy gate"],
            target_head: "TARGET ARTIFACTS",
            target_lines: &["binaries + bundles", "headless analysis"],
            badge: "EVERY FINDING CARRIES ITS EVIDENCE",
            notes: [
                "Findings are evidence envelopes — what was observed, where, and how —",
                "and the policy gate fails closed when a provider cannot support a claim.",
            ],
            aria: "Diagram: an agent hands fathom an artifact; fathom censuses it, runs provider engines over it in headless analysis, and returns evidence-carrying findings through a fail-closed policy gate, over MCP and A2A.",
            caption: "Fathom: reverse engineering for agents — census, provider analysis, and evidence-carrying findings behind a fail-closed gate.",
        },
        "ghidra-bridge" => Flow {
            title: "STDIO IN — HTTP TO THE PLUGIN",
            caller_head: "DIVER",
            caller_lines: &["declares the bridge", "stdio client"],
            server_head: "GHIDRA BRIDGE",
            server_lines: &["stdio ⇄ HTTP relay", "GhidraMCP tool surface", "no headless launch"],
            target_head: "GHIDRA GUI",
            target_lines: &["the running IDE", "plugin HTTP surface"],
            badge: "UPSTREAM PROJECT — DECLARED AND USED, NOT A QOMPASS PRODUCT",
            notes: [
                "The bridge fronts the GhidraMCP plugin inside a running Ghidra GUI;",
                "the estate declares it in Diver, and fathom carries the parity census.",
            ],
            aria: "Diagram: Diver declares the Ghidra bridge, an upstream stdio server that relays to the GhidraMCP plugin's HTTP surface inside a running Ghidra GUI. It is not a Qompass product and cannot launch headless.",
            caption: "The Ghidra bridge: an upstream stdio front for the GhidraMCP plugin in a running Ghidra GUI.",
        },
        "ghost" => Flow {
            title: "OBSERVE FREELY \u{2014} ACT UNDER THE GUARD",
            caller_head: "OPERATOR",
            caller_lines: &["host questions", "guarded action requests"],
            server_head: "GHOST",
            server_lines: &["observe: read-only", "action: approval-bound", "21 ghost_* tools"],
            target_head: "GHOST HOST",
            target_lines: &["dovecot \u{b7} postfix \u{b7} rspamd", "the mail host"],
            badge: "EVERY ACTION BEHIND AN APPROVAL BOUND TO ITS DIGEST",
            notes: [
                "Observe-class tools are read-only and flow freely; every action-class",
                "call runs only behind an operator approval bound to the action's digest.",
            ],
            aria: "Diagram: an operator asks ghost host questions and requests guarded actions; ghost serves its observe tools read-only and routes every action through the approval guard, bound to the action's digest, before it touches the dovecot, postfix, and rspamd mail host.",
            caption: "Ghost: the mail host's control plane \u{2014} observe freely, act only under the guard.",
        },
        "glass-face" => Flow {
            title: "STATUS \u{b7} PROBES \u{b7} CAPABILITY REPORT",
            caller_head: "FLEET OPERATOR",
            caller_lines: &["which face is up?", "what can it render?"],
            server_head: "GLASS-FACE",
            server_lines: &["server status", "doctor probes", "capability report"],
            target_head: "GLASS SERVERS",
            target_lines: &["hbbs rendezvous", "hbbr relay"],
            badge: "ONE OBSERVATION CORE \u{2014} MCP \u{b7} A2A \u{b7} TUI \u{b7} GUI",
            notes: [
                "Four faces read from one observation core, so every face reports",
                "the same host: status, probes, and the per-platform backend matrix.",
            ],
            aria: "Diagram: an operator asks glass-face for the state of the Qompass AI Glass rendezvous and relay servers; glass-face answers with server status, doctor probes, and a render and compute capability report with the per-platform backend matrix, over MCP, A2A, TUI, and GUI faces on one observation core.",
            caption: "Glass-face: status, doctor probes, and a capability report for the Glass rendezvous and relay servers.",
        },
        "gunsmith" => Flow {
            title: "CENSUS \u{2192} VERIFY \u{2192} REGENERATE",
            caller_head: "FLEET OPERATORS",
            caller_lines: &["is this card true?", "regenerate it"],
            server_head: "GUNSMITH",
            server_lines: &["censuses the /opt fleet", "card \u{2194} tools/list verify", "card regeneration"],
            target_head: "FLEET MANIFESTS",
            target_lines: &["agent cards", "the skills census"],
            badge: "CARDS ARE VERIFIED AGAINST THE LIVE SURFACE, NEVER TRUSTED",
            notes: [
                "A card that disagrees with its server's live tools/list is a",
                "finding with diffs, and regeneration rebuilds it from that surface.",
            ],
            aria: "Diagram: gunsmith censuses the /opt fleet, verifies each member's agent card against its live tools/list, and regenerates cards from the live surface; it also censuses skills and serves them over MCP.",
            caption: "Gunsmith: the fleet's card manager \u{2014} census, verification against the live surface, and regeneration.",
        },
        "lumen" => Flow {
            title: "SPRITE → IDENTITY LOCK → FACTORY → PACKAGE",
            caller_head: "OPERATOR",
            caller_lines: &["2D sprites in", "style + atlas checks"],
            server_head: "LUMEN",
            server_lines: &["ingest + identity lock", "parametric factory", "glTF/GLB-first export"],
            target_head: "ENGINE PACKAGES",
            target_lines: &["Blender · Unity", "Unreal · Godot"],
            badge: "DETERMINISTIC — SAME INPUT, SAME PACKAGE",
            notes: [
                "A sprite is locked to the character's identity, projected onto the",
                "canonical rigged base, and exported engine-ready — deterministically.",
            ],
            aria: "Diagram: an operator feeds lumen a 2D sprite; lumen locks the character's identity, projects it onto the canonical rigged base in its parametric factory, and exports deterministic glTF/GLB-first packages for Blender, Unity, Unreal, and Godot.",
            caption: "Lumen: the sprite-to-3D character factory — identity lock, parametric build, and deterministic engine packages.",
        },
        "lupin" => Flow {
            title: "SCAN → ALIGN → VALIDATE → REFINE",
            caller_head: "PHAEDRUS",
            caller_lines: &["findings + candidates", "the research feed"],
            server_head: "LUPIN",
            server_lines: &["opportunity ledger", "capability matching", "pipeline summary"],
            target_head: "TWO LANES",
            target_lines: &["Qompass + NTRanch", "revenue alignment"],
            badge: "AN OPPORTUNITY IS MATCHED TO A CAPABILITY, OR IT WAITS",
            notes: [
                "Phaedrus files what it finds; lupin keeps the ledger, matches each",
                "opportunity to a capability the estate actually has, and summarizes.",
            ],
            aria: "Diagram: phaedrus files findings and revenue candidates into lupin's opportunity ledger; lupin matches each opportunity against the estate's capabilities across the Qompass and NTRanch lanes and summarizes the pipeline.",
            caption: "Lupin: revenue alignment — an opportunity ledger and capability matching across the Qompass and NTRanch lanes.",
        },
        "maglia" => Flow {
            title: "KEYS + POLICY OUT \u{2014} TRAFFIC NEVER",
            caller_head: "MAGLIA NODES",
            caller_lines: &["keys + policy", "coordination"],
            server_head: "MAGLIA-COORD",
            server_lines: &["distributes keys", "distributes policy", "never sees traffic"],
            target_head: "WIREGUARD MESH",
            target_lines: &["kernel data plane", "Rosenpass hybrid keys"],
            badge: "CLASSIC MCELIECE + ML-KEM-768 HYBRID KEY PLANE",
            notes: [
                "The coordination plane distributes keys and policy to the mesh and",
                "is never on the traffic path: the data plane is kernel WireGuard.",
            ],
            aria: "Diagram: maglia nodes take keys and policy from maglia-coord, the coordination plane, which never sees traffic; the mesh itself runs a kernel WireGuard data plane with a Rosenpass hybrid key plane, Classic McEliece plus ML-KEM-768.",
            caption: "Maglia: the post-quantum VPN \u{2014} coordination distributes keys and policy; WireGuard carries the traffic.",
        },
        "meister" => Flow {
            title: "AUTHOR → GATE → EMIT",
            caller_head: "GAME AUTHOR",
            caller_lines: &["authoring calls", "project state reads"],
            server_head: "MEISTER",
            server_lines: &["cast · canon · scenes", "dialogue + systems", "lane gate + preflight"],
            target_head: "SFW GAME PROJECTS",
            target_lines: &["state of record", "release preparation"],
            badge: "33 TOOLS — WRITES PASS THE LIVE LANE GATE",
            notes: [
                "Projects, cast, and canon live in meister's store; scene validation",
                "and preflight stand between an authoring session and a release.",
            ],
            aria: "Diagram: a game author works through meister's 33 tools — projects, cast, canon, scenes, dialogue, and systems — with project state held in meister's store and a live lane gate plus preflight between authoring and release.",
            caption: "Meister: the SFW game maker — authoring and project state, with a lane gate between writing and release.",
        },
        "ontrack" => Flow {
            title: "STOPS IN \u{2014} AN OPTIMIZED ROUTE OUT",
            caller_head: "DRIVER / DISPATCH",
            caller_lines: &["a stop list", "a route request"],
            server_head: "ONTRACK",
            server_lines: &["geocode + matrix", "route optimization", "CSV export"],
            target_head: "THE ROAD",
            target_lines: &["optimized stop order", "the route CSV"],
            badge: "SIX TOOLS \u{2014} STOPS TO ROUTE, END TO END",
            notes: [
                "Stops are parsed and geocoded, the distance matrix is built, and",
                "the optimizer orders the route before the CSV export writes it.",
            ],
            aria: "Diagram: a driver or dispatcher hands ontrack a stop list; ontrack geocodes the stops, builds the distance matrix, optimizes the route, and exports the route CSV, with a live MCP Apps status board over the run.",
            caption: "OnTrack: route optimization over MCP \u{2014} a stop list in, an optimized route out.",
        },
        "overrule" => Flow {
            title: "INGEST → GRAPH → ANSWER",
            caller_head: "CODING AGENT",
            caller_lines: &["why is it done this way?", "what breaks if I change it?"],
            server_head: "OVERRULE",
            server_lines: &["5 read-only tools", "Relate graph traversals", "stdio · Python"],
            target_head: "PROJECT MEMORY",
            target_lines: &["decisions · lessons · tasks", "incidents · provenance"],
            badge: "READ-ONLY, ENFORCED TWICE — TOOLS AND STORE",
            notes: [
                "A decision stands until it is overruled: SUPERSEDES is a first-class",
                "relationship, so the graph keeps every ruling and its replacement.",
            ],
            aria: "Diagram: a coding agent asks overrule why a decision stands, what a change invalidates, and which lesson applies; the server answers with parameterized traversals over the project's Relate graph of decisions, lessons, tasks, incidents, and provenance, read-only at both the tool surface and the store.",
            caption: "Overrule: the project's decisions, lessons, and tasks as a graph an agent can traverse — read-only, with supersession kept as history.",
        },
        "periscope" => Flow {
            title: "BROKERED ACCESS TO A LIVE EDITOR",
            caller_head: "AGENT",
            caller_lines: &["editor questions", "attention calls"],
            server_head: "PERISCOPE",
            server_lines: &["broker session", "LSP + DAP brokering", "MATE attention"],
            target_head: "LIVE NEOVIM",
            target_lines: &["the Diver config", "buffers · LSP · DAP"],
            badge: "ONE BROKER BETWEEN AGENTS AND THE EDITOR",
            notes: [
                "Editor state, language servers, debuggers, formatters, and linters",
                "are reached through the broker — never by scraping editor internals.",
            ],
            aria: "Diagram: an agent asks periscope for editor state and attention; periscope brokers the session into a live Neovim running the Diver config — buffers, language servers, debug adapters, formatters, and linters — and carries MATE shared attention.",
            caption: "Periscope: the Neovim broker — editor state, LSP/DAP brokering, and shared attention for agents.",
        },
        "phaedrus" => Flow {
            title: "WATCH → FILE → DRAFT",
            caller_head: "LUPIN",
            caller_lines: &["reads the feed", "revenue candidates"],
            server_head: "PHAEDRUS",
            server_lines: &["watched systems", "findings + evidence", "candidate drafts"],
            target_head: "WATCHLISTS",
            target_lines: &["literature + systems", "revenue candidates"],
            badge: "READ-MOSTLY — IT OBSERVES AND DRAFTS; IT DOES NOT ACT",
            notes: [
                "Findings from watched systems are filed with their evidence and",
                "drafted into revenue candidates for lupin to align — nothing acts.",
            ],
            aria: "Diagram: phaedrus watches literature and systems on its watchlists, files findings with evidence, and drafts them into revenue candidates that lupin reads and aligns. Read-mostly by design: it observes and drafts, and does not act.",
            caption: "Phaedrus: the research feed — findings filed with evidence, drafted into candidates for Lupin.",
        },
        "phlow" => Flow {
            title: "PLAN → CODE → VALIDATE → REVIEW",
            caller_head: "CLI · TUI · MCP",
            caller_lines: &["three surfaces", "one safe runtime"],
            server_head: "PHLOW",
            server_lines: &["bounded planner", "coder + validation", "reviewer"],
            target_head: "THE WORKSPACE",
            target_lines: &["operator-approved", "checks only"],
            badge: "BOUNDED WORKFLOWS — NOTHING RUNS UNAPPROVED",
            notes: [
                "The CLI, TUI, and MCP server are one runtime: a run is planned,",
                "coded, validated, and reviewed, with the operator approving checks.",
            ],
            aria: "Diagram: phlow's CLI, TUI, and MCP surfaces share one safe runtime: a bounded planner, a coder, validation, and a reviewer run workflows whose checks the operator approves, against the workspace.",
            caption: "Phlow: the agent runtime — bounded planner, coder, validation, and reviewer over one safe core.",
        },
        "qonfig" => Flow {
            title: "PARSE \u{2192} VALIDATE \u{2192} PLAN \u{2192} APPLY",
            caller_head: "OPERATOR",
            caller_lines: &["dotfile configs", "an apply request"],
            server_head: "QONFIG",
            server_lines: &["link \u{b7} clean \u{b7} create", "shell configs", "plan before apply"],
            target_head: "THE DOTFILES",
            target_lines: &["YAML \u{b7} JSON \u{b7} JSONC", "the home directory"],
            badge: "SURFACE UNVERIFIED \u{2014} THE CENSUS PROBE COULD NOT SPAWN IT",
            notes: [
                "Configs are parsed and validated and the plan is shown before",
                "anything is applied; the census probe failed, so this is the design.",
            ],
            aria: "Diagram: an operator hands qonfig dotfile configs in YAML, JSON, or JSONC; qonfig parses and validates them, plans the link, clean, create, and shell changes, and applies the plan to the home directory. The census live probe could not spawn the binary, so the surface stands unverified.",
            caption: "Qonfig: a dotfile manager \u{2014} parse, validate, plan, then apply.",
        },
        "qudit" => Flow {
            title: "CATALOG \u{2192} COMPATIBILITY \u{2192} BUILD SHEET",
            caller_head: "BUILDER",
            caller_lines: &["a parts question", "a build script"],
            server_head: "QUDIT",
            server_lines: &["parts catalog", "repairability lookup", "compatibility engine"],
            target_head: "THE BUILD",
            target_lines: &["a validated parts list", "the build sheet"],
            badge: "BUILD SCRIPTS VALIDATE AGAINST THE COMPATIBILITY ENGINE",
            notes: [
                "The catalog and the laptop repairability lookup feed the engine;",
                "a build sheet is generated only for a combination that validates.",
            ],
            aria: "Diagram: a builder asks qudit about parts and repairability; qudit checks the combination against its compatibility engine and generates the build sheet. The same binary serves an A2A face over loopback HTTP.",
            caption: "Qudit: the PC/laptop builder \u{2014} catalog, compatibility, and the build sheet.",
        },
        "qxet" => Flow {
            title: "CHUNK \u{2192} ADDRESS \u{2192} DEDUPLICATE",
            caller_head: "ARTEFACT OWNERS",
            caller_lines: &["large binaries", "whole-file reads"],
            server_head: "QXET",
            server_lines: &["FastCDC chunking", "SHA-256 chunk store", "fail-closed reads"],
            target_head: "STORED ARTEFACTS",
            target_lines: &["deduplicated chunks", "hash-verified whole"],
            badge: "READS FAIL CLOSED \u{2014} A HASH MISMATCH IS A REFUSAL",
            notes: [
                "FastCDC splits each artefact into chunks stored once by hash;",
                "a read reassembles and re-verifies, and any mismatch refuses.",
            ],
            aria: "Diagram: artefact owners store large binaries in qxet; FastCDC chunking splits them into SHA-256-addressed chunks stored once, and a read reassembles the whole and verifies every hash, failing closed on any mismatch.",
            caption: "Qxet: a content-addressed store \u{2014} chunked, deduplicated, and hash-verified.",
        },
        "pratique" => Flow {
            title: "SUBJECT → DECIDE → AUDIT",
            caller_head: "LANE PIPELINE",
            caller_lines: &["text subjects", "asset subjects"],
            server_head: "PRATIQUE",
            server_lines: &["one pack per process", "pure decide() core", "3 tools · rmcp"],
            target_head: "RULE PACK",
            target_lines: &["text + asset checks", "append-only audit log"],
            badge: "SAME PACK + SAME SUBJECT = SAME VERDICT",
            notes: [
                "The engine carries no rule logic — everything rule-like is pack data,",
                "and a malformed pack fails at startup, never on an empty ruleset.",
            ],
            aria: "Diagram: a lane pipeline sends pratique a text or asset subject; the pure decide() core evaluates it against the one rule pack the process loaded, returns per-check verdicts, and writes the decision to the pack's append-only audit log.",
            caption: "Pratique: an enforcement gate whose pure decide() core judges text and asset subjects against a lane-separated rule pack, with every decision audited.",
        },
        "seahawk" => Flow {
            title: "CURATE → DECIDE → LOG",
            caller_head: "AGENT",
            caller_lines: &["token auth", "lab infrastructure"],
            server_head: "SEAHAWK",
            server_lines: &["curated tool surface", "decide() default-deny", "append-only op log"],
            target_head: "ENGINES + GUIs",
            target_lines: &["Unreal Engine 5.8", "pinned Blender session", "observe / actuate"],
            badge: "EXECUTE-CLASS IS DEFAULT-DENY — LAB ONLY",
            notes: [
                "It began as the broker for Unreal's built-in MCP server; the same",
                "gated surface now drives Blender through a brokered stroke-data provider.",
            ],
            aria: "Diagram: an agent authenticates to seahawk with a token; seahawk presents a curated surface in front of the applications it drives — Unreal Engine 5.8's built-in MCP server and a pinned Blender session today — runs execute- and actuate-class tools through a deterministic decide() gate that denies by default, and keeps an append-only operation log. Lab only.",
            caption: "Seahawk: the automation broker for engines and GUIs — a curated, decide()-gated surface with an append-only log.",
        },
        "sinfonia" => Flow {
            title: "CAPABILITIES \u{2192} SESSION \u{2192} ADMISSION",
            caller_head: "GPU CLIENTS",
            caller_lines: &["session requests", "capability questions"],
            server_head: "SINFONIA",
            server_lines: &["device capabilities", "validated sessions", "deterministic admission"],
            target_head: "THE GPU HOSTS",
            target_lines: &["Venus/Zink rendering", "NVENC / Quick Sync return"],
            badge: "ADMISSION IS DETERMINISTIC \u{2014} THE CONTRACT DECIDES",
            notes: [
                "Session requests are validated against device capabilities, and",
                "host admission is a deterministic decision, never a negotiation.",
            ],
            aria: "Diagram: GPU clients request sessions from sinfonia, the wireless GPU platform's contract core; sinfonia validates each request against device capabilities and the frame-return codec ladder, and admits it to a host deterministically for Venus/Zink rendering with NVENC or Quick Sync frame return.",
            caption: "Sinfonia: the wireless GPU platform's contract core \u{2014} capabilities, sessions, deterministic admission.",
        },
        "slipway" => Flow {
            title: "BUILD → CHECK → CERTIFY → VERIFY ON DEVICE",
            caller_head: "RELEASE OPERATOR",
            caller_lines: &["release bundles", "channel targets"],
            server_head: "SLIPWAY",
            server_lines: &["build + bundle check", "certification gates", "device verification"],
            target_head: "CHANNELS",
            target_lines: &["Google Play · F-Droid", "itch + devices"],
            badge: "CERTIFICATION IS MEASURED, NEVER ASSERTED",
            notes: [
                "A bundle is built, checked, and certified against each channel's",
                "gates; device verification closes the loop before release is done.",
            ],
            aria: "Diagram: a release operator hands slipway a bundle; slipway builds it, checks it, certifies it against the measured channel gates for Google Play, F-Droid, and itch, and verifies it on a device before the release counts as certified.",
            caption: "Slipway: release certification — builds, bundles, and device verification against measured channel gates.",
        },
        "spina" => Flow {
            title: "SPINE IN \u{2014} ESTATE RIG OUT",
            caller_head: "ANIMATION PIPELINE",
            caller_lines: &["Spine skeletons", "animations"],
            server_head: "SPINA",
            server_lines: &["census", "transcode", "verify"],
            target_head: "TOROGAO",
            target_lines: &["estate rig format", "torogao-motion-clip/2"],
            badge: "CLEAN-ROOM \u{2014} THE CLI SURFACE IS PRESERVED WHOLE",
            notes: [
                "Spine skeletons and animations are censused, transcoded into the",
                "estate rig format and motion-clip/2, and verified on the way out.",
            ],
            aria: "Diagram: the animation pipeline hands spina Spine skeletons and animations; spina censuses them, transcodes them clean-room into the estate rig format and torogao-motion-clip/2, and verifies the result for torogao.",
            caption: "Spina: a clean-room Spine transcoder to the estate rig format and torogao-motion-clip/2.",
        },
        "tackle" => Flow {
            title: "HANDSHAKE → READ CORE → WRITE CORE",
            caller_head: "AGENT · LUMEN",
            caller_lines: &["editor calls", "scene work"],
            server_head: "TACKLE",
            server_lines: &["capability handshake", "U1 read core", "U2 write core"],
            target_head: "UNITY EDITOR",
            target_lines: &["loopback :9770", "Godot later"],
            badge: "A COMMITTED BATCH IS EXACTLY ONE UNDO STEP",
            notes: [
                "A Rust server and a C# editor package meet over a capability file",
                "on loopback; writes commit as one undo step, idempotency designed in.",
            ],
            aria: "Diagram: an agent or lumen calls tackle, a Rust MCP server joined to a C# Unity editor package by a capability-file handshake on loopback port 9770; its U1 read core answers scene questions and its U2 write core commits each batch as exactly one undo step.",
            caption: "Tackle: the game-editor broker — a capability handshake, a read core, and a write core that commits as one undo step.",
        },
        "theodolite" => Flow {
            title: "PINNED SERVERS — READ-ONLY ANSWERS",
            caller_head: "HEADLESS CALLERS",
            caller_lines: &["CI · brokers · gates", "no editor present"],
            server_head: "THEODOLITE",
            server_lines: &["pinned LS sessions", "read tools only", "provenance on results"],
            target_head: "LANGUAGE SERVERS",
            target_lines: &["named in bridge.toml", "one session per pin"],
            badge: "READ-ONLY BY DESIGN — NO FORMAT, NO LINT, NO EDITS",
            notes: [
                "Diagnostics are push-accumulated and merged with provenance; the",
                "read surface is the whole surface — mutation sits behind an allowlist.",
            ],
            aria: "Diagram: headless callers — CI, brokers, gates — ask theodolite language questions; theodolite serves them from pinned language-server sessions named in bridge.toml, read-only by design, with provenance merged into diagnostics.",
            caption: "Theodolite: the headless LSP bridge — pinned language-server sessions served as bounded, read-only tools.",
        },
        "twilight" => Flow {
            title: "DETECT → HEALTH → IDENTIFY",
            caller_head: "STUDIO TOOLING",
            caller_lines: &["which engine is up?", "health checks"],
            server_head: "TWILIGHT",
            server_lines: &["engine_detect", "engine_health", "twilight_info"],
            target_head: "LOCAL ENGINES",
            target_lines: &["rose by default", "ollama + peers"],
            badge: "DETECTS BY API SIGNATURE — NEVER BY OPEN PORT",
            notes: [
                "Twilight is the front desk for local inference: it detects engines",
                "by how they answer, reports health, and fails closed on bad config.",
            ],
            aria: "Diagram: studio tooling asks twilight which local inference engine is up; twilight detects engines by API signature — never by open port — reports their health, and identifies itself. Rose is the default engine; configuration is fail-closed TOML.",
            caption: "Twilight: the front desk for local inference engines — detection by API signature, health, and identity.",
        },
        "volta" => Flow {
            title: "SIGNING KEY — TIERED REVOCATION",
            caller_head: "EXECUTORS",
            caller_lines: &["bunker verifies here", "manifest checks"],
            server_head: "VOLTA",
            server_lines: &["action-signing subkey", "tiered revocation", "HKP · VKS · WKD"],
            target_head: "SIGNERS",
            target_lines: &["key publication", "email-verified"],
            badge: "TOP CLASSES: REVOCATION AT MOST A MINUTE OLD",
            notes: [
                "Volta serves the signing subkey for the signed-authority chain; the",
                "MCP surface is at design stage — this is the key service it fronts.",
            ],
            aria: "Diagram: executors such as bunker verify signed manifests against volta, the key service for the signed-authority chain: it serves the action-signing subkey with tiered revocation freshness over HKP, the VKS API, and Web Key Directory, with email-verified publication. The MCP surface is at design stage.",
            caption: "Volta: the key service for the signed-authority chain — the MCP surface is at design stage; the key server is public.",
        },
        "vongola" => Flow {
            title: "ASK THE GATEWAY — READ-ONLY",
            caller_head: "OPERATOR",
            caller_lines: &["stdio, local only", "five read tools"],
            server_head: "VONGOLA-MCP",
            server_lines: &["cert_status", "tls_stats · log_counters", "upstream_health"],
            target_head: "VONGOLA DAEMON",
            target_lines: &["the TLS gateway", "admin surfaces"],
            badge: "READ-ONLY — NO LISTENER, NO WRITE TOOLS",
            notes: [
                "The server opens no listener: it reads the daemon's loopback admin",
                "surfaces and answers unavailable — never cached — when it cannot.",
            ],
            aria: "Diagram: an operator's local stdio client asks vongola-mcp for certificate status, TLS statistics, log counters, routes, and upstream health; the server reads the vongola daemon's loopback admin surfaces and opens no listener of its own. All five tools are read-only.",
            caption: "Vongola-mcp: read-only operator instrumentation for the vongola TLS gateway.",
        },
        _ => return None,
    })
}

/// The centred text lines of one panel, stacked from y=102.
fn panel_lines(x: i32, lines: &'static [&'static str]) -> AnyView {
    lines
        .iter()
        .enumerate()
        .map(|(i, line)| {
            let y = 102 + 24 * (i as i32);
            view! {
                <text class="gfx-text" x=x y=y text-anchor="middle">
                    {*line}
                </text>
            }
        })
        .collect_view()
        .into_any()
}

fn render(f: Flow) -> AnyView {
    view! {
        <svg class="gfx" viewBox="0 0 760 316" role="img" aria-label=f.aria>
            <text class="gfx-head" x="380" y="26" text-anchor="middle">
                {f.title}
            </text>
            <rect class="gfx-panel" x="8" y="48" width="180" height="132" rx="6" />
            <text class="gfx-head" x="98" y="74" text-anchor="middle">
                {f.caller_head}
            </text>
            {panel_lines(98, f.caller_lines)}
            <rect class="gfx-hot" x="252" y="48" width="256" height="132" rx="6" />
            <text class="gfx-head" x="380" y="74" text-anchor="middle">
                {f.server_head}
            </text>
            {panel_lines(380, f.server_lines)}
            <rect class="gfx-panel" x="572" y="48" width="180" height="132" rx="6" />
            <text class="gfx-head" x="662" y="74" text-anchor="middle">
                {f.target_head}
            </text>
            {panel_lines(662, f.target_lines)}
            <line class="gfx-arrow" x1="196" y1="114" x2="244" y2="114" />
            <circle class="gfx-pulse" cx="202" cy="114" r="3.5" />
            <text class="gfx-note" x="220" y="100" text-anchor="middle">
                "tools/call"
            </text>
            <line class="gfx-arrow" x1="516" y1="114" x2="564" y2="114" />
            <circle class="gfx-pulse" cx="522" cy="114" r="3.5" />
            <text class="gfx-note" x="540" y="100" text-anchor="middle">
                "result"
            </text>
            <rect class="gfx-badge" x="110" y="204" width="540" height="28" rx="6" />
            <text class="gfx-badge-text" x="380" y="223" text-anchor="middle">
                {f.badge}
            </text>
            <text class="gfx-note" x="380" y="262" text-anchor="middle">
                {f.notes[0]}
            </text>
            <text class="gfx-note" x="380" y="286" text-anchor="middle">
                {f.notes[1]}
            </text>
        </svg>
    }
    .into_any()
}
