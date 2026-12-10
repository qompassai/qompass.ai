#!/usr/bin/env python3
"""Generate the Research Rolodex artefacts from the entries file of record.

The rolodex ("What Changed the Work", a section of /research) is
content-as-data: the single source is the census's entries file
(~/workspace/qompass-registry-design-20261209/rolodex-entries.toml),
and this script turns it into the two generated artefacts the site
consumes — src/rolodex_data.rs (the baked data module the page
renders) and public/rolodex-index.json (the search/filter index
/js/rolodex.js fetches). Nobody hand-edits the generated files;
a wrong card is fixed in the entries file and regenerated.

Generation gates (ROLODEX.md §4, §6.3, §7 — failures are named in
the generation report, never silently dropped):

- Scope: an entry whose scope is not "qompass" FAILS THE BUILD.
  The qompass.ai rolodex carries Qompass AI effects only.
- Pointer: the change pointer's record must exist, and the
  decision id, where carried, must appear in it. A rotted pointer
  withholds the card.
- Link: the canonical link is derived from the identifier, never
  hand-typed, and probed. A link that does not resolve withholds
  the card. An HTTP 401/403 counts as resolved — the host answered
  and the artefact exists behind access control (a DOI landing on
  a paywalled publisher page is the standing case); the probe
  outcome is recorded either way.
"""

import argparse
import json
import sys
import tomllib
import urllib.error
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT_ENTRIES = (
    Path.home()
    / "workspace"
    / "qompass-registry-design-20261209"
    / "rolodex-entries.toml"
)

REQUIRED = [
    "id",
    "type",
    "title",
    "authors",
    "date",
    "identifier_kind",
    "identifier_display",
    "keywords",
    "change_note",
    "change_pointer_record",
    "change_pointer_label",
    "effect_date",
    "scope",
]

KIND_LABEL = {
    "paper": "PAPER",
    "preprint": "PREPRINT",
    "executive-order": "EXECUTIVE ORDER",
    "dataset": "DATASET",
    "model": "MODEL",
}

LINK_LABEL = {
    "paper": "Read the paper \u2197",
    "preprint": "Read the preprint \u2197",
    "executive-order": "The order \u2197",
    "dataset": "The dataset \u2197",
    "model": "The model \u2197",
}


def canonical_link(entry):
    kind = entry["identifier_kind"]
    ident = entry["identifier"].strip()
    if not ident:
        return None
    if kind == "doi":
        return f"https://doi.org/{ident}"
    if kind == "arxiv":
        return f"https://arxiv.org/abs/{ident}"
    if kind == "hf":
        return f"https://huggingface.co/{ident}"
    if kind == "url":
        return ident
    return None


PROBE_HEADERS = {
    # A browser-shaped request: some publisher hosts (LWW is the
    # standing case) drop connections from non-browser agents, which
    # would misreport a live DOI as dead.
    "User-Agent": (
        "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 "
        "(KHTML, like Gecko) Chrome/126.0 Safari/537.36"
    ),
    "Accept": "text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8",
    "Accept-Language": "en-US,en;q=0.9",
}


def probe(url):
    """Return (ok, outcome). ok=False only when the link does not resolve."""
    last = None
    for _attempt in range(2):
        req = urllib.request.Request(url, method="GET", headers=PROBE_HEADERS)
        try:
            with urllib.request.urlopen(req, timeout=20) as resp:
                return True, f"HTTP {resp.status} ({resp.geturl()})"
        except urllib.error.HTTPError as e:
            if e.code in (401, 403):
                return True, f"HTTP {e.code} (resolved; access-controlled)"
            return False, f"HTTP {e.code}"
        except Exception as e:  # DNS, TLS, timeout — retry once, then report.
            last = f"{type(e).__name__}: {e}"
    return False, last


