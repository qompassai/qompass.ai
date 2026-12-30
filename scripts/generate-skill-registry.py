#!/usr/bin/env python3
"""Generate the Skills Registry from a `qompass-skill-index/1`
snapshot (registry tranche T2; DESIGN §2.2 / §3.3 / §4.2).

The snapshot is built by `build-skill-snapshot-from-export.py`
from the gunsmith census export (`gunsmith-census-export/1`,
registry T0) — gunsmith's census is the census of record, and
this generator consumes its snapshot the way the T1 generator
consumes the MCP snapshot. (The stand-in local census this
script once ran is retired: T0 landed, and the snapshot's
`derivation` block names the export it came from.)

From the snapshot, this generator emits:

- `src/pages/skill_registry_data.rs` (GENERATED — never
  hand-edit; a wrong entry is fixed at its source of truth and
  regenerated),
- `public/registry/skills/v1/index.json` + one `<name>.json`
  per published entry (the machine-readable registry,
  DESIGN §3.3; the format is specified in
  `registry/qompass-skill-index-1.md`),
- `registry/skills-generation-report.md` — the §4.2
  generation report: appearance-gate outcomes, every
  exclusion / withholding / removal named, never silent.

Gates (DESIGN §4.2, §6 T2):

- **Scope:** an entry in the snapshot whose frontmatter
  `metadata.content_label` is not `sfw` fails the build by name. (The
  adapter already excludes such skills into the snapshot's
  `excluded` list; an out-of-scope entry reaching the
  generator's entry list means the feed was planted or
  corrupted, and the build refuses it.)
- **Well-formedness:** an entry whose census `skill_verify`
  verdict is not `well-formed` is withheld from every output
  and named in the generation report. The public catalogue is
  the estate's governed face; the census keeps the malformed
  entry and its issues, where the fix is commissioned.
- **By-name exclusion:** a skill named in `NAME_EXCLUSIONS`
  is withheld from every output — both layers, however it is
  labelled — and named in the generation report with the
  ruling that withholds it. This is the durable form of a
  standing Owner ruling against publishing one named skill;
  it is not a scope or quality judgement, and the census
  keeps the skill itself.
- **Removal guard:** with `--prior`, an entry the prior
  snapshot published that is neither published, withheld, nor
  excluded now fails the build by name unless a human names
  the removal with `--allow-removal`. Retirement is an act,
  not a census accident.
- **History (§4.3):** each entry's `history[]` is carried
  forward from the prior snapshot — one record per distinct
  content version, dated by the first snapshot that carried
  it. History is the only thing that crosses snapshots.

Everything is a pure function of the snapshot (plus the prior
snapshot, when given): two runs over the same inputs are
byte-identical.

Card layer (folded in 2026-12-12, Owner ruling "Fold the
additions into T2"): alongside the census outputs above, this
generator also emits `src/pages/skill_card_data.rs` — the card
wall data ported from the overnight registry build (its
generator of the same name, ported here rather than
reinvented). The card layer's population is the live skill
corpus (~/workspace/custom-skills): a skill is listed iff its
SKILL.md frontmatter carries `content_label: sfw` under
`metadata:` and it is not withheld by name (`NAME_EXCLUSIONS`). Each card
carries the category, method / outputs / guardrails / use-case
prose extracted mechanically from the skill's own SKILL.md,
census counts (references / scripts files, body words), and
the gunsmith `skill_verify` verdict from the newest
skill-validation observe run that carries one — or the plain
absence of a verdict ("no eval recorded"); no verdict is ever
synthesised. The two layers are reconciled by name in the
generation report: a listed skill the census snapshot has not
reached is named there, never silently merged.
"""

import argparse
import hashlib
import json
import os
import re
import sys
from pathlib import Path

SITE_ROOT = Path(__file__).resolve().parent.parent
FORMAT = "qompass-skill-index/1"

# By-name publication exclusions: skill name -> the ruling that
# withholds it. Applied in both layers (census entries in main(),
# corpus directories in build_cards()) and named in the
# generation report on every run that meets one.
NAME_EXCLUSIONS = {
    "zzprobe-flat-check":
        "gunsmith PROBE serving exclusion (F-C4) — Owner ruling "
        "2026-12-29 03:07 PT: the standing layout probe is "
        "withheld from publication by name",
}


def fail(msg):
    print(f"generate-skill-registry: FAIL: {msg}", file=sys.stderr)
    return 1


# ------------------------------------------------------------ outputs

def rust_escape(value):
    out = []
    for ch in str(value):
        if ch == "\\":
            out.append("\\\\")
        elif ch == '"':
            out.append("\\\"")
        elif ch == "\n":
            out.append("\\n")
        elif ch == "\r":
            out.append("\\r")
        elif ch == "\t":
            out.append("\\t")
        elif ord(ch) < 0x20:
            out.append(f"\\u{{{ord(ch):x}}}")
        else:
            out.append(ch)
    return "".join(out)


