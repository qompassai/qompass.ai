#!/usr/bin/env python3
"""Regenerate src/orcid_data.rs from the live ORCID public record.

Usage: python3 scripts/fetch-orcid.py [orcid-id]
No credentials: the public API serves the public record. Output is sorted
newest first and capped at 100 works. Rust string literals are emitted via
json.dumps, whose escaping is compatible for our content.
"""
import json
import re
import sys
import urllib.request

ORCID = sys.argv[1] if len(sys.argv) > 1 else "0000-0002-0302-4812"
URL = f"https://pub.orcid.org/v3.0/{ORCID}/works"

# DOIs ORCID carries (via its Web of Science / Publons feed) that no
# registry resolves — Crossref, DataCite, and doi.org all return 404
# for them (checked 2026-11-24). Emitting one would put a dead DOI
# link on the page, so the doi field is blanked for exactly these and
# the works fall back to their record URLs. Matched case-insensitively:
# DOIs are case-insensitive and the record's casing varies.
UNRESOLVED_DOIS = {
    "10.1136/jim-2022-erm.154",
    "10.1136/jim-2022-erm.224",
    "10.1136/jim-2022-mw.79",
}


def fetch(url: str) -> dict:
    req = urllib.request.Request(url, headers={"Accept": "application/json"})
    with urllib.request.urlopen(req, timeout=30) as resp:
        return json.load(resp)


def title_key(title: str) -> str:
    """Identity key for a work: case, punctuation, and quoting are not
    distinctions (the same talk deposited twice differs exactly there)."""
    return re.sub(r"[^a-z0-9]+", " ", title.lower()).strip()


def record_rank(w: dict) -> tuple:
    """Which record of the same work to keep, best first: a record with a
    real venue (not the type echoed back) over one without; a typed work
    over 'other'; a publisher DOI over a ResearchGate deposit DOI
    (10.13140); then the later year."""
    real_venue = bool(w["venue"]) and w["venue"] != w["kind"] and w["venue"] != "other"
    kind_rank = {"journal-article": 0, "lecture-speech": 1, "data-set": 2, "preprint": 3}.get(w["kind"], 4)
    rg_doi = w["doi"].lower().startswith("10.13140/")
    try:
        year = int(w["year"] or 0)
    except ValueError:
        year = 0
    return (0 if real_venue else 1, kind_rank, 1 if rg_doi else 0, -year)


def dedupe(works: list) -> list:
    """Collapse records of the same work. ORCID groups works by shared
    external identifiers, so one work deposited under two different DOIs
    arrives as two groups and would render as two cards."""
    best = {}
    order = []
    for w in works:
        key = title_key(w["title"])
        if key not in best:
            best[key] = w
            order.append(key)
        elif record_rank(w) < record_rank(best[key]):
            print(f"dedupe: dropping {best[key]['title']!r} ({best[key]['year']}, {best[key]['doi'] or 'no DOI'}) "
                  f"in favour of {w['title']!r} ({w['year']}, {w['doi'] or 'no DOI'})")
            best[key] = w
        else:
            print(f"dedupe: dropping {w['title']!r} ({w['year']}, {w['doi'] or 'no DOI'}) "
                  f"in favour of {best[key]['title']!r} ({best[key]['year']}, {best[key]['doi'] or 'no DOI'})")
    return [best[key] for key in order]


def main() -> int:
    data = fetch(URL)
    works = []
    for group in data.get("group", []):
        summaries = group.get("work-summary") or []
        if not summaries:
            continue
        w = summaries[0]
        title = ((w.get("title") or {}).get("title") or {}).get("value", "").strip()
        if not title:
            continue
        venue = (w.get("journal-title") or {}).get("value", "") or w.get("type", "")
        work_type = w.get("type", "") or ""
        date = w.get("publication-date") or {}
        year = ((date.get("year") or {}).get("value") or "")
        doi = ""
        for ext in w.get("external-ids", {}).get("external-id", []):
            if ext.get("external-id-type") == "doi":
                doi = ext.get("external-id-value", "").strip()
                break
        for prefix in ("https://doi.org/", "http://doi.org/"):
            if doi.startswith(prefix):
                doi = doi[len(prefix):]
                break
        url = (w.get("url") or {}).get("value", "") or ""
        if not url:
            for ext in w.get("external-ids", {}).get("external-id", []):
                if ext.get("external-id-type") == "doi":
                    url = "https://doi.org/" + ext.get("external-id-value", "")
                    break
        if not url:
            url = f"https://orcid.org/{ORCID}"
        # ORCID records can carry http:// URLs (e.g. Scopus record links);
        # the site is https-only, so upgrade the emitted work URL.
        if url.startswith("http://"):
            url = "https://" + url[len("http://"):]
        if not doi:
            for prefix in ("https://doi.org/", "http://doi.org/"):
                if url.startswith(prefix):
                    doi = url[len(prefix):]
                    break
        if doi.lower() in UNRESOLVED_DOIS:
            doi = ""
        works.append(
            {
                "title": title,
                "venue": venue,
                "year": year,
                "url": url,
                "doi": doi,
                "kind": work_type,
            }
        )
    works = dedupe(works)
    works.sort(key=lambda x: x["year"], reverse=True)
    works = works[:100]

    lines = [
        "// ORCID works snapshot — regenerated by scripts/fetch-orcid.py at build time.",
        "// The Research page renders this list as its no-JS baseline; /js/orcid.js then",
        "// refreshes it live from the ORCID public API in the browser.",
        "pub struct Work {",
        "    pub title: &'static str,",
        "    pub url: &'static str,",
        "    pub venue: &'static str,",
        "    pub year: &'static str,",
        "    pub doi: &'static str,",
        "    pub kind: &'static str,",
        "}",
        "",
        "pub static WORKS: &[Work] = &[",
    ]
    for w in works:
        lines.append("    Work {")
        lines.append(f"        title: {json.dumps(w['title'], ensure_ascii=False)},")
        lines.append(f"        url: {json.dumps(w['url'], ensure_ascii=False)},")
        lines.append(f"        venue: {json.dumps(w['venue'], ensure_ascii=False)},")
        lines.append(f"        year: {json.dumps(w['year'], ensure_ascii=False)},")
        lines.append(f"        doi: {json.dumps(w['doi'], ensure_ascii=False)},")
        lines.append(f"        kind: {json.dumps(w['kind'], ensure_ascii=False)},")
        lines.append("    },")
    lines.append("];")
    lines.append("")
    out = "\n".join(lines)
    with open("src/orcid_data.rs", "w", encoding="utf-8") as fh:
        fh.write(out)
    print(f"wrote src/orcid_data.rs with {len(works)} works from ORCID {ORCID}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
