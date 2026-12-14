#!/usr/bin/env python3
"""Census the estate's cron task definitions into one
hash-identified export document (`cron-task-census-export/1`).

The census of record for tasks is the scheduled-job definition
files under `~/workspace/cron.d/` on hatch — the definition
adopted by the fleet merge audit's registry census (P0b: "Tasks
— definition adopted: scheduled job definition files under
`~/workspace/cron.d/` are the estate's task definitions of
record on hatch", 136 files, all GAP for want of a registry
surface). No estate tool censused them before this exporter:
gunsmith's census export (`gunsmith-census-export/1`) covers
fleet members and skills only. This exporter follows that
export's envelope discipline exactly — one document, a
`source_snapshot_id` that is `sha256:<hex>` over the canonical
JSON (object keys sorted recursively) of `{entries}`, the
timestamp carried as envelope, not content — so the registry's
snapshot adapter consumes it the way it consumes the gunsmith
export: the registry is a consumer of the census, not its
owner.

Per definition file, the census carries the facts the registry
asserts against, all read mechanically from the file itself:

- `id`, `title`, `mode`, `enabled`, `owner` — top-level
  frontmatter scalars, read with the estate's frontmatter
  scalar rule (folded continuation lines joined with a single
  space; one pair of matching outer quotes stripped);
- `schedule` — the raw scalar map as written (kind / timezone
  / at / every / time / dow / dom; list scalars are carried as
  their comma-joined items, e.g. `[Tue, Fri]` -> `Tue, Fri`);
- `content_sha256` — SHA-256 over the file's bytes;
- `content_label` — the definition's Bloch label: an explicit
  `metadata.content_label` when the frontmatter carries one,
  else the home rule (cron.d on hatch is the qompassai lane's
  own task store, labelled `sfw` — the labelling the P0b
  census applied to all 136), with `label_source` recording
  which of the two produced it, per entry.

Identity: a task definition's identity of record is its file
(the P0b rule), because the frontmatter `id` is not unique —
archived re-dispatch copies share ids (118 distinct ids over
136 files at the 2026-12-14 census). An entry's `name` is the
file name minus a trailing `.md`; the four archive copies
renamed with a `.md.<epoch>` suffix keep that suffix in their
name, so every name is unique.

The `verify` block is this census's own verdict surface (the
`skill_verify` analogue): `well-formed` iff the frontmatter
parses to a mapping, `id` is present and equals the filename
stem before `__`, `mode` is present, and `schedule.kind` is
present. One derivation produces the issue list, so
`census.issues` and `verify.issues` are identical by
construction. A missing `title` is an issue, not a
malformation — the definition system runs title-less
definitions of record (e.g. `heartbeat`, mode `heartbeat`).

The exporter is read-only: it writes nothing but the export
document it is asked for, and it never runs a definition.

Output: a `cron-task-census-export/1` document (JSON).
"""

import argparse
import hashlib
import json
import sys
from datetime import datetime, timezone
from pathlib import Path

FORMAT = "cron-task-census-export/1"
CENSUS_TOOL = "export-cron-tasks"
CENSUS_VERSION = "1"
HOME = "cron.d"
# Bound of record, named as gunsmith's export names its own:
# a runaway census fails typed instead of emitting without
# limit.
ENTRIES_MAX = 100_000
SCHEDULE_KEYS = ("kind", "timezone", "at", "every", "time",
                 "dow", "dom")


def fail(msg):
    print(f"export-cron-tasks: FAIL: {msg}", file=sys.stderr)
    return 1


# ------------------------------------------------------- frontmatter

def split_frontmatter(text):
    """(frontmatter, body) per the estate split: a leading
    `---` block. Returns (None, text) when there is no block."""
    if text.startswith("\ufeff"):
        text = text[1:]
    if not text.startswith("---\n"):
        return None, text
    rest = text[4:]
    end = rest.find("\n---")
    if end == -1:
        return None, text
    return rest[:end], rest[end + 4:]