def emit_rust(out_dir, envelope, entries, excluded_count):
    lines = [
        "//! GENERATED by scripts/generate-skill-registry.py — do not hand-edit.",
        f"//! Source snapshot: {envelope['source_snapshot_id']}",
        f"//! Generated at: {envelope['generated_at']}",
        "//! Entries: the skill census snapshot the generator consumed",
        "//! (DESIGN §2.2). A wrong entry is fixed at its source of truth",
        "//! (the skill tree) and regenerated — never edited here.",
        "",
        "/// The census snapshot this build's skill registry speaks for.",
        f"pub const SKILL_SNAPSHOT_ID: &str = \"{envelope['source_snapshot_id']}\";",
        "/// When the snapshot was generated (the census run's timestamp).",
        f"pub const SKILL_GENERATED_AT: &str = \"{envelope['generated_at']}\";",
        "/// Skill directories the census saw but the registry scope filter",
        "/// excluded (DESIGN §2.2); each is named in the generation report.",
        f"pub const SKILL_EXCLUDED_COUNT: usize = {excluded_count};",
        "",
        "/// One skill in the registry: card metadata only — the registry",
        "/// is a catalogue, never a republication of the skill's body",
        "/// (DESIGN §3.2). `version` is the derived content hash, short",
        "/// form; `content_sha256` is the same hash in full.",
        "#[derive(Clone, Copy)]",
        "pub struct SkillEntry {",
        "    pub name: &'static str,",
        "    pub dir_name: &'static str,",
        "    pub home: &'static str,",
        "    pub description: &'static str,",
        "    pub version: &'static str,",
        "    pub content_sha256: &'static str,",
        "    pub token_body: u32,",
        "    pub token_references: u32,",
        "    pub token_total: u32,",
        "    pub status: &'static str,",
        "    pub issues: &'static str,",
        "    pub origin_lane: &'static str,",
        "    pub evidence_strength: &'static str,",
        "    pub evidence_supporting_families: &'static str,",
        "    pub evidence_maturity: &'static str,",
        "    pub history: &'static [(&'static str, &'static str)],",
        "}",
        "",
        "#[allow(clippy::too_many_arguments)]",
        "const fn skill(",
        "    name: &'static str,",
        "    dir_name: &'static str,",
        "    home: &'static str,",
        "    description: &'static str,",
        "    version: &'static str,",
        "    content_sha256: &'static str,",
        "    token_body: u32,",
        "    token_references: u32,",
        "    token_total: u32,",
        "    status: &'static str,",
        "    issues: &'static str,",
        "    origin_lane: &'static str,",
        "    evidence_strength: &'static str,",
        "    evidence_supporting_families: &'static str,",
        "    evidence_maturity: &'static str,",
        "    history: &'static [(&'static str, &'static str)],",
        ") -> SkillEntry {",
        "    SkillEntry {",
        "        name,",
        "        dir_name,",
        "        home,",
        "        description,",
        "        version,",
        "        content_sha256,",
        "        token_body,",
        "        token_references,",
        "        token_total,",
        "        status,",
        "        issues,",
        "        origin_lane,",
        "        evidence_strength,",
        "        evidence_supporting_families,",
        "        evidence_maturity,",
        "        history,",
        "    }",
        "}",
        "",
        "/// Every skill in the registry, alphabetical — generated from",
        "/// the census snapshot; the scope filter is applied at",
        "/// generation and the exclusions are named in the report.",
        f"pub const SKILL_ENTRIES: [SkillEntry; {len(entries)}] = [",
    ]
    for e in entries:
        tc = e["token_cost"]
        prov = e["provenance"]
        ev = prov["evidence"]
        issues = "; ".join(e["verification"]["issues"])
        lines.append("    skill(")
        for value in (e["name"], e["dir_name"], e["home"], e["description"],
                      e["version"], e["content_sha256"]):
            lines.append(f"        \"{rust_escape(value)}\",")
        lines.append(f"        {tc['body']},")
        lines.append(f"        {tc['references']},")
        lines.append(f"        {tc['total']},")
        for value in (e["verification"]["status"], issues,
                      prov["origin_lane"],
                      ev["strength"], ev["supporting-families"],
                      ev["maturity"]):
            lines.append(f"        \"{rust_escape(value)}\",")
        history = ", ".join(
            f"(\"{rust_escape(h['version'])}\", "
            f"\"{rust_escape(h['snapshot_date'])}\")"
            for h in e.get("history", []))
        lines.append(f"        &[{history}],")
        lines.append("    ),")
    lines += [
        "];",
        "",
        "/// One registry entry by skill name.",
        "pub fn skill_entry(name: &str) -> Option<&'static SkillEntry> {",
        "    SKILL_ENTRIES.iter().find(|e| e.name == name)",
        "}",
        "",
    ]
    path = out_dir / "src" / "pages" / "skill_registry_data.rs"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text("\n".join(lines), encoding="utf-8")
    return path


def emit_json(out_dir, envelope, entries):
    out = out_dir / "public" / "registry" / "skills" / "v1"
    out.mkdir(parents=True, exist_ok=True)
    for stale in out.glob("*.json"):
        stale.unlink()
    index_entries = [{
        "name": e["name"],
        "description": e["description"],
        "version": e["version"],
        "content_sha256": e["content_sha256"],
        "token_cost": e["token_cost"]["total"],
        "verification": e["verification"]["status"],
    } for e in entries]
    index = {"format": FORMAT, "snapshot": envelope,
             "entries": index_entries}
    (out / "index.json").write_text(
        json.dumps(index, indent=2, ensure_ascii=False) + "\n",
        encoding="utf-8")
    for e in entries:
        # The classification that scopes this registry is internal:
        # it never appears in a published document. The snapshot of
        # record keeps it; the public per-skill document does not.
        import copy
        pub_entry = copy.deepcopy(e)
        pub_entry.get("provenance", {}).pop("content_label", None)
        doc = {"format": FORMAT, "snapshot": envelope, "entry": pub_entry}
        (out / f"{e['name']}.json").write_text(
            json.dumps(doc, indent=2, ensure_ascii=False) + "\n",
            encoding="utf-8")
    return out


