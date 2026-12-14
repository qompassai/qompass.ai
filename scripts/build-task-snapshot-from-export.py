#!/usr/bin/env python3
"""Build the Tasks Registry snapshot from the cron task
census export (`cron-task-census-export/1`, produced by
`scripts/export-cron-tasks.py`).

The pattern is the skills adapter's (registry tranche T2;
DESIGN §2.2 / §4.1): the registry is a consumer of the census
export, not its owner, and this adapter is the only step that
touches the census host. For every task the export censuses,
it re-reads the definition file at the path the census names
(hatch, the census host — the definitions live there, so the
paths resolve in place when the adapter runs there) and
asserts the carry against the census's own facts before
anything is derived:

- the file's SHA-256 equals the censused `content_sha256`;
- the frontmatter `id` and `title`, parsed from the file with
  the estate's scalar rule, equal the censused values;
- the census block and the verify block carry identical
  issue lists (the export derives both from one surface).

A failed assertion fails the adapter by name: frontmatter is
carried exactly as censused, or not at all.

Scope (DESIGN §2.2 / §5.4, Bloch lane law): only a definition
whose censused `content_label` is `sfw` enters the snapshot's
entries. Every other censused definition is named in the
snapshot's `excluded` list with its reason — none is dropped
silently. Verification verdicts are carried verbatim from the
export's `verify` block; the withholding of malformed entries
is the generator's gate (DESIGN §4.2), not the adapter's.

Derived here, at generation: `version` (the content hash,
short form, as the skill surface derives its version) and
`schedule_text` — a deterministic one-line rendering of the
schedule exactly as the definition states it (per kind:
`runonce at <at> (<tz>)`, `interval every <every> from <at>
(<tz>)`, `daily at <time> (<tz>)`, `weekly on <dow> at <time>
(<tz>)`, `monthly on day <dom> at <time> (<tz>)`; any other
kind renders as its stated key/value pairs in census order).

Output: `registry/tasks-snapshot.json` in the
`qompass-task-index/1` envelope, with a `derivation` block
recording the export's sha256, its source snapshot id, and
the reading host — any later reader can trace this snapshot
to exactly one census run. The format is specified in
`registry/qompass-task-index-1.md`.
"""

import argparse
import hashlib
import json
import sys
from datetime import datetime, timezone
from pathlib import Path

SITE_ROOT = Path(__file__).resolve().parent.parent
FORMAT = "qompass-task-index/1"
EXPORT_FORMAT = "cron-task-census-export/1"


def fail(msg):
    print(f"build-task-snapshot: FAIL: {msg}", file=sys.stderr)
    return 1


# ------------------------------------------------------- frontmatter
# The estate frontmatter scalar rule, carried here the way the
# skills adapter carries gunsmith's: folded continuation lines
# joined with a single space; one pair of matching outer
# quotes stripped.

def split_frontmatter(text):
    """(frontmatter, body): a leading `---` block, or
    (None, text) when there is no block."""
    if text.startswith("\ufeff"):
        text = text[1:]
    if not text.startswith("---\n"):
        return None, text
    rest = text[4:]
    end = rest.find("\n---")
    if end == -1:
        return None, text
    return rest[:end], rest[end + 4:]


def top_scalar(frontmatter, key):
    """One top-level scalar by the estate rule, or None."""
    lines = frontmatter.split("\n")
    for i, line in enumerate(lines):
        if not line.startswith(f"{key}:"):
            continue
        value = line[len(key) + 1:].strip()
        if value in (">", ">-", "|", "|-"):
            value = ""
        parts = [value]
        j = i + 1
        while j < len(lines) and lines[j][:1] in (" ", "\t"):
            parts.append(lines[j].strip())
            j += 1
        joined = " ".join(p for p in parts if p != "").strip() \
            if value == "" else " ".join(parts).strip()
        if len(joined) >= 2 and joined[0] == joined[-1] \
                and joined[0] in ("\"", "'"):
            joined = joined[1:-1]
        return joined
    return None


# ------------------------------------------------------------ derive

