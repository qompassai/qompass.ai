//! Four Cardinal Services on the home page, as a bearing compass.
//!
//! One bearing (degrees clockwise from north) drives everything: the
//! card turns under a fixed lubber line, and the readout blends the
//! solutions of the two cardinals nearest the bearing, by proximity
//! weight, into one list. The cardinal cards on /solutions list every
//! solution in plain prerendered HTML — that list is the guarantee,
//! complete and readable with JavaScript off; the compass is
//! presentation over the same table.
//!
//! The instrument mirrors the /about identity card (src/pages/identity.rs):
//! inline SVG, fixed lubber, the card angle written to a CSS custom
//! property and never read back, roles switched on only after
//! hydration, the drift paused on hover or focus and stopped by the
//! first interaction, nothing moving under reduced motion. It mirrors
//! rather than shares that code: the identity card turns between
//! discrete ticks, this one turns through a continuous bearing.

use crate::project_data::Benchmark;
use leptos::prelude::*;

/// One of the four services, centered on its cardinal bearing.
pub struct Cardinal {
    pub mark: &'static str,
    pub name: &'static str,
    pub brief: &'static str,
    pub center: u16,
}

pub const CARDINALS: [Cardinal; 4] = [
    Cardinal {
        mark: "N — NORTH",
        name: "Flagship",
        brief: "The flagship user-facing apps — Diver, the everything editor, \
            and Rose.nvim, the in-editor AI front end that now lives inside Diver.",
        center: 0,
    },
    Cardinal {
        mark: "E — EAST",
        name: "Education",
        brief: "Empowering education solutions — learning tools that live in the \
            editor, PathFinders, our internship program for new builders, and \
            case-by-case placements ruled on their individual merits.",
        center: 90,
    },
    Cardinal {
        mark: "S — SOUTH",
        name: "Platform",
        brief: "Platform and runtime solutions — infrastructure, configuration, \
            security tooling, and the Diver module family that carry a project \
            from first checkout to production.",
        center: 180,
    },
    Cardinal {
        mark: "W — WEST",
        name: "MCP",
        brief: "MCP entire — every solution on this bearing is a Model Context \
            Protocol server, putting Qompass tools in front of agents.",
        center: 270,
    },
];

const N: usize = 0;
const E: usize = 1;
const S: usize = 2;
const W: usize = 3;

const GITHUB: &str = "https://github.com/qompassai/";

/// The three classes the fleet divides into, for the nav dropdown and
/// the class index pages: applications, MCP servers, and packages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    App,
    Mcp,
    Package,
}

impl Class {
    /// The class label, as the nav and the index pages name it.
    pub const fn label(self) -> &'static str {
        match self {
            Self::App => "Apps",
            Self::Mcp => "MCP Servers",
            Self::Package => "Packages",
        }
    }

    /// The class index page's route.
    pub const fn route(self) -> &'static str {
        match self {
            Self::App => "/solutions/apps",
            Self::Mcp => "/solutions/mcp-servers",
            Self::Package => "/solutions/packages",
        }
    }
}

/// One published solution under one cardinal. `slug` is its page,
/// `/solutions/<slug>`; `href` is where it lives (GitHub, `LuaRocks`, or
/// that page itself for a solution that lives on this site).
pub struct Solution {
    pub name: &'static str,
    pub slug: &'static str,
    pub href: &'static str,
    pub cardinal: usize,
    pub class: Class,
    pub version: Option<&'static str>,
    pub blurb: &'static str,
}

impl Solution {
    /// Where the version points: the GitHub release tagged `v<version>`
    /// (any `#fragment` on the href dropped), or the `LuaRocks` module page.
    pub fn version_href(&self) -> Option<String> {
        let version = self.version?;
        Some(self.href.strip_prefix(GITHUB).map_or_else(
            || self.href.to_owned(),
            |rest| {
                let repo = rest.split('#').next().unwrap_or(rest);
                format!("{GITHUB}{repo}/releases/tag/v{version}")
            },
        ))
    }

    /// The project mark. Every solution carries one of the square
    /// emblems in `public/img/projects/`, named for its slug — except
    /// the phlow MCP server, which shares phlow's emblem.
    pub const fn mark(&self) -> Option<&'static str> {
        slug_mark(self.slug)
    }

    /// The crates.io package this server publishes as, where it
    /// publishes one (see `slug_crate` for the one that does not).
    pub const fn crate_name(&self) -> Option<&'static str> {
        slug_crate(self.slug)
    }

    /// The server's crates.io page, where the estate publishes the
    /// crate.
    pub fn crate_href(&self) -> Option<String> {
        self.crate_name().map(|name| format!("https://crates.io/crates/{name}"))
    }

    /// The server's MCP Registry listing, as recorded in the roster
    /// table (the phlow MCP server's roster name is `phlow`). Every
    /// Registry-published server carries one; nothing off the
    /// roster does.
    pub fn registry_href(&self) -> Option<&'static str> {
        if !matches!(self.class, Class::Mcp) {
            return None;
        }
        let key = if self.slug == "phlow-mcp-server" { "phlow" } else { self.slug };
        MCP_SERVERS.iter().find(|s| s.name == key).and_then(|s| s.registry)
    }
}

/// The emblem path for a slug: `/img/projects/<slug>.webp`, spelled out
/// per solution so the mapping stays a compile-time constant table.
const fn slug_mark(slug: &str) -> Option<&'static str> {
    Some(match slug.as_bytes() {
        b"phlow-mcp-server" => "/img/projects/phlow.webp",
        b"qompass-hold" => "/img/projects/qompass-hold.webp",
        b"qssl" => "/img/projects/qssl.webp",
        b"radar" => "/img/projects/radar.webp",
        b"redteam" => "/img/projects/redteam.webp",
        b"tor" => "/img/projects/tor.webp",
        b"vongola" => "/img/projects/vongola.webp",
        b"fathom" => "/img/projects/fathom.webp",
        b"diver-security" => "/img/projects/diver-security.webp",
        b"blaze-ts-nvim" => "/img/projects/blaze-ts-nvim.webp",
        b"blaze-nvim" => "/img/projects/blaze-nvim.webp",
        b"diver" => "/img/projects/diver.webp",
        b"pathfinders" => "/img/projects/pathfinders.webp",
        b"qluv" => "/img/projects/qluv.webp",
        b"rose-nvim" => "/img/projects/rose-nvim.webp",
        b"tuxtype" => "/img/projects/tuxtype.webp",
        b"unreal" => "/img/projects/unreal.webp",
        b"eigenstyle" => "/img/projects/eigenstyle.webp",
        b"blaze-nvim-luarocks" => "/img/projects/blaze-nvim-luarocks.webp",
        b"diver-research" => "/img/projects/diver-research.webp",
        b"telco-admin-quizzes" => "/img/projects/telco-admin-quizzes.webp",
        b"azimuth" => "/img/projects/azimuth.webp",
        b"current" => "/img/projects/current.webp",
        b"dotfiles" => "/img/projects/dotfiles.webp",
        b"qonfig" => "/img/projects/qonfig.webp",
        b"qudaz" => "/img/projects/qudaz.webp",
        b"qxet" => "/img/projects/qxet.webp",
        b"rose" => "/img/projects/rose.webp",
        b"lumen" => "/img/projects/lumen.webp",
        b"diver-ai" => "/img/projects/diver-ai.webp",
        b"diver-comms" => "/img/projects/diver-comms.webp",
        b"diver-config" => "/img/projects/diver-config.webp",
        b"diver-dap" => "/img/projects/diver-dap.webp",
        b"diver-dev" => "/img/projects/diver-dev.webp",
        b"diver-games" => "/img/projects/diver-games.webp",
        b"diver-lintfmt" => "/img/projects/diver-lintfmt.webp",
        b"diver-utils" => "/img/projects/diver-utils.webp",
        b"hyprlua" => "/img/projects/hyprlua.webp",
        b"beacon" => "/img/projects/beacon.webp",
        b"buccaneer" => "/img/projects/buccaneer.webp",
        b"bunker" => "/img/projects/bunker.webp",
        b"debian" => "/img/projects/debian.webp",
        b"network" => "/img/projects/network.webp",
        b"nur" => "/img/projects/nur.webp",
        b"qjp" => "/img/projects/qjp.webp",
        b"moonwalk" => "/img/projects/moonwalk.webp",
        b"bloch" => "/img/projects/bloch.webp",
        b"bosun" => "/img/projects/bosun.webp",
        b"broadside" => "/img/projects/broadside.webp",
        b"cartone" => "/img/projects/cartone.webp",
        b"lupin" => "/img/projects/lupin.webp",
        b"meister" => "/img/projects/meister.webp",
        b"periscope" => "/img/projects/periscope.webp",
        b"phaedrus" => "/img/projects/phaedrus.webp",
        b"seahawk" => "/img/projects/seahawk.webp",
        b"slipway" => "/img/projects/slipway.webp",
        b"tackle" => "/img/projects/tackle.webp",
        b"theodolite" => "/img/projects/theodolite.webp",
        _ => return None,
    })
}

/// The crates.io package for a slug, spelled out per server like
/// the emblem table. Every package here is the estate's own,
/// published under PhaedrusFlow and verified against the crates.io
/// record (name, latest version, owner) on 2026-11-24; lupin and
/// periscope were added on 2026-12-01, when a fresh owner check
/// showed they publish as `lupin-mcp` and `periscope-mcp` (the
/// 2026-11-24 pass checked only the bare names, which belong to
/// other publishers). bosun and buccaneer were added later on
/// 2026-12-01, owner-verified the same day (`bosun` 0.1.3,
/// `buccaneer` 0.1.0, both PhaedrusFlow). One of the seventeen Registry-published
/// servers is absent on purpose: fathom publishes no estate crate
/// — it ships as a Registry .mcpb bundle — and the crates.io names
/// `fathom` and `fathom-mcp` belong to other publishers, so it
/// resolves to None rather than link a stranger's crate.
const fn slug_crate(slug: &str) -> Option<&'static str> {
    Some(match slug.as_bytes() {
        b"bloch" => "blochs",
        b"bosun" => "bosun",
        b"broadside" => "broadside-mcp",
        b"buccaneer" => "buccaneer",
        b"cartone" => "cartone",
        b"eigenstyle" => "eigenstyle",
        b"lumen" => "lumen-mcp",
        b"lupin" => "lupin-mcp",
        b"meister" => "meister",
        b"periscope" => "periscope-mcp",
        b"phaedrus" => "phaedrus",
        b"phlow-mcp-server" => "phlow-mcp",
        b"seahawk" => "seahawk",
        b"slipway" => "slipway-mcp",
        b"tackle" => "tackle-mcp",
        b"theodolite" => "theodolite",
        b"vongola" => "vongola-mcp",
        _ => return None,
    })
}

const fn sol(
    name: &'static str,
    slug: &'static str,
    href: &'static str,
    cardinal: usize,
    class: Class,
    version: Option<&'static str>,
    blurb: &'static str,
) -> Solution {
    Solution { name, slug, href, cardinal, class, version, blurb }
}

/// The `v1.00` release, published 2026-10-15 on every GitHub repository.
const V1: Option<&str> = Some("1.00");
/// The phaedrusflow `LuaRocks` releases, verified 2026-10-15.
const ROCK: Option<&str> = Some("0.1.0-1");