def emit_report(out_dir, envelope, derivation, entries, excluded,
                withheld, removals, prior_note, name_excluded):
    lines = [
        "# Skills Registry — generation report",
        "",
        f"- Snapshot: `{envelope['source_snapshot_id']}`",
        f"- Generated at: {envelope['generated_at']}",
        f"- Census tool: {envelope['census_tool']} "
        f"{envelope['census_version']} (gunsmith census export, "
        f"`gunsmith-census-export/1`)",
    ]
    if derivation:
        lines += [
            f"- Census export sha256: `{derivation['export_sha256']}`",
            f"- Census export generated at: "
            f"{derivation['export_generated_at']}",
            f"- Adapter: {derivation['adapter']} — trees staged "
            f"from {derivation['trees_staged_from']}; verbatim "
            f"assertions held per skill (name, description byte "
            f"length, issue lists).",
        ]
    lines += [
        f"- Entries published: {len(entries)}",
        f"- Directories excluded by the SFW scope filter: "
        f"{len(excluded)}",
        f"- Entries withheld (not well-formed): {len(withheld)}",
        f"- Entries withheld by name (Owner ruling): "
        f"{len(name_excluded)}",
        f"- Prior entries removed by naming: {len(removals)}",
        "",
        "## Method",
        "",
        "Population: every skill in the gunsmith census export of",
        "record (DESIGN §2.2 — gunsmith's census scope is the",
        "registry's scope). Field sources: name / description /",
        "provenance from the censused SKILL.md frontmatter, carried",
        "verbatim under the adapter's assertions; verification is",
        "gunsmith `skill_verify`'s verdict, carried verbatim;",
        "`version` is the derived content hash (Owner-ruled",
        "`registry-skill-version`), the canonical whole-tree hash",
        "in its local form; `token_cost` is the estate counter",
        "(ceil(chars/4)) over the SKILL.md body plus the",
        "`references/` inventory, itemised. Scope: only skills",
        "whose frontmatter `metadata.content_label` is `sfw` enter the",
        "registry; the filter is applied by the adapter and every",
        "exclusion is named below. Malformed entries are withheld",
        "by this generator and named below (DESIGN §4.2).",
        "",
    ]
    if prior_note:
        lines += ["## Supersession", "", prior_note, ""]
    lines += ["## Exclusions (named, per DESIGN §4.2)", ""]
    if excluded:
        for x in excluded:
            lines.append(f"- `{x['name']}` — {x['reason']} "
                         f"(home: {x['home']})")
    else:
        lines.append("- None.")
    lines += ["", "## Entries withheld — not well-formed "
              "(named, per DESIGN §4.2)", ""]
    if withheld:
        for e in withheld:
            issues = "; ".join(e["verification"]["issues"])
            lines.append(f"- `{e['name']}` — {issues}")
    else:
        lines.append("- None.")
    lines += ["", "## Entries withheld by name — Owner ruling "
              "(named, per DESIGN §4.2)", ""]
    if name_excluded:
        for e in name_excluded:
            lines.append(f"- `{e['name']}` — "
                         f"{NAME_EXCLUSIONS[e['name']]}")
    else:
        lines.append("- None.")
    lines += ["", "## Prior entries removed by naming "
              "(per DESIGN §4.2)", ""]
    if removals:
        for name in removals:
            lines.append(f"- `{name}`")
    else:
        lines.append("- None.")
    lines.append("")
    path = out_dir / "registry" / "skills-generation-report.md"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text("\n".join(lines), encoding="utf-8")
    return path


# ---------------------------------------------------------- card layer
# Ported from the overnight registry build's generator (same
# filename, 2026-12-11): the extraction logic — frontmatter
# parsing, section picking, category classification, observe-run
# eval join — is carried over as-is; only the outputs changed
# (a Rust data module in T2's layout instead of content TOMLs).

try:
    import yaml
except ImportError:  # pragma: no cover - hatch has PyYAML
    yaml = None


def card_parse_frontmatter(text):
    m = re.match(r"^---\n(.*?)\n---\n", text, re.S)
    if not m:
        return {}, text
    raw = m.group(1)
    body = text[m.end():]
    if yaml is not None:
        try:
            data = yaml.safe_load(raw) or {}
            return (data if isinstance(data, dict) else {}), body
        except Exception:
            pass
    data = {}
    in_meta = False
    for line in raw.splitlines():
        mm = re.match(r"^([A-Za-z0-9_-]+):\s*(.*)$", line)
        if mm:
            in_meta = mm.group(1) == "metadata" and not mm.group(2).strip()
            data[mm.group(1)] = mm.group(2).strip().strip('"')
            if in_meta:
                data["metadata"] = {}
            continue
        if in_meta:
            cm = re.match(r"^\s+([A-Za-z0-9_-]+):\s*(.*)$", line)
            if cm and isinstance(data.get("metadata"), dict):
                data["metadata"][cm.group(1)] = \
                    cm.group(2).strip().strip('"')
    return data, body


def card_clean_md(text):
    """Flatten a markdown fragment to plain card prose."""
    text = re.sub(r"```.*?```", " ", text, flags=re.S)          # fenced code
    text = re.sub(r"!\[[^\]]*\]\([^)]*\)", " ", text)            # images
    text = re.sub(r"\[([^\]]*)\]\([^)]*\)", r"\1", text)         # links -> text
    text = re.sub(r"`([^`]*)`", r"\1", text)                     # inline code
    text = re.sub(r"<[^>]+>", " ", text)                         # html tags
    text = re.sub(r"^#{1,6}\s+", "", text, flags=re.M)           # headings
    text = re.sub(r"[*_]{1,3}([^*_]+)[*_]{1,3}", r"\1", text)   # emphasis
    text = re.sub(r"^\s*[-*+]\s+", "", text, flags=re.M)         # list bullets
    text = re.sub(r"\s+", " ", text).strip()
    return text


def card_truncate(text, budget):
    if len(text) <= budget:
        return text
    cut = text[:budget]
    for sep in (". ", "; ", " "):
        idx = cut.rfind(sep)
        if idx > budget * 0.5:
            return cut[: idx + (1 if sep == ". " else 0)].rstrip() + ("…" if sep != ". " else "")
    return cut.rstrip() + "…"


