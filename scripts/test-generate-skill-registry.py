#!/usr/bin/env python3
"""Gate proofs for the Skills Registry generator (registry
tranche T2; DESIGN §4.2 / §6 T2 gate).

Each proof runs `generate-skill-registry.py` against a
synthetic snapshot in a temporary tree and checks one gate:

1. a planted malformed entry is withheld from every output
   and named in the generation report;
2. a planted NSFW-labelled entry in the snapshot's entry
   list fails the build by name (the scope gate);
3. the index and the per-entry documents agree byte-for-byte
   on their shared fields, and the token-cost total matches;
4. frontmatter data is carried verbatim: the snapshot's
   description reaches the per-entry document byte-identical;
5. the removal guard: a prior entry that disappears unnamed
   fails the build by name; named via --allow-removal it
   passes and is named in the report;
6. determinism: two runs over the same inputs are
   byte-identical across every output;
7. the profile gate: no profile, an unknown category, neither
   a demo nor a reason, a missing, altered or oversized demo,
   and a review claimed without a record each fail by name;
8. the adapter counts other-lane skills without naming them,
   reads labels at any indent, and carries only named homes;
9. the profile builder keeps a review only while the file is
   unchanged, quotes evidence for flags, and redacts;
10. the committed data agrees: snapshot, profiles, records,
   index and demo files cover the same skills.

Run: python3 scripts/test-generate-skill-registry.py
"""

import hashlib
import importlib.util
import json
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
GEN = ROOT / "scripts" / "generate-skill-registry.py"

failures = []


def check(cond, label, detail=""):
    print(f"{'PASS' if cond else 'FAIL'}: {label} {detail}")
    if not cond:
        failures.append(label)


def entry(name, label="sfw", status="well-formed", issues=None,
          description=None, sha=None):
    sha = sha or ("ab" * 32)
    return {
        "name": name,
        "dir_name": name,
        "home": "custom-skills",
        "description": description or f"Description of {name}.",
        "version": sha[:12],
        "content_sha256": sha,
        "token_cost": {"body": 10, "references": 5, "total": 15},
        "verification": {"status": status, "issues": issues or []},
        "provenance": {
            "origin_lane": "test",
            "content_label": label,
            "evidence": {"strength": "", "supporting-families": "",
                         "maturity": ""},
        },
        "history": [],
    }


def snapshot(entries, excluded=None, snapshot_id="sha256:test",
             generated_at="2026-01-01T00:00:00Z"):
    return {
        "format": "qompass-skill-index/1",
        "snapshot": {
            "generated_at": generated_at,
            "census_tool": "gunsmith",
            "census_version": "0.0.0-test",
            "source_snapshot_id": snapshot_id,
        },
        "entries": entries,
        "excluded": excluded or [],
    }


def profile(e, **over):
    p = {"category": {"primary": "craft", "secondary": [], "source": "registry"},
         "steps": {"kind": "steps", "items": ["One.", "Two."]},
         "audit": {"format": e["verification"], "format_checked": "2026-01-01",
                   "skill_md_sha256": None, "provenance": None, "flags": None,
                   "adapt": None, "review": None, "status": "unaudited"},
         "chosen_for": "",
         "environment": {"rows": [["Nix flake", "Yes"]]},
         "demo": {"none": "No demo was made."}}
    p.update(over)
    return p