def _scalar_value(lines, i, raw, key_indent):
    """Resolve one scalar value starting at line index i (the
    line the key was on): a block indicator (`>`, `>-`, `|`,
    `|-`) or an empty value folds the following lines that are
    indented deeper than the key in, joined with a single
    space; the joined value is trimmed and unquoted once.
    Returns (value, next_i). Lines at or above the key's own
    indent are never consumed — they are siblings, not
    continuations."""
    value = raw.strip()
    if value in (">", ">-", "|", "|-"):
        value = ""
    parts = [value]
    j = i + 1
    while j < len(lines):
        line = lines[j]
        if line.strip() == "":
            break
        indent = len(line) - len(line.lstrip(" "))
        if indent <= key_indent:
            break
        parts.append(line.strip())
        j += 1
    joined = " ".join(p for p in parts if p != "").strip() \
        if value == "" else " ".join(parts).strip()
    if len(joined) >= 2 and joined[0] == joined[-1] \
            and joined[0] in ("\"", "'"):
        joined = joined[1:-1]
    return joined, j


def top_scalar(frontmatter, key):
    """One top-level scalar by the estate rule, or None."""
    lines = frontmatter.split("\n")
    for i, line in enumerate(lines):
        if line.startswith(f"{key}:"):
            value, _ = _scalar_value(lines, i,
                                     line[len(key) + 1:], 0)
            return value
    return None


def block_map(frontmatter, block):
    """The raw scalar map of one top-level block (`schedule:`,
    `metadata:`): its keys are the block's least-indented
    entries; values are raw scalars by the same rule, with
    list scalars (`[a, b]`) carried as comma-joined items."""
    lines = frontmatter.split("\n")
    start = None
    for i, line in enumerate(lines):
        if line == f"{block}:" or line.startswith(f"{block}: "):
            if line == f"{block}:":
                start = i
            break
    if start is None:
        return {}
    out = {}
    i = start + 1
    base_indent = None
    while i < len(lines):
        line = lines[i]
        if line.strip() == "":
            i += 1
            continue
        indent = len(line) - len(line.lstrip(" "))
        if indent == 0:
            break
        if base_indent is None:
            base_indent = indent
        if indent == base_indent and ":" in line:
            key, _, raw = line.strip().partition(":")
            value, i = _scalar_value(lines, i, raw,
                                     base_indent)
            if value.startswith("[") and value.endswith("]"):
                inner = value[1:-1].strip()
                value = ", ".join(p.strip().strip("\"'")
                                  for p in inner.split(",")
                                  if p.strip() != "")
            out[key.strip()] = value
            continue
        i += 1
    return out


def canonical_json(obj):
    """The canonical JSON of record: object keys sorted
    recursively, no insignificant whitespace."""
    return json.dumps(obj, sort_keys=True,
                      separators=(",", ":"),
                      ensure_ascii=False)


# ------------------------------------------------------------ census

