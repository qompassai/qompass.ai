#!/usr/bin/env python3
"""Gate proofs for the Model Registry generator (DESIGN §1/§3.1).

Each proof runs `generate-model-registry.py` against a synthetic
registry in a temporary tree and checks one gate:

1. determinism: two runs over the same inputs are byte-identical;
2. resolution source rule: a card with `hf_estate` resolves
   `estate-upload`, a card without resolves `original`, and a card
   with neither resolves `none`; resolution files are the card's
   quantization rows (path/sha256/size_bytes);
3. snapshot_id changes when an entry changes;
4. index and per-entry documents agree on the resolution block;
5. removal guard: a prior entry that disappears unnamed fails;
   named via --allow-removal it passes;
6. rose resolver projection: the index carries the top-level
   `snapshot_id` and a `models[]` array of {name, resolution}
   agreeing with `entries` (the shape rose's registry resolver
   consumes, DESIGN §3.1).

Run: python3 scripts/test-generate-model-registry.py
"""

import json
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
GEN = ROOT / "scripts" / "generate-model-registry.py"

failures = []


def check(cond, label, detail=""):
    print(f"{'PASS' if cond else 'FAIL'}: {label} {detail}")
    if not cond:
        failures.append(label)


SHA = "ab" * 32
REV = "cd" * 20


def card(name, estate=False, original=True, score=1):
    return {
        "id": "MD-0001",
        "name": name,
        "previous_names": [],
        "display_name": name.title(),
        "family": "test",
        "class": "llm-code",
        "architecture": "dense",
        "parameters": {"total_b": 1.0, "active_b": None},
        "context_length": 1024,
        "quantizations": [{
            "format": "gguf", "quant": "Q4_K_M",
            "file": f"{name}.gguf", "size_bytes": 123,
            "sha256": SHA,
        }],
        "modalities": {"input": ["text"], "output": ["text"]},
        "originator": "Test Org",
        "hf_original": ({"repo": f"orig/{name}",
                         "url": f"https://huggingface.co/orig/{name}",
                         "revision": REV} if original else None),
        "hf_estate": ({"repo": f"estate/{name}",
                       "url": f"https://huggingface.co/estate/{name}",
                       "revision": REV} if estate else None),
        "licence": "Apache-2.0",
        "papers": [],
        "evals": [{
            "test": "HumanEval", "score": score,
            "metric": "pass@1", "provenance": "estate-run",
            "source": "test record", "date": "2026-01-01",
            "harness": "test harness", "conditions": "",
        }],
        "deployments": [],
    }


def registry(cards, updated="2026-01-01"):
    return {"format": "qompass-model-index/1", "next_id": 99,
            "updated": updated,
            "models": {c["name"]: c for c in cards}}


def run_gen(reg, prior_index=None, allow_removal=()):
    tmp = Path(tempfile.mkdtemp(prefix="model-gen-test-"))
    reg_path = tmp / "registry.json"
    reg_path.write_text(json.dumps(reg), encoding="utf-8")
    cmd = [sys.executable, str(GEN), "--registry", str(reg_path),
           "--out-dir", str(tmp)]
    if prior_index is not None:
        prior_path = tmp / "prior-index.json"
        prior_path.write_text(json.dumps(prior_index),
                              encoding="utf-8")
        cmd += ["--prior", str(prior_path)]
    for name in allow_removal:
        cmd += ["--allow-removal", name]
    proc = subprocess.run(cmd, capture_output=True, text=True)
    return proc.returncode, proc.stderr, tmp


def outputs(out_dir):
    base = out_dir / "public" / "registry" / "models" / "v1"
    index = json.loads((base / "index.json").read_text())
    docs = {p.stem: json.loads(p.read_text())
            for p in base.glob("*.json") if p.name != "index.json"}
    data = (out_dir / "src" / "pages"
            / "model_registry_data.rs").read_text()
    return index, docs, data


def tree_bytes(root):
    return {str(p.relative_to(root)): p.read_bytes()
            for p in sorted(root.rglob("*")) if p.is_file()
            and p.name not in ("registry.json", "prior-index.json")}


def main():
    reg = registry([card("alpha", estate=True), card("beta"),
                    card("gamma", original=False)])

    # 1 — determinism.
    rc1, _, tmp1 = run_gen(reg)
    rc2, _, tmp2 = run_gen(reg)
    check(rc1 == 0 and rc2 == 0
          and tree_bytes(tmp1) == tree_bytes(tmp2),
          "two runs over the same registry are byte-identical")

    # 2 — resolution source rule + files.
    index, docs, data = outputs(tmp1)
    by_name = {e["name"]: e for e in index["entries"]}
    files_ok = all(
        e["resolution"]["source"]["files"] == [{
            "path": f"{e['name']}.gguf", "sha256": SHA,
            "size_bytes": 123}]
        for e in index["entries"])
    check(by_name["alpha"]["resolution"]["source"]["kind"]
          == "estate-upload"
          and by_name["alpha"]["resolution"]["source"]["repo"]
          == "estate/alpha"
          and by_name["beta"]["resolution"]["source"]["kind"]
          == "original"
          and by_name["beta"]["resolution"]["source"]["repo"]
          == "orig/beta"
          and by_name["gamma"]["resolution"]["source"]["kind"]
          == "none"
          and files_ok,
          "resolution source rule: estate wins, else original, "
          "else none; files are the quantization rows")

    # 3 — snapshot_id changes when an entry changes.
    changed = registry([card("alpha", estate=True, score=2),
                        card("beta"),
                        card("gamma", original=False)])
    rc3, _, tmp3 = run_gen(changed)
    index3, _, _ = outputs(tmp3)
    check(rc3 == 0
          and index3["snapshot"]["snapshot_id"]
          != index["snapshot"]["snapshot_id"]
          and index3["snapshot"]["snapshot_id"].startswith("sha256:"),
          "snapshot_id is a content hash: it changes when an "
          "entry changes")

    # 4 — index / per-entry agreement on the resolution block.
    agree = all(
        docs[e["name"]]["entry"]["resolution"] == e["resolution"]
        for e in index["entries"])
    check(agree and "MODEL_ENTRIES" in data,
          "index and per-entry documents agree on resolution")

    # 5 — removal guard.
    rc4, err4, _ = run_gen(registry([card("alpha", estate=True)]),
                           prior_index=index)
    rc5, _, tmp5 = run_gen(
        registry([card("alpha", estate=True)]), prior_index=index,
        allow_removal=("beta", "gamma"))
    check(rc4 != 0 and "beta" in err4 and rc5 == 0,
          "removal guard: unnamed removal fails, named passes")

    # 6 — rose resolver projection.
    proj_ok = (
        index["snapshot_id"] == index["snapshot"]["snapshot_id"]
        and index["models"] == [{"name": e["name"],
                                 "resolution": e["resolution"]}
                                for e in index["entries"]])
    check(proj_ok,
          "index carries top-level snapshot_id and the models[] "
          "resolver projection, agreeing with entries")

    total = 6
    print(f"\n{total - len(failures)}/{total} gate proofs passed"
          if not failures else f"\nFAILURES: {failures}")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
