# Model Gate — Completion Record (2026-12-03)

Commission: extend the GGUF intake gate's pattern to every non-GGUF model artefact on
primo — a stdlib-only pre-load gate (static analysis; nothing is ever unpickled or
loaded), planted controls, a full retroactive sweep, and a proposed standing rule.
First lane built the gate and was blocked at the planted-control step by a safety
refusal; this completion lane ran under the Owner's reroute ruling (2026-12-03
19:45 PT: "do the 1st and 2nd and compare") — both control styles, then the
comparison, then the sweep.

## 0. Headline verdict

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

## 1. The gate as delivered

- Tool: `tool/model_gate.py`, **v1.0.1**, sha256
  `06e18cd35a59a34ef93d744e00573cee555b22fe2c9a402b0dcb58c4252b65a8`. Stdlib-only
  (argparse/hashlib/json/pickletools/re/struct/subprocess/sys/zipfile). Static
  pickle analysis via `pickletools.genops` — streams are parsed, never executed.
- Packaging: `tool/flake.nix` (version 1.0.1; `nix build` produces `bin/model-gate`,
  devshell provides it; the flake was authored by the first lane and not
  build-verified by this lane — recorded honestly as UNVERIFIED packaging).
- Primo seat: `~/.local/share/pax/model-gate-20261203/` (tool copies hash-verified
  against hatch at every sync; `controls/`, `work/`, `ollama-census-20261203/`,
  `quarantine/`).
- Verdicts: PASS (exit 0) / SUSPICIOUS (exit 2) / FAIL (exit 2). SUSPICIOUS
  blocks: the gate is fail-closed by design.
- Coverage: safetensors (header/offset validation, trailing-byte detection),
  ONNX (protobuf wire-walk, external-data refs), pickle + PyTorch-zip
  (denylist/suspicious/benign global classification + call-machinery heuristic),
  GGUF (defers to the estate's pinned gguf-radar 0.1.4; without `--gguf-radar`
  a GGUF is SUSPICIOUS, never silently passed), HF blob hash verification
  (classic per-repo layout by name; xet shared store reported UNVERIFIED-HASH
  with an info finding, never a false mismatch).

## 9. PROPOSED standing rule (for the Owner's adoption act; MEMORY.md untouched)

> **MODEL INTAKE GATE (proposed, extends the GGUF gate of 2026-11-29):**
> Every model artefact entering primo — safetensors, PyTorch pickle/zip
> checkpoints (.pt/.pth/.ckpt/.bin), raw pickles, ONNX, and GGUF — passes
> the estate model gate (`model_gate.py`, stdlib-only static analysis;
> artefacts are never unpickled or loaded by the gate) BEFORE first load,
> serving, or agent use. PASS loads; SUSPICIOUS or FAIL blocks (both exit
> non-zero) and the artefact is quarantined by MOVE, never deleted on scan
> authority; sanitize-or-repull, then rescan, is the cure path. GGUF defers
> to gguf-radar under the 2026-11-29 rule, which this rule extends rather
> than replaces; an Ollama pull is an intake under both. The five poisoned
> repos of 2026-11 (Mir2k ×2, timdedid ×3 + its Ollama mirror) remain hard
> excludes by NAME regardless of scan result or file size. The gate's
> standing control set is BOTH control families: the estate-owned
> description-assembled fixtures (Control A, `make_control_a.py`) and the
> published-corpus fixtures (Control B, pinned commits in the gate record);
> a gate change that does not re-run both families plus the GGUF deferral
> controls is UNVERIFIED. Adjudications (allowlist / accept-with-note) are
> recorded per-sha256 in the gate record and carry across copies.
> Calibration proposals pending Owner ruling (not in force): broaden the
> denylist per Control B's edge fixtures (`__builtin__` aliases for
> compile/getattr, module-prefix matching for `requests.*`,
> `socket.create_connection`, `httplib` alias); move `builtins.set`/`slice`
> out of the suspicious set; expand the benign allowlist for verified torch
> storage/rebuild globals (`torch._utils._rebuild_tensor_v2`,
> `torch.FloatStorage`/`LongStorage`).

## 11. ADOPTION — v1.1 becomes the gate of record (2026-12-04)

