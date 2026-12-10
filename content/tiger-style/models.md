## The gate, verified on its controls

**The gate is VERIFIED on its full control battery** (Controls A + B + GGUF
deferral + clean-file controls + routing probes; §3–§5). No control was missed.

**Retroactive sweep: 4,187 unique artefacts** (4,076 estate scope). Estate
verdicts: **PASS 909 · SUSPICIOUS 3,006 · FAIL 161**. The blocking mass is
calibration noise, not compromise: zero dangerous-global hits in any loadable
estate model file, zero hash mismatches on any verifiable HF blob, zero trailing
bytes on any safetensors, and every GGUF on disk is now accounted for against a
recorded scan (§6). One genuinely damaged artefact was found and quarantined by
move: a truncated safetensors shard in an HF staging copy (§7, F1). Two prior
GGUF adjudications (gemma-4 vocab allowlist, qwen3-coder accept-with-note) were
carried correctly; the Ollama census re-run shows exactly one blocking blob —
that same adjudicated qwen3-coder blob (§6.3).

- Tool: `tool/model_gate.py`, **v1.0.1** as delivered (v1.3 is the gate of record; the adoption history is in the reference), sha256
  `06e18cd35a59a34ef93d744e00573cee555b22fe2c9a402b0dcb58c4252b65a8`. Stdlib-only
  (argparse/hashlib/json/pickletools/re/struct/subprocess/sys/zipfile). Static
  pickle analysis via `pickletools.genops` — streams are parsed, never executed.

## Verdicts and coverage

- Verdicts: PASS (exit 0) / SUSPICIOUS (exit 2) / FAIL (exit 2). SUSPICIOUS
  blocks: the gate is fail-closed by design.
- Coverage: safetensors (header/offset validation, trailing-byte detection),
  ONNX (protobuf wire-walk, external-data refs), pickle + PyTorch-zip
  (denylist/suspicious/benign global classification + call-machinery heuristic),
  GGUF (defers to the estate's pinned gguf-radar 0.1.4; without `--gguf-radar`
  a GGUF is SUSPICIOUS, never silently passed), HF blob hash verification
  (classic per-repo layout by name; xet shared store reported UNVERIFIED-HASH
  with an info finding, never a false mismatch).

## The standing rule

**MODEL INTAKE GATE (proposed, extends the GGUF gate of 2026-11-29):**
Every model artefact entering primo — safetensors, PyTorch pickle/zip
checkpoints (.pt/.pth/.ckpt/.bin), raw pickles, ONNX, and GGUF — passes
the estate model gate (`model_gate.py`, stdlib-only static analysis;
artefacts are never unpickled or loaded by the gate) BEFORE first load,
serving, or agent use. PASS loads; SUSPICIOUS or FAIL blocks (both exit
non-zero) and the artefact is quarantined by MOVE, never deleted on scan
authority; sanitize-or-repull, then rescan, is the cure path. GGUF defers
to gguf-radar under the 2026-11-29 rule, which this rule extends rather
than replaces; an Ollama pull is an intake under both. The five poisoned
repos of 2026-11 (Mir2k ×2, timdedid ×3 + its Ollama mirror) remain hard
excludes by NAME regardless of scan result or file size. The gate's
standing control set is BOTH control families: the estate-owned
description-assembled fixtures (Control A, `make_control_a.py`) and the
published-corpus fixtures (Control B, pinned commits in the gate record);
a gate change that does not re-run both families plus the GGUF deferral
controls is UNVERIFIED. Adjudications (allowlist / accept-with-note) are
recorded per-sha256 in the gate record and carry across copies.

## The GGUF arm

GGUF artefacts defer to the estate's pinned scanner, gguf-radar
(0.1.4), under the 2026-11-29 rule this gate extends rather than
replaces. The gate's origin is a named threat: five poisoned GGUF
repositories published in November 2026 — reply-prefix and
chat-template poisoning, agent tool hijacking — which remain hard
excludes by name regardless of any scan result. The intake census
that founded the arm scanned 221 targets: CLEAN 211, SUSPICIOUS 7,
ERROR 3, MALICIOUS 0, with both planted positive controls caught.

## Adjudication, in the open

A gate verdict is never quietly overridden. An exception is an
adjudication: recorded per sha256 in the gate record, stating the
firsthand evidence, and carrying across copies. The v1.3 adoption
record carries the pattern:

**Adjudication (per-sha256, carries across copies):**
faster-whisper-large-v3 `model.bin`, sha256
`69f74147e3334731bc3a76048724833325d2ec74642fb52620eda87352e3d4f1`
— **PASS under v1.3** (binary v6, WhisperSpec rev 3, 1,046
variables, 1 alias, exact fill). Quarantined 2026-12-07 under
v1.1's SUSPICIOUS; un-quarantined by MOVE back to its HF blob
path on the strength of this adjudication and re-scanned there:
PASS, hash VERIFIED.

The same pattern, from a December 2026 build: the gate returned
SUSPICIOUS on a pose-landmark model bundle (a container heuristic —
"pytorch-zip, no pickle stream identified"). The adjudication
proceeded on a firsthand census of the bundle itself: exactly two
data-only flatbuffer files, no pickle or code payload of the class
the gate exists to catch, the publisher's own published artefact.
The verdict stands in the record beside the adjudication — the
gate was not edited, and the exception names its evidence.
