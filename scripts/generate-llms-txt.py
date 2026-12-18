#!/usr/bin/env python3
"""Generate public/llms.txt — the llms.txt index of qompass.ai
(Conventions walk §12, Owner ruling 2026-12-12).

The llms.txt format (llmstxt.org) is a proposal, not a ratified
standard; the estate adopts it because its own agents are the
known consumer class. The file is a Markdown index — H1, a
blockquote summary, H2 sections of link lines — so an agent can
map the site without crawling HTML.

Sources are the site's own route inventory and data tables,
nothing else: the fixed routes scripts/prerender.sh ships, the
SOLUTIONS and MCP_SERVERS tables the pages render, the skills
snapshot and profiles the skill pages are generated from, the ready content pages (apps, projects,
manuscripts), the Tiger Style references, and the Field Notes
index. Nothing is hand-listed here that another table already
carries; a route whose sources carry no description is emitted
without one and named in this script's report — copy is never
invented to fill the gap.

Output is committed (public/llms.txt) like public/search-index.json;
scripts/prerender.sh regenerates it on every prerender and copies
it fresh into dist/, so the shipped file cannot drift from the
routes the same build prerenders.

Run from the repo root: python3 scripts/generate-llms-txt.py
"""
import glob
import importlib.util
import re
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "public" / "llms.txt"
ORIGIN = "https://qompass.ai"
MAX_DESC = 240

sys.dont_write_bytecode = True
sys.path.insert(0, str(ROOT / "scripts"))
import check_collisions  # noqa: E402
import skill_llms  # noqa: E402