**Owner ruling 2026-12-04 07:27 PT: adopt v1.1 as the gate of record.**
The three §9 calibration proposals (denylist broadening; `builtins.set`/
`slice` finding hygiene; torch allowlist expansion), recorded above as
"pending Owner ruling (not in force)", are now IN FORCE. The §9 wording
stands as the pre-adoption record; this section supersedes its status
line only.

Adoption act, executed on primo in the gate seat
`~/.local/share/pax/model-gate-20261203/`:

- `model_gate_v11cand.py` (sha256 `1945e73a…`) installed as
  `model_gate.py` — the gate of record, **version 1.1** — with its
  header banner updated from candidate wording to the adopted-v1.1
  banner (dated, citing this ruling); the scanning logic is the
  candidate verbatim. Installed artefact sha256:
  `2099801f2b8b04168ecc22d5aac476faae430990e12e72476e8ddfc1fe821faa`.
- The superseded v1.0.1 (`model_gate.py`, sha256 `06e18cd3…`) is
  preserved alongside as `model_gate_v101.py`, hash-verified after
  copying. Nothing was deleted; `model_gate_v11cand.py` also remains
  in the seat as the pre-adoption candidate of record.

Sweep deltas of record (v1.0.1 → v1.1, full 4,076-artefact sweep;
`CALIBRATION-COMPARISON.md` + its §8 appendix, independently
re-derived over 4,187 matched pairs): **PASS 909 → 1,002 ·
SUSPICIOUS 3,006 → 2,926 · FAIL 161 → 161 · 95 flips (90
SUSPICIOUS→PASS, 5 SUSPICIOUS→FAIL), zero FAIL→PASS.**

Post-adoption verification, run on the INSTALLED artefact
(`control_battery_postadopt.py`, seat; log
`work/control-battery-postadopt-20261204.log` in the seat) — exit 0,
every pre-registered expectation held:

- **Control A** (5 fixtures): dangerous raw pickle + zip FAIL,
  benign raw + zip PASS, clean safetensors PASS.
- **Control B** (10 fixtures): all malicious fixtures FAIL —
  including the two calibration fixtures `control-b-malicious3.pkl`
  and `control-b-malicious7.pkl` moving SUSPICIOUS (v1.0.1) → FAIL
  (v1.1) — benign PASS; `control-b-malicious4.pickle` stays
  SUSPICIOUS with the explicit `pickle-suspicious-global` finding
  for `requests.api.get`.
- **GGUF deferral controls** (via the pinned gguf-radar): template
  FAIL, tail FAIL, clean PASS; template without radar → SUSPICIOUS
  (`gguf-no-radar`), as required.
- **Routing probes**: `probe-legacy.bin` FAIL and
  `probe-random.bin` SUSPICIOUS under both v1.0.1 and the installed
  v1.1 — agreement.
- **No-unblock invariant**: across the whole control set, the
  installed gate PASSes nothing that v1.0.1 blocked.

The standing rule's control discipline is unchanged: any future gate
change that does not re-run both control families plus the GGUF
deferral controls is UNVERIFIED.

## 12. Adjudication note — UniRig skin checkpoint cure (2026-12-04)

Per-sha256 record for the UniRig skin checkpoint and its derivatives
(auto-rigging spike; full account in
`~/workspace/auto-rigging-study-20261204/SPIKE-RECORD.md` §6.7):

- **Original** `weights/unirig/skin_articulation/model.ckpt`, sha256
  `9d40cf42fb9d4c10d8b373d9f4f557c6fbbc5ebacae7ae6b3dce5a0d8a18bc33`:
  gate verdict **SUSPICIOUS stands unchanged** (pickle references
  `box.box.Box` + tensor-rebuild global; call opcodes with non-benign
  globals). This artefact was **not** adjudicated accept-with-note and
  remains blocked for direct load in every copy. It was cured by
  conversion instead, under the Owner ruling of 2026-12-04 14:30 PT
  authorizing `add_safe_globals([box.box.Box])` for a conversion-only
  sandbox run. The restricted load demanded no global beyond Box; the
  only Box instances are three `hyper_parameters` config entries.