def run_gen(snap, prior=None, allow_removal=(), over=None, assets=None):
    """Run the generator in a fresh temp tree; return
    (returncode, stderr, out_dir)."""
    tmp = Path(tempfile.mkdtemp(prefix="skill-gen-test-"))
    snap_path = tmp / "snapshot.json"
    snap_path.write_text(json.dumps(snap), encoding="utf-8")
    over = over or {}
    (tmp / "skill-profiles.json").write_text(json.dumps({
        "format": "skill-profile/1", "checked_at": "2026-01-01",
        "demo_cap_bytes": 100,
        "categories": {"craft": {"name": "Craft", "description": "Craft."}},
        "profiles": {e["name"]: profile(e, **over.get(e["name"], {}))
                     for e in snap["entries"] if over.get(e["name"], {}) is not None},
    }), encoding="utf-8")
    demos = tmp / "public" / "registry" / "skills" / "demos"
    demos.mkdir(parents=True)
    for name, data in (assets or {}).items():
        (demos / name).write_bytes(data)
    cmd = [sys.executable, str(GEN), "--snapshot", str(snap_path),
           "--out-dir", str(tmp), "--assets-root", str(tmp),
           "--corpus", str(tmp / "no-corpus")]
    if prior is not None:
        prior_path = tmp / "prior.json"
        prior_path.write_text(json.dumps(prior), encoding="utf-8")
        cmd += ["--prior", str(prior_path)]
    for name in allow_removal:
        cmd += ["--allow-removal", name]
    proc = subprocess.run(cmd, capture_output=True, text=True)
    return proc.returncode, proc.stderr, tmp


def outputs(out_dir):
    base = out_dir / "public" / "registry" / "skills" / "v1"
    index = json.loads((base / "index.json").read_text())
    docs = {p.stem: json.loads(p.read_text())
            for p in base.glob("*.json") if p.name != "index.json"}
    report = (out_dir / "registry"
              / "skills-generation-report.md").read_text()
    data = (out_dir / "src" / "pages"
            / "skill_registry_data.rs").read_text()
    return index, docs, report, data