/// Every solution on the compass, with its page slug and version.
///
/// Per cardinal: the org profile's set first, in its order, then the
/// published additions — MCP servers and the phaedrusflow `LuaRocks`
/// modules (crates.io: none published). Cardinal assignments are the
/// Owner's remap, fully ruled 2026-10-25: North 2 (the flagships),
/// East 7 + the two later East additions (Moonwalk, Telco-Admin),
/// South 28 (platform/runtime), West 17 (MCP entire). rose.nvim has no version: the
/// repository is archived (GitHub refuses it a release) and rose now
/// lives inside Diver. The telco-admin practice quizzes live on this
/// site — their `href` is their own page — and carry no version.
pub const SOLUTIONS: [Solution; 58] = [
    sol("Diver", "diver", "https://github.com/qompassai/Diver", N, Class::App, V1, "Your blazingly fast everything editor."),
    sol("Rose.nvim", "rose-nvim", "https://github.com/qompassai/rose.nvim", N, Class::App, None, "The archived Neovim front end for Rose; Rose now lives inside Diver."),
    sol("Blaze-TS.nvim", "blaze-ts-nvim", "https://github.com/qompassai/blaze-ts.nvim", E, Class::App, V1, "A tree-sitter grammar for the Mojo programming language, packaged as a Neovim plugin."),
    sol("Blaze.nvim", "blaze-nvim", "https://github.com/qompassai/blaze.nvim", E, Class::App, V1, "🔥 for Neovim."),
    sol("PathFinders", "pathfinders", "https://github.com/qompassai/PathFinders", E, Class::App, V1, "The Qompass intern program."),
    sol("Qluv", "qluv", "https://github.com/qompassai/qluv", E, Class::App, V1, "Qompass Lua version manager."),
    sol("Tuxtype", "tuxtype", "https://github.com/qompassai/tuxtype", E, Class::App, V1, "Qompass AI on TuxType."),
    sol("Unreal", "unreal", "https://github.com/qompassai/unreal", E, Class::App, V1, "Qompass AI Unreal tooling."),
    sol("Blaze.nvim (LuaRocks)", "blaze-nvim-luarocks", "https://luarocks.org/modules/phaedrusflow/blaze.nvim", E, Class::Package, Some("1.0-1"), "🔥 for AI — the blaze.nvim plugin as a LuaRocks module."),
    sol("Moonwalk", "moonwalk", "https://github.com/qompassai/moonwalk", E, Class::App, V1, "A cross-platform Lua debugger and Debug Adapter Protocol server — a native, plugin-free Neovim debugging workflow, compatible with VS Code and other DAP clients."),
    sol("Telco-Admin Practice Quizzes", "telco-admin-quizzes", "/solutions/telco-admin-quizzes", E, Class::App, None, "Telco-admin practice quizzes with encrypted answer keys, hosted on this site."),
    sol("Qompass-Hold", "qompass-hold", "https://github.com/qompassai/qompass-hold", S, Class::App, V1, "Qompass Secret-Service."),
    sol("Qssl", "qssl", "https://github.com/qompassai/qssl", S, Class::App, V1, "Qompass AI SSL solution."),
    sol("Radar", "radar", "https://github.com/qompassai/radar", S, Class::App, V1, "Risk Analysis Diagnostic Assessment Resolver (R.A.D.A.R)."),
    sol("Redteam", "redteam", "https://github.com/qompassai/redteam", S, Class::App, V1, "Qompass AI on red teaming."),
    sol("Tor", "tor", "https://github.com/qompassai/tor", S, Class::App, V1, "Qompass AI Tor setup."),
    sol("Azimuth", "azimuth", "https://github.com/qompassai/Azimuth", S, Class::App, V1, "Your helpful AI navigator."),
    sol("Current", "current", "https://github.com/qompassai/current", S, Class::App, V1, "Qompass AI Current: your self-hosted AI runner."),
    sol("Dotfiles", "dotfiles", "https://github.com/qompassai/dotfiles", S, Class::App, V1, "XDG dotfiles for the Qompass AI development environment — a Qonfig link map paired with a Nix flake user environment."),
    sol("Qonfig", "qonfig", "https://github.com/qompassai/qonfig", S, Class::App, V1, "A quality dotfile manager."),
    sol("Qudaz", "qudaz", "https://github.com/qompassai/qudaz", S, Class::App, V1, "Qompass AI CUDA library for Zig."),
    sol("Qxet", "qxet", "https://github.com/qompassai/qxet", S, Class::App, V1, "QXet: Quality AI eXchange — content-addressed storage for large binary artifacts."),
    sol("Rose", "rose", "https://github.com/qompassai/rose", S, Class::App, V1, "Qompass AI's fork of Ollama, the local model server — upstream releases with the fork delta re-applied, serving local specialists on local hardware."),
    sol("Beacon", "beacon", "https://github.com/qompassai/beacon", S, Class::App, V1, "Beacon: a quality e-mail solution."),
    sol("Debian", "debian", "https://github.com/qompassai/debian", S, Class::App, V1, "Debian Linux for stable servers — the Qompass AI base configuration."),
    sol("Network", "network", "https://github.com/qompassai/network", S, Class::App, V1, "Qompass AI network tooling."),
    sol("NUR", "nur", "https://github.com/qompassai/NUR", S, Class::App, V1, "Qompass AI's Nix user repository — the qompassai package set, built from source."),
    sol("Qjp", "qjp", "https://github.com/qompassai/qjp", S, Class::App, V1, "NixOS module for NVIDIA Jetson devices."),
    sol("Diver-AI", "diver-ai", "https://luarocks.org/modules/phaedrusflow/diver-ai", S, Class::Package, ROCK, "Diver AI suite: ai.* harness (registry/supervisor/policy), MCP, ACP, A2A, herd, rose integration, media, recon, plus salesforce.mcp."),
    sol("Diver-Comms", "diver-comms", "https://luarocks.org/modules/phaedrusflow/diver-comms", S, Class::Package, ROCK, "Diver mail tooling: comms.* clients (aerc, neomutt), mail and MIME helpers."),
    sol("Diver-Config", "diver-config", "https://luarocks.org/modules/phaedrusflow/diver-config", S, Class::Package, ROCK, "Diver config library modules: config.ui.* (UI library: icons, image rendering, themes, virtual text) and config.data.* (database adapters)."),
    sol("Diver-DAP", "diver-dap", "https://luarocks.org/modules/phaedrusflow/diver-dap", S, Class::Package, ROCK, "Diver debug-adapter suite: dap.* session engine, adapters, store, lifecycle and integrations (Moonwalk, phlow)."),
    sol("Diver-Dev", "diver-dev", "https://luarocks.org/modules/phaedrusflow/diver-dev", S, Class::Package, ROCK, "Diver developer tooling: dev.* BSP servers, SCIP indexers, browser (BiDi/CDP), apps, Salesforce suite, git/jj/cargo runners."),
    sol("Diver-Games", "diver-games", "https://luarocks.org/modules/phaedrusflow/diver-games", S, Class::Package, ROCK, "Diver game-engine tooling: games.* for Aseprite, Blender, Godot, LÖVE, Redot, TIC-80, Unity, Unreal and Voidsprite, plus shared character kit."),
    sol("Diver-Lintfmt", "diver-lintfmt", "https://luarocks.org/modules/phaedrusflow/diver-lintfmt", S, Class::Package, ROCK, "Diver tool catalogs: formatters.* (138 formatter adapters + engine) and linters.* (185 linter adapters + engine). One adapter per file."),
    sol("Diver-Research", "diver-research", "https://luarocks.org/modules/phaedrusflow/diver-research", S, Class::Package, ROCK, "Diver research workflow: research.* journal registry, ORCID, OpenAlex, Web of Science, Zenodo, deadlines, watchlist, templates, Zotero."),
    sol("Diver-Security", "diver-security", "https://luarocks.org/modules/phaedrusflow/diver-security", S, Class::Package, ROCK, "Diver security toolkit: security.* RCE/MiTM/zombie/supply-chain guards, red/blue suites, pass integration, Ghidra bridge, PQC tokens."),
    sol("Diver-Utils", "diver-utils", "https://luarocks.org/modules/phaedrusflow/diver-utils", S, Class::Package, ROCK, "Diver foundations: shared utility library (utils.*), tools.*, plus the shared primitives other diver rocks build on."),
    sol("Hyprlua", "hyprlua", "https://luarocks.org/modules/phaedrusflow/hyprlua", S, Class::Package, ROCK, "LuaCATS annotations for the Hyprland 0.55+ Lua config API."),
    sol("Vongola", "vongola", "https://github.com/qompassai/vongola", W, Class::Mcp, Some("1.1.1"), "Read-only operator instrumentation for the Vongola TLS gateway — the secure, performant reverse-proxy server."),
    sol("Bunker", "bunker", "https://github.com/qompassai/bunker", W, Class::App, V1, "An Attic-based Nix binary cache with hybrid Ed25519 + ML-DSA-65 narinfo signing."),
    sol("Eigenstyle", "eigenstyle", "https://github.com/qompassai/eigenstyle", W, Class::Mcp, Some("1.0.4"), "Your voice profile as a tool — a Rust workspace (MCP server, TUI, and GPUI GUI) over a measured writing fingerprint."),
    sol("Fathom", "fathom", "https://github.com/qompassai/fathom", W, Class::Mcp, Some("1.0.0"), "Spec-led Rust port of REA — a reverse-engineering tool provider for agents (MCP/A2A), with evidence-carrying findings and a fail-closed policy gate."),
    sol("Lumen", "lumen", "https://github.com/qompassai/lumen", W, Class::Mcp, Some("2.1.1"), "Lux in motu — a deterministic cross-media conversion engine (2D art, 3D models, engine packages), served over MCP; atelier's image lane folded in (2026-10-27)."),
    sol("Phlow MCP Server", "phlow-mcp-server", "https://github.com/qompassai/phlow#mcp-wire-contract", W, Class::Mcp, Some("1.1.2"), "Phlow's MCP server surface: one safe runtime shared with the CLI and TUI, over the MCP wire contract."),
    sol("Bloch", "bloch", "https://github.com/qompassai/bloch", W, Class::Mcp, Some("1.0.4"), "Roadmaps, lessons, and memory — the estate's learning record: lessons_search and the memory_propose / memory_promote gate for the fleet's lessons."),
    sol("Broadside", "broadside", "https://github.com/qompassai/broadside", W, Class::Mcp, Some("1.0.0"), "This website as a tool — deterministic build, verify, and deploy for qompass.ai: signed JWKS, receipts, and the honeypot."),
    sol("Cartone", "cartone", "https://github.com/qompassai/cartone", W, Class::Mcp, Some("0.1.0"), "Generation broker — a job queue and per-job cost ledger over image, video, and TTS routes."),
    sol("Lupin", "lupin", "https://github.com/qompassai/lupin", W, Class::Mcp, Some("1.1.1"), "Revenue alignment across the Qompass and NTRanch lanes: opportunity ledger, capability matching, and pipeline summary."),
    sol("Meister", "meister", "https://github.com/qompassai/meister", W, Class::Mcp, Some("0.6.1"), "SFW game maker — authoring and project state for SFW games, with a live lane gate."),
    sol("Periscope", "periscope", "https://github.com/qompassai/periscope", W, Class::Mcp, Some("1.1.1"), "Neovim broker — a broker into a live Neovim/Diver config: LSP, formatters, linters, DAP, and MATE shared attention."),
    sol("Phaedrus", "phaedrus", "https://github.com/qompassai/phaedrus", W, Class::Mcp, Some("1.0.0"), "Research feed — literature-watch findings, watchlist, and revenue-candidate drafts."),
    sol("Seahawk", "seahawk", "https://github.com/qompassai/seahawk", W, Class::Mcp, Some("1.0.3"), "Engine- and GUI-general automation broker — Unreal Engine's built-in MCP server and Blender today: token auth, execute-class default-deny through decide(), append-only op log · lab-only."),
    sol("Slipway", "slipway", "https://github.com/qompassai/slipway", W, Class::Mcp, Some("1.1.1"), "Release certification — Android build, sign, verify, install, and release with measured certification gates."),
    sol("Tackle", "tackle", "https://github.com/qompassai/tackle", W, Class::Mcp, Some("0.4.1"), "Editor broker — Unity first, Godot later: a live game-editor broker (a committed batch is exactly one undo step); the server tree is now at 0.4.1."),
    sol("Theodolite", "theodolite", "https://github.com/qompassai/theodolite", W, Class::Mcp, Some("1.1.0"), "Headless LSP bridge — pinned language-server sessions as bounded read tools; read-only by design, no format or lint tools."),
    sol("Bosun", "bosun", "https://github.com/qompassai/bosun", W, Class::Mcp, Some("0.1.3"), "Remote device provisioning — inventory, diagnostics, and operator-gated installs for the household fleet: reads ungated, every mutation through a pure decide() gate, iOS served by a real MDM."),
    sol("Buccaneer", "buccaneer", "https://github.com/qompassai/buccaneer", W, Class::Mcp, Some("0.1.0"), "Security-assessment engine — rose-first, chains into fathom: an autonomous penetration-testing agent in Rust — rose-local models by default, deterministic authorization gates, MCP-native, no telemetry."),
];

