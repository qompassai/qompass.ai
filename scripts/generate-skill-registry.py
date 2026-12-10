#!/usr/bin/env python3
"""Generate the Skills Registry data from a census of the estate's
skill trees (registry tranche T2's site half; DESIGN §2.2 / §3).

Two phases, one script:

1. Census — walk the skill root (default `~/workspace/custom-skills`,
   override with SKILL_CENSUS_ROOT), parse each `SKILL.md`'s
   frontmatter, and write the snapshot envelope to
   `registry/skills-snapshot.json` (`qompass-skill-index/1`).
2. Generation — from that snapshot, emit:
   - `src/pages/skill_registry_data.rs` (GENERATED — never hand-edit),
   - `public/registry/skills/v1/index.json` + one `<name>.json` per
     entry (the machine-readable registry, DESIGN §3.3),
   - `registry/skills-generation-report.md` (counts, exclusions,
     method — the §4.2 generation report for this snapshot).

Field sources (DESIGN §2.2): name / description / provenance from
SKILL.md frontmatter via the census; `version` is the derived
content hash (Owner-ruled `registry-skill-version`: a content
change *is* a version change); `content_sha256` is the canonical
whole-tree hash in the local form documented below;
`token_cost` is the estate counter (ceil(chars/4)) over the
SKILL.md body plus the `references/` inventory, itemised.

Scope (DESIGN §2.2): the SFW fleet's skills. A skill whose
frontmatter `content_label` is not `sfw` does not enter the
registry; every exclusion is named in the snapshot and the report.
System skills under /opt/muse/skills carry no estate frontmatter
and are outside this census root entirely.

Verification: this build's census is a *local structural check* —
frontmatter parses, name and description present, directory name
matches the frontmatter name. It stands in for gunsmith
`skill_verify` until the census export (registry T0/T2) re-sources
this generator; the snapshot's `census_tool` says so, on the page
and in the JSON. A wrong entry is fixed at its source of truth
(the skill tree) and regenerated — never edited in the outputs.

Canonical tree hash (local form): SHA-256 over the skill
directory's files in byte-sorted relative-path order; per file,
the digest takes the relative path (UTF-8), a NUL, the content
length as 8-byte big-endian, then the content. A symlink hashes
its target string in place of content. Empty directories do not
contribute. This is the length-prefixed, symlink-aware form the
design names; gunsmith's tree hash of record supersedes it when
the census export lands, and the snapshot id changes with it.
"""

import hashlib
import json
import math
import os
import sys
from datetime import datetime, timezone
from pathlib import Path

SITE_ROOT = Path(__file__).resolve().parent.parent
CENSUS_ROOT = Path(os.environ.get(
    "SKILL_CENSUS_ROOT", Path.home() / "workspace" / "custom-skills"))
CENSUS_HOME = "workspace/custom-skills"
FORMAT = "qompass-skill-index/1"
CENSUS_TOOL = ("generate-skill-registry.py 1 (local structural census; "
               "re-sources from the gunsmith census export when "
               "registry T2 lands)")
CENSUS_VERSION = "1"


# ---------------------------------------------------------------- census

def parse_frontmatter(text):
    """Parse the leading `---` block of a SKILL.md.

    A YAML-subset reader for the fields the registry consumes:
    top-level scalars (plain, quoted, or folded `>` / `|` blocks)
    and the nested `metadata.evidence` map (strength,
    supporting-families, maturity). Returns (fields, body) or
    (None, body) when there is no frontmatter block.
    """
    if not text.startswith("---\n"):
        return None, text
    end = text.find("\n---\n", 4)
    if end == -1:
        return None, text
    block = text[4:end]
    body = text[end + 5:]

    fields = {}
    evidence = {}
    lines = block.split("\n")
    i = 0
    section = None  # "metadata" / "evidence" while inside those maps
    while i < len(lines):
        line = lines[i]
        i += 1
        if not line.strip() or line.lstrip().startswith("#"):
            continue
        indent = len(line) - len(line.lstrip(" "))
        stripped = line.strip()
        if ":" not in stripped:
            continue
        key, _, rest = stripped.partition(":")
        key = key.strip()
        rest = rest.strip()
        if indent == 0:
            section = None
            if rest in (">", ">-", "|", "|-", ">+", "|+"):
                folded = []
                while i < len(lines) and (not lines[i].strip()
                                          or lines[i][0] == " "):
                    folded.append(lines[i].strip())
                    i += 1
                joiner = " " if rest.startswith(">") else "\n"
                fields[key] = joiner.join(folded).strip()
            elif rest:
                fields[key] = rest.strip("\"'")
            elif key == "metadata":
                section = "metadata"
            continue
        if section == "metadata" and key == "evidence" and not rest:
            section = "evidence"
            continue
        if section == "evidence":
            evidence[key] = rest.strip("\"'")
    if evidence:
        fields["evidence"] = evidence
    return fields, body