def main():
    # 1 — malformed is withheld and named.
    snap = snapshot([
        entry("good-skill"),
        entry("bad-skill", status="malformed",
              issues=["frontmatter has no name"]),
    ])
    rc, err, tmp = run_gen(snap)
    index, docs, report, data = outputs(tmp)
    check(rc == 0
          and [e["name"] for e in index["entries"]] == ["good-skill"]
          and "bad-skill" not in docs
          and "bad-skill" not in data
          and "`bad-skill`" in report
          and "frontmatter has no name" in report,
          "planted malformed entry withheld + named")

    # 2 — NSFW-labelled entry in the entry list fails by name.
    snap = snapshot([entry("dark-skill", label="nsfw")])
    rc, err, tmp = run_gen(snap)
    check(rc != 0 and "dark-skill" in err,
          "planted NSFW-labelled entry fails the build by name")

    # 3 — index / per-entry agreement on shared fields.
    snap = snapshot([entry("alpha"), entry("beta")])
    rc, err, tmp = run_gen(snap)
    index, docs, report, data = outputs(tmp)
    agree = rc == 0 and all(
        docs[s["name"]]["entry"][k] == s[k]
        and docs[s["name"]]["entry"]["token_cost"]["total"]
        == s["token_cost"]
        and docs[s["name"]]["entry"]["verification"]["status"]
        == s["verification"]
        for s in index["entries"]
        for k in ("name", "description", "version", "content_sha256"))
    check(agree, "index and per-entry documents agree on "
                 "shared fields")

    # 4 — verbatim carry of the description.
    desc = "Folded description — with punctuation,  spaces,\n" \
           "and a newline the snapshot carries as-is."
    snap = snapshot([entry("verbatim-skill", description=desc)])
    rc, err, tmp = run_gen(snap)
    index, docs, report, data = outputs(tmp)
    check(rc == 0
          and docs["verbatim-skill"]["entry"]["description"] == desc
          and index["entries"][0]["description"] == desc,
          "description carried byte-identical into both documents")

    # 5 — removal guard.
    prior = snapshot([entry("kept"), entry("retired")],
                     snapshot_id="sha256:prior")
    now = snapshot([entry("kept")], snapshot_id="sha256:now")
    rc, err, tmp = run_gen(now, prior=prior)
    unnamed_fails = rc != 0 and "retired" in err
    rc2, err2, tmp2 = run_gen(now, prior=prior,
                              allow_removal=("retired",))
    index2, docs2, report2, data2 = outputs(tmp2)
    check(unnamed_fails and rc2 == 0 and "`retired`" in report2,
          "removal guard: unnamed removal fails, named passes "
          "+ is reported")

    # 6 — determinism.
    snap = snapshot([entry("alpha"), entry("beta")])
    rc1, _, tmp1 = run_gen(snap)
    rc2, _, tmp2 = run_gen(snap)
    def tree_bytes(root):
        return {str(p.relative_to(root)): p.read_bytes()
                for p in sorted(root.rglob("*")) if p.is_file()
                and p.name not in ("snapshot.json", "prior.json")}
    check(rc1 == 0 and rc2 == 0
          and tree_bytes(tmp1) == tree_bytes(tmp2),
          "two runs over the same snapshot are byte-identical")

    # 7 — the profile gate.
    snap = snapshot([entry("alpha")])
    gif = b"GIF89a-demo"
    demo = {"file": "a.gif", "poster": "a.webp", "bytes": len(gif),
            "sha256": hashlib.sha256(gif).hexdigest(), "seconds": 1.0,
            "recorded": "2026-01-01", "caption": "A run.", "network": False}
    files = {"a.gif": gif, "a.webp": b"poster"}
    rc, err, tmp = run_gen(snap, over={"alpha": {"demo": demo}}, assets=files)
    check(rc == 0 and outputs(tmp)[0]["entries"][0]["demo"] is True,
          "a good demo is published")
    audit = profile(snap["entries"][0])["audit"]
    big = b"x" * 101
    for label, over, assets, needle in [
            ("missing profile", None, {}, "no profile"),
            ("unknown category", {"category": {"primary": "nope", "secondary": [], "source": "registry"}},
             {}, "unknown category"),
            ("neither demo nor reason", {"demo": {"none": ""}}, {}, "no demo and no reason"),
            ("missing demo file", {"demo": demo}, {"a.gif": gif}, "is missing"),
            ("altered demo file", {"demo": demo}, {**files, "a.gif": b"other"}, "does not match"),
            ("oversized demo", {"demo": {**demo, "sha256": hashlib.sha256(big).hexdigest()}},
             {**files, "a.gif": big}, "cap 100"),
            ("review claimed without a record", {"audit": {**audit, "status": "reviewed"}},
             {}, "without its review"),
            ("profile verdict differs", {"audit": {**audit, "format": {"status": "x", "issues": []}}},
             {}, "not the snapshot's")]:
        rc, err, _ = run_gen(snap, over={"alpha": over}, assets=assets)
        check(rc != 0 and needle in err and "alpha" in err, f"refused: {label}")

    adapter_proofs()
    builder_proofs()
    committed_data_proof()
    print(f"\nFAILURES: {failures}" if failures else "\nall gate proofs passed")
    return 1 if failures else 0


def skill_file(root, name, meta, body="Body.\n", description="Does a thing."):
    (root / name).mkdir(parents=True)
    path = root / name / "SKILL.md"
    path.write_text(f"---\nname: {name}\ndescription: {description}\n{meta}---\n{body}", encoding="utf-8")
    return path