def card_sections(body):
    """Map normalised H2 titles to their raw section text."""
    out = {}
    parts = re.split(r"^##\s+", body, flags=re.M)
    for part in parts[1:]:
        title, _, rest = part.partition("\n")
        key = re.sub(r"[^a-z0-9 ]", "", title.strip().lower()).strip()
        key = re.sub(r"^\d+\s+", "", key)  # drop leading numbering
        out.setdefault(key, rest)
    return out


def card_pick_section(secs, *names):
    for name in names:
        for key, val in secs.items():
            if key == name or key.startswith(name):
                return val
    return None


# --- categories ------------------------------------------------------------
# A small, principled set. Classification is by ordered rules over the
# skill name (then description keywords); OVERRIDES settles the cases
# the rules cannot read. Both live here so the assignment is code of
# record, re-runnable, and auditable.

CARD_CATEGORIES = [
    ("anim", "Animation & Motion"),
    ("char", "Characters, Rigging & 3D"),
    ("game", "Game Production"),
    ("mcp", "MCP & Agent Tooling"),
    ("re", "Reverse Engineering & Extraction"),
    ("media", "Media, Audio & Video"),
    ("design", "Design & UX"),
    ("verify", "Verification & Gates"),
    ("eng", "Engineering & Infrastructure"),
    ("research", "Research & Knowledge"),
]
CARD_CAT_NAME = dict(CARD_CATEGORIES)

# Language categories (Owner ruling 2026-12-29): the former single
# "Language & Style Guides" category is split per language. The
# language set is derived at generation time from the skills the
# classifier files under the language class — in practice the
# `dev-<language>-...` tiger-style guides — never from a fixed list:
# a language with a listed skill gets its own category. Display
# names come from LANG_DISPLAY for the tokens of record, with a
# title-cased fallback for a token the map has not met.
LANG_DISPLAY = {
    "apex": "Apex", "astro": "Astro", "awk": "AWK", "bash": "Bash",
    "c": "C", "cmake": "CMake", "cpp": "C++", "csharp": "C#",
    "css": "CSS", "cuda": "CUDA", "d": "D", "dockerfile": "Dockerfile",
    "elixir": "Elixir", "fish": "Fish", "gdscript": "GDScript",
    "glsl": "GLSL", "go": "Go", "graphql": "GraphQL",
    "groovy": "Groovy", "hcl": "HCL", "hlsl": "HLSL", "html": "HTML",
    "java": "Java", "json": "JSON", "julia": "Julia", "just": "Just",
    "kotlin": "Kotlin", "lua": "Lua", "mdx": "MDX", "mojo": "Mojo",
    "nginx": "Nginx", "nix": "Nix", "odin": "Odin", "php": "PHP",
    "powershell": "PowerShell", "proto": "Protobuf",
    "python": "Python", "r": "R", "rego": "Rego", "ron": "RON",
    "ruby": "Ruby", "rust": "Rust", "scala": "Scala",
    "slang": "Slang", "slint": "Slint", "soql": "SOQL",
    "spirv": "SPIR-V", "sql": "SQL", "starlark": "Starlark",
    "swift": "Swift", "systemd": "systemd", "toml": "TOML",
    "triton": "Triton", "typescript": "TypeScript", "typst": "Typst",
    "verse": "Verse", "vim": "Vim", "vimdoc": "Vimdoc",
    "wgsl": "WGSL", "yaml": "YAML", "zig": "Zig",
}

# Language-class skills whose language the name does not carry as a
# `dev-<language>-` token. Convention of record for a skill that
# genuinely spans languages (no per-language token exists): it
# files under the single multi-language category, never back into
# a generic language bucket.
LANG_NAME_OVERRIDES = {
    "data-postgresql-operate": "sql",
    "fleet-tiger-style-maintain": "multi",
}


def lang_category(name):
    """(key, display name) of the language category for one
    language-class skill, derived from the skill's own name."""
    token = LANG_NAME_OVERRIDES.get(name)
    if token is None and name.startswith("dev-"):
        token = name.split("-")[1]
    if token is None:
        token = "multi"
    if token == "multi":
        return "lang-multi", "Multi-Language Skills"
    display = LANG_DISPLAY.get(token, token.replace("-", " ").title())
    return f"lang-{token}", f"{display} Skills"


def card_categories(cards):
    """The full category list in display order: the derived
    language categories first (alphabetical by display name),
    then the standing categories."""
    langs = sorted(
        {(c["category"], c["category_name"]) for c in cards
         if c["category"].startswith("lang-")},
        key=lambda kn: kn[1])
    return langs + CARD_CATEGORIES

CARD_OVERRIDES = {
    "api-and-interface-design": "eng",
    "github-personal": "eng",
    "luarocks": "eng",
    "local-ache": "eng",
    "local-bacchetta": "eng",
    "local-boudoir-templates": "game",
    "local-brainstorming": "research",
    "local-cubism-inochi2d-authoring": "char",
    "local-desperado": "game",
    "local-doujin-corpus": "re",
    "local-eigenstyle": "mcp",
    "local-emissive-3d": "char",
    "local-f3d-verdict-render": "verify",
    "local-face-plausibility-gate": "verify",
    "local-face-state-measurement": "verify",
    "local-glass": "design",
    "local-hotel-tales-grammar": "game",
    "local-img-video-mesh-pipeline": "char",
    "local-kinetic-ui": "anim",
    "local-leptos": "eng",
    "local-lumen": "game",
    "local-lumen-pipes": "game",
    "local-manga-pages": "media",
    "local-md-table-format": "research",
    "local-media-qa-gate": "verify",
    "local-mesh-trial-repair-qa": "verify",
    "local-midi-generation": "media",
    "local-ontrack-publish": "eng",
    "local-openverse-sourcing": "research",
    "local-owner-voice": "media",
    "local-polyhaven-sourcing": "research",
    "local-qonfig": "eng",
    "local-qxet": "eng",
    "local-readonly-db-role": "eng",
    "local-receiving-code-review": "eng",
    "local-router-fingerprint": "verify",
    "local-sculpt-first": "char",
    "local-serve-preflight": "eng",
    "local-skill-search": "mcp",
    "local-skill-trust": "mcp",
    "local-slipway": "eng",
    "local-teach": "research",
    "local-theodolite": "mcp",
    "local-usability-audit": "design",
    "local-video-reference-performance-transfer": "anim",
    "local-vongola": "eng",
    "local-wannier": "eng",
    "local-weighted-mesh-puppet": "char",
    "local-wgsl-bevy-shader": "char",
    "local-writing-plans": "research",
    "local-writing-skills": "mcp",
    "local-ai-surface-ux-eval": "design",
    "local-constructed-adapter-toolbench": "research",
    "local-diver-docs": "eng",
    "local-diver-lsp-config": "eng",
    "local-moonwalk-debug": "mcp",
    "local-muse-linkedin-learning": "research",
    "local-nanolize-run": "eng",
    "local-spina": "media",
    "local-video-corpus-acquisition": "media",
}

