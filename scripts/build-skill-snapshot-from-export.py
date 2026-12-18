#!/usr/bin/env python3
"""Build the Skills Registry snapshot from the gunsmith census
export (registry tranche T2; DESIGN §2.2 / §4.1).

The census of record for skills is gunsmith's census, consumed
through its general export format `gunsmith-census-export/1`
(registry T0; DECISION-RULED `registry-census-second-consumer` —
the registry is a consumer of the export, not its owner). This
adapter is the only step that touches the census host: for every
skill the export censuses, it stages the skill's tree from the
path the census names (primo, the census host — the T1 adapter
staged its /opt bytes from primo the same way), reads the
SKILL.md frontmatter verbatim from that tree, and asserts the
carry against the census's own facts before anything is derived:

- the frontmatter `name` parsed from the staged tree equals the
  censused name;
- the frontmatter `description`, parsed with gunsmith's own
  scalar rule (folded lines joined with a single space), has
  exactly the censused `description_len` (UTF-8 bytes — Rust
  `String::len`, gunsmith's measure);
- the census block and the verify block carry identical issue
  lists (the export derives both from one surface).

A failed assertion fails the adapter by name: frontmatter is
carried exactly as censused, or not at all.

Derived here, at generation (DESIGN §2.2): `content_sha256`
(the canonical whole-tree hash, local form — length-prefixed,
symlink-aware; gunsmith's tree hash of record supersedes it
when one lands, as the format specification records) and
`token_cost` (the estate counter, ceil(chars/4), over the
SKILL.md body plus the `references/` inventory, itemised).

Scope (DESIGN §2.2, and the filter discipline the solutions
pages established): only a skill whose frontmatter
`metadata.content_label` is `sfw` enters the snapshot's
entries. An
unlabelled skill is named in the snapshot's `excluded` list
with its reason. A skill labelled for the other lane is counted
in `excluded_adult` and never named here, because each lane's
skills are listed on its own registry only. Verification
verdicts are carried verbatim from the export's `skill_verify`
block; the withholding of malformed entries is the generator's
gate (DESIGN §4.2), not the adapter's.

Output: `registry/skills-snapshot.json` in the
`qompass-skill-index/1` envelope (§2.3), with a `derivation`
block recording the export's sha256, its source snapshot id,
and the staging host — any later reader can trace this
snapshot to exactly one census run.
"""

import argparse
import hashlib
import json
import math
import os
import re
import subprocess
import sys
import tarfile
from datetime import datetime, timezone
from io import BytesIO
from pathlib import Path

SITE_ROOT = Path(__file__).resolve().parent.parent
FORMAT = "qompass-skill-index/1"
EXPORT_FORMAT = "gunsmith-census-export/1"
PRIMO_SSH = Path.home() / "workspace" / "bin" / "primo-ssh"
DIR_NAME_OK = re.compile(r"^[A-Za-z0-9._-]+$")


def fail(msg):
    print(f"build-skill-snapshot: FAIL: {msg}", file=sys.stderr)
    return 1


# ------------------------------------------------------- frontmatter

def split_frontmatter(text):
    """(frontmatter, body) per gunsmith's split: a leading `---`
    block. Returns (None, text) when there is no block."""
    if text.startswith("\ufeff"):
        text = text[1:]
    if not text.startswith("---\n"):
        return None, text
    rest = text[4:]
    end = rest.find("\n---")
    if end == -1:
        return None, text
    return rest[:end], rest[end + 4:]


def gunsmith_scalar(frontmatter, key):
    """One top-level scalar, gunsmith's rule (skills.rs
    `frontmatter_scalar`): folded continuation lines (indented
    lines that follow) are joined with a single space; a block
    indicator (`>`, `>-`, `|`, `|-`) starts from empty; the
    joined value is trimmed and unquoted once."""
    lines = frontmatter.split("\n")
    i = 0
    while i < len(lines):
        line = lines[i]
        i += 1
        if not line.startswith(f"{key}:"):
            continue
        value = line[len(key) + 1:].strip()
        if value in (">", ">-", "|", "|-"):
            value = ""
        parts = [value]
        while i < len(lines) and lines[i][:1] in (" ", "\t"):
            parts.append(lines[i].strip())
            i += 1
        joined = " ".join(parts).strip()
        if len(joined) >= 2 and joined[0] == joined[-1] \
                and joined[0] in ("\"", "'"):
            joined = joined[1:-1]
        return joined
    return None


