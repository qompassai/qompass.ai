//! Batch 9 concept diagrams — the second `/standards` tranche.
//!
//! One diagram per discipline chapter added 2026-12-07 (Skills,
//! Agent Cards, Models, Adapters, Memory, Authorization Gates),
//! rendered inside the chapter body. Owned ids are listed in
//! `IDS`; the registry in `diagrams.rs` delegates here.
//! Follow the authoring contract in that module's header: `gfx-*`
//! classes only, text at 10.5px or larger at viewBox scale, motion
//! only via the stylesheet's reduced-motion-gated classes, and
//! every figure must still read perfectly as a static diagram.
//!
//! Each diagram teaches its chapter's own model, traced from the
//! doctrine the chapter carries — never decoration. Skills draws
//! the graduation path and the three-layer tool gate; Agent Cards
//! the card ↔ server.json join invariant; Models the fail-closed
//! intake gate; Adapters the provenance chain and the identity
//! bar; Memory the promote path through the lane wall; Gates the
//! one pure `decide()` function and what its block carries.

use leptos::prelude::*;

/// The diagram ids this module owns.
pub const IDS: &[&str] = &[
    "standards-skills",
    "standards-agent-cards",
    "standards-models",
    "standards-adapters",
    "standards-memory",
    "standards-gates",
];

/// The bare `<svg>` for one of this module's ids, or `None`.
pub fn diagram(id: &'static str) -> Option<AnyView> {
    match id {
        "standards-skills" => Some(skills()),
        "standards-agent-cards" => Some(agent_cards()),
        "standards-models" => Some(models()),
        "standards-adapters" => Some(adapters()),
        "standards-memory" => Some(memory()),
        "standards-gates" => Some(gates()),
        _ => None,
    }
}

/// The diagram for one Standards chapter, by guide slug, or `None`.
pub fn for_slug(slug: &str) -> Option<AnyView> {
    match slug {
        "skills" => Some(skills()),
        "agent-cards" => Some(agent_cards()),
        "models" => Some(models()),
        "adapters" => Some(adapters()),
        "memory" => Some(memory()),
        "gates" => Some(gates()),
        _ => None,
    }
}

/// The caption for one Standards chapter's diagram, or "" when none.
pub fn caption(slug: &str) -> &'static str {
    match slug {
        "skills" => {
            "Skill first: a capability starts as a trigger-scoped skill, loads through \
             the CAN / SHOULD / ALLOWED gate, and graduates to a server only on \
             demonstrated need — carrying its outcome evidence with it."
        }
        "agent-cards" => {
            "The card is the manifest: authored from the server's own repo, valid \
             against the A2A standard, and held to the card ↔ server.json join \
             invariant by a test in every fleet repo."
        }
        "models" => {
            "No load before the gate: static analysis only, PASS loads, SUSPICIOUS \
             and FAIL block, quarantine is by move — and every exception is an \
             adjudication recorded per hash."
        }
        "adapters" => {
            "Provenance before use: a frozen dataset and a pinned trainer feed the \
             identity gate, and the estate-lora/1 record is issued or withheld on \
             the gate's numbers alone."
        }
        "memory" => {
            "Fleet memory under lane law: a candidate is born labelled, its proposal \
             is hash-bound, and promotion crosses the lane wall only through \
             memory_promote — never by hand-copy."
        }
        "gates" => {
            "One pure function decides: decide() reads policy, log, and action — no \
             model, no clock — and a block carries every failure plus the remedies \
             that could clear it."
        }
        _ => "",
    }
}

