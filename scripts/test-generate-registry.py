#!/usr/bin/env python3
"""Gate proofs for scripts/generate-registry.py (DESIGN §4.2 / §6 T1).

Each planted case must fail (or pass) exactly as named:
  1. a planted out-of-scope entry fails the build BY NAME;
  2. a planted unvalidated server.json fails the build BY NAME;
  3. a snapshot removing a previously published entry fails until
     the removal is named with --allow-removal;
  4. a member WITH a remote endpoint gets a Server Card; a stdio
     member gets none;
  5. the served server.json is byte-identical to the source raw;
  6. (TI) a live bundle gains a terminal command running the
     pinned installer artefact with both hashes of record, its
     version derived from the release tag, carried in the data
     module;
  7. (TI) a dead bundle asset yields NO button and NO terminal
     command (§4.2 — the gate is the same for both);
  8. (TI) cargo terminal commands run the pinned installer
     artefact, not a bare `cargo install`.

Run: python3 scripts/test-generate-registry.py  (exit 0 = all pass)
"""
import json
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
GEN = ROOT / "scripts" / "generate-registry.py"
ROSTER = ROOT / "registry" / "roster.json"


def entry(name, slug, raw, **kw):
    e = {
        "name": name,
        "slug": slug,
        "server_json_raw": raw,
        "server_json_sha256": "0" * 64,
        "currency": {"published": "1.0.0", "latest_released": None, "installed": None, "status": "current"},
        "verification": {"card_verdict": None, "tool_count": None, "surface_tokens": None, "checked_at": "t", "checks": []},
        "install_state": "installed",
        "published_official": False,
        "asset_probes": {},
        "history": [],
    }
    e.update(kw)
    return e


def snap(entries):
    return {
        "format": "test",
        "snapshot": {"generated_at": "2026-12-09T00:00:00Z", "census_tool": "test", "census_version": "0", "source_snapshot_id": "test-snap"},
        "entries": entries,
    }


def doc(name, **kw):
    d = {"name": name, "description": "A test server.", "version": "1.0.0", "packages": []}
    d.update(kw)
    return json.dumps(d)


def run(tmp, snapshot, prior=None, extra=()):
    sp = Path(tmp) / "snapshot.json"
    sp.write_text(json.dumps(snapshot))
    cmd = [sys.executable, str(GEN), "--snapshot", str(sp), "--roster", str(ROSTER), "--out-dir", str(Path(tmp) / "out")]
    if prior is not None:
        pp = Path(tmp) / "prior.json"
        pp.write_text(json.dumps(prior))
        cmd += ["--prior", str(pp)]
    cmd += list(extra)
    return subprocess.run(cmd, capture_output=True, text=True)