/// The solution whose page is `/solutions/<slug>`, if any.
pub fn solution_page(slug: &str) -> Option<&'static Solution> {
    SOLUTIONS.iter().find(|s| s.slug == slug)
}

/// One MCP server in the estate inventory: what it is, where it
/// stands, and the evidence line.
///
/// Statuses use the vocabulary the
/// tests pin: Commissioned, Design stage, In development, Legacy,
/// Live, Published.
pub struct McpServer {
    pub name: &'static str,
    pub role: &'static str,
    pub status: &'static str,
    pub detail: &'static str,
    pub href: Option<&'static str>,
    pub registry: Option<&'static str>,
}

const fn mcp(
    name: &'static str,
    role: &'static str,
    status: &'static str,
    detail: &'static str,
    href: Option<&'static str>,
    registry: Option<&'static str>,
) -> McpServer {
    McpServer { name, role, status, detail, href, registry }
}

/// The display form of a roster name, for titles and links: each
/// word capitalized ("ghidra bridge" -> "Ghidra Bridge").
///
/// The roster `name` itself stays the lowercase key — slugs and client
/// config keys derive from it; this is presentation only.
pub fn mcp_display_name(name: &str) -> String {
    name.split(' ')
        .map(|word| {
            let mut chars = word.chars();
            chars.next().map_or_else(String::new, |first| {
                first.to_uppercase().collect::<String>() + chars.as_str()
            })
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Every MCP server in the estate roster, alphabetical — the
/// public mirror of the internal census, refreshed 2026-11-23
/// against each server's landed tree (its server.json and
/// agent-card records) and the live MCP Registry. Publication
/// links and Registry listing versions were re-verified firsthand
/// on 2026-12-01 and live in `MCP_LINKS` (in `mcp_pages`). Bosun joined
/// the roster on 2026-12-01: published to crates.io and the Registry on
/// 2026-11-27, after the refresh, and verified firsthand at the same
/// standard. Pratique, overrule, and Diver's MCP sidecar joined on
/// 2026-12-01 (completeness census): each verified firsthand at the
/// same standard. Qompass lane
/// only: servers whose records name the NTRanch lane
/// (io.github.NTRanch/*) are never listed here.
///
/// The Ghidra bridge is upstream,
/// not a Qompass product, and is listed as External because the
/// estate declares and uses it; rea, the upstream server fathom
/// superseded, is not listed. Vongola was restored 2026-10-20: the
/// census omitted it then (corrected the same day), so its entry
/// and page are read from the server's own source
/// (crates/vongola-mcp). Every server has a page:
/// `/solutions/mcp/<name>`.
pub const MCP_SERVERS: [McpServer; 27] = [
    mcp(
        "atelier",
        "Media generation — image, video, and music behind ComfyUI",
        "Legacy",
        "Folded into Lumen as its image lane (2026-10-27) · the standalone server was retired before it shipped; its surface lives on in lumen.",
        Some("https://github.com/qompassai/atelier"),
        None,
    ),
    mcp(
        "blender-gate",
        "Live Blender control — read tools, a session lock, and an audited code-execution gate",
        "In development",
        "v0.1.0 · a clean-room Rust MCP server for a live Blender instance: read tools, a single-writer session lock, and an audited default-deny execute_code gate under lane law · 20 tools in the server's own table · rmcp, modern-era only · not yet on the MCP Registry.",
        None,
        None,
    ),
    mcp(
        "bloch",
        "Roadmaps, lessons, and memory — the estate's learning record",
        "Published",
        "MCP Registry ai.qompass/bloch 1.0.4 (latest listing) · rmcp, modern-era only · lessons_search and the memory_propose / memory_promote gate are how the fleet's servers file and recall oracle-labelled lessons.",
        Some("https://github.com/qompassai/bloch"),
        Some("https://registry.modelcontextprotocol.io/?q=bloch"),
    ),
    mcp(
        "bosun",
        "Remote device provisioning — inventory, diagnostics, and operator-gated installs for the household fleet",
        "Published",
        "MCP Registry ai.qompass/bosun 0.1.3 · rmcp, modern-era only · twelve tools in six groups: inventory and diagnostics read ungated, and every mutation — register, install, update, reboot, MDM push — passes a pure decide() gate that checks the device's declared capability first, then requires operator approval · iOS is served by a real MDM (check-in, SCEP identity, APNs push).",
        Some("https://github.com/qompassai/bosun"),
        Some("https://registry.modelcontextprotocol.io/?q=bosun"),
    ),
    mcp(
        "broadside",
        "This website — build, verify, deploy, with a honeypot",
        "Published",
        "MCP Registry ai.qompass/broadside 1.0.0 · deterministic build, verify, and deploy for this site: signed JWKS, receipts, and the honeypot · rmcp, modern-era only.",
        Some("https://github.com/qompassai/broadside"),
        Some("https://registry.modelcontextprotocol.io/?q=broadside"),
    ),
    mcp(
        "buccaneer",
        "Security-assessment engine — rose-first, chains into fathom",
        "In development",
        "GitHub qompassai/buccaneer · crate 0.1.0 · an autonomous penetration-testing agent in Rust — rose-local models by default, deterministic authorization gates, MCP-native, no telemetry (the repo's own description) · the v1 gate is pending.",
        Some("https://github.com/qompassai/buccaneer"),
        None,
    ),
    mcp(
        "bunker",
        "Signed-manifest executor for consequential actions",
        "In development",
        "The Stage C server is under construction · the product it fronts, a secure Nix cache server, is public at GitHub qompassai/bunker.",
        Some("https://github.com/qompassai/bunker"),
        None,
    ),
    mcp(
        "cartone",
        "Generation broker — job queue and per-job cost ledger over image, video, and TTS routes",
        "Published",
        "MCP Registry ai.qompass/cartone 0.1.0 · a job queue and per-job cost ledger over image, video, and TTS routes · 6 tools · rmcp, modern-era only.",
        Some("https://github.com/qompassai/cartone"),
        Some("https://registry.modelcontextprotocol.io/?q=cartone"),
    ),
    mcp(
        "diver",
        "The editor's own MCP server — the seven-tool workspace surface, as a Rust sidecar",
        "Live",
        "GitHub qompassai/Diver · crate diver-mcp-server 0.1.0 · the Rust rmcp replacement for Diver's in-editor Lua MCP server: seven tools (read_file, list_files, search_text, get_diagnostics, write_file, edit_file, run_command) behind the fail-closed policy gate · stdio, modern-era only · not yet on the MCP Registry.",
        Some("https://github.com/qompassai/Diver"),
        None,
    ),
    mcp(
        "eigenstyle",
        "Voice and style fingerprinting for drafts",
        "Published",
        "MCP Registry ai.qompass/eigenstyle 1.0.4 · the server is 1.0.4 — tree and Registry agree · a personal voice profile as a tool: corpus, fingerprint, and draft-checking · migrated to rmcp, modern-era only (2026-10-27).",
        Some("https://github.com/qompassai/eigenstyle"),
        Some("https://registry.modelcontextprotocol.io/?q=eigenstyle"),
    ),
    mcp(
        "fathom",
        "Reverse engineering and artifact analysis",
        "Published",
        "MCP Registry ai.qompass/fathom 1.0.0 · reverse-engineering tools for agents over MCP/A2A, with evidence-carrying findings and a fail-closed policy gate · rmcp, modern-era only · DOI 10.5281/zenodo.23874785 (the v1.0.0 release record).",
        Some("https://github.com/qompassai/fathom"),
        Some("https://registry.modelcontextprotocol.io/?q=fathom"),
    ),
    mcp(
        "ghidra bridge",
        "GhidraMCP plugin surface over stdio, fronting a running Ghidra GUI",
        "External",
        "Upstream bridge declared in Diver; not a Qompass product, and not launchable headless.",
        None,
        None,
    ),
    mcp(
        "lumen",
        "Deterministic conversion between 2D, 3D, and engine packages",
        "Published",
        "MCP Registry ai.qompass/lumen 2.1.1 (latest listing) · 15 tools in the landed tree, atelier's image lane folded in · rmcp, modern-era only · DOI 10.5281/zenodo.24511915 (the v2.1.1 release record).",
        Some("https://github.com/qompassai/lumen"),
        Some("https://registry.modelcontextprotocol.io/?q=lumen"),
    ),
    mcp(
        "lupin",
        "Revenue alignment across the Qompass and NTRanch lanes",
        "Published",
        "MCP Registry ai.qompass/lupin 1.1.1 · revenue alignment: opportunity ledger, capability matching, and pipeline summary · rmcp, modern-era only.",
        Some("https://github.com/qompassai/lupin"),
        Some("https://registry.modelcontextprotocol.io/?q=lupin"),
    ),
    mcp(
        "meister",
        "SFW game maker — authoring and project state for SFW games",
        "Published",
        "MCP Registry ai.qompass/meister 0.6.1 · authoring and project state for SFW games, with a live lane gate · 33 tools in the server's catalog table · rmcp, modern-era only.",
        Some("https://github.com/qompassai/meister"),
        Some("https://registry.modelcontextprotocol.io/?q=meister"),
    ),
    mcp(
        "overrule",
        "Project memory for coding agents — decisions, lessons, tasks, and provenance as a graph",
        "Live",
        "GitHub qompassai/overrule · v0.1.0 release with a Zenodo DOI · five read-only MCP tools over a Relate graph — decision_context, impact_of_change, blocked_work, lessons_for, brief · stdio, Python · not yet on the MCP Registry.",
        Some("https://github.com/qompassai/overrule"),
        None,
    ),
    mcp(
        "periscope",
        "Neovim broker — editor state, LSP/DAP, shared attention",
        "Published",
        "MCP Registry ai.qompass/periscope 1.1.1 · broker into a live Neovim/Diver config: LSP, formatters, linters, DAP, MATE attention · rmcp, modern-era only.",
        Some("https://github.com/qompassai/periscope"),
        Some("https://registry.modelcontextprotocol.io/?q=periscope"),
    ),
    mcp(
        "phaedrus",
        "Research feed — findings, watchlists, revenue candidates",
        "Published",
        "MCP Registry ai.qompass/phaedrus 1.0.0 · research feed: literature-watch findings, watchlist, and revenue-candidate drafts · rmcp, modern-era only.",
        Some("https://github.com/qompassai/phaedrus"),
        Some("https://registry.modelcontextprotocol.io/?q=phaedrus"),
    ),
    mcp(
        "phlow",
        "Agent runtime — CLI, TUI, and MCP over one safe core",
        "Published",
        "MCP Registry ai.qompass/phlow 1.1.2 · the phlow-mcp crate is 1.1.2 · rmcp, modern-era only — the migration is complete · the runtime's confinement layer (phlow-seccomp: Landlock and seccomp) is landed on main.",
        Some("https://github.com/qompassai/phlow"),
        Some("https://registry.modelcontextprotocol.io/?q=phlow"),
    ),
    mcp(
        "pratique",
        "Enforcement gate — a pure decide() core over lane-separated rule packs",
        "Live",
        "GitHub qompassai/pratique · crate 0.2.0, and a Zenodo DOI on the v0.2.0 release · three tools — pratique_check_text, pratique_check_asset, pratique_gate_status · one process loads exactly one rule pack; every decision is written to the pack's append-only audit log · rmcp, modern-era only · not yet on the MCP Registry.",
        Some("https://github.com/qompassai/pratique"),
        None,
    ),
    mcp(
        "seahawk",
        "Automation broker for engines and GUIs — Unreal and Blender today, curated surface, computer use",
        "Published",
        "MCP Registry ai.qompass/seahawk 1.3.1 · engine- and GUI-general automation broker — broker for Unreal Engine's built-in MCP server and a pinned Blender session today: token auth, execute-class default-deny through decide(), append-only op log · lab-only · rmcp, modern-era only.",
        Some("https://github.com/qompassai/seahawk"),
        Some("https://registry.modelcontextprotocol.io/?q=seahawk"),
    ),
    mcp(
        "slipway",
        "Release certification — builds, bundles, and device verification",
        "Published",
        "MCP Registry ai.qompass/slipway 1.1.1 · Android build, sign, verify, install, and release with measured certification gates · rmcp, modern-era only.",
        Some("https://github.com/qompassai/slipway"),
        Some("https://registry.modelcontextprotocol.io/?q=slipway"),
    ),
    mcp(
        "tackle",
        "Editor broker — Unity first, Godot later",
        "Published",
        "MCP Registry ai.qompass/tackle 0.4.1 · the server's version of record is 0.4.1: a live game-editor broker (U1 read core, U2 write core — a committed batch is exactly one undo step) · rmcp, modern-era only.",
        Some("https://github.com/qompassai/tackle"),
        Some("https://registry.modelcontextprotocol.io/?q=tackle"),
    ),
    mcp(
        "theodolite",
        "Headless LSP bridge — diagnostics and semantics without an editor",
        "Published",
        "MCP Registry ai.qompass/theodolite 1.1.0 · the 1.1.0 release is landed · pinned language-server sessions as bounded read tools · read-only by design: no format or lint tools · rmcp, modern-era only.",
        Some("https://github.com/qompassai/theodolite"),
        Some("https://registry.modelcontextprotocol.io/?q=theodolite"),
    ),
    mcp(
        "twilight",
        "Front desk for local inference engines",
        "Live",
        "GitHub qompassai/twilight · a Rust MCP that detects, catalogs, and drives local model engines · probed live in the 2026-10-20 Inspector sweep (dual-era, 3 tools) · local release; public release pending.",
        Some("https://github.com/qompassai/twilight"),
        None,
    ),
    mcp(
        "volta",
        "Key service for the signed-authority chain",
        "Design stage",
        "The key server itself is public: GitHub qompassai/volta — a Hagrid-derived OpenPGP key service (HKP, VKS API, Web Key Directory, email-verified publication) · the MCP surface for the signed-authority chain remains at design stage.",
        Some("https://github.com/qompassai/volta"),
        None,
    ),
    mcp(
        "vongola",
        "Read-only operator instrumentation for the vongola TLS gateway",
        "Published",
        "MCP Registry ai.qompass/vongola 1.1.1 (latest listing) · read-only operator instrumentation for the vongola TLS gateway · rmcp, modern-era only.",
        Some("https://github.com/qompassai/vongola"),
        Some("https://registry.modelcontextprotocol.io/?q=vongola"),
    ),

];

/// Primary references for a generated solution page (the MCP servers
///
/// and the `LuaRocks` packages carry no guide TOML, so their citations
/// live here): `(title, url, note)` triples the page renders as its
/// REFERENCES section. Every URL is liveness-checked when the list
///
/// changes; a slug with no entry renders no section.
pub fn solution_references(slug: &str) -> &'static [(&'static str, &'static str, &'static str)] {
    match slug {
        "blaze-nvim-luarocks" => &[
            (
                "LuaRocks — the blaze.nvim rock",
                "https://luarocks.org/modules/phaedrusflow/blaze.nvim",
                "The Mojo language support plugin for Neovim, published as a LuaRock.",
            ),
            (
                "Diver — the Neovim distribution this rock belongs to",
                "https://github.com/qompassai/diver",
                "Blaze ships inside the Diver distribution as its Mojo lane.",
            ),
        ],
        "diver-ai" => &[
            (
                "LuaRocks — the diver-ai rock",
                "https://luarocks.org/modules/phaedrusflow/diver-ai",
                "AI tooling lane of the Diver Neovim distribution, published as a LuaRock.",
            ),
            (
                "Diver — the Neovim distribution this rock belongs to",
                "https://github.com/qompassai/diver",
                "The source repository the rock is published from.",
            ),
        ],
        "diver-comms" => &[
            (
                "LuaRocks — the diver-comms rock",
                "https://luarocks.org/modules/phaedrusflow/diver-comms",
                "Communication tooling lane of the Diver Neovim distribution, published as a LuaRock.",
            ),
            (
                "Diver — the Neovim distribution this rock belongs to",
                "https://github.com/qompassai/diver",
                "The source repository the rock is published from.",
            ),
        ],
        "diver-config" => &[
            (
                "LuaRocks — the diver-config rock",
                "https://luarocks.org/modules/phaedrusflow/diver-config",
                "Configuration lane of the Diver Neovim distribution, published as a LuaRock.",
            ),
            (
                "Diver — the Neovim distribution this rock belongs to",
                "https://github.com/qompassai/diver",
                "The source repository the rock is published from.",
            ),
        ],
        "diver-dap" => &[
            (
                "LuaRocks — the diver-dap rock",
                "https://luarocks.org/modules/phaedrusflow/diver-dap",
                "Debug-adapter lane of the Diver Neovim distribution, published as a LuaRock.",
            ),
            (
                "Diver — the Neovim distribution this rock belongs to",
                "https://github.com/qompassai/diver",
                "The source repository the rock is published from.",
            ),
        ],
        "diver-dev" => &[
            (
                "LuaRocks — the diver-dev rock",
                "https://luarocks.org/modules/phaedrusflow/diver-dev",
                "Development tooling lane of the Diver Neovim distribution, published as a LuaRock.",
            ),
            (
                "Diver — the Neovim distribution this rock belongs to",
                "https://github.com/qompassai/diver",
                "The source repository the rock is published from.",
            ),
        ],
        "diver-games" => &[
            (
                "LuaRocks — the diver-games rock",
                "https://luarocks.org/modules/phaedrusflow/diver-games",
                "Games lane of the Diver Neovim distribution, published as a LuaRock.",
            ),
            (
                "Diver — the Neovim distribution this rock belongs to",
                "https://github.com/qompassai/diver",
                "The source repository the rock is published from.",
            ),
        ],
        "diver-lintfmt" => &[
            (
                "LuaRocks — the diver-lintfmt rock",
                "https://luarocks.org/modules/phaedrusflow/diver-lintfmt",
                "Lint and format lane of the Diver Neovim distribution, published as a LuaRock.",
            ),
            (
                "Diver — the Neovim distribution this rock belongs to",
                "https://github.com/qompassai/diver",
                "The source repository the rock is published from.",
            ),
        ],
        "diver-research" => &[
            (
                "LuaRocks — the diver-research rock",
                "https://luarocks.org/modules/phaedrusflow/diver-research",
                "Research and journal lane of the Diver Neovim distribution, published as a LuaRock.",
            ),
            (
                "Diver — the Neovim distribution this rock belongs to",
                "https://github.com/qompassai/diver",
                "The source repository the rock is published from.",
            ),
        ],
        "diver-security" => &[
            (
                "LuaRocks — the diver-security rock",
                "https://luarocks.org/modules/phaedrusflow/diver-security",
                "Security tooling lane of the Diver Neovim distribution, published as a LuaRock.",
            ),
            (
                "Diver — the Neovim distribution this rock belongs to",
                "https://github.com/qompassai/diver",
                "The source repository the rock is published from.",
            ),
        ],
        "diver-utils" => &[
            (
                "LuaRocks — the diver-utils rock",
                "https://luarocks.org/modules/phaedrusflow/diver-utils",
                "Utility lane of the Diver Neovim distribution, published as a LuaRock.",
            ),
            (
                "Diver — the Neovim distribution this rock belongs to",
                "https://github.com/qompassai/diver",
                "The source repository the rock is published from.",
            ),
        ],
        "eigenstyle" => &[
            (
                "Model Context Protocol — specification",
                "https://modelcontextprotocol.io/specification/2025-06-18",
                "The MCP tool surface Eigenstyle serves: tools/list and tools/call over JSON-RPC.",
            ),
            (
                "JSON-RPC 2.0 — specification",
                "https://www.jsonrpc.org/specification",
                "The wire format under every MCP exchange.",
            ),
        ],
        "fathom" => &[
            (
                "Model Context Protocol — specification",
                "https://modelcontextprotocol.io/specification/2025-06-18",
                "Fathom serves its providers over MCP (stdio and HTTP) — the tool contract.",
            ),
            (
                "A2A Protocol — Agent2Agent specification",
                "https://a2a-protocol.org/latest/",
                "Fathom also answers over the A2A agent protocol.",
            ),
            (
                "Ghidra — NSA software reverse engineering framework",
                "https://github.com/NationalSecurityAgency/ghidra",
                "The upstream analysis engine behind Fathom's native binary provider.",
            ),
        ],
        "hyprlua" => &[
            (
                "LuaRocks — the hyprlua rock",
                "https://luarocks.org/modules/phaedrusflow/hyprlua",
                "Lua bindings and helpers for the Hyprland compositor, published as a LuaRock.",
            ),
            (
                "Hyprland wiki",
                "https://wiki.hypr.land/",
                "The compositor hyprlua scripts against: its IPC and configuration model.",
            ),
        ],
        "lumen" => &[
            (
                "Model Context Protocol — specification",
                "https://modelcontextprotocol.io/specification/2025-06-18",
                "Lumen's style and VRM operations are served as MCP tools (stdio).",
            ),
            (
                "A2A Protocol — Agent2Agent specification",
                "https://a2a-protocol.org/latest/",
                "Lumen also serves the same operations over the A2A agent protocol.",
            ),
            (
                "VRM specification — VRM consortium",
                "https://github.com/vrm-c/vrm-specification",
                "The avatar format Lumen inspects and grades: a glTF 2.0 extension for humanoid avatars.",
            ),
            (
                "glTF 2.0 — Khronos specification",
                "https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html",
                "The base 3D format under every VRM file: the GLB container Lumen parses.",
            ),
        ],
        "phlow-mcp-server" => &[
            (
                "Model Context Protocol — specification",
                "https://modelcontextprotocol.io/specification/2025-06-18",
                "The server surface this package exposes for the Phlow runtime.",
            ),
            (
                "JSON-RPC 2.0 — specification",
                "https://www.jsonrpc.org/specification",
                "The wire format under every MCP exchange.",
            ),
            (
                "A2A Protocol — Agent2Agent specification",
                "https://a2a-protocol.org/latest/",
                "The agent protocol Phlow's runtime also speaks.",
            ),
        ],
        _ => &[],
    }
}

/// The MCP estate as a status table, on /solutions under the
/// cardinal directory: every server, what it is, and where it
/// stands — including the ones with no public home yet. In the
/// design system's bench-table dress, like the study pages.
#[component]
pub fn McpServers() -> impl IntoView {
    view! {
        <figure class="bench mcp-bench">
            <figcaption class="bench-title">"MCP servers — the estate, with status"</figcaption>
            <div class="bench-scroll">
                <table class="bench-table">
                    <thead>
                        <tr>
                            <th>"Server"</th>
                            <th>"Role"</th>
                            <th>"Status"</th>
                            <th>"Standing"</th>
                            <th>"Links"</th>
                        </tr>
                    </thead>
                    <tbody>
                        {MCP_SERVERS
                            .iter()
                            .map(|s| {
                                let slug = s.name.replace(' ', "-");
                                let display = mcp_display_name(s.name);
                                view! {
                                    <tr>
                                        <td>
                                            <a href=format!("/solutions/mcp/{slug}")>{display}</a>
                                        </td>
                                        <td>{s.role}</td>
                                        <td>{s.status}</td>
                                        <td>{s.detail}</td>
                                        <td>
                                            {s.href.map(|href| view! { <a href=href>"GitHub"</a> })}
                                            {(s.href.is_some() && s.registry.is_some())
                                                .then(|| view! { <span>" · "</span> })}
                                            {s.registry.map(|href| view! { <a href=href>"Registry"</a> })}
                                        </td>
                                    </tr>
                                }
                            })
                            .collect_view()}
                    </tbody>
                </table>
            </div>
            <figcaption class="bench-note">
                "Fleet standings refreshed 2026-11-23 against the landed trees — each server's own server.json and agent-card records — and the live MCP Registry, read the same day. “Published” means listed on the official MCP Registry; “Live” means running and probed on our infrastructure. Each server's name links to its page: the full client config and tool list."
            </figcaption>
        </figure>
    }
}

/// Measured benchmark tables for a solution page.
///
/// In the same `Benchmark` model the project study pages render.
/// Every figure was measured on primo for this site (2026-10-18) —
/// never taken from a project's own marketing — and each table's
/// note states the method, the machine, and the raw record the
/// values can be re-checked against. A slug with no entry renders
/// no BENCHMARKS section.
pub fn solution_benchmarks(slug: &str) -> &'static [Benchmark] {
    match slug {
        "moonwalk" => &[
            Benchmark {
                title: "Moonwalk — DAP session performance (measured 2026-10-18)",
                columns: &["Measurement", "Median", "Runs"],
                rows: &[
                    &["Launch → first breakpoint stopped", "104.7 ms", "10"],
                    &["Stepping (next × 200 per run)", "24.7 steps/s", "5"],
                    &["loop.lua plain (bundled Lua 5.4, spawn → exit)", "2.24 ms", "10"],
                    &["loop.lua under Moonwalk, no breakpoints (launch → terminated)", "130.1 ms", "10"],
                ],
                note: "Measured on primo (13th Gen Intel Core i7-13620H) with a release build of Moonwalk (qompassai/moonwalk @ d6a0b0a), driven over stdio by Moonwalk's own black-box DAP test client (test/dap/client.py) and fixtures (breakme.lua, loop.lua); one warm-up run discarded per measurement. Launch → stopped is timed from sending the launch request — the adapter is already spawned and initialized — to the stopped event at a line breakpoint. Stepping issues 200 next requests back-to-back, each awaiting its stopped event: DAP round-trip throughput, not raw Lua speed. The no-breakpoint figure is a whole debug session (launch → terminated) around a fixture that runs in 2.24 ms plain, so the 58× ratio of medians is the fixed cost of starting a session, not per-line overhead. Raw record: bench_moonwalk.py and moonwalk-results.json in the site-bench-20261018 work record.",
            },
        ],
        "lumen" => &[
            Benchmark {
                title: "Lumen — style grade throughput (measured 2026-10-18)",
                columns: &["Input", "Preset", "Median per grade", "Throughput"],
                rows: &[
                    &["448×448 portrait crop", "demo_toon_portrait", "7.77 ms", "25.8 Mpix/s"],
                    &["448×448 portrait crop", "ukiyo_e", "8.23 ms", "24.4 Mpix/s"],
                    &["1024×1024 (Lanczos3 upscale)", "demo_toon_portrait", "41.0 ms", "25.6 Mpix/s"],
                    &["1024×1024 (Lanczos3 upscale)", "ukiyo_e", "42.6 ms", "24.6 Mpix/s"],
                ],
                note: "Measured on primo (13th Gen Intel Core i7-13620H) with Lumen's release build, timing lumen::style::grade_image — the pixel path behind the style_apply MCP tool — at strength 1.0: 20 timed runs per row after 3 warm-ups, the median reported; PNG decode/encode and the per-run input clone sit outside the timed region. The subject is the 448×448 Séraphine portrait crop from the 2026-10-18 Lumen study, and that crop upscaled to 1024×1024. Throughput counts input megapixels per second. Raw record: run_lumen_bench.py and lumen-results.json in the site-bench-20261018 work record.",
            },
        ],
        "hyprlua" => &[
            Benchmark {
                title: "Hyprlua — typed coverage (counted 2026-10-18; coverage, not speed)",
                columns: &["Surface", "Counted", "Of"],
                rows: &[
                    &["Annotation modules present in library/", "2", "17 planned in library/map.md"],
                    &["Config keys named (HL.ConfigKey)", "341", "—"],
                    &["Config keys with a declared type (HL.ConfigValueTypes)", "337", "341 (98.8%)"],
                    &["Active ---@field annotations", "344", "—"],
                    &["---@class definitions", "4", "—"],
                    &["---@alias definitions", "3", "—"],
                ],
                note: "Counted from the addon's library/ tree (qompassai/hyprlua @ e103ee8) by line pattern: active annotations start with exactly ---@, and four commented-out ----@field lines are excluded. An annotations package has no runtime, so its honest value metric is typed coverage, not speed. The config surface is nearly fully typed — the four keys without a declared type are general.float_gaps, general.gaps_in, general.gaps_out and layout.single_window_aspect_ratio — while the module surface is early: only hl.config and hl.input of the 17 planned modules are present, and the top-level hl.lua is not yet among them. The repo does not state a total for the full Hyprland ≥ 0.55 Lua API surface, so no percentage of that surface is claimed. Raw record: count_hyprlua.py and hyprlua-results.json in the site-bench-20261018 work record.",
            },
        ],
        _ => &[],
    }
}