CARD_RULES = [
    ("lang", r"tiger-style-"),
    ("re", r"fathom|rung|extract|intake|bundle-native|il2cpp|iostore|source-mdl|mvmz|assetripper|decrypt|gumroad|corpus"),
    ("mcp", r"mcp|agent|flow-agent|phlow|bloch|lane|dispatch|guardrail|mate-ladder|job-guards|skill"),
    ("anim", r"anim|motion|sprite|kinetic|cadence|cel|rotoscope|springs|spring-|pose|dream|ambient|section-tour|clip|frame|dialogue|cinematic|held|drawn|video"),
    ("char", r"character|rig|blender|mesh|face|sculpt|groom|cubism|headhack|3d|cups|dimensional|portrait|art-direction|companion"),
    ("game", r"game|level|studio|playtest|ardor|lumen|opentoonz|desperado|hotel-tales|boudoir"),
    ("design", r"design|ux|ui|usability|glass|screen"),
    ("verify", r"gate|verif|census|qa|measurement|audit|conformance|fingerprint|drift"),
    ("media", r"media|audio|transcri|midi|manga|voice|chunked"),
    ("eng", r"bunker|crates|fdroid|publish|git|repo|domain|serve|vongola|slipway|bacchetta|firebase|firestore|salesforce|sf-|agentscript|leptos|wannier|qonfig|qxet|ache"),
    ("research", r"research|docs|sourcing|search|memory|teach|brainstorm|writing|public-apis|signal|knowledge|md-table"),
]


def card_classify(name, description):
    if name in CARD_OVERRIDES:
        return CARD_OVERRIDES[name]
    low = name.lower()
    for key, pattern in CARD_RULES:
        if re.search(pattern, low):
            return key
    desc = description.lower()
    for key, pattern in CARD_RULES:
        if re.search(pattern, desc):
            return key
    return "research"


def card_latest_verify(observe_dir):
    """Newest observe run carrying verify JSON -> (run_label, {skill: data})."""
    if not os.path.isdir(observe_dir):
        return "", {}
    for run in sorted(os.listdir(observe_dir), reverse=True):
        path = os.path.join(observe_dir, run)
        if not os.path.isdir(path):
            continue
        files = [f for f in os.listdir(path) if f.endswith(".verify.json")]
        if not files:
            continue
        verdicts = {}
        for f in files:
            try:
                with open(os.path.join(path, f), encoding="utf-8") as fh:
                    data = json.load(fh)
                verdicts[data.get("skill", f[: -len(".verify.json")])] = data
            except Exception:
                continue
        label = f"{run[:4]}-{run[4:6]}-{run[6:8]}"
        return label, verdicts
    return "", {}


