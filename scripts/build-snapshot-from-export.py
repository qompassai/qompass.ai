#!/usr/bin/env python3
"""Build the T1 registry snapshot from a real T0 census export.

Integration step for tranche T1 (see RECORD.md in
~/workspace/qompass-registry-design-20261209): the generator
(scripts/generate-registry.py) was proven against a FIXTURE snapshot
because the T0 gunsmith census export had not landed when T1 built.
This adapter consumes the real export (format
gunsmith-census-export/1) and emits registry/snapshot.json in the
exact shape the generator consumes — same §2.3 envelope, carried
verbatim from the export. The generator is unchanged by this step;
the only generator change in the integration is that it now also
prints the snapshot's `excluded` list in the generation report.

Field sources (DESIGN.md §2.1 — a field with no named source does
not ship):
  name / packages / version   the member's server.json of record,
                              verbatim bytes read from
                              --server-json-root/<member>/specs/
                              (primo's /opt layout); the adapter
                              FAILS if the parsed bytes differ from
                              the export's server_json document —
                              that equality is the population-wide
                              verbatim proof at snapshot-build time
  currency.published          server.json version
  currency.latest_released    crates.io record for the member's
                              cargo package (live probe, below)
  currency.installed          the live surface's own version
                              report: surface_index.server_version
                              for probed MCP members; the CLI
                              --version probe's first line for CLI
                              members; otherwise null (not sourced)
  currency.status             derived per DESIGN §2.1: "current"
                              iff published == latest_released ==
                              installed; "drift" when all three are
                              known and differ; otherwise "partial"
                              with the unsourced values named
  verification.card_verdict   the export's card_verify verdict,
                              verbatim (agree / disagree /
                              unverifiable / error / cli-surface)
  verification.tool_count     surface_index tool_count (live
                              tools/list); for CLI members the
                              card-declared tool count, with the
                              basis named in tool_count_basis
  verification.surface_tokens surface_index budget full_list_tokens
  install_state               census install_state, verbatim
  published_official          inherited from the prior snapshot
                              (the staging programme's record as
                              carried by the T1 fixture snapshot);
                              False for members the prior snapshot
                              does not carry — never invented here
  asset_probes                live HTTPS probes run by THIS script
                              at snapshot build time (bundle asset
                              liveness, crates.io resolution) —
                              the fixture's probe results are never
                              carried forward

Appearance gates (DESIGN §4.2 / §5.4), applied here and named in
the snapshot's `excluded` list (the generator prints them in the
generation report — failures are named, never silently dropped):
  - a census member with no server.json of record does not appear
    (there is nothing verbatim to serve);
  - a member whose server.json name is outside ai.qompass/* does
    not appear (Bloch scope filter). The generator's own scope
    gate remains as the backstop for anything fed to it as an
    entry.

Run (from the site repo root, after staging the export and the
/opt server.json tree from primo):
  python3 scripts/build-snapshot-from-export.py \
      --export /path/to/census-export.json \
      --server-json-root /path/to/opt-mirror \
      --prior registry/snapshot.json
"""
import argparse
import hashlib
import json
import re
import sys
import urllib.request
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
NAME_RE = re.compile(r"^ai\.qompass/[a-z0-9][a-z0-9._-]*$")
SEMVER = re.compile(r"\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?(?:\+[0-9A-Za-z.-]+)?")
UA = {"User-Agent": "qompass-registry-t1-integration (build-snapshot-from-export)"}


def probe_url(url: str) -> bool:
    req = urllib.request.Request(url, method="GET", headers=UA)
    try:
        with urllib.request.urlopen(req, timeout=20) as resp:
            resp.read(64)
            return 200 <= resp.status < 300
    except Exception:
        return False


def probe_crate(crate: str):
    """Returns (resolves, latest_released). One crates.io API call
    serves both the §3.5 resolution probe and the §2.1 currency
    source."""
    url = f"https://crates.io/api/v1/crates/{crate}"
    req = urllib.request.Request(url, method="GET", headers=UA)
    try:
        with urllib.request.urlopen(req, timeout=20) as resp:
            if not (200 <= resp.status < 300):
                return False, None
            doc = json.loads(resp.read().decode("utf-8"))
    except Exception:
        return False, None
    info = doc.get("crate") or {}
    return True, (info.get("max_stable_version") or info.get("newest_version"))


