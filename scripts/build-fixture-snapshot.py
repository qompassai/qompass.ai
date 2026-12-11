#!/usr/bin/env python3
"""Build the T1 FIXTURE census snapshot (registry/snapshot.json).

Used only until the real T0 gunsmith census export lands (see
RECORD.md in ~/workspace/qompass-registry-design-20261209 — "integration
with the real T0 export" is a named remainder of tranche T1).

Sources, all firsthand:
- the staged, publication-validated server.json documents in
  ~/workspace/mcp-registry-staging-20261114/ (ai.qompass/* members
  only; the io.github.NTRanch/* members are out of scope by Bloch law
  and are never read into this snapshot);
- generation-time probes run by this script (bundle asset liveness
  over HTTPS, crates.io resolution for cargo packages);
- currency/verification facts are NOT invented: fields the fixture
  cannot source from gunsmith's census carry null + an explicit
  "unknown (fixture)" status, displayed as such.

Run from the repo root: python3 scripts/build-fixture-snapshot.py
"""
import hashlib
import json
import urllib.request
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
STAGING = Path.home() / "workspace" / "mcp-registry-staging-20261114"
OUT = ROOT / "registry" / "snapshot.json"
MEMBERS = ["bloch", "broadside", "lupin", "seahawk", "vongola"]  # ai.qompass/* only
# Tool counts from the site census of record (2026-10-20, MCP_DETAILS /
# MCP_SERVERS in the pre-T1 site tree); basis is named per entry.
TOOL_COUNTS = {"bloch": 11, "lupin": 6, "seahawk": 14, "vongola": 5}


def probe(url: str) -> bool:
    req = urllib.request.Request(url, method="GET", headers={"User-Agent": "qompass-registry-t1-fixture"})
    try:
        with urllib.request.urlopen(req, timeout=20) as resp:
            resp.read(64)
            return 200 <= resp.status < 300
    except Exception:
        return False


def main() -> int:
    now = datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    entries = []
    for slug in MEMBERS:
        raw = (STAGING / slug / "server.json").read_bytes()
        doc = json.loads(raw)
        packages = doc.get("packages", [])
        bundle_live = None
        cargo_resolves = None
        for pkg in packages:
            if pkg.get("registryType") == "mcpb":
                bundle_live = probe(pkg["identifier"])
            if pkg.get("registryType") == "cargo":
                cargo_resolves = probe(f"https://crates.io/api/v1/crates/{pkg['identifier']}")
        entries.append(
            {
                "name": doc["name"],
                "slug": slug,
                "server_json_raw": raw.decode("utf-8"),
                "server_json_sha256": hashlib.sha256(raw).hexdigest(),
                "currency": {
                    "published": doc["version"],
                    "latest_released": None,
                    "installed": None,
                    "status": "unknown (fixture — T0 census export pending)",
                },
                "verification": {
                    "card_verdict": None,
                    "tool_count": TOOL_COUNTS.get(slug),
                    "tool_count_basis": "site census of record, 2026-10-20"
                    if slug in TOOL_COUNTS
                    else None,
                    "surface_tokens": None,
                    "checked_at": now,
                    "checks": [
                        {
                            "name": "server.json validated (staging programme)",
                            "result": "pass",
                            "basis": "mcp-publisher validate against the live official Registry, 2026-11-14 (staging README)",
                        },
                        {
                            "name": "card verdict (gunsmith card_verify)",
                            "result": "not-checked",
                            "basis": "fixture snapshot — the T0 census export has not landed",
                        },
                        {
                            "name": "currency (D-646/D-1543)",
                            "result": "not-checked",
                            "basis": "fixture snapshot — latest_released/installed come from the T0 census export",
                        },
                    ],
                },
                "install_state": "unknown (fixture)",
                "published_official": True,
                "asset_probes": {
                    "linux_bundle_live": bundle_live,
                    "cargo_resolves": cargo_resolves,
                    "probed_at": now,
                    "basis": "live HTTPS probe by scripts/build-fixture-snapshot.py at fixture build time",
                },
                "history": [],
            }
        )
    canonical = json.dumps(entries, sort_keys=True, separators=(",", ":")).encode()
    snap = {
        "format": "qompass-registry-snapshot/1 (fixture for T0)",
        "snapshot": {
            "generated_at": now,
            "census_tool": "fixture-builder (scripts/build-fixture-snapshot.py)",
            "census_version": "0",
            "source_snapshot_id": hashlib.sha256(canonical).hexdigest(),
        },
        "entries": entries,
    }
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(json.dumps(snap, indent=1, ensure_ascii=False) + "\n")
    print(f"fixture snapshot: {len(entries)} entries -> {OUT}")
    for e in entries:
        print(f"  {e['name']}: bundle_live={e['asset_probes']['linux_bundle_live']} cargo_resolves={e['asset_probes']['cargo_resolves']}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