/// The skills diagram.
///
/// A new capability on the left starts as a skill; the hot middle
/// panel is the skill itself — trigger-scoped loading as a
/// three-layer gate (CAN / SHOULD / ALLOWED) and the evidence
/// block; the right panel is graduation to a server, gated on
/// demonstrated need. Below, the outcome log; the badge carries
/// the trigger law.
fn skills() -> AnyView {
    view! {
        <svg
            class="gfx"
            viewBox="0 0 760 356"
            role="img"
            aria-label="Diagram: a new capability starts as a skill — a SKILL.md core with references, loaded by trigger through a three-layer gate: deterministic config decides what CAN load, the triggered skill decides what SHOULD, and the authorization gate decides what is ALLOWED. The skill carries an evidence block of verification strength, supporting families, and maturity. Only demonstrated need — state, a decide-class gate, a daemon, or multi-client reach — graduates it to an MCP server. Every use is recorded in the outcome log and ranked by verified outcomes."
        >
            <text class="gfx-head" x="380" y="26" text-anchor="middle">
                "SKILL FIRST — SERVER ON EVIDENCE"
            </text>
            <rect class="gfx-panel" x="8" y="48" width="180" height="176" rx="6" />
            <text class="gfx-head" x="98" y="74" text-anchor="middle">
                "A NEW CAPABILITY"
            </text>
            <text class="gfx-text" x="98" y="102" text-anchor="middle">
                "starts as a skill"
            </text>
            <text class="gfx-text" x="98" y="126" text-anchor="middle">
                "SKILL.md core"
            </text>
            <text class="gfx-text" x="98" y="150" text-anchor="middle">
                "references/ for depth"
            </text>
            <text class="gfx-note" x="98" y="182" text-anchor="middle">
                "thin capabilities are"
            </text>
            <text class="gfx-note" x="98" y="200" text-anchor="middle">
                "playbooks, not servers"
            </text>
            <rect class="gfx-hot" x="236" y="48" width="288" height="176" rx="6" />
            <text class="gfx-head" x="380" y="74" text-anchor="middle">
                "THE SKILL, LOADED BY TRIGGER"
            </text>
            <rect class="gfx-chip" x="252" y="86" width="256" height="38" rx="4" />
            <text class="gfx-text" x="264" y="103">
                "CAN — config"
            </text>
            <text class="gfx-note" x="264" y="118">
                "what may load in this session"
            </text>
            <rect class="gfx-chip" x="252" y="132" width="256" height="38" rx="4" />
            <text class="gfx-text" x="264" y="149">
                "SHOULD — the skill"
            </text>
            <text class="gfx-note" x="264" y="164">
                "what the trigger calls for"
            </text>
            <rect class="gfx-chip" x="252" y="178" width="256" height="38" rx="4" />
            <text class="gfx-text" x="264" y="195">
                "ALLOWED — the gate"
            </text>
            <text class="gfx-note" x="264" y="210">
                "permission is decided, not matched"
            </text>
            <rect class="gfx-panel" x="572" y="48" width="180" height="176" rx="6" />
            <text class="gfx-head" x="662" y="74" text-anchor="middle">
                "GRADUATION"
            </text>
            <text class="gfx-text" x="662" y="102" text-anchor="middle">
                "an MCP server — only on"
            </text>
            <text class="gfx-text" x="662" y="126" text-anchor="middle">
                "demonstrated need:"
            </text>
            <text class="gfx-text" x="662" y="150" text-anchor="middle">
                "state · a decide() gate"
            </text>
            <text class="gfx-note" x="662" y="182" text-anchor="middle">
                "a daemon · multi-client"
            </text>
            <text class="gfx-note" x="662" y="200" text-anchor="middle">
                "or registry reach"
            </text>
            <line class="gfx-arrow" x1="196" y1="110" x2="228" y2="110" />
            <circle class="gfx-pulse" cx="202" cy="110" r="3.5" />
            <text class="gfx-note" x="212" y="96" text-anchor="middle">
                "trigger"
            </text>
            <line class="gfx-arrow" x1="532" y1="110" x2="564" y2="110" />
            <circle class="gfx-pulse" cx="538" cy="110" r="3.5" />
            <text class="gfx-note" x="548" y="96" text-anchor="middle">
                "evidence"
            </text>
            <rect class="gfx-chip" x="180" y="244" width="400" height="26" rx="4" />
            <text class="gfx-text" x="380" y="261" text-anchor="middle">
                "OUTCOME LOG — RANKED BY VERIFIED OUTCOMES"
            </text>
            <rect class="gfx-badge" x="110" y="286" width="540" height="28" rx="6" />
            <text class="gfx-badge-text" x="380" y="305" text-anchor="middle">
                "TRIGGER MATCHING IS NEVER THE ONLY GATE"
            </text>
            <text class="gfx-note" x="380" y="334" text-anchor="middle">
                "Evidence is labelled by verification strength — self-reported work is"
            </text>
            <text class="gfx-note" x="380" y="352" text-anchor="middle">
                "bookkeeping; rated weight comes only from a reviewer or a gate."
            </text>
        </svg>
    }
    .into_any()
}