/// Real media artifacts shown on a generated solution page: (src, alt,
/// caption). Only artifacts the project itself produced — outputs of the
/// shipped engine, never illustrations. Empty for most slugs.
pub fn solution_media(slug: &str) -> Vec<(&'static str, &'static str, &'static str)> {
    match slug {
        "lumen" => vec![
            ("/img/lumen/lumen_grade_compare.webp", "Before and after panels of Lumen style grades applied to a single portrait crop", "Lumen's shipped grade presets applied to one portrait crop by the engine itself — the before/after board from the 2026-10-18 lightshow video study, produced with the engine's own style operations."),
            ("/img/lumen/demo_toon_pixel_check.png", "The demo_toon grade checked on a pixel-art sprite", "The demo_toon preset — landed as a shipped style on 2026-10-18 — checked on a pixel sprite from the same study: the posterize step that speckles painted portraits stays clean on pixel art."),
        ],
        _ => Vec::new(),
    }
}

/// A cardinal stays in the readout up to this far off the bearing
/// (raw weight cos 80° ≈ 0.17); past it the share is too small to read.
const READOUT_MAX_OFF: u16 = 80;

/// The idle sweep: one degree per step, six steps a second.
#[cfg(feature = "hydrate")]
const SWEEP_STEP: std::time::Duration = std::time::Duration::from_millis(167);