def build_cards(corpus_dir, observe_dir):
    """The card layer's census of the live corpus.

    Returns (cards, excluded_named, totals): one card per skill
    whose SKILL.md frontmatter carries `content_label: sfw`
    under `metadata:` and that is not withheld by name
    (NAME_EXCLUSIONS);
    every other skill directory is in excluded_named with its
    label class. Pure function of the corpus + observe runs.
    """
    eval_label, verdicts = card_latest_verify(observe_dir)
    cards = []
    excluded_named = []
    excluded_counts = {"nsfw": 0, "nsfw-pure": 0, "unlabelled": 0,
                       "other": 0, "by-name": 0}
    total = 0
    for dirname in sorted(os.listdir(corpus_dir)):
        skill_md = os.path.join(corpus_dir, dirname, "SKILL.md")
        if not os.path.isfile(skill_md):
            continue
        total += 1
        with open(skill_md, encoding="utf-8", errors="replace") as fh:
            text = fh.read()
        fm, body = card_parse_frontmatter(text)
        meta = fm.get("metadata")
        label = str(meta.get("content_label", "")
                    if isinstance(meta, dict) else "").strip()
        name = str(fm.get("name", dirname)).strip()
        ruling = NAME_EXCLUSIONS.get(name) \
            or NAME_EXCLUSIONS.get(dirname)
        if ruling is not None:
            excluded_counts["by-name"] += 1
            excluded_named.append(
                {"name": name, "dir_name": dirname,
                 "class": f"withheld by name — {ruling}"})
            continue
        if label != "sfw":
            if label in ("nsfw", "nsfw-pure"):
                excluded_counts[label] += 1
                cls = label
            elif not label:
                excluded_counts["unlabelled"] += 1
                cls = "unlabelled"
            else:
                excluded_counts["other"] += 1
                cls = f"other ({label})"
            excluded_named.append(
                {"name": name, "dir_name": dirname,
                 "class": f"metadata.content_label class: {cls}"})
            continue
        description = card_clean_md(str(fm.get("description", "")).strip())
        h1 = re.search(r"^#\s+(.+)$", body, re.M)
        title = card_clean_md(h1.group(1)) if h1 else name
        secs = card_sections(body)

        purpose_src = re.split(r"\b(Use when|Trigger when|Use for|Use if)\b", description)[0].strip()
        purpose = card_truncate(purpose_src, 200) or "No purpose statement recorded."

        use_match = re.search(r"\b(Use when|Trigger when|Use for|Use if)\b[:\s]*(.*)", description, re.S)
        if use_match:
            use_cases = card_truncate(use_match.group(2).strip(), 260)
        else:
            purpose_sec = card_pick_section(secs, "purpose")
            use_cases = (
                card_truncate(card_clean_md(purpose_sec), 260)
                if purpose_sec
                else "No use-case statement recorded in the skill."
            )

        method_sec = card_pick_section(
            secs, "workflow", "procedure", "authoring procedure", "method", "technique inventory", "how it works"
        )
        method = (
            card_truncate(card_clean_md(method_sec), 400)
            if method_sec
            else "No method section recorded in the skill."
        )

        outputs_sec = card_pick_section(secs, "output contract", "outputs", "deliverables", "output")
        outputs = (
            card_truncate(card_clean_md(outputs_sec), 300)
            if outputs_sec
            else "No output contract recorded in the skill."
        )

        guard_sec = card_pick_section(
            secs, "operating rules", "boundaries", "failure behavior", "guardrails", "gates", "quality gates", "rules", "limits"
        )
        guardrails = (
            card_truncate(card_clean_md(guard_sec), 300)
            if guard_sec
            else "No guardrails section recorded in the skill."
        )

        cat = card_classify(name, description)
        if cat == "lang":
            cat, cat_name = lang_category(name)
        else:
            cat_name = CARD_CAT_NAME[cat]
        v = verdicts.get(name) or verdicts.get(dirname)
        if v:
            eval_state = "verified"
            verdict = str(v.get("verdict", ""))
            issues = len(v.get("issues", []))
            tools_ref = len(v.get("referenced_tools", []))
            tools_unresolved = len(v.get("unresolved_candidates", []))
        else:
            eval_state, verdict, issues, tools_ref, tools_unresolved = "none", "", 0, 0, 0

        def count_files(sub, _dirname=dirname):
            root = os.path.join(corpus_dir, _dirname, sub)
            if not os.path.isdir(root):
                return 0
            return sum(len(files) for _, _, files in os.walk(root))

        digest = hashlib.sha1(dirname.encode()).hexdigest()
        delay = f"{(int(digest[:4], 16) % 2400) / 1000:.2f}s"
        search = " ".join([name, title, cat_name, purpose, use_cases]).lower()
        cards.append(
            {
                "slug": dirname,
                "name": name,
                "title": title,
                "purpose": purpose,
                "category": cat,
                "category_name": cat_name,
                "method": method,
                "outputs": outputs,
                "guardrails": guardrails,
                "use_cases": use_cases,
                "search": search,
                "eval_state": eval_state,
                "eval_verdict": verdict,
                "eval_issues": issues,
                "eval_tools": tools_ref,
                "eval_unresolved": tools_unresolved,
                "eval_run": eval_label if eval_state == "verified" else "",
                "refs": count_files("references"),
                "scripts": count_files("scripts"),
                "body_words": len(body.split()),
                "delay": delay,
            }
        )
    totals = {
        "corpus_total": total,
        "listed": len(cards),
        "excluded": excluded_counts,
        "eval_run": eval_label,
        "eval_verified": sum(1 for c in cards if c["eval_state"] == "verified"),
    }
    return cards, excluded_named, totals


CARD_STR_FIELDS = [
    "slug", "name", "title", "purpose", "category", "category_name",
    "method", "outputs", "guardrails", "use_cases", "search",
    "eval_state", "eval_verdict", "eval_run", "delay",
]
CARD_INT_FIELDS = [
    "eval_issues", "eval_tools", "eval_unresolved",
    "refs", "scripts", "body_words",
]


def emit_card_rust(out_dir, cards, excluded_count):
    lines = [
        "//! GENERATED by scripts/generate-skill-registry.py — do not hand-edit.",
        "//!",
        "//! Source: the live skill corpus (~/workspace/custom-skills)",
        "//! plus the gunsmith `skill_verify` artefacts of the",
        "//! skill-validation observe runs. A wrong card is fixed at",
        "//! its source of truth (the skill tree) and regenerated —",
        "//! never edited here.",
        "",
        "/// Skill directories the card layer's scope filter excluded.",
        "///",
        "/// Each is named in the generation report.",
        f"pub const SKILL_CARD_EXCLUDED_COUNT: usize = {excluded_count};",
        "",
        "/// One skill's card: the registry's presentation layer.",
        "///",
        "/// Category, the method / outputs / guardrails / use-case",
        "/// prose extracted from the skill's own SKILL.md, corpus",
        "/// census counts, and the observe-run eval verdict where",
        "/// one exists (`eval_state` is \"none\" and the card prints",
        "/// \"no eval recorded\" otherwise; no verdict is ever",
        "/// synthesised). Census facts of record (content hash,",
        "/// token cost, verification) live in",
        "/// `skill_registry_data`, joined by `name`.",
        "#[derive(Clone, Copy)]",
        "pub struct SkillCard {",
    ]
    for f in CARD_STR_FIELDS:
        lines.append(f"    pub {f}: &'static str,")
    for f in CARD_INT_FIELDS:
        lines.append(f"    pub {f}: u32,")
    lines += [
        "}",
        "",
        "/// The registry categories in display order, as (key, name)",
        "/// pairs. The generator assigns every card one of these",
        "/// keys; the index groups by them and the per-category",
        "/// motif is keyed on them too.",
        "pub static SKILL_CATEGORIES: &[(&str, &str)] = &[",
    ]
    for key, name in card_categories(cards):
        lines.append(f"    (\"{key}\", \"{rust_escape(name)}\"),")
    lines += [
        "];",
        "",
        "/// Every listed skill's card, alphabetical by name —",
        "/// generated from the corpus; the registry scope filter",
        "/// is applied at generation and the exclusions are named",
        "/// in the report.",
        f"pub const SKILL_CARDS: [SkillCard; {len(cards)}] = [",
    ]
    for c in sorted(cards, key=lambda c: c["name"]):
        lines.append("    SkillCard {")
        for f in CARD_STR_FIELDS:
            lines.append(f"        {f}: \"{rust_escape(c[f])}\",")
        for f in CARD_INT_FIELDS:
            lines.append(f"        {f}: {c[f]},")
        lines.append("    },")
    lines += [
        "];",
        "",
        "/// One card by skill name.",
        "pub fn skill_card(name: &str) -> Option<&'static SkillCard> {",
        "    SKILL_CARDS.iter().find(|c| c.name == name)",
        "}",
        "",
        "/// How many cards belong to the category named `key`.",
        "#[must_use]",
        "pub fn category_count(key: &str) -> usize {",
        "    SKILL_CARDS.iter().filter(|c| c.category == key).count()",
        "}",
        "",
        "/// How many cards carry a gunsmith verify verdict.",
        "#[must_use]",
        "pub fn verified_count() -> usize {",
        "    SKILL_CARDS.iter().filter(|c| c.eval_state == \"verified\").count()",
        "}",
        "",
    ]
    path = out_dir / "src" / "pages" / "skill_card_data.rs"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text("\n".join(lines), encoding="utf-8")
    return path