def tree_hash(skill_dir):
    """The canonical whole-tree hash, local form (see module doc)."""
    digest = hashlib.sha256()
    files = []
    for path in skill_dir.rglob("*"):
        if ".git" in path.parts:
            continue
        if path.is_symlink() or path.is_file():
            files.append(path)
    for path in sorted(files, key=lambda p: p.relative_to(skill_dir)
                       .as_posix().encode()):
        rel = path.relative_to(skill_dir).as_posix()
        if path.is_symlink():
            content = os.readlink(path).encode()
        else:
            content = path.read_bytes()
        digest.update(rel.encode())
        digest.update(b"\0")
        digest.update(len(content).to_bytes(8, "big"))
        digest.update(content)
    return digest.hexdigest()


def token_cost(chars):
    return math.ceil(chars / 4)


def census_skill(skill_dir):
    """One census record for a skill directory, or the exclusion."""
    dir_name = skill_dir.name
    skill_md = skill_dir / "SKILL.md"
    if not skill_md.is_file():
        return None, (dir_name, "no SKILL.md")
    text = skill_md.read_text(encoding="utf-8", errors="replace")
    fields, body = parse_frontmatter(text)

    label = (fields or {}).get("content_label")
    if label != "sfw":
        reason = (f"content_label: {label}" if label
                  else "no content_label in frontmatter")
        return None, (dir_name, reason)

    issues = []
    if fields is None:
        issues.append("frontmatter missing or unparseable")
        fields = {}
    name = fields.get("name", "")
    description = fields.get("description", "")
    if not name:
        issues.append("name missing from frontmatter")
    if not description:
        issues.append("description missing from frontmatter")
    if name and name != dir_name:
        issues.append(f"frontmatter name {name!r} != directory {dir_name!r}")

    ref_chars = 0
    ref_dir = skill_dir / "references"
    if ref_dir.is_dir():
        for path in sorted(ref_dir.rglob("*")):
            if path.is_file() and not path.is_symlink():
                ref_chars += len(path.read_bytes())

    content_sha256 = tree_hash(skill_dir)
    evidence = fields.get("evidence", {})
    entry = {
        "name": name or dir_name,
        "dir_name": dir_name,
        "home": CENSUS_HOME,
        "description": " ".join(description.split()),
        "version": content_sha256[:12],
        "content_sha256": content_sha256,
        "token_cost": {
            "body": token_cost(len(body)),
            "references": token_cost(ref_chars),
            "total": token_cost(len(body)) + token_cost(ref_chars),
        },
        "verification": {
            "status": "well-formed" if not issues else "malformed",
            "issues": issues,
        },
        "provenance": {
            "origin_lane": fields.get("origin_lane", ""),
            "content_label": label,
            "evidence": {
                "strength": evidence.get("strength", ""),
                "supporting-families": evidence.get("supporting-families", ""),
                "maturity": evidence.get("maturity", ""),
            },
        },
        "history": [],
    }
    return entry, None


def run_census():
    entries = []
    excluded = []
    for skill_dir in sorted(CENSUS_ROOT.iterdir()):
        if not skill_dir.is_dir():
            continue
        entry, exclusion = census_skill(skill_dir)
        if entry is not None:
            entries.append(entry)
        else:
            excluded.append({"dir_name": exclusion[0],
                             "reason": exclusion[1]})
    entries.sort(key=lambda e: e["name"])
    return entries, excluded


# ------------------------------------------------------------ generation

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


def emit_rust(snapshot, entries, excluded_count):
    lines = [
        "//! GENERATED by scripts/generate-skill-registry.py — do not hand-edit.",
        f"//! Source snapshot: {snapshot['source_snapshot_id']}",
        f"//! Generated at: {snapshot['generated_at']}",
        "//! Entries: the skill census snapshot the generator consumed",
        "//! (DESIGN §2.2). A wrong entry is fixed at its source of truth",
        "//! (the skill tree) and regenerated — never edited here.",
        "",
        "/// The census snapshot this build's skill registry speaks for.",
        f"pub const SKILL_SNAPSHOT_ID: &str = \"{snapshot['source_snapshot_id']}\";",
        "/// When the snapshot was generated (the census run's timestamp).",
        f"pub const SKILL_GENERATED_AT: &str = \"{snapshot['generated_at']}\";",
        "/// Skill directories the census saw but the SFW scope filter",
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
        "    pub evidence_maturity: &'static str,",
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
        "    evidence_maturity: &'static str,",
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
        "        evidence_maturity,",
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
                      prov["origin_lane"], ev["strength"], ev["maturity"]):
            lines.append(f"        \"{rust_escape(value)}\",")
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
    path = SITE_ROOT / "src" / "pages" / "skill_registry_data.rs"
    path.write_text("\n".join(lines), encoding="utf-8")
    return path