def adapter_proofs():
    tmp = Path(tempfile.mkdtemp(prefix="skill-adapter-test-"))
    metas = {"two": "metadata:\n  content_label: sfw\n",
             "four": "metadata:\n    evidence:\n        strength: reviewer\n    content_label: sfw\n",
             "other-lane": "metadata:\n  content_label: nsfw\n",
             "unlabelled": "", "unlabelled-other": ""}
    skills = []
    for name, meta in metas.items():
        path = skill_file(tmp, name, meta)
        skills.append({"kind": "skill",
                       "census": {"name": name, "dir_name": name, "home": "h", "path": str(path),
                                  "description_len": 13, "issues": []},
                       "verify": {"verdict": "well-formed", "issues": []}})
    (tmp / "export.json").write_text(json.dumps({
        "format": "gunsmith-census-export/1", "entries": skills,
        "snapshot": {"generated_at": "t", "census_version": "0", "source_snapshot_id": "s"}}))
    (tmp / "prior.json").write_text(json.dumps(snapshot(
        [{**entry("away"), "home": "repo:away"}, entry("gone")])))
    proc = subprocess.run(
        [sys.executable, str(ROOT / "scripts" / "build-skill-snapshot-from-export.py"),
         "--export", str(tmp / "export.json"), "--out", str(tmp / "out.json"),
         "--carry-from", str(tmp / "prior.json"), "--carry-home", "repo:away",
         "--other-lane", "unlabelled-other", "--other-lane", "two"],
        capture_output=True, text=True)
    text = (tmp / "out.json").read_text() if proc.returncode == 0 else ""
    out = json.loads(text) if text else {"entries": [], "excluded": []}
    names = [e["name"] for e in out["entries"]]
    check(names == ["away", "four", "two"], "labels read at two and four spaces; only the named home carried",
          f"{names} {proc.stderr}")
    check(bool(text) and "other" not in text.replace("other_lane", "") and out["excluded_adult"] == 2,
          "other-lane skills counted, never named; the flag cannot hide a labelled skill")
    check([x["name"] for x in out["excluded"]] == ["unlabelled"], "unlabelled skill named")