/// A press has to travel this far (CSS px) before it turns the card,
/// so a tap on a tick stays a tap.
#[cfg(feature = "hydrate")]
const DRAG_SLOP: f64 = 4.0;

const POINTS: [&str; 16] =
    ["N", "NNE", "NE", "ENE", "E", "ESE", "SE", "SSE", "S", "SSW", "SW", "WSW", "W", "WNW", "NW", "NNW"];

/// The eight winds the card carries as ticks, with their bearings.
const WINDS: [(u16, &str); 8] =
    [(0, "N"), (45, "NE"), (90, "E"), (135, "SE"), (180, "S"), (225, "SW"), (270, "W"), (315, "NW")];

/// Any whole-degree angle onto `0..360`.
pub fn normalize(deg: i32) -> u16 {
    u16::try_from(deg.rem_euclid(360)).unwrap_or(0)
}

/// Unsigned angular distance between two bearings, `0..=180`.
pub fn off(a: u16, b: u16) -> u16 {
    let d = (a % 360).abs_diff(b % 360);
    d.min(360 - d)
}

/// Signed whole degrees from `from` to `to` the short way round, in
/// `-179..=180` (a half-turn goes clockwise).
pub fn shortest_turn(from: u16, to: u16) -> i32 {
    let ahead = (i32::from(to % 360) - i32::from(from % 360)).rem_euclid(360);
    if ahead > 180 {
        ahead - 360
    } else {
        ahead
    }
}

/// Raw proximity weight `max(0, cos δ)`, exactly zero at and past 90°.
fn weight(off: u16) -> f64 {
    if off >= 90 {
        0.0
    } else {
        f64::from(off).to_radians().cos()
    }
}

/// One cardinal in the readout and its display share of the blend.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Share {
    pub cardinal: usize,
    pub share: f64,
}

/// The cardinals in the readout at `bearing`, primary first.
///
/// Share is weight over the summed weight of every cardinal with a
/// positive weight; a cardinal is listed only within `READOUT_MAX_OFF`.
/// Ties go clockwise from north. At most two are ever listed, since no
/// bearing lies within 80° of three cardinals.
pub fn blend(bearing: u16) -> Vec<Share> {
    let total: f64 = CARDINALS.iter().map(|c| weight(off(bearing, c.center))).sum();
    let mut shares: Vec<Share> = CARDINALS
        .iter()
        .enumerate()
        .filter(|(_, c)| off(bearing, c.center) <= READOUT_MAX_OFF)
        .map(|(i, c)| Share { cardinal: i, share: weight(off(bearing, c.center)) / total })
        .collect();
    shares.sort_by(|a, b| b.share.total_cmp(&a.share).then(a.cardinal.cmp(&b.cardinal)));
    shares
}

