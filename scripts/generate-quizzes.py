#!/usr/bin/env python3
"""Generate public/quizzes.json — the telco-admin practice sets as a
runtime-fetched static asset for the QuizRunner island.

The sets' source of record is content/field-notes/quizzes/ (the files
build.rs compiles into field_notes_data::QUIZZES for the server). The
runner island used to read that same compiled-in table, which put the
whole corpus — questions, answers, explanations — inside the front
WASM (261,165 B of it; S2-PILOT-RECORD §9). The island now fetches
this file when it starts, so the corpus ships as plain static data,
the way public/search-index.json and public/rolodex-index.json do.

The derivation here is build.rs's emit_field_notes, exactly: the
answer is the index of the one choice whose text equals the source
answer string (anything else fails the generation, as it fails the
build), and a structured explanation flattens to its correct-part
text, its sections and index keywords, and one note per choice in
choice order ("text" or "text (section, section)"). The Rust test
`the_runtime_corpus_matches_the_compiled_sets` pins this file against
the compiled table field by field, so the two derivations cannot
drift apart silently.

What this file exposes, stated plainly: /quizzes.json is a public
static asset. Anyone can download it and read every question, answer,
and explanation — the same exposure the compiled-in WASM already
gave anyone willing to pull strings out of it, in a plainer wrapper.
What it does NOT do is put any of that text in a served page: the
sealed-page invariant (telco-quizzes.spec.ts, "the served page holds
no answer explanation") is about page HTML and still holds. The
encrypted answer-key envelopes are a separate mechanism and are
untouched by this file.

Run from the repo root: python3 scripts/generate-quizzes.py
(scripts/prerender.sh runs it and copies the result into dist/).
"""
import json
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BASE = ROOT / "content" / "field-notes"
OUT = ROOT / "public" / "quizzes.json"


def flatten(item, where):
    """One source question -> the runner's question record."""
    matches = [i for i, c in enumerate(item["choices"]) if c == item["answer"]]
    if len(matches) != 1:
        raise SystemExit(f"{where}: answer matches {len(matches)} choices")
    expl = item["explanation"]
    if isinstance(expl, str):
        text, sections, index_paths, notes = expl, [], [], []
    else:
        correct = expl["correct"]
        by_choice = expl.get("choices", {})
        notes = []
        for choice in item["choices"]:
            part = by_choice.get(choice)
            if part is None:
                raise SystemExit(f"{where}: no note for choice {choice!r}")
            if part.get("sections"):
                notes.append(f"{part['text']} ({', '.join(part['sections'])})")
            else:
                notes.append(part["text"])
        text = correct["text"]
        sections = correct.get("sections", [])
        index_paths = correct.get("indexKeywords", [])
    return {
        "number": item["id"],
        "prompt": item["question"],
        "choices": item["choices"],
        "answer": matches[0],
        "explanation": text,
        "sections": sections,
        "index_paths": index_paths,
        "choice_notes": notes,
    }


def main():
    order = tomllib.loads((BASE / "quizzes.toml").read_text())["order"]
    on_disk = sorted(p.name for p in (BASE / "quizzes").glob("*.json"))
    if sorted(order) != on_disk:
        raise SystemExit(f"quizzes.toml order {sorted(order)} != quiz files {on_disk}")
    sets = []
    for name in order:
        f = json.loads((BASE / "quizzes" / name).read_text())
        sets.append(
            {
                "slug": f["id"],
                "title": f["title"],
                "description": f.get("description", ""),
                "questions": [
                    flatten(q, f"{name} question {q['id']}") for q in f["questions"]
                ],
            }
        )
    OUT.write_text(json.dumps(sets, indent=1, ensure_ascii=False) + "\n")
    total = sum(len(s["questions"]) for s in sets)
    print(f"quizzes.json: {len(sets)} sets, {total} questions -> {OUT}")


if __name__ == "__main__":
    sys.exit(main())