/// The agent-cards diagram.
///
/// The server's own repo on the left is the truth; the hot middle
/// panel is the card, declaring the fleet binding and the real
/// tool groups; the right panel is server.json, joined to the
/// card by the invariant the fleet holds by test. Below,
/// validation in three parts; the badge carries the truth law.
fn agent_cards() -> AnyView {
    view! {
        <svg
            class="gfx"
            viewBox="0 0 760 356"
            role="img"
            aria-label="Diagram: an Agent Card is authored from the server's own repo — its README, manifest, and live tool surface. The card declares exactly one interface under the fleet's custom MCP binding, its real tool groups as skills, and the server's version of record. Card and server.json form a provisioning pair joined by an invariant — name, version, and registry name agree exactly — asserted by a test in every fleet repo. Validation is the official schema, a deliberately broken positive control that must come back invalid, and a structural check."
        >
            <text class="gfx-head" x="380" y="26" text-anchor="middle">
                "THE CARD IS THE MANIFEST — HELD TRUE BY TEST"
            </text>
            <rect class="gfx-panel" x="8" y="48" width="180" height="176" rx="6" />
            <text class="gfx-head" x="98" y="74" text-anchor="middle">
                "THE SERVER'S REPO"
            </text>
            <text class="gfx-text" x="98" y="102" text-anchor="middle">
                "README · manifest"
            </text>
            <text class="gfx-text" x="98" y="126" text-anchor="middle">
                "live tool surface"
            </text>
            <text class="gfx-text" x="98" y="150" text-anchor="middle">
                "version of record"
            </text>
            <text class="gfx-note" x="98" y="182" text-anchor="middle">
                "truth is gathered from"
            </text>
            <text class="gfx-note" x="98" y="200" text-anchor="middle">
                "the server itself"
            </text>
            <rect class="gfx-hot" x="236" y="48" width="288" height="176" rx="6" />
            <text class="gfx-head" x="380" y="74" text-anchor="middle">
                "agent-card.json"
            </text>
            <rect class="gfx-chip" x="252" y="86" width="256" height="38" rx="4" />
            <text class="gfx-text" x="264" y="103">
                "supportedInterfaces"
            </text>
            <text class="gfx-note" x="264" y="118">
                "one entry — the fleet MCP binding"
            </text>
            <rect class="gfx-chip" x="252" y="132" width="256" height="38" rx="4" />
            <text class="gfx-text" x="264" y="149">
                "skills[]"
            </text>
            <text class="gfx-note" x="264" y="164">
                "the real tool groups, no more"
            </text>
            <rect class="gfx-chip" x="252" y="178" width="256" height="38" rx="4" />
            <text class="gfx-text" x="264" y="195">
                "capabilities"
            </text>
            <text class="gfx-note" x="264" y="210">
                "booleans describe the MCP reality"
            </text>
            <rect class="gfx-panel" x="572" y="48" width="180" height="176" rx="6" />
            <text class="gfx-head" x="662" y="74" text-anchor="middle">
                "server.json"
            </text>
            <text class="gfx-text" x="662" y="102" text-anchor="middle">
                "title == card name"
            </text>
            <text class="gfx-text" x="662" y="126" text-anchor="middle">
                "version == card version"
            </text>
            <text class="gfx-text" x="662" y="150" text-anchor="middle">
                "name == registryName"
            </text>
            <text class="gfx-note" x="662" y="182" text-anchor="middle">
                "the join invariant —"
            </text>
            <text class="gfx-note" x="662" y="200" text-anchor="middle">
                "asserted by test"
            </text>
            <line class="gfx-arrow" x1="196" y1="110" x2="228" y2="110" />
            <circle class="gfx-pulse" cx="202" cy="110" r="3.5" />
            <text class="gfx-note" x="212" y="96" text-anchor="middle">
                "authored"
            </text>
            <line class="gfx-arrow" x1="532" y1="110" x2="564" y2="110" />
            <circle class="gfx-pulse" cx="538" cy="110" r="3.5" />
            <text class="gfx-note" x="548" y="96" text-anchor="middle">
                "joined"
            </text>
            <rect class="gfx-chip" x="155" y="244" width="450" height="26" rx="4" />
            <text class="gfx-text" x="380" y="261" text-anchor="middle">
                "VALIDATION — SCHEMA · POSITIVE CONTROL · STRUCTURE"
            </text>
            <rect class="gfx-badge" x="85" y="286" width="590" height="28" rx="6" />
            <text class="gfx-badge-text" x="380" y="305" text-anchor="middle">
                "A CARD THAT CONTRADICTS ITS SERVER IS WORSE THAN NO CARD"
            </text>
            <text class="gfx-note" x="380" y="334" text-anchor="middle">
                "The proto is normative; the JSON schema is necessary, not sufficient —"
            </text>
            <text class="gfx-note" x="380" y="352" text-anchor="middle">
                "a validator that passes the broken control proves nothing."
            </text>
        </svg>
    }
    .into_any()
}

