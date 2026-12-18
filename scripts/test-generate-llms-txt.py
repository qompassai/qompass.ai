#!/usr/bin/env python3
"""Gate proofs for scripts/generate-llms-txt.py (Conventions §12).

Cases:
  1. Fixture tree: every source class contributes its route —
     fixed (prerender.sh ROUTES), solution (SOLUTIONS), guide
     (ready app toml), MCP server (MCP_SERVERS), skill
     (registry/*.json), manuscript (ready toml + snapshot title),
     Tiger Style reference, Field Notes entry — and the fathom
     re-history route rides along.
  2. A route whose sources carry no description is emitted
     without one and NAMED in the generator's report (no copy
     is invented for it).
  3. Real tree: the emitted file parses as the proposal's shape
     (H1, blockquote summary, H2 sections, link lines), every
     URL is unique and absolute on the site origin, and every
     section is non-empty.
  4. Real tree: regeneration is deterministic — two runs are
     byte-identical.

Run: python3 scripts/test-generate-llms-txt.py  (exit 0 = all pass)
"""
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
GEN = ROOT / "scripts" / "generate-llms-txt.py"

FAILURES = []


def check(name, ok, detail=""):
    print(f"{'PASS' if ok else 'FAIL'}  {name}" + (f" — {detail}" if detail and not ok else ""))
    if not ok:
        FAILURES.append(name)


def write(path, text):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text)


def fixture_tree(base):
    write(base / "scripts" / "generate-search-index.py", "FIXED = []\n")
    shutil.copy(GEN, base / "scripts" / "generate-llms-txt.py")
    write(base / "scripts" / "prerender.sh", 'ROUTES=("/" "/bare")\n')
    write(
        base / "src/pages/compass_services.rs",
        'sol("Widget", "widget", "https://example.com", N, Class::App, V1, "A widget of record.")\n',
    )
    write(
        base / "src/pages/registry_data.rs",
        'pub const MCP_SERVERS: [McpServer; 1] = [\n    mcp("Test Server", "Does tests.", "a", "b", None),\n];\n',
    )
    for name in ("skill_llms.py", "check_collisions.py"):
        shutil.copy(ROOT / "scripts" / name, base / "scripts" / name)
    entry = {"name": "demo-skill", "dir_name": "demo-skill",
             "description": "A demo skill. Use when a demonstration of the registry is wanted."}
    profile = {"category": {"primary": "demo", "secondary": []}, "audit": {"skill_md_sha256": "ab" * 32},
               "environment": {"line": "jq; verified"}}
    write(base / "registry/skills-snapshot.json", json.dumps({"entries": [entry]}))
    write(base / "registry/skill-profiles.json",
          json.dumps({"categories": {"demo": {"name": "Demo"}}, "profiles": {"demo-skill": profile}}))
    write(base / "registry/skill-names.json", '{"names": {}}')
    write(base / "registry/skill-categories.json",
          json.dumps({"categories": {"demo": {"name": "Demo", "scope": "registry-local"}}}))
    write(base / "registry/category-near-duplicates.json", '{"rows": []}')
    # A changed llms.txt is only written after a check against the second registry.
    for name, data in (("skills-snapshot", {"entries": []}), ("skill-names", {"names": {}}),
                       ("skill-categories", {"categories": {}}), ("category-near-duplicates", {"rows": []})):
        write(base / f"second/registry/{name}.json", json.dumps(data))
    write(base / "registry/llms-notes.json", json.dumps({
        "format": "skill-llms-notes/1", "added_pairs": [], "rejected_pairs": [], "scopes": {},
        "gaps": [{"need": "Flying", "evidence": "nothing flies", "absent": ["aeroplane"]}]}))
    write(
        base / "src/manuscript_data.rs",
        'Manuscript { slug: "paper-one", title: "Paper One Title", },\n',
    )
    write(
        base / "content/manuscripts/paper-one.toml",
        'slug = "paper-one"\nready = true\nwhy = "Why this paper matters. More follows here."\n',
    )
    write(
        base / "content/apps/guide-one.toml",
        'slug = "guide-one"\nname = "Guide One"\nready = true\nsummary = "A guide of record."\n',
    )
    write(
        base / "content/tiger-style/demo-reference.md",
        "# Demo — the standard in full\n\nThe demo paragraph states the standard plainly and in full.\n",
    )
    write(
        base / "src/pages/field_service.rs",
        'NoteEntry {\n    slug: "demo-note",\n    title: "Demo Note",\n    blurb: "A demo blurb.",\n},\n',
    )
    write(base / "src/pages/ontrack_privacy.rs", '<Title text="ONTrack Privacy - Qompass AI" />\n')
    write(base / "src/pages/light_show.rs", '<Title text="Test Light Show - Qompass AI" />\n')