def parse_provenance(frontmatter):
    """The estate frontmatter fields the registry carries
    (metadata.origin_lane, metadata.content_label,
    metadata.evidence) — a YAML-subset read of top-level
    scalars plus the metadata map, as the stand-in census
    read them. Since the 2026-12-12 frontmatter fold (audit
    §11), origin_lane and content_label live under
    `metadata:`; they are surfaced here under their bare
    names so the snapshot's provenance shape is unchanged."""
    fields = {}
    evidence = {}
    section = None
    meta_indent = 2
    for line in frontmatter.split("\n"):
        if not line.strip() or line.lstrip().startswith("#"):
            continue
        indent = len(line) - len(line.lstrip(" "))
        stripped = line.strip()
        if ":" not in stripped:
            continue
        key, _, rest = stripped.partition(":")
        key, rest = key.strip(), rest.strip()
        if indent == 0:
            section = None
            if rest:
                fields[key] = rest.strip("\"'")
            elif key == "metadata":
                section = "metadata"
                meta_indent = None
            continue
        if meta_indent is None:
            meta_indent = indent
        if section == "metadata":
            if key == "evidence" and not rest:
                section = "evidence"
                continue
            if key in ("content_label", "origin_lane"):
                fields[key] = rest.strip("\"'")
            continue
        if section == "evidence":
            if indent <= meta_indent:
                # A metadata-level key following the evidence
                # map (the fold appends its keys at the end of
                # the metadata block).
                section = "metadata"
                if key in ("content_label", "origin_lane"):
                    fields[key] = rest.strip("\"'")
                continue
            evidence[key] = rest.strip("\"'")
    return fields, evidence


# ------------------------------------------------------------ census

def tree_hash(skill_dir):
    """The canonical whole-tree hash, local form: SHA-256 over
    the directory's files in byte-sorted relative-path order;
    per file, the digest takes the relative path (UTF-8), a
    NUL, the content length as 8-byte big-endian, then the
    content. A symlink hashes its target string in place of
    content. Empty directories do not contribute."""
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