/// The models diagram.
///
/// An artefact arriving on the left; the hot middle panel is the
/// gate itself — static analysis, never a load — with its three
/// verdicts; the right panel is quarantine by move and the cure
/// path. Below, the adjudication chip; the badge carries the
/// fail-closed law.
fn models() -> AnyView {
    view! {
        <svg
            class="gfx"
            viewBox="0 0 760 356"
            role="img"
            aria-label="Diagram: every model artefact passes the intake gate before first load, serving, or agent use. The gate is stdlib-only static analysis — pickle streams are parsed, never executed; nothing is unpickled or loaded. PASS loads; SUSPICIOUS and FAIL both block. A blocked artefact is quarantined by move, never deleted on scan authority; the cure is sanitize or re-pull, then rescan. GGUF artefacts defer to the pinned gguf-radar. Exceptions exist only as adjudications recorded per sha256 in the gate record."
        >
            <text class="gfx-head" x="380" y="26" text-anchor="middle">
                "NO LOAD BEFORE THE GATE"
            </text>
            <rect class="gfx-panel" x="8" y="48" width="180" height="176" rx="6" />
            <text class="gfx-head" x="98" y="74" text-anchor="middle">
                "AN ARTEFACT ARRIVES"
            </text>
            <text class="gfx-text" x="98" y="102" text-anchor="middle">
                "safetensors · ONNX"
            </text>
            <text class="gfx-text" x="98" y="126" text-anchor="middle">
                "pickle · PyTorch zip"
            </text>
            <text class="gfx-text" x="98" y="150" text-anchor="middle">
                "GGUF — defers to radar"
            </text>
            <text class="gfx-note" x="98" y="182" text-anchor="middle">
                "an Ollama pull is"
            </text>
            <text class="gfx-note" x="98" y="200" text-anchor="middle">
                "an intake too"
            </text>
            <rect class="gfx-hot" x="236" y="48" width="288" height="176" rx="6" />
            <text class="gfx-head" x="380" y="74" text-anchor="middle">
                "model_gate"
            </text>
            <rect class="gfx-chip" x="252" y="86" width="256" height="38" rx="4" />
            <text class="gfx-text" x="264" y="103">
                "STATIC ANALYSIS"
            </text>
            <text class="gfx-note" x="264" y="118">
                "parsed, never unpickled or loaded"
            </text>
            <rect class="gfx-chip" x="252" y="132" width="256" height="38" rx="4" />
            <text class="gfx-text" x="264" y="149">
                "PASS"
            </text>
            <text class="gfx-note" x="264" y="164">
                "loads, serves, is used"
            </text>
            <rect class="gfx-chip" x="252" y="178" width="256" height="38" rx="4" />
            <text class="gfx-text" x="264" y="195">
                "SUSPICIOUS · FAIL"
            </text>
            <text class="gfx-note" x="264" y="210">
                "both block — the gate is fail-closed"
            </text>
            <rect class="gfx-panel" x="572" y="48" width="180" height="176" rx="6" />
            <text class="gfx-head" x="662" y="74" text-anchor="middle">
                "QUARANTINE"
            </text>
            <text class="gfx-text" x="662" y="102" text-anchor="middle">
                "by MOVE, never deleted"
            </text>
            <text class="gfx-text" x="662" y="126" text-anchor="middle">
                "on scan authority"
            </text>
            <text class="gfx-text" x="662" y="150" text-anchor="middle">
                "cure: sanitize or re-pull"
            </text>
            <text class="gfx-note" x="662" y="182" text-anchor="middle">
                "then rescan — the gate"
            </text>
            <text class="gfx-note" x="662" y="200" text-anchor="middle">
                "decides again"
            </text>
            <line class="gfx-arrow" x1="196" y1="110" x2="228" y2="110" />
            <circle class="gfx-pulse" cx="202" cy="110" r="3.5" />
            <text class="gfx-note" x="212" y="96" text-anchor="middle">
                "intake"
            </text>
            <line class="gfx-arrow" x1="532" y1="110" x2="564" y2="110" />
            <circle class="gfx-pulse" cx="538" cy="110" r="3.5" />
            <text class="gfx-note" x="548" y="96" text-anchor="middle">
                "verdict"
            </text>
            <rect class="gfx-chip" x="155" y="244" width="450" height="26" rx="4" />
            <text class="gfx-text" x="380" y="261" text-anchor="middle">
                "EXCEPTIONS ARE ADJUDICATIONS — PER SHA256, ON RECORD"
            </text>
            <rect class="gfx-badge" x="110" y="286" width="540" height="28" rx="6" />
            <text class="gfx-badge-text" x="380" y="305" text-anchor="middle">
                "SUSPICIOUS BLOCKS — THE GATE IS FAIL-CLOSED"
            </text>
            <text class="gfx-note" x="380" y="334" text-anchor="middle">
                "The standing control set is both fixture families plus the GGUF"
            </text>
            <text class="gfx-note" x="380" y="352" text-anchor="middle">
                "deferral controls — a gate change that skips them is UNVERIFIED."
            </text>
        </svg>
    }
    .into_any()
}