/// The 16-wind point nearest `bearing` (22.5° sectors, a boundary
/// rounds clockwise).
pub fn point_name(bearing: u16) -> &'static str {
    let sector = (u32::from(bearing % 360) * 100 + 1125) / 2250 % 16;
    usize::try_from(sector).ok().and_then(|i| POINTS.get(i)).copied().unwrap_or("N")
}

/// The bearing line: `045° — NE`.
pub fn bearing_text(bearing: u16) -> String {
    let b = bearing % 360;
    format!("{b:03}° — {}", point_name(b))
}

/// The slider's spoken value: `045 degrees — NE — Flagship and Education`.
pub fn value_text(bearing: u16) -> String {
    let b = bearing % 360;
    let names: Vec<&str> = blend(b).iter().filter_map(|s| CARDINALS.get(s.cardinal)).map(|c| c.name).collect();
    format!("{b:03} degrees — {} — {}", point_name(b), names.join(" and "))
}

/// Screen angle of a point `(dx, dy)` from the dial center, degrees
/// clockwise from straight up (screen y grows downward).
#[cfg(any(test, feature = "hydrate"))]
fn pointer_angle(dx: f64, dy: f64) -> f64 {
    dx.atan2(-dy).to_degrees()
}

/// The bearing after the card is dragged from screen angle `from` to
/// `to`, having started at `start`. The card turns with the pointer,
/// so the bearing under the lubber moves the other way.
#[cfg(any(test, feature = "hydrate"))]
#[allow(
    clippy::cast_possible_truncation,
    reason = "both angles come from atan2, so |start - (to - from)| < 1080; NaN saturates to 0"
)]
fn drag_bearing(start: u16, from: f64, to: f64) -> u16 {
    normalize((f64::from(start) - (to - from)).round() as i32)
}

fn solutions_of(cardinal: usize) -> impl Iterator<Item = &'static Solution> {
    SOLUTIONS.iter().filter(move |s| s.cardinal == cardinal)
}

/// Every solution of one class, alphabetical by display name — the
/// order of the class index pages.
pub fn solutions_of_class(class: Class) -> Vec<&'static Solution> {
    let mut out: Vec<&'static Solution> = SOLUTIONS.iter().filter(|s| s.class == class).collect();
    out.sort_by(|a, b| a.name.cmp(b.name));
    out
}

/// The version of one solution, linked out to its release; nothing for
/// a solution without one.
pub fn version_link(s: &'static Solution) -> impl IntoView {
    s.version.zip(s.version_href()).map(|(v, href)| {
        view! {
            <a class="cs-version" href=href aria-label=format!("{} version {v}", s.name)>
                {v}
            </a>
        }
    })
}

/// One solution: its page on this site, then its version.
fn solution_item(s: &'static Solution) -> impl IntoView {
    view! {
        <li>
            <a class="cs-solution" href=format!("/solutions/{}", s.slug)>
                {s.name}
            </a>
            {version_link(s)}
        </li>
    }
}

/// The links of one cardinal.
fn solution_links(cardinal: usize) -> impl IntoView {
    view! { <ul class="service-links">{solutions_of(cardinal).map(solution_item).collect_view()}</ul> }
}

/// The four cardinal cards, every solution listed under its cardinal —
/// shown on /solutions under the fleet.
#[component]
pub fn CardinalCards() -> impl IntoView {
    view! {
        <div class="cs-directory">
            {CARDINALS
                .iter()
                .enumerate()
                .map(|(i, c)| {
                    view! {
                        <article class="cs-group">
                            <p class="pillar-mark">{c.mark}</p>
                            <h2>{c.name}</h2>
                            <p>{c.brief}</p>
                            {solution_links(i)}
                        </article>
                    }
                })
                .collect_view()}
        </div>
    }
}

/// The section: compass and readout, and the binding line.
///
/// Every piece of state is a signal named here:
/// - `bearing` — the readout's bearing, always in `0..360`, because
///   every change goes through `steer`.
/// - `turn` — the card's unwrapped angle in degrees. `steer` moves it the
///   short way so the card never spins the long way across north;
///   nothing reads it back.
/// - `held` — the visitor has steered (drag, tick, or key): the sweep
///   stops for good. `hovering` pauses it only while the pointer or
///   focus is on the instrument.
/// - `hydrated`, `sweeping`, `dragging` — false in the prerender.
#[component]
pub fn CompassServices() -> impl IntoView {
    let bearing = RwSignal::new(0_u16);
    let turn = RwSignal::new(0_i32);
    let held = RwSignal::new(false);
    let hovering = RwSignal::new(false);
    let hydrated = RwSignal::new(false);
    let sweeping = RwSignal::new(false);
    let dragging = RwSignal::new(false);
    let shares = Memo::new(move |_| blend(bearing.get()));

    let steer = move |to: u16| {
        let to = to % 360;
        // Saturating: at six degrees a second the counter needs over
        // eleven years of sweep to get near i32::MAX.
        turn.update(|t| *t = t.saturating_add(shortest_turn(bearing.get_untracked(), to)));
        bearing.set(to);
    };
    let take_helm = move || {
        held.set(true);
        sweeping.set(false);
    };

    Effect::new(move |_| {
        hydrated.set(true);
        #[cfg(feature = "hydrate")]
        start_sweep(sweeping, held, hovering, bearing, steer);
    });

    // Drag: (pointer id, screen angle at press, bearing at press, press x, y).
    let press = StoredValue::new(None::<(i32, f64, u16, f64, f64)>);
    let instrument = NodeRef::<leptos::html::Div>::new();

    let on_down = move |ev: leptos::ev::PointerEvent| {
        #[cfg(feature = "hydrate")]
        {
            let Some(el) = instrument.get_untracked() else {
                return;
            };
            let rect = el.get_bounding_client_rect();
            let (x, y) = (f64::from(ev.client_x()), f64::from(ev.client_y()));
            let angle = pointer_angle(x - rect.left() - rect.width() / 2.0, y - rect.top() - rect.height() / 2.0);
            press.set_value(Some((ev.pointer_id(), angle, bearing.get_untracked(), x, y)));
        }
        #[cfg(not(feature = "hydrate"))]
        let _ = (ev, instrument, press);
    };
    let on_move = move |ev: leptos::ev::PointerEvent| {
        #[cfg(feature = "hydrate")]
        {
            let (Some((id, from, start, x0, y0)), Some(el)) = (press.get_value(), instrument.get_untracked()) else {
                return;
            };
            if id != ev.pointer_id() {
                return;
            }
            let (x, y) = (f64::from(ev.client_x()), f64::from(ev.client_y()));
            if !dragging.get_untracked() {
                if (x - x0).hypot(y - y0) < DRAG_SLOP {
                    return;
                }
                let _ = el.set_pointer_capture(id);
                dragging.set(true);
                take_helm();
            }
            let rect = el.get_bounding_client_rect();
            let to = pointer_angle(x - rect.left() - rect.width() / 2.0, y - rect.top() - rect.height() / 2.0);
            steer(drag_bearing(start, from, to));
        }
        #[cfg(not(feature = "hydrate"))]
        let _ = ev;
    };
    let on_up = move |_| {
        press.set_value(None);
        dragging.set(false);
    };

    let on_key = move |ev: leptos::ev::KeyboardEvent| {
        let step = if ev.shift_key() { 10 } else { 1 };
        let delta = match ev.key().as_str() {
            "ArrowRight" | "ArrowUp" => step,
            "ArrowLeft" | "ArrowDown" => -step,
            _ => return,
        };
        ev.prevent_default();
        take_helm();
        steer(normalize(i32::from(bearing.get_untracked()) + delta));
    };

    let card_style = move || format!("--cs-turn: {}deg", -turn.get());

    let rose = (0..72_u16)
        .map(|i| {
            let at = i * 5;
            let (y2, class) = if at % 45 == 0 {
                (44, "cs-major")
            } else if at % 15 == 0 {
                (32, "cs-minor")
            } else {
                (24, "cs-fine")
            };
            view! { <line class=class x1="300" y1="12" x2="300" y2=y2 transform=format!("rotate({at} 300 300)") /> }
        })
        .collect_view();

    let names = CARDINALS
        .iter()
        .map(|c| {
            view! {
                <text class="cs-service-name" x="300" y="112" transform=format!("rotate({} 300 300)", c.center)>
                    {c.name.to_uppercase()}
                </text>
            }
        })
        .collect_view();

    let ticks = WINDS
        .iter()
        .map(|&(at, wind)| {
            let label = format!("Set bearing to {at:03} degrees — {wind}");
            let cardinal = at % 90 == 0;
            view! {
                <g
                    class=move || if bearing.get() == at { "cs-tick is-heading" } else { "cs-tick" }
                    transform=format!("rotate({at} 300 300)")
                    role=move || hydrated.get().then_some("button")
                    tabindex=move || hydrated.get().then_some("0")
                    aria-label=label
                    on:click=move |_| {
                        take_helm();
                        steer(at);
                    }
                    on:keydown=move |ev| {
                        let key = ev.key();
                        if key == "Enter" || key == " " {
                            ev.prevent_default();
                            take_helm();
                            steer(at);
                        }
                    }
                >
                    <rect class="cs-hit" x="272" y="4" width="56" height="84" rx="6" />
                    <text class=if cardinal { "cs-wind is-cardinal" } else { "cs-wind" } x="300" y="72">
                        {wind}
                    </text>
                </g>
            }
        })
        .collect_view();

    // One blended list: the primary cardinal's solutions first.
    let readout_links =
        move || shares.get().into_iter().flat_map(|s| solutions_of(s.cardinal)).map(solution_item).collect_view();

    view! {
        <section class="services-band" aria-labelledby="services-head">
            <p class="band-label" id="services-head">"FOUR CARDINAL SERVICES"</p>
            <div class="cs-layout">
                <div class="cs-housing">
                    <div
                        class=move || {
                            if dragging.get() {
                                "cs-instrument is-dragging"
                            } else if sweeping.get() && !hovering.get() {
                                "cs-instrument is-sweeping"
                            } else {
                                "cs-instrument"
                            }
                        }
                        node_ref=instrument
                        on:pointerdown=on_down
                        on:pointermove=on_move
                        on:pointerup=on_up
                        on:pointercancel=on_up
                        on:mouseenter=move |_| hovering.set(true)
                        on:mouseleave=move |_| hovering.set(false)
                        on:focusin=move |_| hovering.set(true)
                        on:focusout=move |_| hovering.set(false)
                    >
                        <svg class="cs-dial" viewBox="0 0 600 600" aria-hidden="true">
                            <g class="cs-card" style=card_style>
                                <circle class="cs-rim" cx="300" cy="300" r="292" />
                                {rose}
                                {names}
                                <circle class="cs-inner" cx="300" cy="300" r="150" />
                            </g>
                        </svg>
                        <svg class="cs-dial cs-ticks" viewBox="0 0 600 600" role="group" aria-label="Bearing presets">
                            <g class="cs-card" style=card_style>
                                {ticks}
                            </g>
                            <polygon class="cs-lubber" points="288,0 312,0 300,18" />
                            <line class="cs-lubber" x1="300" y1="18" x2="300" y2="46" />
                        </svg>
                        <div
                            class="cs-hub"
                            role=move || hydrated.get().then_some("slider")
                            tabindex=move || hydrated.get().then_some("0")
                            aria-label=move || hydrated.get().then_some("Service bearing")
                            aria-valuemin=move || hydrated.get().then_some("0")
                            aria-valuemax=move || hydrated.get().then_some("359")
                            aria-valuenow=move || hydrated.get().then(|| bearing.get().to_string())
                            aria-valuetext=move || hydrated.get().then(|| value_text(bearing.get()))
                            on:keydown=on_key
                        >
                            <span class="cs-hub-label">"BEARING"</span>
                            <span class="cs-hub-value">{move || bearing_text(bearing.get())}</span>
                        </div>
                    </div>
                    <p class="cs-plate">"FIXED POINT · SPOKANE — 47.66° N, 117.43° W"</p>
                </div>
                <div class="compass-services-readout" aria-live=move || if sweeping.get() { "off" } else { "polite" }>
                    <p class="cs-r-bearing">{move || bearing_text(bearing.get())}</p>
                    <ul class="service-links">{readout_links}</ul>
                </div>
            </div>
            <p class="cs-binding">
                "Every solution on this compass is built under " <a href="/standards">"Standards"</a>
                ", weighed in " <a href="/analysis">"Analysis"</a> ", and proven in "
                <a href="/field-notes">"Field Notes"</a> "."
            </p>
        </section>
    }
    // Type-erased at the boundary, like the identity section: the full
    // static type of this tree is deep enough to strain the query depth
    // once nested in the home page.
    .into_any()
}