def stage_trees(missing, staging_dir):
    """Pull the censused skill directories from primo in one
    tar stream. `missing` is a list of absolute census-host
    directory paths; each lands under staging/<dir_name>."""
    staging_dir.mkdir(parents=True, exist_ok=True)
    remote = "cd / && tar -cf - " + " ".join(
        "'" + p.lstrip("/") + "'" for p in missing)
    proc = subprocess.run([str(PRIMO_SSH), remote],
                          capture_output=True)
    if proc.returncode != 0:
        raise RuntimeError(
            f"primo-ssh staging failed rc={proc.returncode}: "
            f"{proc.stderr.decode(errors='replace')[:400]}")
    with tarfile.open(fileobj=BytesIO(proc.stdout)) as tar:
        tar.extractall(staging_dir / "raw")
    staged = {}
    for path in missing:
        src = staging_dir / "raw" / path.lstrip("/")
        dest = staging_dir / Path(path).name
        if dest.exists():
            import shutil
            shutil.rmtree(dest)
        src.rename(dest)
        staged[Path(path).name] = dest
    return staged


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--export", required=True,
                    help="gunsmith-census-export/1 document (JSON)")
    ap.add_argument("--out", default=str(
        SITE_ROOT / "registry" / "skills-snapshot.json"))
    ap.add_argument("--staging-dir", default="/tmp/qompass-skill-trees",
                    help="where censused trees are staged from primo")
    ap.add_argument("--generated-at", default=None,
                    help="pin the snapshot timestamp (UTC, "
                         "YYYY-MM-DDTHH:MM:SSZ); default: now")
    ap.add_argument("--names", help="registry/skill-names.json")
    ap.add_argument("--carry-from", default=None,
                    help="prior snapshot to carry entries from, for "
                         "homes the census host does not hold")
    ap.add_argument("--carry-home", action="append", default=[],
                    help="home whose prior entries are carried "
                         "verbatim when the export lacks them")
    ap.add_argument("--other-lane", action="append", default=[],
                    help="unlabelled skill that belongs to the other "
                         "lane: counted, never named")
    args = ap.parse_args()

    export_path = Path(args.export)
    export_bytes = export_path.read_bytes()
    export = json.loads(export_bytes)
    if export.get("format") != EXPORT_FORMAT:
        return fail(f"{export_path} is not {EXPORT_FORMAT} "
                    f"(format: {export.get('format')!r})")
    envelope = export["snapshot"]
    skills = [e for e in export["entries"] if e.get("kind") == "skill"]
    if not skills:
        return fail("the export censuses no skills")

    # Resolve every censused tree: a census path that exists on
    # this host is used in place; the rest are staged from primo.
    staging_dir = Path(args.staging_dir)
    local, missing = {}, []
    for e in skills:
        md_path = Path(e["census"]["path"])
        if md_path.is_file():
            local[e["census"]["dir_name"]] = md_path.parent
        else:
            if not DIR_NAME_OK.match(e["census"]["dir_name"]):
                return fail(f"census dir_name "
                            f"{e['census']['dir_name']!r} is not a "
                            f"safe directory name")
            missing.append(str(md_path.parent))
    staged = stage_trees(missing, staging_dir) if missing else {}
    trees = {**local, **staged}

    entries, excluded, adult = [], [], 0
    for e in sorted(skills, key=lambda x: x["census"]["name"]):
        census, verify = e["census"], e["verify"]
        name = census["name"]
        tree = trees[census["dir_name"]]
        text = (tree / "SKILL.md").read_text(
            encoding="utf-8", errors="replace")
        frontmatter, body = split_frontmatter(text)
        if frontmatter is None:
            return fail(f"{name}: staged SKILL.md has no "
                        f"frontmatter block")
        parsed_name = gunsmith_scalar(frontmatter, "name")
        if parsed_name != name:
            return fail(f"{name}: frontmatter name "
                        f"{parsed_name!r} != censused name")
        description = gunsmith_scalar(frontmatter, "description")
        if description is None:
            return fail(f"{name}: no description in frontmatter")
        desc_len = len(description.encode("utf-8"))
        if desc_len != census["description_len"]:
            return fail(f"{name}: parsed description is "
                        f"{desc_len} bytes, census says "
                        f"{census['description_len']} — the "
                        f"verbatim carry cannot be established")
        if census["issues"] != verify["issues"]:
            return fail(f"{name}: census issues "
                        f"{census['issues']} != verify issues "
                        f"{verify['issues']}")
        fields, evidence = parse_provenance(frontmatter)
        label = fields.get("content_label")
        if label in ("nsfw", "nsfw-pure") or (
                not label and name in args.other_lane):
            # Counted, never named: those skills are listed on
            # their own registry only.
            adult += 1
            continue
        if label != "sfw":
            reason = (f"content_label: {label}" if label
                      else "no content_label under metadata: "
                           "in frontmatter")
            excluded.append({"name": name,
                             "dir_name": census["dir_name"],
                             "home": census["home"],
                             "reason": reason})
            continue
        ref_chars = 0
        ref_dir = tree / "references"
        if ref_dir.is_dir():
            for path in sorted(ref_dir.rglob("*")):
                if path.is_file() and not path.is_symlink():
                    ref_chars += len(path.read_bytes())
        content_sha256 = tree_hash(tree)
        entries.append({
            "name": name,
            "dir_name": census["dir_name"],
            "home": census["home"],
            "description": description,
            "version": content_sha256[:12],
            "content_sha256": content_sha256,
            "token_cost": {
                "body": token_cost(len(body)),
                "references": token_cost(ref_chars),
                "total": token_cost(len(body))
                         + token_cost(ref_chars),
            },
            "verification": {
                "status": verify["verdict"],
                "issues": verify["issues"],
            },
            "provenance": {
                "origin_lane": fields.get("origin_lane", ""),
                "content_label": label,
                "evidence": {
                    "strength": evidence.get("strength", ""),
                    "supporting-families":
                        evidence.get("supporting-families", ""),
                    "maturity": evidence.get("maturity", ""),
                },
            },
            "history": [],
        })

    carried, carried_checked = [], None
    if args.carry_from:
        seen = {e["census"]["name"] for e in skills}
        prior = json.loads(Path(args.carry_from).read_text())
        carried_checked = prior["snapshot"]["generated_at"][:10]
        for e in prior["entries"]:
            if e["home"] in args.carry_home and e["name"] not in seen:
                entries.append({**e, "history": []})
                carried.append(e["name"])
        entries.sort(key=lambda e: e["name"])

    # The registry may assign a name of its own (registry/skill-names.json).
    # dir_name keeps the skill's own name, which stays valid as an alias.
    if args.names:
        assigned = json.loads(Path(args.names).read_text())["names"]
        for e in entries:
            e["name"] = assigned.get(e["dir_name"], {}).get("canonical", e["dir_name"])
        carried = [assigned.get(n, {}).get("canonical", n) for n in carried]
        entries.sort(key=lambda e: e["name"])

    generated_at = args.generated_at or datetime.now(
        timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    snapshot = {
        "format": FORMAT,
        "snapshot": {
            "generated_at": generated_at,
            "census_tool": "gunsmith",
            "census_version": envelope["census_version"],
            "source_snapshot_id": envelope["source_snapshot_id"],
        },
        "derivation": {
            "adapter": "build-skill-snapshot-from-export.py 1",
            "export_format": EXPORT_FORMAT,
            "export_sha256": hashlib.sha256(export_bytes).hexdigest(),
            "export_generated_at": envelope["generated_at"],
            "trees_staged_from": "primo (the census host), at the "
                                 "paths the census names",
            "assertions": "frontmatter name == censused name; "
                          "description byte length == censused "
                          "description_len; census issues == "
                          "verify issues — per skill, by name",
            "carried": {"homes": args.carry_home, "names": carried,
                        "checked_at": carried_checked},
        },
        "entries": entries,
        "excluded": excluded,
        "excluded_adult": adult,
    }
    out = Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(snapshot, indent=2,
                              ensure_ascii=False) + "\n",
                   encoding="utf-8")
    print(f"build-skill-snapshot: {len(entries)} entries, "
          f"{len(carried)} of them carried, {len(excluded)} excluded "
          f"(named), {adult} on the other lane (counted), census snapshot "
          f"{envelope['source_snapshot_id']}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