def main() -> int:
    failures = []

    def check(label, cond, detail=""):
        print(f"{'PASS' if cond else 'FAIL'}: {label} {detail}")
        if not cond:
            failures.append(label)

    good = entry("ai.qompass/bloch", "bloch", doc("ai.qompass/bloch"))

    with tempfile.TemporaryDirectory() as tmp:
        r = run(tmp, snap([good, entry("io.github.NTRanch/ache", "ache", doc("io.github.NTRanch/ache"))]))
        check("planted out-of-scope entry fails by name", r.returncode != 0 and "io.github.NTRanch/ache" in r.stderr, r.stderr.strip()[:120])

    with tempfile.TemporaryDirectory() as tmp:
        bad = entry("ai.qompass/broken", "broken", json.dumps({"name": "ai.qompass/broken", "description": "x"}))
        r = run(tmp, snap([good, bad]))
        check("planted unvalidated server.json fails by name", r.returncode != 0 and "ai.qompass/broken" in r.stderr, r.stderr.strip()[:120])

    with tempfile.TemporaryDirectory() as tmp:
        prior = snap([good, entry("ai.qompass/gone", "gone", doc("ai.qompass/gone"))])
        r = run(tmp, snap([good]), prior=prior)
        check("unnamed removal fails by name", r.returncode != 0 and "gone" in r.stderr, r.stderr.strip()[:120])
        r2 = run(tmp, snap([good]), prior=prior, extra=("--allow-removal", "gone"))
        check("named removal passes", r2.returncode == 0, r2.stderr.strip()[:120])

    with tempfile.TemporaryDirectory() as tmp:
        remote = entry(
            "ai.qompass/remoteone",
            "remoteone",
            doc("ai.qompass/remoteone", remotes=[{"type": "streamable-http", "url": "https://example.com/mcp"}]),
        )
        r = run(tmp, snap([good, remote]))
        base = Path(tmp) / "out" / "public" / "registry" / "v0.1" / "servers"
        check("remote member gets a server card", (base / "remoteone" / "server-card.json").exists())
        check("stdio member gets NO server card", not (base / "bloch" / "server-card.json").exists())
        served = (base / "bloch" / "server.json").read_bytes()
        check("served server.json is byte-identical", served == doc("ai.qompass/bloch").encode())

    # --- TI proofs (DESIGN §6 TI): the terminal routes run the
    # pinned installer artefact; the bundle terminal command is
    # gated exactly like the button (§4.2). ---
    bundle_pkg = {
        "registryType": "mcpb",
        "identifier": "https://github.com/qompassai/bundled/releases/download/v2.0.0/bundled-mcp-2.0.0-linux-x64.mcpb",
        "fileSha256": "a" * 64,
        "transport": {"type": "stdio"},
    }
    with tempfile.TemporaryDirectory() as tmp:
        bundled = entry(
            "ai.qompass/bundled",
            "bundled",
            doc("ai.qompass/bundled", packages=[bundle_pkg]),
            asset_probes={"linux_bundle_live": True},
        )
        r = run(tmp, snap([bundled]))
        base = Path(tmp) / "out" / "public" / "registry" / "v0.1" / "servers"
        entry_doc = json.loads((base / "bundled" / "entry.json").read_text())
        term = entry_doc["install"].get("linux_bundle_terminal", {})
        cmd = term.get("command", "")
        check("live bundle gains a terminal command (TI)", r.returncode == 0 and bool(cmd), r.stderr.strip()[:120])
        check(
            "bundle command runs the pinned installer with both hashes",
            "qompassai/qompass.ai/releases/download/v0.1.0/install-mcp.sh" in cmd
            and "0c3f8a56eed79d53f83715deb940ec102557fb86529705ad815f33511428245c" in cmd
            and ("bundle bundled 2.0.0 " + bundle_pkg["identifier"] + " " + "a" * 64) in cmd,
            cmd[:160],
        )
        check("bundle terminal version derives from the release tag", term.get("version") == "2.0.0", str(term.get("version")))
        data_rs = (Path(tmp) / "out" / "src" / "pages" / "registry_data.rs").read_text()
        check("data module carries the bundle command", "linux_bundle_command: Some(" in data_rs)

    with tempfile.TemporaryDirectory() as tmp:
        dead = entry(
            "ai.qompass/bundled",
            "bundled",
            doc("ai.qompass/bundled", packages=[bundle_pkg]),
            asset_probes={"linux_bundle_live": False},
        )
        r = run(tmp, snap([dead]))
        base = Path(tmp) / "out" / "public" / "registry" / "v0.1" / "servers"
        entry_doc = json.loads((base / "bundled" / "entry.json").read_text())
        check(
            "dead bundle asset: NO button and NO terminal command (§4.2)",
            r.returncode == 0
            and entry_doc["install"]["linux"] == "absent"
            and "linux_bundle_terminal" not in entry_doc["install"],
        )

    with tempfile.TemporaryDirectory() as tmp:
        cargo_pkg = {
            "registryType": "cargo",
            "identifier": "cargocrate",
            "version": "3.1.4",
            "transport": {"type": "stdio"},
        }
        cargod = entry(
            "ai.qompass/cargod",
            "cargod",
            doc("ai.qompass/cargod", packages=[cargo_pkg]),
            asset_probes={"cargo_resolves": True},
        )
        r = run(tmp, snap([cargod]))
        base = Path(tmp) / "out" / "public" / "registry" / "v0.1" / "servers"
        entry_doc = json.loads((base / "cargod" / "entry.json").read_text())
        lcmd = entry_doc["install"]["linux_terminal"]["command"]
        tcmd = entry_doc["install"]["termux"]["command"]
        check(
            "cargo commands run the pinned installer (not bare cargo install)",
            r.returncode == 0
            and "install-mcp.sh" in lcmd and "cargo cargod 3.1.4 cargocrate" in lcmd
            and "install-mcp-termux.sh" in tcmd and "cargod 3.1.4 cargocrate" in tcmd
            and not lcmd.startswith("cargo install"),
            lcmd[:160],
        )

    # --- gateway class (Owner ruling 2026-12-14): the class and
    # its route block pass through to entry.json and the index; a
    # gateway entry without a backend list fails BY NAME; a direct
    # entry carries neither key anywhere. ---
    with tempfile.TemporaryDirectory() as tmp:
        gw = entry(
            "ai.qompass/gateone",
            "gateone",
            doc("ai.qompass/gateone"),
            member_class="gateway",
            gateway={
                "transport": "streamable-http",
                "endpoint": "http://127.0.0.1:9999/mcp",
                "auth": "OAuth 2.1 authorization-code + PKCE (S256)",
                "backends": [{"member": "ai.qompass/bloch", "slug": "bloch", "exposed_read_tools": 3}],
            },
        )
        r = run(tmp, snap([good, gw]))
        base = Path(tmp) / "out" / "public" / "registry" / "v0.1" / "servers"
        gdoc = json.loads((base / "gateone" / "entry.json").read_text()) if r.returncode == 0 else {}
        check(
            "gateway class + route block pass through to entry.json",
            r.returncode == 0
            and gdoc.get("member_class") == "gateway"
            and gdoc.get("gateway", {}).get("backends", [{}])[0].get("slug") == "bloch",
            r.stderr.strip()[:120],
        )
        idx = json.loads((base / "index.json").read_text()) if r.returncode == 0 else {"servers": []}
        gidx = next((s for s in idx["servers"] if s["name"] == "ai.qompass/gateone"), {})
        didx = next((s for s in idx["servers"] if s["name"] == "ai.qompass/bloch"), {})
        check(
            "index marks the gateway; the direct member stays unmarked",
            gidx.get("member_class") == "gateway" and "member_class" not in didx,
        )
        bdoc = json.loads((base / "bloch" / "entry.json").read_text()) if r.returncode == 0 else {}
        check(
            "direct member entry.json carries no gateway keys",
            "member_class" not in bdoc and "gateway" not in bdoc,
        )

    with tempfile.TemporaryDirectory() as tmp:
        badgw = entry("ai.qompass/badgate", "badgate", doc("ai.qompass/badgate"), member_class="gateway")
        r = run(tmp, snap([good, badgw]))
        check("gateway without a backend list fails by name", r.returncode != 0 and "ai.qompass/badgate" in r.stderr, r.stderr.strip()[:120])

    total = 17
    print(f"\n{total - len(failures)}/{total} gate proofs passed" if not failures else f"\nFAILURES: {failures}")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