def append_card_report(out_dir, cards, excluded_named, totals,
                       census_names, census_excluded_names):
    """Append the card layer's sections to the generation report:
    the listing rule's outcome, every exclusion named, the eval
    coverage, and the by-name reconciliation against the census
    layer — the two layers' difference is stated, never merged
    silently."""
    card_names = {c["name"] for c in cards}
    not_censused = sorted(card_names - census_names)
    card_excluded_names = {x["name"] for x in excluded_named}
    only_card_excl = sorted(card_excluded_names - census_excluded_names)
    only_census_excl = sorted(census_excluded_names - card_excluded_names)
    by_cat = {}
    for c in cards:
        by_cat[c["category_name"]] = by_cat.get(c["category_name"], 0) + 1
    lines = [
        "",
        "## Card layer (folded presentation layer, 2026-12-12)",
        "",
        "Population: the live skill corpus "
        f"({totals['corpus_total']} skill directories with a "
        "SKILL.md). Listing rule: a skill is listed iff its "
        "SKILL.md frontmatter carries `content_label: sfw` "
        "under `metadata:` and it is not withheld by name "
        "(NAME_EXCLUSIONS) — "
        f"{totals['listed']} listed, "
        f"{sum(totals['excluded'].values())} excluded "
        f"({totals['excluded']['nsfw']} nsfw, "
        f"{totals['excluded']['nsfw-pure']} nsfw-pure, "
        f"{totals['excluded']['unlabelled']} unlabelled, "
        f"{totals['excluded']['other']} other, "
        f"{totals['excluded']['by-name']} withheld by name). "
        "Card fields are "
        "derived mechanically from each skill's own SKILL.md "
        "(frontmatter + named body sections) — never hand-written "
        "per skill; a field whose source section does not exist "
        "falls back to a plain \"not recorded\" sentence.",
        "",
        f"Eval coverage: the gunsmith `skill_verify` verdicts of "
        f"the skill-validation observe run of {totals['eval_run']} "
        f"— {totals['eval_verified']} of {totals['listed']} listed "
        f"skills carry a verdict; the other "
        f"{totals['listed'] - totals['eval_verified']} print \"no "
        "eval recorded\". Verdicts are carried verbatim, including "
        "a malformed verdict where the run recorded one.",
        "",
        "Categories: " + ", ".join(
            f"{name} {by_cat[name]}" for _, name in CARD_CATEGORIES
            if name in by_cat) + ".",
        "",
        "## Card-layer exclusions (named)",
        "",
    ]
    if excluded_named:
        for x in sorted(excluded_named, key=lambda x: x["name"]):
            lines.append(f"- `{x['name']}` — {x['class']} "
                         f"(dir: {x['dir_name']})")
    else:
        lines.append("- None.")
    lines += ["", "## Layer reconciliation (by name)", ""]
    lines.append(
        f"- Listed on the card layer but not in the census "
        f"snapshot's entry list ({len(not_censused)}): "
        + (", ".join(f"`{n}`" for n in not_censused) if not_censused
           else "none")
        + ". These carry a card (and a card page) but no census "
        "facts of record — no content hash, token cost, or census "
        "verification is shown for them until the census next "
        "reaches them.")
    lines.append(
        f"- Excluded on the card layer but not in the census "
        f"snapshot's excluded list ({len(only_card_excl)}): "
        + (", ".join(f"`{n}`" for n in only_card_excl)
           if only_card_excl else "none") + ".")
    lines.append(
        f"- Excluded in the census snapshot but not on the card "
        f"layer ({len(only_census_excl)}): "
        + (", ".join(f"`{n}`" for n in only_census_excl)
           if only_census_excl else "none") + ".")
    lines.append("")
    path = out_dir / "registry" / "skills-generation-report.md"
    with open(path, "a", encoding="utf-8") as fh:
        fh.write("\n".join(lines))
    return path


