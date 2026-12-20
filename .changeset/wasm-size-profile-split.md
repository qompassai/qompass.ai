---
'qompass-ai': patch
---

Improves build time and trims the shipped WASM bundle by splitting the WASM size profile out of the release profile. Build wall time drops from 130.63 s to 72.87 s, and the WASM artefact is 97.80% of its previous size, with prerendered output unchanged.

Declared retroactively on 2026-12-20: this entry covers the S3 pilot landing `390e740` ("build: split the WASM size profile out of the release profile"), which shipped without the changeset its landing owed under this repo's `.changeset/` convention. Gate numbers are from the S3 pilot record (medians of 3, warm cache): build wall 130.63 s → 72.87 s; WASM 500,947 → 489,930 B (97.80% of baseline).