/// The adapters diagram.
///
/// The frozen dataset on the left; clean-room training as the
/// hot middle panel; the identity gate on the right, holding its
/// pre-registered bar. Below, the provenance record's issuance
/// rule; the badge carries the tournament's honest verdict.
fn adapters() -> AnyView {
    view! {
        <svg
            class="gfx"
            viewBox="0 0 760 356"
            role="img"
            aria-label="Diagram: an adapter build starts from a frozen dataset — every file hash-verified against its pin, the manifest itself hashed. Clean-room training runs a trainer pinned by commit, import-tested before launch, with every deviation recorded with its evidence. The checkpoint then faces the identity gate: a pre-registered separation bar — worst same-identity distance must beat best cross-identity distance, and planted cross pairs must be rejected. The estate-lora/1 provenance record is issued or withheld on those numbers alone; in December 2026 the bar failed every contender put to it, and it stands."
        >
            <text class="gfx-head" x="380" y="26" text-anchor="middle">
                "PROVENANCE BEFORE USE — IDENTITY BY MEASUREMENT"
            </text>
            <rect class="gfx-panel" x="8" y="48" width="180" height="176" rx="6" />
            <text class="gfx-head" x="98" y="74" text-anchor="middle">
                "FROZEN DATASET"
            </text>
            <text class="gfx-text" x="98" y="102" text-anchor="middle">
                "hash manifest"
            </text>
            <text class="gfx-text" x="98" y="126" text-anchor="middle">
                "canon pins verified"
            </text>
            <text class="gfx-text" x="98" y="150" text-anchor="middle">
                "at copy time"
            </text>
            <text class="gfx-note" x="98" y="182" text-anchor="middle">
                "a cure re-freezes — the"
            </text>
            <text class="gfx-note" x="98" y="200" text-anchor="middle">
                "old hash stays legible"
            </text>
            <rect class="gfx-hot" x="236" y="48" width="288" height="176" rx="6" />
            <text class="gfx-head" x="380" y="74" text-anchor="middle">
                "CLEAN-ROOM TRAINING"
            </text>
            <rect class="gfx-chip" x="252" y="86" width="256" height="38" rx="4" />
            <text class="gfx-text" x="264" y="103">
                "TRAINER PINNED"
            </text>
            <text class="gfx-note" x="264" y="118">
                "exact commit · import-tested first"
            </text>
            <rect class="gfx-chip" x="252" y="132" width="256" height="38" rx="4" />
            <text class="gfx-text" x="264" y="149">
                "CONFIG IN THE RECORD"
            </text>
            <text class="gfx-note" x="264" y="164">
                "rank · schedule · steps · seed"
            </text>
            <rect class="gfx-chip" x="252" y="178" width="256" height="38" rx="4" />
            <text class="gfx-text" x="264" y="195">
                "DEVIATIONS NAMED"
            </text>
            <text class="gfx-note" x="264" y="210">
                "with evidence, at the point taken"
            </text>
            <rect class="gfx-panel" x="572" y="48" width="180" height="176" rx="6" />
            <text class="gfx-head" x="662" y="74" text-anchor="middle">
                "THE IDENTITY GATE"
            </text>
            <text class="gfx-text" x="662" y="102" text-anchor="middle">
                "pre-registered bar:"
            </text>
            <text class="gfx-text" x="662" y="126" text-anchor="middle">
                "max(same) < min(cross)"
            </text>
            <text class="gfx-text" x="662" y="150" text-anchor="middle">
                "planted pairs rejected"
            </text>
            <text class="gfx-note" x="662" y="182" text-anchor="middle">
                "judged on held-out"
            </text>
            <text class="gfx-note" x="662" y="200" text-anchor="middle">
                "identities, never trained on"
            </text>
            <line class="gfx-arrow" x1="196" y1="110" x2="228" y2="110" />
            <circle class="gfx-pulse" cx="202" cy="110" r="3.5" />
            <text class="gfx-note" x="212" y="96" text-anchor="middle">
                "trains"
            </text>
            <line class="gfx-arrow" x1="532" y1="110" x2="564" y2="110" />
            <circle class="gfx-pulse" cx="538" cy="110" r="3.5" />
            <text class="gfx-note" x="548" y="96" text-anchor="middle">
                "checkpoint"
            </text>
            <rect class="gfx-chip" x="130" y="244" width="500" height="26" rx="4" />
            <text class="gfx-text" x="380" y="261" text-anchor="middle">
                "estate-lora/1 — ISSUED OR WITHHELD ON THE NUMBERS ALONE"
            </text>
            <rect class="gfx-badge" x="110" y="286" width="540" height="28" rx="6" />
            <text class="gfx-badge-text" x="380" y="305" text-anchor="middle">
                "THE BAR FAILED EVERY CONTENDER — AND STANDS"
            </text>
            <text class="gfx-note" x="380" y="334" text-anchor="middle">
                "No universal threshold is proposed where the measured ranges overlap —"
            </text>
            <text class="gfx-note" x="380" y="352" text-anchor="middle">
                "thresholds are calibrated per production enrolment instead."
            </text>
        </svg>
    }
    .into_any()
}

