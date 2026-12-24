#!/usr/bin/env python3
"""Census the Zenodo DOI state of every MCP roster server.

Reads the DOIs of record from the site's MCP_LINKS table
(src/pages/mcp_pages.rs) and asks Zenodo's own API for each
record: does it resolve, what is its concept DOI (the citation
DOI of record — the version DOI in MCP_LINKS stamps one
release), and what title does the record carry. Emits
registry/doi-census.json, which scripts/generate-mcp-card-data.py
consumes. A DOI is claimed live only when the Zenodo API
answers for it — never from the links table alone.

Run from the repo root: python3 scripts/census-doi.py
Re-run when a member mints or re-stamps a DOI; the file is a
dated census, not a live feed.
"""
import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CHECKED_AT = "2026-12-24"


def zenodo_record(doi):
    rid = doi.rsplit(".", 1)[-1]
    r = subprocess.run(
        ["curl", "-s", "--max-time", "30", f"https://zenodo.org/api/records/{rid}"],
        capture_output=True, text=True,
    )
    try:
        d = json.loads(r.stdout)
    except Exception:
        return None
    if "doi" not in d:
        return None
    return d


def main():
    src = (ROOT / "src/pages/mcp_pages.rs").read_text()
    blocks = re.findall(r'links\(\s*"([a-z0-9-]+)",(.*?)\n    \)', src, re.S)
    out = {}
    for slug, body in blocks:
        m = re.search(r'"(10\.5281/[^"]+)"', body)
        if not m:
            out[slug] = {"state": "no-doi-of-record"}
            continue
        doi = m.group(1)
        rec = zenodo_record(doi)
        if rec is None:
            out[slug] = {"state": "unverified", "version_doi": doi}
            continue
        out[slug] = {
            "state": "resolves",
            "version_doi": doi,
            "concept_doi": rec.get("conceptdoi"),
            "record_title": (rec.get("metadata") or {}).get("title"),
        }
    doc = {"checked_at": CHECKED_AT, "source": "zenodo.org/api/records", "entries": out}
    (ROOT / "registry/doi-census.json").write_text(json.dumps(doc, indent=1) + "\n")
    states = {}
    for v in out.values():
        states[v["state"]] = states.get(v["state"], 0) + 1
    print(f"doi census: {len(out)} servers, states: {states}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