def census_file(path, cron_dir):
    """The census + verify entry for one definition file."""
    file_name = path.name
    name = file_name[:-3] if file_name.endswith(".md") \
        else file_name
    stem = file_name.split("__")[0]
    raw = path.read_bytes()
    content_sha256 = hashlib.sha256(raw).hexdigest()
    text = raw.decode("utf-8", errors="replace")
    frontmatter, _ = split_frontmatter(text)

    issues = []
    if frontmatter is None:
        issues.append("no frontmatter block")
        census = {
            "id": None, "title": None, "mode": None,
            "enabled": None, "schedule": {}, "owner": "",
            "path": str(path), "file_name": file_name,
            "home": HOME, "content_sha256": content_sha256,
            "content_label": None, "label_source": None,
            "format_ok": False, "issues": issues,
        }
        return {"kind": "task", "name": name, "census": census,
                "verify": {"verdict": "malformed",
                           "issues": issues}}

    fid = top_scalar(frontmatter, "id")
    title = top_scalar(frontmatter, "title")
    mode = top_scalar(frontmatter, "mode")
    enabled_raw = top_scalar(frontmatter, "enabled")
    owner = top_scalar(frontmatter, "owner") or ""
    schedule_all = block_map(frontmatter, "schedule")
    schedule = {k: schedule_all[k] for k in SCHEDULE_KEYS
                if k in schedule_all}
    metadata = block_map(frontmatter, "metadata")

    format_ok = True
    if fid is None or fid == "":
        issues.append("frontmatter carries no id")
        format_ok = False
    if mode is None or mode == "":
        issues.append("frontmatter carries no mode")
        format_ok = False
    if "kind" not in schedule:
        issues.append("frontmatter schedule carries no kind")
        format_ok = False
    if title is None or title == "":
        title = None
        issues.append("frontmatter carries no title")
    if fid is not None and fid != stem:
        issues.append(f"frontmatter id {fid!r} != filename "
                      f"stem {stem!r}")
    enabled = {"true": True, "false": False}.get(
        (enabled_raw or "").lower())

    if "content_label" in metadata:
        label = metadata["content_label"]
        label_source = "frontmatter"
    else:
        label = "sfw"
        label_source = "home-default"

    well_formed = format_ok and fid == stem
    census = {
        "id": fid, "title": title, "mode": mode,
        "enabled": enabled, "schedule": schedule,
        "owner": owner, "path": str(path),
        "file_name": file_name, "home": HOME,
        "content_sha256": content_sha256,
        "content_label": label, "label_source": label_source,
        "format_ok": format_ok, "issues": issues,
    }
    return {"kind": "task", "name": name, "census": census,
            "verify": {
                "verdict": "well-formed" if well_formed
                           else "malformed",
                "issues": issues,
            }}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--cron-dir",
                    default=str(Path.home() / "workspace"
                                / "cron.d"),
                    help="the task definition tree to census")
    ap.add_argument("--out", required=True,
                    help="where to write the export document")
    ap.add_argument("--generated-at", default=None,
                    help="pin the export timestamp (UTC, "
                         "YYYY-MM-DDTHH:MM:SSZ); default: now")
    args = ap.parse_args()

    cron_dir = Path(args.cron_dir)
    if not cron_dir.is_dir():
        return fail(f"{cron_dir} is not a directory")
    files = sorted(
        (p for p in cron_dir.rglob("*") if p.is_file()),
        key=lambda p: p.relative_to(cron_dir)
        .as_posix().encode())
    if not files:
        return fail(f"{cron_dir} holds no definition files")
    if len(files) > ENTRIES_MAX:
        return fail(f"census would carry {len(files)} entries "
                    f"(bound {ENTRIES_MAX})")

    entries = [census_file(p, cron_dir) for p in files]
    entries.sort(key=lambda e: e["name"])
    seen, dupes = set(), set()
    for e in entries:
        if e["name"] in seen:
            dupes.add(e["name"])
        seen.add(e["name"])
    if dupes:
        return fail("entry names are not unique: "
                    + ", ".join(sorted(dupes)))

    core = {"entries": entries}
    source_snapshot_id = "sha256:" + hashlib.sha256(
        canonical_json(core).encode("utf-8")).hexdigest()
    generated_at = args.generated_at or datetime.now(
        timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    export = {
        "format": FORMAT,
        "snapshot": {
            "generated_at": generated_at,
            "census_tool": CENSUS_TOOL,
            "census_version": CENSUS_VERSION,
            "source_snapshot_id": source_snapshot_id,
        },
        "entries": entries,
        "summary": {"task_count": len(entries)},
    }
    out = Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(export, indent=2,
                              ensure_ascii=False) + "\n",
                   encoding="utf-8")
    malformed = sum(1 for e in entries
                    if e["verify"]["verdict"] != "well-formed")
    print(f"export-cron-tasks: {len(entries)} task definitions "
          f"censused ({malformed} malformed), snapshot "
          f"{source_snapshot_id}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