/// The memory diagram.
///
/// A candidate on the left, born labelled; the hot middle panel
/// is `memory_promote` — hash verification, the lane wall, the
/// attestation; the target repo on the right. Below, the named
/// refusals; the badge carries the hand-copy law.
fn memory() -> AnyView {
    view! {
        <svg
            class="gfx"
            viewBox="0 0 760 356"
            role="img"
            aria-label="Diagram: a memory candidate is born with its metadata — origin lane, content label from the closed set, and evidence. memory_propose returns a content hash binding the proposal; memory_promote verifies that hash, applies the lane wall — sharing is governed by content label, not origin — and records a signed attestation in the target file. Unlabelled candidates, hash mismatches, and wall crossings refuse by name. Nothing is promoted by hand-copying: that would bypass hash, wall, and attestation in one move."
        >
            <text class="gfx-head" x="380" y="26" text-anchor="middle">
                "BIRTH METADATA FROM BIRTH — THE LANE WALL HOLDS"
            </text>
            <rect class="gfx-panel" x="8" y="48" width="180" height="176" rx="6" />
            <text class="gfx-head" x="98" y="74" text-anchor="middle">
                "A CANDIDATE"
            </text>
            <text class="gfx-text" x="98" y="102" text-anchor="middle">
                "origin_lane"
            </text>
            <text class="gfx-text" x="98" y="126" text-anchor="middle">
                "content_label"
            </text>
            <text class="gfx-text" x="98" y="150" text-anchor="middle">
                "evidence, from creation"
            </text>
            <text class="gfx-note" x="98" y="182" text-anchor="middle">
                "unlabelled candidates"
            </text>
            <text class="gfx-note" x="98" y="200" text-anchor="middle">
                "refuse by name"
            </text>
            <rect class="gfx-hot" x="236" y="48" width="288" height="176" rx="6" />
            <text class="gfx-head" x="380" y="74" text-anchor="middle">
                "memory_promote"
            </text>
            <rect class="gfx-chip" x="252" y="86" width="256" height="38" rx="4" />
            <text class="gfx-text" x="264" y="103">
                "HASH VERIFIED"
            </text>
            <text class="gfx-note" x="264" y="118">
                "content_sha256, bound at propose"
            </text>
            <rect class="gfx-chip" x="252" y="132" width="256" height="38" rx="4" />
            <text class="gfx-text" x="264" y="149">
                "THE LANE WALL"
            </text>
            <text class="gfx-note" x="264" y="164">
                "content label governs, not origin"
            </text>
            <rect class="gfx-chip" x="252" y="178" width="256" height="38" rx="4" />
            <text class="gfx-text" x="264" y="195">
                "ATTESTATION"
            </text>
            <text class="gfx-note" x="264" y="210">
                "who promoted, what was verified"
            </text>
            <rect class="gfx-panel" x="572" y="48" width="180" height="176" rx="6" />
            <text class="gfx-head" x="662" y="74" text-anchor="middle">
                "THE TARGET REPO"
            </text>
            <text class="gfx-text" x="662" y="102" text-anchor="middle">
                "memory lands with"
            </text>
            <text class="gfx-text" x="662" y="126" text-anchor="middle">
                "its attestation in"
            </text>
            <text class="gfx-text" x="662" y="150" text-anchor="middle">
                "the file itself"
            </text>
            <text class="gfx-note" x="662" y="182" text-anchor="middle">
                "cross-lane moves take"
            </text>
            <text class="gfx-note" x="662" y="200" text-anchor="middle">
                "the owner's tap"
            </text>
            <line class="gfx-arrow" x1="196" y1="110" x2="228" y2="110" />
            <circle class="gfx-pulse" cx="202" cy="110" r="3.5" />
            <text class="gfx-note" x="212" y="96" text-anchor="middle">
                "propose"
            </text>
            <line class="gfx-arrow" x1="532" y1="110" x2="564" y2="110" />
            <circle class="gfx-pulse" cx="538" cy="110" r="3.5" />
            <text class="gfx-note" x="548" y="96" text-anchor="middle">
                "promote"
            </text>
            <rect class="gfx-chip" x="155" y="244" width="450" height="26" rx="4" />
            <text class="gfx-text" x="380" y="261" text-anchor="middle">
                "REFUSALS ARE NAMED — UNLABELLED · HASH · WALL"
            </text>
            <rect class="gfx-badge" x="110" y="286" width="540" height="28" rx="6" />
            <text class="gfx-badge-text" x="380" y="305" text-anchor="middle">
                "PROMOTE ONLY THROUGH THE GATE — NEVER HAND-COPY"
            </text>
            <text class="gfx-note" x="380" y="334" text-anchor="middle">
                "A refusal is the gate working, not an obstacle to route around —"
            </text>
            <text class="gfx-note" x="380" y="352" text-anchor="middle">
                "read it by name, and record the ruling that answers it."
            </text>
        </svg>
    }
    .into_any()
}