def load_search_index_module():
    """Reuse generate-search-index.py's FIXED table (the fixed
    routes' titles and one-line summaries of record) instead of
    carrying a second copy that could drift from it."""
    path = ROOT / "scripts" / "generate-search-index.py"
    sys.dont_write_bytecode = True  # importing the sibling must not litter scripts/__pycache__
    spec = importlib.util.spec_from_file_location("generate_search_index", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def clean(text: str) -> str:
    """One line, whitespace-collapsed, bounded — the same
    treatment generate-search-index.py gives its summaries."""
    text = text.replace('\\"', '"').replace("\\n", " ")
    return re.sub(r"\s+", " ", text).strip()[:MAX_DESC]


def first_sentence(text: str) -> str:
    text = clean(text)
    match = re.match(r"(.+?[.!?])(\s|$)", text)
    if match and len(match.group(1)) >= 40:
        return match.group(1)
    return text


class Index:
    def __init__(self):
        self.sections = []  # [(name, [(title, url, desc|None)])]
        self.seen = set()
        self.no_desc = []
        self.no_title = []

    def section(self, name):
        entries = []
        self.sections.append((name, entries))
        return entries

    def add(self, entries, title, url, desc):
        if url in self.seen:
            return
        self.seen.add(url)
        if not title:
            self.no_title.append(url)
            title = url
        if desc:
            desc = clean(desc)
        else:
            desc = None
            self.no_desc.append(url)
        entries.append((title, url, desc))


def fixed_routes():
    """The static routes of record: the ROUTES array literal in
    scripts/prerender.sh — the same list the prerender ships."""
    text = (ROOT / "scripts" / "prerender.sh").read_text()
    match = re.search(r"^ROUTES=\(([^)]*)\)", text, re.M)
    if not match:
        raise SystemExit("generate-llms-txt: ROUTES array not found in prerender.sh")
    return re.findall(r'"([^"]+)"', match.group(1))


def component_title(route, filename, needle):
    """A fixed route's page title from its component's <Title>,
    for the routes generate-search-index.py's FIXED table does
    not carry. The suffix every page title shares is stripped."""
    text = (ROOT / "src" / "pages" / filename).read_text()
    match = re.search(r'<Title text="([^"]*' + re.escape(needle) + r'[^"]*)"', text)
    if not match:
        return None
    return re.sub(r"\s+-\s+Qompass AI$", "", match.group(1))


def pages_section(index, fixed_table):
    entries = index.section("Pages")
    by_url = {url: (title, summary) for title, url, summary, _kind in fixed_table}
    fallback_titles = {
        "/ontrack/privacy": ("ontrack_privacy.rs", "ONTrack Privacy"),
        "/light-show/testers": ("light_show.rs", "Test Light Show"),
    }
    for route in fixed_routes():
        title, desc = by_url.get(route, (None, None))
        if title is None and route in fallback_titles:
            filename, needle = fallback_titles[route]
            title = component_title(route, filename, needle)
        index.add(entries, title, route, desc)
    return entries


def solutions_section(index):
    entries = index.section("Solutions")
    services = (ROOT / "src/pages/compass_services.rs").read_text()
    sol_re = re.compile(
        r'sol\("([^"]+)",\s*"([^"]+)",\s*"[^"]+",\s*[NEWS],\s*Class::\w+,\s*(?:[^,]+),\s*"((?:[^"\\]|\\.)*)"\)'
    )
    for name, slug, blurb in sol_re.findall(services):
        index.add(entries, name, f"/solutions/{slug}", blurb)
    for path in sorted(glob.glob(str(ROOT / "content/apps/*.toml"))):
        with open(path, "rb") as fh:
            guide = tomllib.load(fh)
        if guide.get("ready"):
            index.add(entries, guide["name"], f"/solutions/{guide['slug']}", guide.get("summary", ""))
    for path in sorted(glob.glob(str(ROOT / "content/projects/*.toml"))):
        with open(path, "rb") as fh:
            page = tomllib.load(fh)
        if page.get("ready"):
            index.add(entries, page["name"], f"/solutions/{page['slug']}", first_sentence(page.get("abstract", "")))
    return entries


def mcp_section(index):
    entries = index.section("MCP Servers")
    mcp_section_text = (ROOT / "src/pages/registry_data.rs").read_text().split("MCP_SERVERS", 1)[-1]
    mcp_re = re.compile(
        r'mcp\(\s*"([^"]+)",\s*"((?:[^"\\]|\\.)*)",\s*"(?:[^"]+)",\s*"(?:[^"\\]|\\.)*",\s*(?:Some|None)',
        re.S,
    )
    for name, role in mcp_re.findall(mcp_section_text):
        slug = name.lower().replace(" ", "-")
        index.add(entries, f"{name} (MCP server)", f"/solutions/mcp/{slug}", role)
    index.add(
        entries,
        "The RE Toolchain: Ghidra, IDA, Hopper",
        "/solutions/mcp/fathom/re-history",
        "The reverse-engineering toolchain history that hangs off Fathom's MCP page.",
    )
    return entries


def skills_section():
    """The registry part, from the same snapshot and profiles the skill
    pages are generated from (see scripts/skill_llms.py)."""
    entries, profiles, cats, notes = skill_llms.load(ROOT)
    return skill_llms.rules_section(), [
        *skill_llms.skill_sections(
            entries, profiles, cats, notes,
            lambda e: f"{ORIGIN}/solutions/skills/{e['name']}",
            lambda e: f"curl -fsS {ORIGIN}/registry/skills/v1/{e['name']}.json",
        ),
        *skill_llms.gaps_section(notes),
    ], len(entries)


def research_section(index):
    entries = index.section("Research")
    data = (ROOT / "src/manuscript_data.rs").read_text()
    titles = {}
    for slug, title in re.findall(r'slug:\s*"([^"]+)",\s*title:\s*"((?:[^"\\]|\\.)*)"', data):
        titles[slug] = title.replace('\\"', '"')
    for path in sorted(glob.glob(str(ROOT / "content/manuscripts/*.toml"))):
        with open(path, "rb") as fh:
            page = tomllib.load(fh)
        if not page.get("ready"):
            continue
        slug = page["slug"]
        title = titles.get(slug)
        if title is None:
            print(f"generate-llms-txt: ready manuscript {slug} has no title in manuscript_data.rs", file=sys.stderr)
        index.add(entries, title, f"/research/{slug}", first_sentence(page.get("why", "")))
    return entries


def standards_section(index):
    entries = index.section("Standards")
    for path in sorted(glob.glob(str(ROOT / "content/tiger-style/*-reference.md"))):
        slug = Path(path).name[: -len("-reference.md")]
        text = Path(path).read_text()
        title_match = re.search(r"^#\s+(.+)$", text, re.M)
        title = title_match.group(1).strip() if title_match else None
        desc = None
        for para in re.split(r"\n\s*\n", text):
            para = para.strip()
            if para and not para.startswith("#"):
                desc = first_sentence(para)
                break
        index.add(entries, title, f"/standards/{slug}", desc)
    return entries


def field_notes_section(index):
    entries = index.section("Field Notes")
    text = (ROOT / "src/pages/field_service.rs").read_text()
    note_re = re.compile(
        r'NoteEntry\s*\{\s*slug:\s*"([^"]+)",\s*title:\s*"((?:[^"\\]|\\.)*)",\s*blurb:\s*"((?:[^"\\]|\\.)*)",?\s*\}',
        re.S,
    )
    for slug, title, blurb in note_re.findall(text):
        index.add(entries, title.replace('\\"', '"'), f"/field-notes/notes/{slug}", blurb)
    return entries


def render(index, rules, skills):
    lines = [
        "# Qompass AI",
        "",
        "> Qompass AI — navigating deep tech's murky waters: post-quantum security, local-first AI tooling, and the estate's MCP server and skill catalogues, from a one-person research and engineering practice.",
        "",
        "This index is generated by scripts/generate-llms-txt.py from the site's own route inventory and data tables, and is regenerated on every prerender (scripts/prerender.sh); it is never hand-edited. The llms.txt format is a proposal (llmstxt.org), not a ratified standard — it is published because the estate's own agents are its known consumer class.",
        "",
        "The Skills Registry lists every skill once, under its main category, after the site's own sections. The skills' own files are not published, so an Install command fetches the skill's public record (its facts as JSON), not the skill. The SKILL.md SHA-256 is the same value the skill's page shows; a skill carried over from an earlier census without its file says \"not on record\".",
        "",
        *rules,
    ]
    for name, entries in index.sections:
        lines.append(f"## {name}")
        lines.append("")
        for title, url, desc in entries:
            line = f"- [{title}]({ORIGIN}{url})"
            if desc:
                line += f": {desc}"
            lines.append(line)
        lines.append("")
    lines += skills
    return "\n".join(lines).rstrip() + "\n"


def main() -> int:
    search_index = load_search_index_module()
    index = Index()
    pages_section(index, search_index.FIXED)
    solutions_section(index)
    mcp_section(index)
    research_section(index)
    standards_section(index)
    field_notes_section(index)
    OUT.parent.mkdir(parents=True, exist_ok=True)
    rules, skills, count = skills_section()
    text = render(index, rules, skills)
    check_collisions.guard(ROOT, text)
    OUT.write_text(text)
    total = sum(len(entries) for _name, entries in index.sections)
    for name, entries in index.sections:
        print(f"llms.txt: {name}: {len(entries)} routes")
    print(f"llms.txt: {count} skills")
    print(f"llms.txt: {total} routes total -> {OUT} ({OUT.stat().st_size} bytes)")
    if index.no_desc:
        print(f"llms.txt: {len(index.no_desc)} routes carry no description in their sources (emitted without one):")
        for url in index.no_desc:
            print(f"  no-description: {url}")
    if index.no_title:
        print(f"llms.txt: {len(index.no_title)} routes carry no title in their sources (URL used as link text):")
        for url in index.no_title:
            print(f"  no-title: {url}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