def emit_json(snapshot, entries):
    out_dir = SITE_ROOT / "public" / "registry" / "skills" / "v1"
    out_dir.mkdir(parents=True, exist_ok=True)
    for stale in out_dir.glob("*.json"):
        stale.unlink()
    index_entries = [{
        "name": e["name"],
        "description": e["description"],
        "version": e["version"],
        "content_sha256": e["content_sha256"],
        "token_cost": e["token_cost"]["total"],
        "verification": e["verification"]["status"],
    } for e in entries]
    index = {"format": FORMAT, "snapshot": snapshot, "entries": index_entries}
    (out_dir / "index.json").write_text(
        json.dumps(index, indent=2, ensure_ascii=False) + "\n",
        encoding="utf-8")
    for e in entries:
        doc = {"format": FORMAT, "snapshot": snapshot, "entry": e}
        (out_dir / f"{e['name']}.json").write_text(
            json.dumps(doc, indent=2, ensure_ascii=False) + "\n",
            encoding="utf-8")
    return out_dir


def emit_report(snapshot, entries, excluded):
    malformed = [e for e in entries
                 if e["verification"]["status"] != "well-formed"]
    lines = [
        "# Skills Registry — generation report",
        "",
        f"- Snapshot: `{snapshot['source_snapshot_id']}`",
        f"- Generated at: {snapshot['generated_at']}",
        f"- Census tool: {snapshot['census_tool']}",
        f"- Census root: `{CENSUS_ROOT}` (home: `{CENSUS_HOME}`)",
        f"- Entries published: {len(entries)}",
        f"- Directories excluded by the SFW scope filter: {len(excluded)}",
        f"- Entries not well-formed: {len(malformed)}",
        "",
        "## Method",
        "",
        "Population: every directory under the census root carrying a",
        "`SKILL.md`. Scope (DESIGN §2.2): only skills whose frontmatter",
        "`content_label` is `sfw` enter the registry; the filter is",
        "applied here, at generation. Version is the derived content",
        "hash (Owner-ruled); the hash's local canonical form is",
        "documented in the generator. Verification in this snapshot",
        "is the generator's structural check (frontmatter parses,",
        "name and description present, directory name matches the",
        "frontmatter name) standing in for gunsmith `skill_verify`",
        "until the census export re-sources this generator.",
        "",
        "## Exclusions (named, per DESIGN §4.2)",
        "",
    ]
    if excluded:
        for x in excluded:
            lines.append(f"- `{x['dir_name']}` — {x['reason']}")
    else:
        lines.append("- None.")
    lines += ["", "## Entries not well-formed", ""]
    if malformed:
        for e in malformed:
            issues = "; ".join(e["verification"]["issues"])
            lines.append(f"- `{e['name']}` — {issues}")
    else:
        lines.append("- None.")
    lines.append("")
    path = SITE_ROOT / "registry" / "skills-generation-report.md"
    path.write_text("\n".join(lines), encoding="utf-8")
    return path


def main():
    if not CENSUS_ROOT.is_dir():
        print(f"generate-skill-registry: census root {CENSUS_ROOT} "
              "is not a directory", file=sys.stderr)
        return 1
    entries, excluded = census()
    canonical = json.dumps({"entries": entries, "excluded": excluded},
                           sort_keys=True, ensure_ascii=False)
    snapshot = {
        "generated_at": datetime.now(timezone.utc)
                        .strftime("%Y-%m-%dT%H:%M:%SZ"),
        "census_tool": CENSUS_TOOL,
        "census_version": CENSUS_VERSION,
        "source_snapshot_id": hashlib.sha256(
            canonical.encode()).hexdigest(),
    }
    snapshot_doc = {"format": FORMAT, "snapshot": snapshot,
                    "entries": entries, "excluded": excluded}
    snapshot_path = SITE_ROOT / "registry" / "skills-snapshot.json"
    snapshot_path.parent.mkdir(parents=True, exist_ok=True)
    snapshot_path.write_text(
        json.dumps(snapshot_doc, indent=2, ensure_ascii=False) + "\n",
        encoding="utf-8")
    emit_rust(snapshot, entries, len(excluded))
    emit_json(snapshot, entries)
    emit_report(snapshot, entries, excluded)
    print(f"generate-skill-registry: {len(entries)} entries, "
          f"{len(excluded)} excluded, snapshot "
          f"{snapshot['source_snapshot_id'][:12]}")
    return 0


def census():
    return run_census()


if __name__ == "__main__":
    sys.exit(main())