# -------------------------------------------------------------- main

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--snapshot", default=str(
        SITE_ROOT / "registry" / "skills-snapshot.json"))
    ap.add_argument("--prior", default=None,
                    help="prior skills snapshot JSON (removal "
                         "guard + history carry-forward)")
    ap.add_argument("--allow-removal", action="append", default=[],
                    help="skill name whose removal a human has "
                         "named (repeatable)")
    ap.add_argument("--out-dir", default=str(SITE_ROOT),
                    help="site tree root to write into")
    ap.add_argument("--corpus", default=str(
        Path.home() / "workspace" / "custom-skills"),
        help="the live skill corpus the card layer reads")
    ap.add_argument("--observe-runs", default=str(
        Path.home() / "workspace" / "skill-validation-trigger-20261209"
        / "runs"),
        help="the skill-validation observe runs the card layer "
             "takes its eval verdicts from")
    args = ap.parse_args()

    snapshot = json.loads(Path(args.snapshot).read_text())
    if snapshot.get("format") != FORMAT:
        return fail(f"{args.snapshot} is not {FORMAT} "
                    f"(format: {snapshot.get('format')!r})")
    envelope = snapshot["snapshot"]
    entries = snapshot["entries"]
    excluded = snapshot.get("excluded", [])
    out_dir = Path(args.out_dir)

    # Scope gate: no out-of-scope entry may reach the outputs.
    for e in entries:
        label = e["provenance"].get("content_label")
        if label != "sfw":
            return fail(f"scope gate: entry {e['name']!r} carries "
                        f"content_label {label!r} in the snapshot's "
                        f"entry list — out-of-scope entries are "
                        f"excluded by the adapter, never published")
        if e["version"] != e["content_sha256"][:12] \
                or len(e["content_sha256"]) != 64:
            return fail(f"snapshot integrity: entry {e['name']!r} "
                        f"version is not the short form of its "
                        f"content_sha256")
        if not e["description"]:
            return fail(f"snapshot integrity: entry {e['name']!r} "
                        f"carries no description")

    # Well-formedness gate: malformed entries are withheld.
    published, withheld = [], []
    for e in entries:
        if e["verification"]["status"] == "well-formed":
            published.append(e)
        else:
            withheld.append(e)
    published.sort(key=lambda e: e["name"])

    # By-name exclusion: a named ruling withholds these from
    # publication however they are labelled (NAME_EXCLUSIONS).
    name_excluded = [e for e in published
                     if e["name"] in NAME_EXCLUSIONS]
    if name_excluded:
        published = [e for e in published
                     if e["name"] not in NAME_EXCLUSIONS]

    # Prior snapshot: removal guard + history carry-forward.
    removals = []
    prior_note = None
    if args.prior:
        prior = json.loads(Path(args.prior).read_text())
        prior_entries = {e["name"]: e for e in prior["entries"]}
        prior_env = prior["snapshot"]
        accounted = {e["name"] for e in published} \
            | {e["name"] for e in withheld} \
            | {e["name"] for e in name_excluded} \
            | {x["name"] for x in excluded}
        disappeared = sorted(set(prior_entries) - accounted)
        unnamed = [n for n in disappeared
                   if n not in args.allow_removal]
        if unnamed:
            return fail("removal guard: prior entries neither "
                        "published, withheld, nor excluded now, "
                        "and not named via --allow-removal: "
                        + ", ".join(unnamed))
        removals = disappeared
        basis = "same census of record" \
            if prior_env["source_snapshot_id"] \
            == envelope["source_snapshot_id"] \
            else "census basis changed (prior: " \
                 f"{prior_env.get('census_tool', '?')} snapshot " \
                 f"{prior_env['source_snapshot_id']}; this " \
                 f"snapshot: gunsmith census export " \
                 f"{envelope['source_snapshot_id']})"
        prior_note = (
            f"This snapshot supersedes `{prior_env['source_snapshot_id']}` "
            f"(generated {prior_env['generated_at']}) whole, per "
            f"DESIGN §4.3 — {basis}. "
            f"{len(removals)} prior entries do not appear in this "
            f"snapshot and are removed by naming below; retained "
            f"entries carry their content-version history forward "
            f"(history is keyed by content hash, so a version first "
            f"seen under the prior census keeps its first-seen date).")
        for e in published:
            history = []
            p = prior_entries.get(e["name"])
            if p is not None:
                history = list(p.get("history", []))
                if not any(h["version"] == p["content_sha256"]
                           for h in history):
                    history.append({
                        "version": p["content_sha256"],
                        "snapshot_date": prior_env["generated_at"],
                    })
            if not any(h["version"] == e["content_sha256"]
                       for h in history):
                history.append({
                    "version": e["content_sha256"],
                    "snapshot_date": envelope["generated_at"],
                })
            e["history"] = history
    else:
        for e in published:
            e["history"] = [{
                "version": e["content_sha256"],
                "snapshot_date": envelope["generated_at"],
            }]

    emit_rust(out_dir, envelope, published, len(excluded))
    emit_json(out_dir, envelope, published)
    emit_report(out_dir, envelope, snapshot.get("derivation"),
                published, excluded, withheld, removals, prior_note,
                name_excluded)

    # Card layer: the folded presentation census of the live
    # corpus, reconciled against this snapshot by name.
    cards, card_excluded, card_totals = build_cards(
        args.corpus, args.observe_runs)
    emit_card_rust(out_dir, cards, len(card_excluded))
    append_card_report(
        out_dir, cards, card_excluded, card_totals,
        {e["name"] for e in entries},
        {x["name"] for x in excluded})
    print(f"generate-skill-registry: {len(published)} entries, "
          f"{len(excluded)} excluded, {len(withheld)} withheld, "
          f"{len(name_excluded)} withheld by name, "
          f"{len(removals)} removed by naming, snapshot "
          f"{envelope['source_snapshot_id']}; card layer: "
          f"{card_totals['listed']} listed, "
          f"{sum(card_totals['excluded'].values())} excluded, "
          f"{card_totals['eval_verified']} with eval verdicts "
          f"(run {card_totals['eval_run']})")
    return 0


if __name__ == "__main__":
    sys.exit(main())