def builder_proofs():
    tmp = Path(tempfile.mkdtemp(prefix="skill-profile-test-"))
    (tmp / "registry").mkdir()
    body = ("## Notes\n\n1. Rule.\n2. Rule.\n3. Rule.\n4. Rule.\n\n## Workflow\n\n"
            "1. Fetch it from /home/someone/x.\n2. Mail a@b.example.\n3. Mention secretword.\n4. Stop.\n\n"
            "```sh\ncurl https://example.com\n```\n")
    path = skill_file(tmp / "skills", "s", "metadata:\n  content_label: sfw\n", body)
    skill_file(tmp / "skills", "t", "metadata:\n  content_label: sfw\n", "A networked graph of ideas.\n")
    reg = tmp / "registry"
    cat = {"primary": "c", "secondary": [], "source": "registry"}

    def put(name, obj):
        (reg / name).write_text(json.dumps(obj))

    put("snapshot.json", snapshot([entry("s"), entry("t")]))
    put("skill-categories.json", {"categories": {"c": {"name": "C", "description": "C."}},
                                  "skills": {"s": cat, "t": cat}})
    put("skill-demos.json", {"cap_bytes": 1, "demos": {}, "none": {"s": "why", "t": "why"}})
    put("skill-reviews.json", {"reviews": {"s": {
        "date": "2026-01-01", "verdict": "Read.",
        "skill_md_sha256": hashlib.sha256(path.read_bytes()).hexdigest()}}})
    rev = "a" * 40
    shell = {"flake": True, "nixpkgs_rev": rev, "packages": ["jq"], "outside": {}, "flake_check": True,
             "tools_resolve": True, "state": "verified", "checked": "2026-01-01"}

    def put_envs(**s_over):
        put("skill-environments.json", {"pin": {"rev": rev}, "environments": {
            "s": {**shell, **s_over}, "t": {**shell, "packages": []}}})

    put_envs()
    (tmp / "deny").write_text("secretword\n")

    def build():
        proc = subprocess.run(
            [sys.executable, str(ROOT / "scripts" / "build-skill-profiles.py"), "--root", str(tmp),
             "--snapshot", str(reg / "snapshot.json"), "--skills", str(tmp / "skills"),
             "--checked-at", "2026-01-01", "--deny", str(tmp / "deny")], capture_output=True, text=True)
        if proc.returncode:
            return proc.stderr, None
        text = (reg / "skill-profiles.json").read_text()
        return text, json.loads(text)["profiles"]

    text, got = build()
    s, t = got["s"], got["t"]
    check(s["steps"]["items"] == ["Fetch it from ~/x.", "Mail [address].", "Stop."],
          "workflow list preferred, redacted, denied line dropped", str(s["steps"]))
    net = s["audit"]["flags"]["network"]
    check(net["found"] and net["at"] == "SKILL.md:22" and "curl" in net["text"],
          "network flag quotes its line", str(net))
    sys.path.insert(0, str(ROOT / "scripts"))
    load = importlib.util.spec_from_file_location("profiles", ROOT / "scripts" / "build-skill-profiles.py")
    mod = importlib.util.module_from_spec(load)
    sys.dont_write_bytecode = True
    load.loader.exec_module(mod)
    states = ["Adapted clean-room from the technique x in A/B (MIT).",
              "Provenance. Adapted clean-room from a/b (MIT).", "Source: estate-original.",
              "Clean-room: measured grammar and method only.",
              "Rewritten 2026-12-17 for the estate from a/b."]
    prose = ["Collision is not derived from the art.", "Everything it ships is estate-original text.",
             "Extract the workbook, then write values rewritten in the files.",
             "Any index derived from dispatch IDs is checked."]
    check(all(mod.BASIS.search(x) for x in states) and not any(mod.BASIS.search(x) for x in prose),
          "only attribution sentences count as provenance")
    check(not any(f["found"] for f in t["audit"]["flags"].values()), "prose alone raises no flag")
    check(s["audit"]["status"] == "reviewed" and t["audit"]["status"] == "unaudited",
          "review applies to the reviewed file only")
    path.write_text(path.read_text() + "changed\n")
    check(build()[1]["s"]["audit"]["status"] == "unaudited", "an edited file loses its review")
    check(s["environment"]["line"] == "`nix develop` in the skill's folder; jq; verified"
          and "no runtime dependencies" in t["environment"]["line"], "environment line names packages, or none")
    put_envs(nixpkgs_rev="b" * 40)
    check("not the registry pin" in build()[0], "a lock off the registry pin stops the build")
    put_envs(outside={"sf": "not packaged"})
    check("says verified without" in build()[0], "verified with something missing stops the build")
    put_envs(tools_resolve=False)
    check("says verified without" in build()[0], "verified with a failed check stops the build")
    put_envs(state="unverified", outside={"sf": "not packaged"}, reason="It also needs sf.")
    check(build()[1]["s"]["environment"]["rows"][-1] == ["Checked", "Unverified. It also needs sf."],
          "unverified is said with its reason")
    put_envs()
    put("skill-demos.json", {"cap_bytes": 1, "demos": {}, "none": {"s": "why"}})
    check("t: needs exactly one" in build()[0], "a skill with neither demo nor reason stops the build")


def committed_data_proof():
    snap = json.loads((ROOT / "registry" / "skills-snapshot.json").read_text())
    prof = json.loads((ROOT / "registry" / "skill-profiles.json").read_text())
    base = ROOT / "public" / "registry" / "skills"
    index = json.loads((base / "v1" / "index.json").read_text())
    want = sorted(e["name"] for e in snap["entries"] if e["verification"]["status"] == "well-formed")
    files = sorted(p.stem for p in (base / "v1").glob("*.json") if p.name != "index.json")
    check(want == files == [e["name"] for e in index["entries"]], "snapshot, index and records agree",
          f"{len(want)} skills")
    check({e["name"] for e in snap["entries"]} == set(prof["profiles"]), "every entry has a profile")
    used = {f for p in prof["profiles"].values() if "file" in p["demo"]
            for f in (p["demo"]["file"], p["demo"]["poster"])}
    check(used == {p.name for p in (base / "demos").iterdir()}, "demo folder holds exactly the demos named")


if __name__ == "__main__":
    sys.exit(main())