def schedule_text(schedule):
    """The deterministic one-line rendering of a stated
    schedule (see the module docstring for the per-kind
    shapes). Missing components are omitted, never invented."""
    kind = schedule.get("kind", "")
    tz = schedule.get("timezone")
    zone = f" ({tz})" if tz else ""
    if kind == "runonce" and "at" in schedule:
        return f"runonce at {schedule['at']}{zone}"
    if kind == "interval" and "every" in schedule:
        anchor = f" from {schedule['at']}" \
            if "at" in schedule else ""
        return f"interval every {schedule['every']}" \
               f"{anchor}{zone}"
    if kind == "daily" and "time" in schedule:
        return f"daily at {schedule['time']}{zone}"
    if kind == "weekly" and "time" in schedule:
        days = f" on {schedule['dow']}" \
            if "dow" in schedule else ""
        return f"weekly{days} at {schedule['time']}{zone}"
    if kind == "monthly" and "time" in schedule:
        dom = f" on day {schedule['dom']}" \
            if "dom" in schedule else ""
        return f"monthly{dom} at {schedule['time']}{zone}"
    pairs = ", ".join(f"{k} {v}" for k, v in schedule.items())
    return pairs


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--export", required=True,
                    help="cron-task-census-export/1 document "
                         "(JSON)")
    ap.add_argument("--out", default=str(
        SITE_ROOT / "registry" / "tasks-snapshot.json"))
    ap.add_argument("--generated-at", default=None,
                    help="pin the snapshot timestamp (UTC, "
                         "YYYY-MM-DDTHH:MM:SSZ); default: now")
    args = ap.parse_args()

    export_path = Path(args.export)
    export_bytes = export_path.read_bytes()
    export = json.loads(export_bytes)
    if export.get("format") != EXPORT_FORMAT:
        return fail(f"{export_path} is not {EXPORT_FORMAT} "
                    f"(format: {export.get('format')!r})")
    envelope = export["snapshot"]
    tasks = [e for e in export["entries"]
             if e.get("kind") == "task"]
    if not tasks:
        return fail("the export censuses no tasks")

    entries, excluded = [], []
    for e in sorted(tasks, key=lambda x: x["name"]):
        census, verify = e["census"], e["verify"]
        name = e["name"]
        path = Path(census["path"])
        if not path.is_file():
            return fail(f"{name}: censused definition "
                        f"{census['path']} is not a file on "
                        f"this host — the adapter runs on the "
                        f"census host (hatch)")
        raw = path.read_bytes()
        digest = hashlib.sha256(raw).hexdigest()
        if digest != census["content_sha256"]:
            return fail(f"{name}: file sha256 {digest} != "
                        f"censused content_sha256 "
                        f"{census['content_sha256']} — the "
                        f"verbatim carry cannot be established")
        text = raw.decode("utf-8", errors="replace")
        frontmatter, _ = split_frontmatter(text)
        if frontmatter is None:
            return fail(f"{name}: definition has no "
                        f"frontmatter block")
        parsed_id = top_scalar(frontmatter, "id")
        if parsed_id != census["id"]:
            return fail(f"{name}: frontmatter id "
                        f"{parsed_id!r} != censused id "
                        f"{census['id']!r}")
        parsed_title = top_scalar(frontmatter, "title")
        if parsed_title == "":
            parsed_title = None
        if parsed_title != census["title"]:
            return fail(f"{name}: frontmatter title "
                        f"{parsed_title!r} != censused title "
                        f"{census['title']!r}")
        if census["issues"] != verify["issues"]:
            return fail(f"{name}: census issues "
                        f"{census['issues']} != verify issues "
                        f"{verify['issues']}")
        label = census["content_label"]
        if label != "sfw":
            reason = (f"content_label: {label}" if label
                      else "no content_label determined at "
                           "census")
            excluded.append({"name": name,
                             "id": census["id"],
                             "file_name": census["file_name"],
                             "home": census["home"],
                             "reason": reason})
            continue
        entries.append({
            "name": name,
            "id": census["id"],
            "file_name": census["file_name"],
            "home": census["home"],
            "source_path": census["path"],
            "title": census["title"],
            "mode": census["mode"],
            "enabled": census["enabled"],
            "schedule": census["schedule"],
            "schedule_text": schedule_text(census["schedule"]),
            "owner": census["owner"],
            "version": census["content_sha256"][:12],
            "content_sha256": census["content_sha256"],
            "verification": {
                "status": verify["verdict"],
                "issues": verify["issues"],
            },
            "provenance": {
                "content_label": label,
                "label_source": census["label_source"],
            },
            "history": [],
        })

    generated_at = args.generated_at or datetime.now(
        timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    snapshot = {
        "format": FORMAT,
        "snapshot": {
            "generated_at": generated_at,
            "census_tool": envelope["census_tool"],
            "census_version": envelope["census_version"],
            "source_snapshot_id": envelope["source_snapshot_id"],
        },
        "derivation": {
            "adapter": "build-task-snapshot-from-export.py 1",
            "export_format": EXPORT_FORMAT,
            "export_sha256": hashlib.sha256(
                export_bytes).hexdigest(),
            "export_generated_at": envelope["generated_at"],
            "definitions_read_from": "hatch (the census "
                                     "host), at the paths "
                                     "the census names",
            "assertions": "file sha256 == censused "
                          "content_sha256; frontmatter id and "
                          "title == censused values; census "
                          "issues == verify issues — per "
                          "definition, by name",
        },
        "entries": entries,
        "excluded": excluded,
    }
    out = Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(snapshot, indent=2,
                              ensure_ascii=False) + "\n",
                   encoding="utf-8")
    print(f"build-task-snapshot: {len(entries)} entries, "
          f"{len(excluded)} excluded (named), census snapshot "
          f"{envelope['source_snapshot_id']}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