def semver_in(text):
    if not text:
        return None
    m = SEMVER.search(text)
    return m.group(0) if m else None


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--export", required=True, help="T0 census export JSON (gunsmith-census-export/1)")
    ap.add_argument(
        "--server-json-root",
        required=True,
        help="tree holding <member>/specs/server.json raw bytes (primo /opt layout)",
    )
    ap.add_argument("--prior", default=None, help="prior snapshot JSON (published_official inheritance)")
    ap.add_argument("--out", default=str(ROOT / "registry" / "snapshot.json"))
    args = ap.parse_args()

    export = json.loads(Path(args.export).read_text())
    if export.get("format") != "gunsmith-census-export/1":
        print(f"build-snapshot: FAIL: export format is {export.get('format')!r}, not gunsmith-census-export/1", file=sys.stderr)
        return 1
    envelope = export["snapshot"]
    sj_root = Path(args.server_json_root)
    now = datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")

    prior_entries = {}
    if args.prior:
        prior = json.loads(Path(args.prior).read_text())
        prior_entries = {e["slug"]: e for e in prior["entries"]}

    members = [e for e in export["entries"] if e.get("kind") == "mcp-member"]
    skills = [e for e in export["entries"] if e.get("kind") == "skill"]
    entries, excluded = [], []

    for member in sorted(members, key=lambda e: e["name"]):
        slug = member["name"]
        census = member["census"]
        sj = member.get("server_json")
        if sj is None:
            excluded.append(
                {
                    "member": slug,
                    "name": None,
                    "reason": "no server.json of record in the census — nothing verbatim to serve (§4.2 appearance gate)",
                }
            )
            continue
        raw_path = sj_root / slug / "specs" / "server.json"
        if not raw_path.exists():
            print(f"build-snapshot: FAIL: {slug}: export carries a server_json but {raw_path} is missing", file=sys.stderr)
            return 1
        raw = raw_path.read_bytes()
        if json.loads(raw) != sj:
            print(
                f"build-snapshot: FAIL: {slug}: on-disk server.json differs from the export's document (verbatim proof broken)",
                file=sys.stderr,
            )
            return 1
        name = sj.get("name")
        if not NAME_RE.match(name or ""):
            excluded.append(
                {
                    "member": slug,
                    "name": name,
                    "reason": f"server.json name '{name}' is outside the registry namespace ai.qompass/* — withheld by the Bloch scope filter (DESIGN §5.4)",
                }
            )
            continue

        doc = sj
        packages = doc.get("packages", [])
        card_verify = member.get("card_verify") or {}
        verdict = card_verify.get("verdict")
        surface = member.get("surface_index")
        surface = surface if isinstance(surface, dict) else None

        # --- live probes (this run, this host) --------------------
        probes = {"linux_bundle_live": None, "windows_bundle_live": None, "cargo_resolves": None, "probed_at": now,
                  "basis": "live HTTPS probe by scripts/build-snapshot-from-export.py at snapshot build time"}
        crate_latest = {}
        for pkg in packages:
            ident = pkg.get("identifier", "")
            if pkg.get("registryType") == "mcpb":
                live = probe_url(ident)
                if "linux" in ident:
                    probes["linux_bundle_live"] = live
                if "windows" in ident:
                    probes["windows_bundle_live"] = live
            elif pkg.get("registryType") == "cargo" and ident not in crate_latest:
                resolves, latest = probe_crate(ident)
                crate_latest[ident] = (resolves, latest)
                probes["cargo_resolves"] = resolves

        # --- currency (§2.1) --------------------------------------
        published = doc.get("version")
        cargo_pkg = next((p for p in packages if p.get("registryType") == "cargo"), None)
        latest_released = crate_latest.get(cargo_pkg["identifier"], (None, None))[1] if cargo_pkg else None
        installed = None
        installed_basis = None
        if surface and surface.get("server_version"):
            installed = surface["server_version"]
            installed_basis = "live surface server_version (gunsmith surface_index, T0 census export)"
        elif verdict == "cli-surface":
            for probe in card_verify.get("probes", []):
                if probe.get("flag") == "--version":
                    installed = semver_in((probe.get("result") or {}).get("first_line"))
                    installed_basis = "CLI --version probe first line (gunsmith cli_surface_report, T0 census export)"
        missing = []
        if latest_released is None:
            missing.append("latest_released not sourced (no cargo package record on crates.io)" if cargo_pkg else "latest_released not sourced (no cargo package)")
        if installed is None:
            missing.append("installed not sourced (no live surface version report)")
        if latest_released is not None and installed is not None:
            status = "current" if published == latest_released == installed else "drift"
        else:
            status = "partial — " + "; ".join(missing)
        currency = {
            "published": published,
            "latest_released": latest_released,
            "installed": installed,
            "status": status,
        }

        # --- verification (§2.1) ----------------------------------
        if surface:
            tool_count = surface.get("tool_count")
            tool_basis = "live tools/list via gunsmith surface_index (T0 census export)"
            surface_tokens = (surface.get("budget") or {}).get("full_list_tokens")
        elif verdict == "cli-surface":
            declared = card_verify.get("declared_tools") or []
            tool_count = len(declared)
            tool_basis = "card-declared tools — CLI member, no live tools/list"
            surface_tokens = None
        else:
            tool_count = None
            tool_basis = None
            surface_tokens = None

        if verdict == "agree":
            card_check = ("pass", "gunsmith card_verify against the member's live surface (T0 census export): agree")
        elif verdict == "disagree":
            card_check = (
                "fail",
                f"gunsmith card_verify against the member's live surface (T0 census export): disagree ({len(card_verify.get('diffs', []))} diff(s), named in the export)",
            )
        elif verdict == "cli-surface":
            card_check = ("pass", "CLI member — gunsmith cli_surface_report (T0 census export); no MCP card surface to verify")
        elif verdict == "unverifiable":
            card_check = ("not-checked", f"gunsmith card_verify: unverifiable — {card_verify.get('reason')}")
        elif verdict == "error":
            err = card_verify.get("error") or {}
            card_check = ("not-checked", f"gunsmith card_verify: live probe failed — {err.get('code')}: {err.get('message')}")
        else:
            card_check = ("not-checked", f"gunsmith card_verify verdict not recognised: {verdict!r}")

        prior_entry = prior_entries.get(slug)
        staged_check = None
        if prior_entry:
            for chk in prior_entry.get("verification", {}).get("checks", []):
                if "mcp-publisher" in (chk.get("basis") or "") and chk.get("result") == "pass":
                    staged_check = chk
        if staged_check:
            validation_check = staged_check
        else:
            validation_check = {
                "name": "server.json validated",
                "result": "not-checked",
                "basis": "structural validation is enforced by the registry generator as a build gate (DESIGN §4.2); mcp-publisher is not installed on this host",
            }

        currency_check_result = {"current": "pass", "drift": "fail"}.get(status, "not-checked")
        checks = [
            {"name": "card verdict (gunsmith card_verify)", "result": card_check[0], "basis": card_check[1]},
            validation_check,
            {
                "name": "currency (D-646/D-1543)",
                "result": currency_check_result,
                "basis": (
                    f"published {published} (server.json); latest_released {latest_released} (crates.io); "
                    f"installed {installed} ({installed_basis or 'not sourced'})"
                ),
            },
        ]
        verification = {
            "card_verdict": verdict,
            "tool_count": tool_count,
            "tool_count_basis": tool_basis,
            "surface_tokens": surface_tokens,
            "checked_at": envelope["generated_at"],
            "checks": checks,
        }

        entries.append(
            {
                "name": name,
                "slug": slug,
                "server_json_raw": raw.decode("utf-8"),
                "server_json_sha256": hashlib.sha256(raw).hexdigest(),
                "currency": currency,
                "verification": verification,
                "install_state": census.get("install_state"),
                "published_official": (prior_entry or {}).get("published_official", False),
                "asset_probes": probes,
                "history": [],
            }
        )

    snap = {
        "format": "qompass-registry-snapshot/1",
        "snapshot": envelope,
        "entries": entries,
        "excluded": excluded,
    }
    out_path = Path(args.out)
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_text(json.dumps(snap, indent=1, ensure_ascii=False) + "\n")
    print(
        f"real snapshot: {len(entries)} entries, {len(excluded)} excluded "
        f"(census: {len(members)} members, {len(skills)} skills — skills are T2's surface) -> {out_path}"
    )
    for e in entries:
        print(
            f"  {e['name']}: verdict={e['verification']['card_verdict']} currency={e['currency']['status']} "
            f"bundle_live={e['asset_probes']['linux_bundle_live']} cargo_resolves={e['asset_probes']['cargo_resolves']}"
        )
    for x in excluded:
        print(f"  EXCLUDED {x['member']}: {x['reason']}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
