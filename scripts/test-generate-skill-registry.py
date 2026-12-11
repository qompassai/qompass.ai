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
   byte-identical across every output.

Run: python3 scripts/test-generate-skill-registry.py
"""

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


def run_gen(snap, prior=None, allow_removal=()):
    """Run the generator in a fresh temp tree; return
    (returncode, stderr, out_dir)."""
    tmp = Path(tempfile.mkdtemp(prefix="skill-gen-test-"))
    snap_path = tmp / "snapshot.json"
    snap_path.write_text(json.dumps(snap), encoding="utf-8")
    cmd = [sys.executable, str(GEN), "--snapshot", str(snap_path),
           "--out-dir", str(tmp)]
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

    print(f"\n{6 - len(failures)}/6 gate proofs passed"
          if not failures else f"\nFAILURES: {failures}")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
