#!/usr/bin/env python3
"""Gate proofs for the Tasks Registry generator (the task
surface; DESIGN §4.2).

Each proof runs `generate-task-registry.py` against a
synthetic snapshot in a temporary tree and checks one gate:

1. a planted malformed entry is withheld from every output
   and named in the generation report;
2. a planted NSFW-labelled entry in the snapshot's entry
   list fails the build by name (the scope gate);
3. the index and the per-entry documents agree byte-for-byte
   on their shared fields;
4. frontmatter data is carried verbatim: the snapshot's title
   reaches the per-entry document byte-identical;
5. the removal guard: a prior entry that disappears unnamed
   fails the build by name; named via --allow-removal it
   passes and is named in the report;
6. determinism: two runs over the same inputs are
   byte-identical across every output.

Run: python3 scripts/test-generate-task-registry.py
"""

import json
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
GEN = ROOT / "scripts" / "generate-task-registry.py"

failures = []


def check(cond, label, detail=""):
    print(f"{'PASS' if cond else 'FAIL'}: {label} {detail}")
    if not cond:
        failures.append(label)


def entry(name, label="sfw", status="well-formed", issues=None,
          title=None, sha=None):
    sha = sha or ("cd" * 32)
    return {
        "name": name,
        "id": name.split("__")[0],
        "file_name": f"{name}.md",
        "home": "cron.d",
        "source_path": f"/home/hatch/workspace/cron.d/daily/"
                       f"{name}.md",
        "title": title if title is not None
                 else f"Title of {name}",
        "mode": "task",
        "enabled": True,
        "schedule": {"kind": "daily",
                     "timezone": "America/Los_Angeles",
                     "time": "07:00:00"},
        "schedule_text": "daily at 07:00:00 "
                         "(America/Los_Angeles)",
        "owner": "",
        "version": sha[:12],
        "content_sha256": sha,
        "verification": {"status": status,
                         "issues": issues or []},
        "provenance": {"content_label": label,
                       "label_source": "home-default"},
        "history": [],
    }


def snapshot(entries, excluded=None, snapshot_id="sha256:test",
             generated_at="2026-01-01T00:00:00Z"):
    return {
        "format": "qompass-task-index/1",
        "snapshot": {
            "generated_at": generated_at,
            "census_tool": "export-cron-tasks",
            "census_version": "1",
            "source_snapshot_id": snapshot_id,
        },
        "entries": entries,
        "excluded": excluded or [],
    }


def run_gen(snap, prior=None, allow_removal=()):
    """Run the generator in a fresh temp tree; return
    (returncode, stderr, out_dir)."""
    tmp = Path(tempfile.mkdtemp(prefix="task-gen-test-"))
    snap_path = tmp / "snapshot.json"
    snap_path.write_text(json.dumps(snap), encoding="utf-8")
    cmd = [sys.executable, str(GEN), "--snapshot",
           str(snap_path), "--out-dir", str(tmp)]
    if prior is not None:
        prior_path = tmp / "prior.json"
        prior_path.write_text(json.dumps(prior),
                              encoding="utf-8")
        cmd += ["--prior", str(prior_path)]
    for name in allow_removal:
        cmd += ["--allow-removal", name]
    proc = subprocess.run(cmd, capture_output=True, text=True)
    return proc.returncode, proc.stderr, tmp


def outputs(out_dir):
    base = out_dir / "public" / "registry" / "tasks" / "v1"
    index = json.loads((base / "index.json").read_text())
    docs = {p.stem: json.loads(p.read_text())
            for p in base.glob("*.json")
            if p.name != "index.json"}
    report = (out_dir / "registry"
              / "tasks-generation-report.md").read_text()
    data = (out_dir / "src" / "pages"
            / "task_registry_data.rs").read_text()
    return index, docs, report, data


def main():
    # 1 — malformed is withheld and named.
    snap = snapshot([
        entry("good-task__daily@07:00:00"),
        entry("bad-task__daily@07:00:00", status="malformed",
              issues=["frontmatter carries no mode"]),
    ])
    rc, err, tmp = run_gen(snap)
    index, docs, report, data = outputs(tmp)
    check(rc == 0
          and [e["name"] for e in index["entries"]]
              == ["good-task__daily@07:00:00"]
          and "bad-task__daily@07:00:00" not in docs
          and "bad-task" not in data
          and "`bad-task__daily@07:00:00`" in report
          and "frontmatter carries no mode" in report,
          "planted malformed entry withheld + named")

    # 2 — NSFW-labelled entry in the entry list fails by name.
    snap = snapshot([entry("dark-task__daily@07:00:00",
                           label="nsfw")])
    rc, err, tmp = run_gen(snap)
    check(rc != 0 and "dark-task__daily@07:00:00" in err,
          "planted NSFW-labelled entry fails the build by name")

    # 3 — index / per-entry agreement on shared fields.
    snap = snapshot([entry("alpha__daily@07:00:00"),
                     entry("beta__daily@07:00:00")])
    rc, err, tmp = run_gen(snap)
    index, docs, report, data = outputs(tmp)
    agree = rc == 0 and all(
        docs[s["name"]]["entry"][k] == s[k]
        and docs[s["name"]]["entry"]["verification"]["status"]
        == s["verification"]
        for s in index["entries"]
        for k in ("name", "id", "title", "schedule_text",
                  "version", "content_sha256"))
    check(agree, "index and per-entry documents agree on "
                 "shared fields")

    # 4 — verbatim carry of the title.
    title = "Walkable-decisions sweep — with punctuation,  " \
            "spaces,\nand a newline the snapshot carries " \
            "as-is."
    snap = snapshot([entry("verbatim-task__daily@07:00:00",
                           title=title)])
    rc, err, tmp = run_gen(snap)
    index, docs, report, data = outputs(tmp)
    check(rc == 0
          and docs["verbatim-task__daily@07:00:00"]["entry"]
              ["title"] == title
          and index["entries"][0]["title"] == title,
          "title carried byte-identical into both documents")

    # 5 — removal guard.
    prior = snapshot([entry("kept__daily@07:00:00"),
                      entry("retired__daily@07:00:00")],
                     snapshot_id="sha256:prior")
    now = snapshot([entry("kept__daily@07:00:00")],
                   snapshot_id="sha256:now")
    rc, err, tmp = run_gen(now, prior=prior)
    unnamed_fails = rc != 0 and "retired__daily@07:00:00" in err
    rc2, err2, tmp2 = run_gen(now, prior=prior,
                              allow_removal=(
                                  "retired__daily@07:00:00",))
    index2, docs2, report2, data2 = outputs(tmp2)
    check(unnamed_fails and rc2 == 0
          and "`retired__daily@07:00:00`" in report2,
          "removal guard: unnamed removal fails, named passes "
          "+ is reported")

    # 6 — determinism.
    snap = snapshot([entry("alpha__daily@07:00:00"),
                     entry("beta__daily@07:00:00")])
    rc1, _, tmp1 = run_gen(snap)
    rc2, _, tmp2 = run_gen(snap)
    def tree_bytes(root):
        return {str(p.relative_to(root)): p.read_bytes()
                for p in sorted(root.rglob("*")) if p.is_file()
                and p.name not in ("snapshot.json",
                                   "prior.json")}
    check(rc1 == 0 and rc2 == 0
          and tree_bytes(tmp1) == tree_bytes(tmp2),
          "two runs over the same snapshot are byte-identical")

    print(f"\n{6 - len(failures)}/6 gate proofs passed"
          if not failures else f"\nFAILURES: {failures}")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