- **Converted** `model.safetensors`, sha256
  `c45d78d2691902b67f5bc30ad20d090bd85edee778e2aee45852c3dd4a7f2b4b`:
  all 4,623 tensors from the restricted load; tensor-census equality
  vs the load verified 4,623/4,623 (0 mismatches). **Gate v1.1 rescan
  2026-12-04: PASS** (`safetensors-structure-ok`). This is the
  artefact of record for the cure; loads proceed from it.
- **Re-export** `model.reexport.ckpt`, sha256
  `a03f2c3c452f33e5046abb4f4736749efc2d4c474f6e44fe63216503275f736f`:
  Lightning-consumable form rebuilt only from the converted tensors
  (Box configs as plain dicts). Static gate verdict: SUSPICIOUS
  (`torch._tensor._rebuild_from_type_v2` + REDUCE machinery — the
  standard torch-pickle heuristic pair). Proven to load under
  `weights_only=True` with no safe globals registered; its one
  consumption (the spike's skin run, 2026-12-04) ran under
  `TORCH_FORCE_WEIGHTS_ONLY_LOAD=1`. Not a general load authorization:
  any future use re-derives from the PASS safetensors.

## 17. ADOPTION — v1.2 becomes the gate of record (2026-12-06)

**Owner commission 2026-12-06 09:40 PT: add header-schema
validation to the gate's safetensors arm, with both control
families re-run in full as the binding condition.** Evidence base:
the safetensors seat + gate differential
(`~/workspace/safetensors-differential-20261206/RECORD.md`) —
planted differentials P1 (`__metadata__` with an integer value)
and P2 (a tensor entry missing `dtype`): the v1.1 gate returned
ok for both; the reference loader (safetensors 0.8.0 `safe_open`,
the differential seat's loader of record) rejects both. The gate
seat copy was hash-verified before any work: primo
`model_gate.py` sha256 `2099801f…`, matching v1.1 of record
exactly.

**The change (safetensors arm only; no other arm's semantics
change).** `scan_safetensors` gains header-schema validation;
every new finding is warn-severity (verdict SUSPICIOUS, blocking
exit 2):

- `__metadata__` must be a JSON object whose values are all
  strings → `safetensors-metadata-not-object` /
  `safetensors-metadata-nonstring`.
- Every tensor entry must carry `dtype`, present and in the
  known set → `safetensors-missing-dtype` /
  `safetensors-unknown-dtype`. The known set is the reference
  loader's own: safetensors 0.8.0's header parser enumerates
  exactly 22 variants in its unknown-variant error, captured
  firsthand from the seat loader — BOOL, U8, I8, U16, I16, U32,
  I32, U64, I64, F16, BF16, F32, F64, C64, F4, F6_E2M3, F6_E3M2,
  F8_E4M3, F8_E5M2, F8_E8M0, F8_E4M3FNUZ, F8_E5M2FNUZ.
- `shape` must be present and a list of non-negative ints
  (bools excluded) → `safetensors-missing-shape` /
  `safetensors-bad-shape`.
- **Offset tiling — the commission's open question, resolved IN
  for overlap/gaps and OUT for ordering, on probe evidence.**
  Planted files against the reference parser showed it rejects,
  at header parse ("invalid offset for tensor ..."): exact
  aliasing (two tensors on one range), partial overlap, an
  interior gap, a leading gap, and an empty tensor placed away
  from the tiling position — while ACCEPTING a header whose
  order differs from offset order, and an empty tensor at the
  tiling position. The gate therefore checks that the ranges,
  sorted by start, tile the data buffer exactly (first violation
  only, matching the parser's fail-at-first-error behaviour) →
  `safetensors-offset-overlap` / `safetensors-offset-gap`.
  Header order itself is not checked. Corpus side: all 265
  on-disk corpus safetensors headers tile exactly (0 overlaps,
  0 gaps, 0 unordered) — the check is neutral on real files.

**Verdict class.** All new failures are SUSPICIOUS-class,
adopting the differential's reading: header-schema strictness
gaps, not code-execution holes — a safetensors header carries
no executable payload, and SUSPICIOUS blocks identically to
FAIL (exit 2). What the change restores is the PASS guarantee:
a gate PASS once again implies the reference loader accepts
the file. FAIL stays reserved for the pre-existing
structural/integrity failures (bad header length, bad JSON,
bad/out-of-file offsets) and for dangerous content in the
other arms.

**Artefacts (primo seat `~/.local/share/pax/model-gate-20261203/`).**

- Candidate `model_gate_v12cand.py`, sha256
  `e5094df901de4e47d246ab7001899ddec73cdae4a930e4db014b89af2797c1d9`
  — retained in the seat and in hatch `tool/` beside the lane
  tooling (`control_battery_v12cand.py`, `sweep_v12_samecorpus.py`,
  `compare_v12.py`). Its diff against v1.1 is confined to the
  banner and `scan_safetensors` (verified hunk-by-hunk).
- Installed `model_gate.py` — **version 1.2, the gate of
  record** — sha256
  `bec5dfeb8ea2edbfb979047c7cf76be6732becb5f06478c792cfedbcfbb34c97`.
  Banner updated from candidate wording to adopted wording,
  per the §11 pattern; the scanning logic is the candidate
  verbatim.
- v1.1 preserved alongside as `model_gate_v11.py`, sha256
  `2099801f…` (hash-verified after copying, following the
  `model_gate_v101.py` preservation precedent). Nothing was
  deleted.

**Verification — one session, 2026-12-06, run against the
candidate and re-run against the installed artefact.**

- **Control battery** (`control_battery_v12cand.py`;
  post-adoption run `control_battery_postadopt_v12.py`, log
  `work/control-battery-postadopt-v12.log` in the seat): exit 0
  on both runs, every pre-registered expectation held —
  **Control A** 5/5 (dangerous raw + zip FAIL, benign raw + zip
  PASS, clean safetensors PASS); **Control B** 10/10 (all
  malicious FAIL, including the malicious3/7 calibration
  fixtures; malicious4 SUSPICIOUS with the explicit
  `requests.api.get` suspicious-global finding; benign PASS);
  **GGUF deferral** 3/3 via the pinned radar (template FAIL,
  tail FAIL, clean PASS) plus template-without-radar
  SUSPICIOUS (`gguf-no-radar`); routing probes agree with v1.1;
  the no-unblock invariant holds (the new gate PASSes nothing
  v1.1 blocked, across the whole control set).
- **Planted positive controls** (direct `scan_safetensors`;
  differential seat `controls-planted/`): P1 ok → warn
  `safetensors-metadata-nonstring` TRIPPED; P2 ok → warn
  `safetensors-missing-dtype` TRIPPED; P3 truncated header
  fail → fail; P4 clean ok → ok; P5 offset alias ok → warn
  `safetensors-offset-overlap` TRIPPED; P6 interior gap ok →
  warn `safetensors-offset-gap` TRIPPED; P7 unordered header
  ok → ok (accept control); P8 leading gap ok → warn
  `safetensors-offset-gap` TRIPPED; P9 empty tensor at the
  tiling position ok → ok (accept control).
- **Differential re-run** (`diff_rerun_v12.py`, differential
  seat): **agreement 16/16** — the differential's original 11
  artefacts plus the 5 offset planted controls — on the load
  decision and on field-level name/dtype/shape/metadata
  comparison, for the candidate and again for the installed
  gate. P1 and P2 flip from differential to agreement, as do
  P5/P6/P8; the reference error texts match the gate's new
  findings ("invalid type: integer `3`, expected a string";
  "missing field `dtype`"; "invalid offset for tensor ...").
- **Corpus sweep delta** (`sweep_v12_samecorpus.py`, reusing
  the sweep driver's own `scan_one` so scan semantics are
  identical by construction; outputs `work/inventory-v12cand.jsonl`
  + `work/summary-v12cand.json` in the seat): run over exactly
  the v1.1 corpus — the 4,200 rows of
  `work/inventory-v11cand.jsonl` (estate subset 4,089, whose
  v1.1 counts re-derive this record's §11 figures exactly:
  PASS 1,002 · SUSPICIOUS 2,926 · FAIL 161). Result: **zero
  verdict flips on the 4,156 artefacts still on disk; zero
  FAIL→PASS in any scope; zero rows carry a new v1.2 finding
  kind; finding-kind sets are unchanged on every same-verdict
  row.** The only deltas are 44 rows whose files no longer
  exist (17 PASS, 19 SUSPICIOUS, 8 FAIL under v1.1 — uv
  archive-cache and HF blob-store churn since 2026-12-04),
  recorded MISSING, not verdict changes; estate counts over
  the full row set therefore read PASS 985 · SUSPICIOUS 2,907
  · FAIL 153, entirely accounted for by the missing rows. The
  schema-only candidate build and the final tiling build
  produced byte-identical inventories (sha256 `69841591…`),
  mechanically confirming the tiling addition is also
  corpus-neutral. Corpus-definition note: a fresh-universe
  enumeration on 2026-12-06 finds 333,105 artefacts — the
  estate gained ~329k reverse-engineering extraction-shard
  `.bin` files in pax seats after the 2026-12-04 sweep
  (originals-cleanroom programme) — so the delta was run over
  the v1.1 corpus of record, not the grown universe; sweeping
  the new population is a separate act, not part of this gate
  change's regression evidence. The abandoned fresh-universe
  run is recorded here rather than silently dropped.

**Standing discipline unchanged:** any future gate change that
does not re-run both control families plus the GGUF deferral
controls is UNVERIFIED. The flake packaging remains as §1
recorded it (not build-verified by this lane). No flag fired
during this lane (Pax-direct primo route, per the Owner's
2026-12-06 09:25 PT route ruling pattern). Skill-trust: no
custom skill was materially used — the lane followed this
record's own conventions — so no outcome is recorded.

## 18. ADOPTION — v1.3 (CTranslate2 handler) becomes the gate of record (2026-12-07)

Adopted 2026-12-07 ~11:41 PT under Owner ruling 2026-12-07
10:54 PT (the spero-1 trial's Best mode was gate-blocked: faster-
whisper-large-v3's `model.bin` is CTranslate2 format, which had
no handler and fell to format-unrecognised SUSPICIOUS). v1.3
differs from v1.2 ONLY by a `scan_ctranslate2` handler plus its
positive-identification routing probe, and one docstring line.
The handler statically parses the CT2 table per the reference
loader of record (ctranslate2 4.6.0 `src/models/model.cc`,
current_binary_version 6): NUL-terminated printable strings,
dtype ids inside the loader's DataType enum, every variable's
declared byte count equal to shape × dtype width (a mismatch is
a memory-safety defect — the loader reads the declared count
into a shape-sized buffer), and exact-fill tiling of the file.
Tensor data is skipped by seek, never read. Routing is by
positive header identification only, never by file name: the
moved-corpus sweep caught a name-routed first candidate
FAILing 233 estate DFA1/DFA2/PEN3 fixture files (also named
`model.bin`) as malformed CT2; the cured routing re-verified
with zero gate-vs-gate flips. Installed `model_gate.py` sha256
`005439fc…` (cured candidate `edd13e33…`, banner-only
difference); v1.2 preserved as `model_gate_v12.py` (sha256
`bec5dfeb…`). Evidence, in the primo gate seat's `work/`:
standing battery ALL CONTROLS PASS pre- and post-adoption
(`control-battery-v13cand.log`, `control-battery-v13.log`;
battery `control_battery_v13cand.py`, CT2 planted controls in
`controls-ct2/`), same-corpus sweep over the v1.2 corpus with
zero flips on the 845 artefacts still at their paths, and a
moved-corpus sweep over the 2,882 XDG-relocated artefacts with
zero flips. Full record:
`~/workspace/spero-trial-20261207/GATE-CT2-HANDLER.md`.

**Adjudication (per-sha256, carries across copies):**
faster-whisper-large-v3 `model.bin`, sha256
`69f74147e3334731bc3a76048724833325d2ec74642fb52620eda87352e3d4f1`
— **PASS under v1.3** (binary v6, WhisperSpec rev 3, 1,046
variables, 1 alias, exact fill). Quarantined 2026-12-07 under
v1.1's SUSPICIOUS; un-quarantined by MOVE back to its HF blob
path on the strength of this adjudication and re-scanned there:
PASS, hash VERIFIED.