/// Start the idle sweep: one degree clockwise per `SWEEP_STEP`.
///
/// A step is skipped while the pointer or focus rests on the
/// instrument, and the sweep ends for good once the visitor steers.
/// Without `matchMedia`, or for a visitor who asked for reduced
/// motion, it never starts and the card stays where the prerender drew it.
#[cfg(feature = "hydrate")]
fn start_sweep(
    sweeping: RwSignal<bool>,
    held: RwSignal<bool>,
    hovering: RwSignal<bool>,
    bearing: RwSignal<u16>,
    steer: impl Fn(u16) + 'static,
) {
    let reduced = web_sys::window()
        .and_then(|w| w.match_media("(prefers-reduced-motion: reduce)").ok().flatten())
        .is_none_or(|m| m.matches());
    if reduced {
        return;
    }
    sweeping.set(true);
    let step = move || {
        if held.get_untracked() || hovering.get_untracked() {
            return;
        }
        steer(bearing.get_untracked().saturating_add(1) % 360);
    };
    if let Ok(handle) = leptos::leptos_dom::helpers::set_interval_with_handle(step, SWEEP_STEP) {
        on_cleanup(move || handle.clear());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names_at(bearing: u16) -> Vec<&'static str> {
        blend(bearing).iter().filter_map(|s| CARDINALS.get(s.cardinal)).map(|c| c.name).collect()
    }

    fn near(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn an_exact_cardinal_is_that_service_alone_at_full_share() {
        for (bearing, name) in [(0, "Flagship"), (90, "Education"), (180, "Platform"), (270, "MCP")] {
            let b = blend(bearing);
            assert_eq!(names_at(bearing), vec![name], "{bearing}");
            assert!(b.first().is_some_and(|s| near(s.share, 1.0)), "{bearing}");
        }
    }

    #[test]
    fn an_exact_intercardinal_splits_fifty_fifty_clockwise_from_north() {
        for (bearing, pair) in [
            (45, ["Flagship", "Education"]),
            (135, ["Education", "Platform"]),
            (225, ["Platform", "MCP"]),
            (315, ["Flagship", "MCP"]),
        ] {
            assert_eq!(names_at(bearing), pair.to_vec(), "{bearing}");
            assert!(blend(bearing).iter().all(|s| near(s.share, 0.5)), "{bearing}");
        }
    }

    #[test]
    fn the_neighbor_appears_ten_degrees_off() {
        assert_eq!(names_at(9), vec!["Flagship"]);
        let b = blend(10);
        assert_eq!(names_at(10), vec!["Flagship", "Education"]);
        assert_eq!(b.iter().map(|s| (s.share * 100.0).round()).collect::<Vec<_>>(), vec![85.0, 15.0]);
        assert_eq!(names_at(80), vec!["Education", "Flagship"]);
        assert_eq!(names_at(81), vec!["Education"]);
    }

    #[test]
    fn the_blend_wraps_through_north() {
        assert_eq!(names_at(359), vec!["Flagship"]);
        assert_eq!(names_at(350), vec!["Flagship", "MCP"]);
        for d in 1..=44 {
            let east = blend(d);
            let west = blend(360 - d);
            assert_eq!(east.len(), west.len(), "{d}");
            for (e, w) in east.iter().zip(&west) {
                assert!(near(e.share, w.share), "{d}");
            }
        }
    }

    #[test]
    fn sixteen_wind_names_turn_over_at_sector_boundaries() {
        assert_eq!(point_name(0), "N");
        assert_eq!(point_name(11), "N");
        assert_eq!(point_name(12), "NNE");
        assert_eq!(point_name(33), "NNE");
        assert_eq!(point_name(34), "NE");
        assert_eq!(point_name(45), "NE");
        assert_eq!(point_name(90), "E");
        assert_eq!(point_name(191), "S");
        assert_eq!(point_name(192), "SSW");
        assert_eq!(point_name(348), "NNW");
        assert_eq!(point_name(349), "N");
        assert_eq!(point_name(359), "N");
    }

    #[test]
    fn readout_and_spoken_values_are_zero_padded() {
        assert_eq!(bearing_text(0), "000° — N");
        assert_eq!(bearing_text(45), "045° — NE");
        assert_eq!(value_text(45), "045 degrees — NE — Flagship and Education");
        assert_eq!(value_text(270), "270 degrees — W — MCP");
    }

    #[test]
    fn every_bearing_lists_one_or_two_services_primary_first() {
        for b in 0..360 {
            let shares = blend(b);
            assert!((1..=2).contains(&shares.len()), "{b}");
            assert!(shares.iter().all(|s| s.share > 0.0 && s.share <= 1.0), "{b}");
            assert!(shares.windows(2).all(|w| w.first().map(|s| s.share) >= w.get(1).map(|s| s.share)), "{b}");
            assert!(shares.iter().map(|s| s.share).sum::<f64>() <= 1.0 + 1e-9, "{b}");
        }
    }

    #[test]
    fn out_of_range_bearings_fold_onto_the_card() {
        assert_eq!(normalize(-1), 359);
        assert_eq!(normalize(360), 0);
        assert_eq!(normalize(i32::MIN), 232);
        assert_eq!(normalize(i32::MAX), 127);
        assert_eq!(names_at(360), names_at(0));
        assert_eq!(names_at(u16::MAX), names_at(u16::MAX % 360));
        assert_eq!(point_name(u16::MAX), point_name(u16::MAX % 360));
        assert_eq!(bearing_text(405), "045° — NE");
    }

    #[test]
    fn the_card_turns_the_short_way_round() {
        assert_eq!(shortest_turn(359, 0), 1);
        assert_eq!(shortest_turn(0, 359), -1);
        assert_eq!(shortest_turn(0, 180), 180);
        assert_eq!(shortest_turn(10, 10), 0);
        assert_eq!(off(350, 10), 20);
        assert_eq!(off(0, 180), 180);
    }

    #[test]
    fn dragging_turns_the_bearing_against_the_pointer() {
        assert!(near(pointer_angle(0.0, -1.0), 0.0));
        assert!(near(pointer_angle(1.0, 0.0), 90.0));
        assert!(near(pointer_angle(0.0, 1.0), 180.0));
        assert!(near(pointer_angle(-1.0, 0.0), -90.0));
        // Card dragged 30° clockwise: the bearing under the lubber backs off 30°.
        assert_eq!(drag_bearing(0, 0.0, 30.0), 330);
        assert_eq!(drag_bearing(45, 90.0, 45.0), 90);
        // Across the bottom seam (-170° to 170° is 20° anticlockwise).
        assert_eq!(drag_bearing(10, -170.0, 170.0), 30);
        assert_eq!(drag_bearing(10, f64::NAN, 0.0), 0);
    }

    #[test]
    fn the_org_profile_set_stands_exactly_in_order() {
        // The org profile's set, under the Owner's 2026-10-25 cardinal
        // remap: each cardinal's org members come first, in org order.
        let expected = [
            (N, "https://github.com/qompassai/Diver"),
            (N, "https://github.com/qompassai/rose.nvim"),
            (E, "https://github.com/qompassai/blaze-ts.nvim"),
            (E, "https://github.com/qompassai/blaze.nvim"),
            (E, "https://github.com/qompassai/PathFinders"),
            (E, "https://github.com/qompassai/qluv"),
            (E, "https://github.com/qompassai/tuxtype"),
            (E, "https://github.com/qompassai/unreal"),
            (S, "https://github.com/qompassai/qompass-hold"),
            (S, "https://github.com/qompassai/qssl"),
            (S, "https://github.com/qompassai/radar"),
            (S, "https://github.com/qompassai/redteam"),
            (S, "https://github.com/qompassai/tor"),
            (S, "https://github.com/qompassai/Azimuth"),
            (S, "https://github.com/qompassai/current"),
            (S, "https://github.com/qompassai/dotfiles"),
            (S, "https://github.com/qompassai/qonfig"),
            (S, "https://github.com/qompassai/qudaz"),
            (S, "https://github.com/qompassai/qxet"),
            (S, "https://github.com/qompassai/rose"),
            (S, "https://github.com/qompassai/beacon"),
            (S, "https://github.com/qompassai/debian"),
            (S, "https://github.com/qompassai/network"),
            (S, "https://github.com/qompassai/NUR"),
            (S, "https://github.com/qompassai/qjp"),
            (W, "https://github.com/qompassai/vongola"),
            (W, "https://github.com/qompassai/bunker"),
        ];
        for (cardinal, count) in [(N, 2), (E, 6), (S, 17), (W, 2)] {
            let got: Vec<&str> = solutions_of(cardinal).take(count).map(|s| s.href).collect();
            let want: Vec<&str> = expected.iter().filter(|(c, _)| *c == cardinal).map(|(_, h)| *h).collect();
            assert_eq!(got, want, "{cardinal}");
        }
    }

    #[test]
    fn the_completed_membership_counts_and_links_are_sound() {
        let counts: Vec<usize> = (0..4).map(|c| solutions_of(c).count()).collect();
        assert_eq!(counts, vec![2, 9, 28, 19]);
        for (i, s) in SOLUTIONS.iter().enumerate() {
            assert!(s.cardinal < CARDINALS.len(), "{}", s.name);
            assert!(
                s.href.starts_with("https://github.com/qompassai/")
                    || s.href.starts_with("https://luarocks.org/modules/phaedrusflow/")
                    || s.href == format!("/solutions/{}", s.slug),
                "{}",
                s.name
            );
            assert!(SOLUTIONS.iter().skip(i + 1).all(|o| o.href != s.href && o.name != s.name), "{}", s.name);
        }
    }

    #[test]
    fn every_slug_is_unique_lowercase_hyphenated_and_resolves() {
        for (i, s) in SOLUTIONS.iter().enumerate() {
            assert!(!s.slug.is_empty() && !s.slug.starts_with('-') && !s.slug.ends_with('-'), "{}", s.name);
            assert!(s.slug.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'), "{}", s.slug);
            assert!(SOLUTIONS.iter().skip(i + 1).all(|o| o.slug != s.slug), "{}", s.slug);
            assert_eq!(solution_page(s.slug).map(|p| p.name), Some(s.name), "{}", s.slug);
        }
        for (name, slug) in [
            ("Blaze.nvim", "blaze-nvim"),
            ("Blaze.nvim (LuaRocks)", "blaze-nvim-luarocks"),
            ("Phlow MCP Server", "phlow-mcp-server"),
            ("Blaze-TS.nvim", "blaze-ts-nvim"),
            ("Rose.nvim", "rose-nvim"),
        ] {
            assert_eq!(SOLUTIONS.iter().find(|s| s.name == name).map(|s| s.slug), Some(slug), "{name}");
        }
    }

    #[test]
    fn a_slug_off_the_table_resolves_to_nothing() {
        for slug in ["", "Diver", "blaze.nvim", "../diver", "diver/", "diver ", "phlow", "rose%2Dnvim", "nur\0"] {
            assert!(solution_page(slug).is_none(), "{slug:?}");
        }
    }

    #[test]
    fn github_solutions_carry_their_published_versions() {
        // The MCP servers carry their MCP Registry listing versions
        // (first read at the roster refresh of 2026-11-23; re-read
        // against the live Registry on 2026-12-01). Two exceptions:
        // seahawk's listing follows its crate line (1.3.1), which
        // has no matching GitHub release — re-verified 2026-12-01:
        // the v1.3.1 tag exists but no v1.3.1 release does, and the
        // card's version link points at a release — so its card
        // carries the latest release line (1.0.3) and its server
        // page states the listing version. buccaneer has no
        // Registry listing at all, so its card carries its release
        // line (0.1.0). Every other GitHub
        // solution carries the v1.00 release of 2026-10-15 — except
        // the archived rose.nvim, which carries none.
        let registry_versions: [(&str, &str); 18] = [
            ("bloch", "1.0.4"),
            ("bosun", "0.1.3"),
            ("broadside", "1.0.0"),
            ("buccaneer", "0.1.0"),
            ("cartone", "0.1.0"),
            ("eigenstyle", "1.0.4"),
            ("fathom", "1.0.0"),
            ("lumen", "2.1.1"),
            ("lupin", "1.1.1"),
            ("meister", "0.6.1"),
            ("periscope", "1.1.1"),
            ("phaedrus", "1.0.0"),
            ("phlow-mcp-server", "1.1.2"),
            ("seahawk", "1.0.3"),
            ("slipway", "1.1.1"),
            ("tackle", "0.4.1"),
            ("theodolite", "1.1.0"),
            ("vongola", "1.1.1"),
        ];
        for s in SOLUTIONS.iter().filter(|s| s.href.starts_with(GITHUB)) {
            if s.slug == "rose-nvim" {
                assert_eq!(s.version, None);
                assert_eq!(s.version_href(), None);
            } else if s.class == Class::Mcp {
                let want = registry_versions.iter().find(|(slug, _)| *slug == s.slug).map(|(_, v)| *v);
                assert_eq!(s.version, want, "{}", s.name);
            } else {
                assert_eq!(s.version, Some("1.00"), "{}", s.name);
            }
        }
        let release = |slug| solution_page(slug).and_then(Solution::version_href);
        assert_eq!(release("qssl").as_deref(), Some("https://github.com/qompassai/qssl/releases/tag/v1.00"));
        assert_eq!(release("diver").as_deref(), Some("https://github.com/qompassai/Diver/releases/tag/v1.00"));
        assert_eq!(release("lumen").as_deref(), Some("https://github.com/qompassai/lumen/releases/tag/v2.1.1"));
        // The fragment on the href is not part of the repository.
        assert_eq!(
            release("phlow-mcp-server").as_deref(),
            Some("https://github.com/qompassai/phlow/releases/tag/v1.1.2")
        );
    }

    #[test]
    fn luarocks_solutions_carry_their_published_versions_never_1_00() {
        let rocks: Vec<(&str, Option<&str>, Option<String>)> = SOLUTIONS
            .iter()
            .filter(|s| s.href.starts_with("https://luarocks.org/"))
            .map(|s| (s.slug, s.version, s.version_href()))
            .collect();
        assert_eq!(rocks.len(), 12);
        for (slug, version, href) in &rocks {
            let want = if *slug == "blaze-nvim-luarocks" { "1.0-1" } else { "0.1.0-1" };
            assert_eq!(*version, Some(want), "{slug}");
            assert_eq!(href.as_deref(), solution_page(slug).map(|s| s.href), "{slug}");
        }
    }

    #[test]
    fn every_solution_carries_a_mark_that_exists() {
        assert_eq!(SOLUTIONS.iter().filter(|s| s.mark().is_some()).count(), SOLUTIONS.len());
        for mark in SOLUTIONS.iter().filter_map(Solution::mark) {
            let path = format!("{}/public{mark}", env!("CARGO_MANIFEST_DIR"));
            assert!(std::path::Path::new(&path).is_file(), "{path}");
        }
    }

    #[test]
    fn the_classes_divide_the_fleet() {
        let count = |class| SOLUTIONS.iter().filter(|s| s.class == class).count();
        assert_eq!(count(Class::App), 28);
        assert_eq!(count(Class::Mcp), 18);
        assert_eq!(count(Class::Package), 12);
        // Every package is a LuaRocks module; every MCP server lives on GitHub.
        assert!(SOLUTIONS
            .iter()
            .filter(|s| s.class == Class::Package)
            .all(|s| s.href.starts_with("https://luarocks.org/")));
        assert!(SOLUTIONS
            .iter()
            .filter(|s| s.class == Class::Mcp)
            .all(|s| s.href.starts_with("https://github.com/qompassai/")));
    }

    #[test]
    fn the_mcp_table_is_alphabetical_unique_and_in_vocabulary() {
        assert_eq!(MCP_SERVERS.len(), 27);
        let vocab = ["Commissioned", "Design stage", "External", "In development", "Legacy", "Live", "Published"];
        for (i, s) in MCP_SERVERS.iter().enumerate() {
            assert!(vocab.contains(&s.status), "{}: {}", s.name, s.status);
            assert!(!s.role.is_empty() && !s.detail.is_empty(), "{}", s.name);
            if let Some(href) = s.href {
                assert!(href.starts_with("https://github.com/qompassai/"), "{}: {href}", s.name);
            }
            if let Some(registry) = s.registry {
                assert!(registry.starts_with("https://registry.modelcontextprotocol.io/"), "{}: {registry}", s.name);
                assert_eq!(s.status, "Published", "{}", s.name);
            }
            if i > 0 {
                assert!(MCP_SERVERS[i - 1].name < s.name, "{}", s.name);
            }
        }
    }

    #[test]
    fn mcp_display_names_capitalize_every_word() {
        assert_eq!(mcp_display_name("fathom"), "Fathom");
        assert_eq!(mcp_display_name("ghidra bridge"), "Ghidra Bridge");
        assert_eq!(mcp_display_name("vongola"), "Vongola");
    }

    #[test]
    fn the_mcp_table_marks_the_registry_seventeen_published() {
        for name in ["bloch", "bosun", "broadside", "cartone", "eigenstyle", "fathom", "lumen", "lupin", "meister", "periscope", "phaedrus", "phlow", "seahawk", "slipway", "tackle", "theodolite", "vongola"] {
            let s = MCP_SERVERS.iter().find(|s| s.name == name).expect(name);
            assert_eq!(s.status, "Published", "{name}");
            assert!(s.href.is_some(), "{name}");
            assert!(s.registry.is_some(), "{name}");
        }
    }

    #[test]
    fn mcp_solutions_link_their_crate_and_registry_listing() {
        // The estate's crates, verified against crates.io on
        // 2026-11-24 (owner PhaedrusFlow, latest version on the
        // released line); lupin and periscope were corrected on
        // 2026-12-01 — they publish as lupin-mcp and periscope-mcp;
        // bosun and buccaneer were added on 2026-12-01, owner-
        // verified the same day. fathom publishes no estate crate
        // — the crates.io names are other publishers' — so it
        // carries no crates link, never a stranger's.
        let crates: [(&str, Option<&str>); 18] = [
            ("bloch", Some("blochs")),
            ("bosun", Some("bosun")),
            ("broadside", Some("broadside-mcp")),
            ("buccaneer", Some("buccaneer")),
            ("cartone", Some("cartone")),
            ("eigenstyle", Some("eigenstyle")),
            ("fathom", None),
            ("lumen", Some("lumen-mcp")),
            ("lupin", Some("lupin-mcp")),
            ("meister", Some("meister")),
            ("periscope", Some("periscope-mcp")),
            ("phaedrus", Some("phaedrus")),
            ("phlow-mcp-server", Some("phlow-mcp")),
            ("seahawk", Some("seahawk")),
            ("slipway", Some("slipway-mcp")),
            ("tackle", Some("tackle-mcp")),
            ("theodolite", Some("theodolite")),
            ("vongola", Some("vongola-mcp")),
        ];
        for s in SOLUTIONS.iter().filter(|s| s.class == Class::Mcp) {
            let want = crates.iter().find(|(slug, _)| *slug == s.slug).and_then(|(_, c)| *c);
            assert_eq!(s.crate_name(), want, "{}", s.name);
            assert_eq!(
                s.crate_href(),
                want.map(|name| format!("https://crates.io/crates/{name}")),
                "{}",
                s.name
            );
            // Every Registry-published server links its listing.
            // buccaneer is the one MCP solution with no listing to
            // link — its card runs ahead of a listing (Owner
            // ruling, 2026-12-01) — so it alone carries none.
            if s.slug == "buccaneer" {
                assert!(s.registry_href().is_none(), "{}", s.name);
            } else {
                assert!(s.registry_href().is_some(), "{}", s.name);
            }
        }
        // Nothing off the MCP class borrows a listing or a crate.
        for s in SOLUTIONS.iter().filter(|s| s.class != Class::Mcp) {
            assert_eq!(s.crate_name(), None, "{}", s.name);
            assert_eq!(s.registry_href(), None, "{}", s.name);
        }
    }

    #[test]
    fn the_cardinal_names_carry_the_remap_meanings() {
        assert_eq!(
            CARDINALS.iter().map(|c| c.name).collect::<Vec<_>>(),
            ["Flagship", "Education", "Platform", "MCP"]
        );
        // West is MCP entire: every West solution is an MCP-class
        // server or a server-bearing app (Bunker).
        let west: Vec<&str> = solutions_of(W).map(|s| s.slug).collect();
        assert_eq!(
            west,
            [
                "vongola",
                "bunker",
                "eigenstyle",
                "fathom",
                "lumen",
                "phlow-mcp-server",
                "bloch",
                "broadside",
                "cartone",
                "lupin",
                "meister",
                "periscope",
                "phaedrus",
                "seahawk",
                "slipway",
                "tackle",
                "theodolite",
                "bosun",
                "buccaneer"
            ]
        );
    }
}