def rust_str(value):
    out = (
        str(value)
        .replace("\\", "\\\\")
        .replace('"', '\\"')
        .replace("\n", "\\n")
        .replace("\r", "\\r")
        .replace("\t", "\\t")
    )
    return f'"{out}"'


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--entries", type=Path, default=DEFAULT_ENTRIES)
    ap.add_argument("--site-root", type=Path, default=ROOT)
    ap.add_argument(
        "--report",
        type=Path,
        default=None,
        help="generation report path (default: beside the entries file)",
    )
    ap.add_argument(
        "--no-probe",
        action="store_true",
        help="skip link probes (outcomes recorded as not probed)",
    )
    args = ap.parse_args()

    report_path = args.report or args.entries.with_name(
        "rolodex-generation-report.md"
    )
    report = [
        "# Rolodex generation report",
        "",
        f"Entries file: `{args.entries}`",
        f"Probes: {'skipped (--no-probe)' if args.no_probe else 'live'}",
        "",
    ]

    with open(args.entries, "rb") as f:
        data = tomllib.load(f)
    entries = data.get("entry", [])

    shipped = []
    withheld = []
    for entry in entries:
        eid = entry.get("id", "<missing id>")
        missing = [k for k in REQUIRED if k not in entry]
        if missing:
            print(f"generate-rolodex: entry {eid}: missing fields {missing}", file=sys.stderr)
            return 2
        if entry["type"] not in KIND_LABEL:
            print(f"generate-rolodex: entry {eid}: unknown type {entry['type']}", file=sys.stderr)
            return 2
        if entry["scope"] != "qompass":
            print(
                f"generate-rolodex: entry {eid}: scope is {entry['scope']!r}, "
                "not 'qompass' — the qompass.ai rolodex carries Qompass AI "
                "effects only (ROLODEX.md §7). Build failed.",
                file=sys.stderr,
            )
            return 2

        # Pointer gate: the record exists, and the decision id, where
        # carried, appears in it.
        record = Path(entry["change_pointer_record"]).expanduser()
        if not record.is_file():
            withheld.append((eid, f"change pointer record not found: {record}"))
            continue
        decision = entry.get("change_pointer_decision", "").strip()
        if decision and decision not in record.read_text(errors="replace"):
            withheld.append(
                (eid, f"decision id {decision!r} not found in {record}")
            )
            continue

        link = canonical_link(entry)
        if link is None:
            withheld.append(
                (eid, "no resolvable identifier — canonical link cannot be derived")
            )
            continue
        if args.no_probe:
            outcome = "not probed (--no-probe)"
        else:
            ok, outcome = probe(link)
            if not ok:
                withheld.append((eid, f"canonical link did not resolve: {link} — {outcome}"))
                continue
        entry = dict(entry)
        entry["_link"] = link
        entry["_probe"] = outcome
        shipped.append(entry)

    shipped.sort(key=lambda e: e["effect_date"], reverse=True)

    report.append(f"## Shipped ({len(shipped)})")
    report.append("")
    for e in shipped:
        report.append(
            f"- `{e['id']}` — {e['_link']} — probe: {e['_probe']}"
        )
    report.append("")
    report.append(f"## Withheld ({len(withheld)})")
    report.append("")
    if withheld:
        for eid, why in withheld:
            report.append(f"- `{eid}` — {why}")
    else:
        report.append("- none")
    report.append("")
    report_path.write_text("\n".join(report))

    # Baked data module.
    lines = [
        "// Research Rolodex snapshot — generated by scripts/generate-rolodex.py",
        "// from the entries file of record",
        "// (~/workspace/qompass-registry-design-20261209/rolodex-entries.toml).",
        "// Do not hand-edit; fix the entries file and regenerate.",
        "",
        "pub struct RolodexEntry {",
        "    pub id: &'static str,",
        "    pub kind: &'static str,",
        "    pub kind_label: &'static str,",
        "    pub title: &'static str,",
        "    pub authors: &'static str,",
        "    pub date: &'static str,",
        "    pub link: &'static str,",
        "    pub link_label: &'static str,",
        "    pub identifier_display: &'static str,",
        "    pub keywords: &'static [&'static str],",
        "    pub change_note: &'static str,",
        "    pub pointer: &'static str,",
        "    pub effect_date: &'static str,",
        "    pub effect_year: &'static str,",
        "}",
        "",
        "pub static ROLODEX: &[RolodexEntry] = &[",
    ]
    for e in shipped:
        kw = ", ".join(rust_str(k) for k in e["keywords"])
        lines += [
            "    RolodexEntry {",
            f"        id: {rust_str(e['id'])},",
            f"        kind: {rust_str(e['type'])},",
            f"        kind_label: {rust_str(KIND_LABEL[e['type']])},",
            f"        title: {rust_str(e['title'])},",
            f"        authors: {rust_str(e['authors'])},",
            f"        date: {rust_str(e['date'])},",
            f"        link: {rust_str(e['_link'])},",
            f"        link_label: {rust_str(LINK_LABEL[e['type']])},",
            f"        identifier_display: {rust_str(e['identifier_display'])},",
            f"        keywords: &[{kw}],",
            f"        change_note: {rust_str(e['change_note'])},",
            f"        pointer: {rust_str(e['change_pointer_label'])},",
            f"        effect_date: {rust_str(e['effect_date'])},",
            f"        effect_year: {rust_str(e['effect_date'][:4])},",
            "    },",
        ]
    lines += ["];", ""]
    (args.site_root / "src" / "rolodex_data.rs").write_text("\n".join(lines))

    # Search/filter index (the generate-search-index.py pattern at
    # section scale, ROLODEX.md §5.3).
    index = [
        {
            "id": e["id"],
            "anchor": f"rolodex-{e['id']}",
            "type": e["type"],
            "title": e["title"],
            "authors": e["authors"],
            "keywords": e["keywords"],
            "change_note": e["change_note"],
            "effect_date": e["effect_date"],
        }
        for e in shipped
    ]
    (args.site_root / "public" / "rolodex-index.json").write_text(
        json.dumps(index, indent=2, ensure_ascii=False) + "\n"
    )

    print(
        f"generate-rolodex: {len(shipped)} shipped, {len(withheld)} withheld; "
        f"report at {report_path}"
    )
    for eid, why in withheld:
        print(f"generate-rolodex: WITHHELD {eid}: {why}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