/// The gates diagram.
///
/// A proposed action on the left with its inputs; `decide()` as
/// the hot middle panel — pure, fixed check order, every failure
/// reported; the two verdicts on the right, Allow above Block,
/// the block carrying its remedy plan. The badge carries the
/// finality law.
fn gates() -> AnyView {
    view! {
        <svg
            class="gfx"
            viewBox="0 0 760 356"
            role="img"
            aria-label="Diagram: before every tool call and every external message, one pure function — decide() — answers from the policy, the append-only event log, and the proposed action alone. No model is consulted, no clock is read. It checks in a fixed order — contract, audience, trust, effects, attention — and reports every failure, not the first. Allow carries the label the material bears and the effects to record. Block carries every failing check and a remedy plan: sanitize and retry, a single-use digest-bound approval, or isolation in a disposable trajectory. Approvals never clear effect failures and never change the label."
        >
            <text class="gfx-head" x="380" y="26" text-anchor="middle">
                "ONE PURE FUNCTION DECIDES"
            </text>
            <rect class="gfx-panel" x="8" y="48" width="180" height="176" rx="6" />
            <text class="gfx-head" x="98" y="74" text-anchor="middle">
                "A PROPOSED ACTION"
            </text>
            <text class="gfx-text" x="98" y="102" text-anchor="middle">
                "policy"
            </text>
            <text class="gfx-text" x="98" y="126" text-anchor="middle">
                "the event log"
            </text>
            <text class="gfx-text" x="98" y="150" text-anchor="middle">
                "the action itself"
            </text>
            <text class="gfx-note" x="98" y="182" text-anchor="middle">
                "nothing else is read —"
            </text>
            <text class="gfx-note" x="98" y="200" text-anchor="middle">
                "no model, no clock"
            </text>
            <rect class="gfx-hot" x="236" y="48" width="288" height="176" rx="6" />
            <text class="gfx-head" x="380" y="74" text-anchor="middle">
                "decide()"
            </text>
            <rect class="gfx-chip" x="252" y="86" width="256" height="38" rx="4" />
            <text class="gfx-text" x="264" y="103">
                "FIXED CHECK ORDER"
            </text>
            <text class="gfx-note" x="264" y="118">
                "contract → audience → trust"
            </text>
            <rect class="gfx-chip" x="252" y="132" width="256" height="38" rx="4" />
            <text class="gfx-text" x="264" y="149">
                "→ EFFECTS → ATTENTION"
            </text>
            <text class="gfx-note" x="264" y="164">
                "every failure reported, not the first"
            </text>
            <rect class="gfx-chip" x="252" y="178" width="256" height="38" rx="4" />
            <text class="gfx-text" x="264" y="195">
                "PURE AND REPLAYABLE"
            </text>
            <text class="gfx-note" x="264" y="210">
                "same inputs, same decision"
            </text>
            <rect class="gfx-panel" x="572" y="48" width="180" height="80" rx="6" />
            <text class="gfx-head" x="662" y="74" text-anchor="middle">
                "ALLOW"
            </text>
            <text class="gfx-text" x="662" y="100" text-anchor="middle">
                "label + effects"
            </text>
            <rect class="gfx-panel" x="572" y="144" width="180" height="80" rx="6" />
            <text class="gfx-head" x="662" y="170" text-anchor="middle">
                "BLOCK"
            </text>
            <text class="gfx-text" x="662" y="196" text-anchor="middle">
                "failures + remedies"
            </text>
            <line class="gfx-arrow" x1="196" y1="110" x2="228" y2="110" />
            <circle class="gfx-pulse" cx="202" cy="110" r="3.5" />
            <text class="gfx-note" x="212" y="96" text-anchor="middle">
                "proposed"
            </text>
            <line class="gfx-arrow" x1="532" y1="88" x2="564" y2="88" />
            <circle class="gfx-pulse" cx="538" cy="88" r="3.5" />
            <line class="gfx-arrow" x1="532" y1="184" x2="564" y2="184" />
            <circle class="gfx-pulse" cx="538" cy="184" r="3.5" />
            <rect class="gfx-chip" x="130" y="244" width="500" height="26" rx="4" />
            <text class="gfx-text" x="380" y="261" text-anchor="middle">
                "REMEDY PLAN — SANITIZE · APPROVE ONCE · ISOLATE"
            </text>
            <rect class="gfx-badge" x="110" y="286" width="540" height="28" rx="6" />
            <text class="gfx-badge-text" x="380" y="305" text-anchor="middle">
                "A DENY IS FINAL — NO OVERRIDE PARAMETER"
            </text>
            <text class="gfx-note" x="380" y="334" text-anchor="middle">
                "Approvals are single-use and digest-bound; they never clear effect"
            </text>
            <text class="gfx-note" x="380" y="352" text-anchor="middle">
                "failures, and they never change the label."
            </text>
        </svg>
    }
    .into_any()
}