def run_generator(cwd):
    second = Path(cwd) / "second"  # only the fixture has one; the real file must not change
    env = {k: v for k, v in os.environ.items() if k != "SKILL_REGISTRY_OTHER"}
    return subprocess.run(
        [sys.executable, "scripts/generate-llms-txt.py"],
        cwd=cwd, capture_output=True, text=True,
        env={**env, "SKILL_REGISTRY_OTHER": str(second)} if second.is_dir() else env,
    )


def main() -> int:
    with tempfile.TemporaryDirectory() as tmp:
        base = Path(tmp)
        fixture_tree(base)
        proc = run_generator(base)
        check("fixture: generator exits 0", proc.returncode == 0, proc.stderr[-500:])
        out = (base / "public" / "llms.txt").read_text()
        for url in [
            "/solutions/widget",
            "/solutions/guide-one",
            "/solutions/mcp/test-server",
            "/solutions/mcp/fathom/re-history",
            "/solutions/skills/demo-skill",
            "/research/paper-one",
            "/standards/demo",
            "/field-notes/notes/demo-note",
        ]:
            check(f"fixture: route listed {url}", f"](https://qompass.ai{url})" in out)
        check(
            "fixture: manuscript title comes from the snapshot",
            "[Paper One Title](https://qompass.ai/research/paper-one)" in out,
        )
        check(
            "fixture: description-less route named in report",
            "no-description: /bare" in proc.stdout,
        )
        check(
            "fixture: description-less route emitted without a description",
            "- [/bare](https://qompass.ai/bare)\n" in out,
        )

    proc = run_generator(ROOT)
    check("real: generator exits 0", proc.returncode == 0, proc.stderr[-500:])
    text = (ROOT / "public" / "llms.txt").read_text()
    lines = text.splitlines()
    check("real: H1 first", lines[0] == "# Qompass AI")
    check("real: blockquote summary", any(line.startswith("> ") for line in lines[:6]))
    sections = [line[3:] for line in lines if line.startswith("## ")]
    check(
        "real: sections of record, in order",
        sections[:7] == ["Selection rules", "Pages", "Solutions", "MCP Servers", "Research", "Standards", "Field Notes"]
        and all(s.startswith("Skills: ") for s in sections[7:-1]) and sections[-1] == "No skill covers",
        str(sections),
    )
    link_re = re.compile(r"^- \[(.+)\]\((https://qompass\.ai/[^)]*)\)(: .+)?$")
    links = [line for line in lines if line.startswith("- [")]
    bad = [line for line in links if not link_re.match(line)]
    check("real: every link line parses", not bad, str(bad[:3]))
    urls = [link_re.match(line).group(2) for line in links]
    check("real: URLs unique", len(urls) == len(set(urls)), f"{len(urls)} links, {len(set(urls))} unique")
    per_section = {}
    current = None
    for line in lines:
        if line.startswith("## "):
            current = line[3:]
            per_section[current] = 0
        elif line.startswith("- [") and current:
            per_section[current] += 1
    check("real: every section non-empty",
          all(per_section[name] > 0 for name in sections if name not in ("Selection rules", "No skill covers")),
          str(per_section))
    for url in ["/", "/solutions/skills", "/solutions/mcp/fathom", "/field-notes/notes/tia-598-color-code", "/standards/adapters"]:
        check(f"real: route listed {url}", f"](https://qompass.ai{url})" in text)

    first = (ROOT / "public" / "llms.txt").read_bytes()
    proc2 = run_generator(ROOT)
    second = (ROOT / "public" / "llms.txt").read_bytes()
    check("real: regeneration deterministic", proc2.returncode == 0 and first == second)

    print(f"\n{len(FAILURES)} failure(s)" if FAILURES else "\nall gate proofs pass")
    return 1 if FAILURES else 0


if __name__ == "__main__":
    sys.exit(main())
