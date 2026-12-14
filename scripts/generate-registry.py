#!/usr/bin/env python3
"""Generate the qompass.ai MCP registry from ONE census snapshot.

Design of record: ~/workspace/qompass-registry-design-20261209/DESIGN.md
§2.3 (snapshot envelope), §3.1 (static generation inside the site
build), §3.3 (machine endpoints), §3.5 (install surface), §4.2
(appearance gates), §4.3 (supersession/history); ADDENDUM.md A1
(Atom change feed) and A3 (manifest-diff audit); RATINGS.md §4
(check-by-check evidence in entry.json; verification.tool_classes
is populated only by the toolclass merge — see the adapter and the
toolclass crate's CONSUMPTION.md — and passes through when present).

Consumes:
  registry/snapshot.json   the census snapshot (the T0 gunsmith
                           census export, adapted by
                           scripts/build-snapshot-from-export.py;
                           the fixture built by
                           scripts/build-fixture-snapshot.py is
                           superseded history). The snapshot may
                           carry an `excluded` list — census members
                           withheld by the §4.2 appearance gates at
                           snapshot-build time; they are named in
                           the generation report, never silently
                           dropped.
  registry/roster.json     the human-page roster (the retired
                           MCP_SERVERS constant, as data)

Emits:
  src/pages/registry_data.rs            Rust data module: MCP_SERVERS
                                        (re-sourced) + REGISTRY_ENTRIES
                                        + snapshot id/date constants
  public/registry/v0.1/servers          full index (documented
                                        no-pagination divergence, §3.3)
  public/registry/v0.1/servers/<slug>/server.json   VERBATIM bytes
  public/registry/v0.1/servers/<slug>/entry.json    estate enrichment
  public/registry/v0.1/servers/<slug>/versions      history[] list
  public/registry/v0.1/servers/<slug>/server-card.json
                                        only for members whose
                                        server.json carries remotes[]
                                        (ext-server-card shape, SEP-2127);
                                        stdio members get NO card
  public/registry/changes.atom          snapshot-diff change feed (A1)
  registry/generation-report.md         gates, withholdings, A3 diff
                                        audit, per-platform matrix

Appearance gates (§4.2), enforced here, failing the build BY NAME:
  - namespace must be ai.qompass/* (Bloch scope filter);
  - server.json must validate structurally against the schema of
    record's required shape (name/description/version, semver,
    known package registryTypes, transport types) — mcp-publisher
    is not installed on this host; the staging programme's
    mcp-publisher validation is carried in the snapshot's checks;
  - a snapshot that would remove a previously published entry
    fails until the removal is named via --allow-removal <slug>.
  - member_class (Owner ruling 2026-12-14): an entry may carry
    member_class "gateway" plus a gateway block (transport,
    endpoint, auth, backend member list). The generator fails a
    gateway entry that carries no backend list, by name, and
    passes member_class + gateway through to entry.json and the
    index. A gateway's tool_count is its backends' fronted tools
    (see the entry's tool_count_basis), never its own.

Run from the repo root: python3 scripts/generate-registry.py
"""
import argparse
import hashlib
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SEMVER = re.compile(r"^\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?(?:\+[0-9A-Za-z.-]+)?$")
NAME_RE = re.compile(r"^ai\.qompass/[a-z0-9][a-z0-9._-]*$")
KNOWN_REGISTRY_TYPES = {"mcpb", "cargo", "npm", "pypi", "nuget", "oci"}
# --- Installer artefact (DESIGN §6, tranche TI) ---------------------
# The terminal routes run the estate installer artefact:
# a versioned, hash-pinned script of record, fetched from its
# pinned release — never a floating ref. The generated one-liner
# verifies the script's own SHA-256 against the hash baked in
# here before executing it, so an unreleased or tampered pin
# fails closed at the fetch. Per-script hashes are the release
# manifest of record (the artefact's RELEASES.md, tranche TI
# build). Home: FOLDED into this repo (installer/) by Owner
# ruling 2026-12-11 — the standalone qompassai/mcp-installer
# repo planned at TI build time was never created, and the
# v0.1.0 release is cut from this repo instead (see the
# registry programme's TI-RECORD).
INSTALLER_REPO = "qompassai/qompass.ai"
INSTALLER_VERSION = "0.1.0"
INSTALLER_BASE = (
    f"https://github.com/{INSTALLER_REPO}/releases/download/v{INSTALLER_VERSION}"
)
INSTALLER_SHA256 = {
    "install-mcp.sh": "0c3f8a56eed79d53f83715deb940ec102557fb86529705ad815f33511428245c",
    "install-mcp.ps1": "95bbedeaeb7eefe97066ce6f2ab629ab7fe274ee87576ac7dc26ed7728f06019",
    "install-mcp-termux.sh": "5080892ffba783a06025b2f09b838d87cac873df6e3de9905927bd4376e9739e",
}
INSTALLER_NOTE = (
    f"Terminal routes run the estate installer artefact "
    f"({INSTALLER_REPO} v{INSTALLER_VERSION}, DESIGN §6 TI): each "
    f"generated command fetches the pinned script from "
    f"{INSTALLER_BASE}, verifies its SHA-256 against the hash of "
    f"record baked into the generator, and only then runs it. The "
    f"v{INSTALLER_VERSION} release upload is TI's landing act; "
    f"until it is live the commands fail closed at the fetch."
)


def posix_installer_cmd(script: str, invocation: str) -> str:
    """One-command terminal route (POSIX form): fetch the pinned
    installer, verify its hash, run it with the given invocation."""
    sha = INSTALLER_SHA256[script]
    return (
        f'd=$(mktemp -d) && curl -fsSL {INSTALLER_BASE}/{script} -o "$d/{script}" '
        f'&& echo "{sha}  $d/{script}" | sha256sum -c - '
        f'&& sh "$d/{script}" {invocation}'
    )


def ps_installer_cmd(invocation: str) -> str:
    """One-command terminal route (PowerShell form), same shape."""
    script = "install-mcp.ps1"
    sha = INSTALLER_SHA256[script]
    return (
        f'$d = Join-Path ([System.IO.Path]::GetTempPath()) '
        f'("qompass-install-" + [guid]::NewGuid().ToString("N")); '
        f'New-Item -ItemType Directory $d | Out-Null; '
        f'Invoke-WebRequest "{INSTALLER_BASE}/{script}" -OutFile "$d\\{script}"; '
        f'if ((Get-FileHash "$d\\{script}").Hash -ine "{sha}") '
        f'{{ throw "installer SHA-256 mismatch - aborting" }}; '
        f'& "$d\\{script}" {invocation}'
    )


def bundle_version(pkg: dict, doc_version: str) -> str:
    """The bundle package's version of record: mcpb packages carry
    no version field, so it is the release-tag segment of the
    package identifier (…/download/v<version>/<asset>), falling
    back to the server.json version."""
    m = re.search(r"/download/v?([^/]+)/", pkg.get("identifier", ""))
    return m.group(1) if m else doc_version


def fail(msg: str) -> int:
    print(f"generate-registry: FAIL: {msg}", file=sys.stderr)
    return 1


def rust_str(s):
    if s is None:
        return "None"
    out = (
        s.replace("\\", "\\\\")
        .replace('"', '\\"')
        .replace("\n", "\\n")
        .replace("\r", "\\r")
        .replace("\t", "\\t")
    )
    return f'Some("{out}")' if False else f'"{out}"'


def rust_opt(s):
    return "None" if s is None else f"Some({rust_str(s)})"


def validate_server_json(entry):
    """Structural validation against the server.schema.json shape of
    record. Returns a list of problems (empty = valid)."""
    name = entry.get("name", "<unnamed>")
    raw = entry.get("server_json_raw")
    if raw is None:
        return [f"{name}: snapshot entry carries no server_json_raw"]
    try:
        doc = json.loads(raw)
    except json.JSONDecodeError as exc:
        return [f"{name}: server.json is not valid JSON ({exc})"]
    problems = []
    if doc.get("name") != entry.get("name"):
        problems.append(f"{name}: server.json name does not match snapshot entry name")
    for field in ("description", "version"):
        if not doc.get(field):
            problems.append(f"{name}: server.json missing required field '{field}'")
    if doc.get("version") and not SEMVER.match(str(doc["version"])):
        problems.append(f"{name}: version '{doc['version']}' is not semver")
    for pkg in doc.get("packages", []):
        rt = pkg.get("registryType")
        if rt not in KNOWN_REGISTRY_TYPES:
            problems.append(f"{name}: package registryType '{rt}' is not a known type")
        if not pkg.get("identifier"):
            problems.append(f"{name}: package of type '{rt}' has no identifier")
        t = (pkg.get("transport") or {}).get("type")
        if t not in ("stdio", "streamable-http", "sse"):
            problems.append(f"{name}: package transport type '{t}' is not valid")
    for remote in doc.get("remotes", []) or []:
        if not remote.get("url"):
            problems.append(f"{name}: remote without url")
    return problems


def derive_install(entry, doc):
    """§3.5 install derivation + §4.2 button gate.

    Returns (install, buttons, withholdings) where buttons maps
    platform -> dict for the Rust module, withholdings is a list of
    (platform, missing-piece) named for the generation report."""
    probes = entry.get("asset_probes", {})
    packages = doc.get("packages", [])
    install = {"linux": "absent", "windows": "absent", "termux": "absent", "asset_live": {}}
    buttons = {}
    withholdings = []
    slug = entry["slug"]
    version = doc["version"]

    def mcpb(platform_word):
        for pkg in packages:
            if pkg.get("registryType") == "mcpb" and platform_word in pkg.get("identifier", ""):
                return pkg
        return None

    # Linux bundle button.
    pkg = mcpb("linux")
    if pkg is None:
        withholdings.append(("linux bundle", "no linux-x64 mcpb package in server.json"))
    elif not pkg.get("fileSha256"):
        withholdings.append(("linux bundle", "mcpb package carries no fileSha256"))
    elif probes.get("linux_bundle_live") is not True:
        withholdings.append(("linux bundle", "package identifier does not resolve at generation time (asset not live)"))
    else:
        install["linux"] = {"identifier": pkg["identifier"], "fileSha256": pkg["fileSha256"]}
        install["asset_live"]["linux"] = True
        buttons["linux"] = {"url": pkg["identifier"], "sha256": pkg["fileSha256"]}
        bver = bundle_version(pkg, version)
        bundle_cmd = posix_installer_cmd(
            "install-mcp.sh",
            f"bundle {slug} {bver} {pkg['identifier']} {pkg['fileSha256']}",
        )
        install["linux_bundle_terminal"] = {
            "identifier": pkg["identifier"],
            "version": bver,
            "command": bundle_cmd,
        }
        buttons["linux_bundle_cmd"] = bundle_cmd

    # Windows bundle button — no fleet member carries one today (§3.5).
    pkg = mcpb("windows")
    if pkg is None:
        withholdings.append(("windows bundle", "no windows-x64 mcpb package in server.json"))
    elif not pkg.get("fileSha256"):
        withholdings.append(("windows bundle", "mcpb package carries no fileSha256"))
    elif probes.get("windows_bundle_live") is not True:
        withholdings.append(("windows bundle", "package identifier does not resolve at generation time (asset not live)"))
    else:
        install["windows"] = {"identifier": pkg["identifier"], "fileSha256": pkg["fileSha256"]}
        install["asset_live"]["windows"] = True
        buttons["windows"] = {"url": pkg["identifier"], "sha256": pkg["fileSha256"]}
        bver = bundle_version(pkg, version)
        bundle_cmd = ps_installer_cmd(
            f'-Name {slug} -Version {bver} '
            f'-BundleUrl "{pkg["identifier"]}" -Sha256 "{pkg["fileSha256"]}"'
        )
        install["windows_bundle_terminal"] = {
            "identifier": pkg["identifier"],
            "version": bver,
            "command": bundle_cmd,
        }
        buttons["windows_bundle_cmd"] = bundle_cmd

    # Cargo terminal route (Linux + Termux forms of the same command).
    cargo = next((p for p in packages if p.get("registryType") == "cargo"), None)
    if cargo is None:
        withholdings.append(("linux terminal (cargo)", "no cargo package in server.json"))
        withholdings.append(("termux terminal (cargo)", "no cargo package in server.json"))
    elif probes.get("cargo_resolves") is not True:
        withholdings.append(("linux terminal (cargo)", "cargo identifier does not resolve at generation time"))
        withholdings.append(("termux terminal (cargo)", "cargo identifier does not resolve at generation time"))
    else:
        crate = cargo["identifier"]
        pinned = cargo.get("version", version)
        # §3.5: the terminal route runs the installer artefact,
        # whose cargo mode performs the install through cargo's
        # checksum-verified path plus the D-1543 version probe and
        # prints the config snippet — none of which a bare
        # `cargo install` line does. (T1 generated the bare form;
        # TI supersedes it, as its INSTALLER_NOTE anticipated.)
        linux_cmd = posix_installer_cmd(
            "install-mcp.sh", f"cargo {slug} {pinned} {crate}"
        )
        termux_cmd = posix_installer_cmd(
            "install-mcp-termux.sh", f"{slug} {pinned} {crate}"
        )
        install["termux"] = {"identifier": crate, "version": pinned, "command": termux_cmd}
        install["linux_terminal"] = {"identifier": crate, "version": pinned, "command": linux_cmd}
        install["asset_live"]["cargo"] = True
        buttons["linux_cmd"] = linux_cmd
        buttons["termux_cmd"] = termux_cmd
    return install, buttons, withholdings


def server_card(entry, doc):
    """ext-server-card shape (SEP-2127): identity + REMOTE endpoints
    only. Returns None when the member has no remote endpoint — a
    card is never invented for a stdio member."""
    remotes = doc.get("remotes") or []
    if not remotes:
        return None
    card = {
        "$schema": "https://static.modelcontextprotocol.io/schemas/v1/server-card.schema.json",
        "name": doc["name"],
        "version": doc["version"],
        "description": doc["description"][:100],
        "remotes": [
            {
                "type": r.get("type", "streamable-http"),
                "url": r["url"],
                **({"supportedProtocolVersions": r["supportedProtocolVersions"]} if r.get("supportedProtocolVersions") else {}),
            }
            for r in remotes
        ],
    }
    if doc.get("title"):
        card["title"] = doc["title"]
    if doc.get("websiteUrl"):
        card["websiteUrl"] = doc["websiteUrl"]
    if doc.get("repository"):
        card["repository"] = doc["repository"]
    return card


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--snapshot", default=str(ROOT / "registry" / "snapshot.json"))
    ap.add_argument("--prior", default=None, help="prior snapshot JSON (removal guard + diff + feed)")
    ap.add_argument("--allow-removal", action="append", default=[], help="slug whose removal a human has named")
    ap.add_argument("--roster", default=str(ROOT / "registry" / "roster.json"))
    ap.add_argument("--out-dir", default=str(ROOT), help="site tree root to write into")
    args = ap.parse_args()
    out = Path(args.out_dir)

    snap = json.loads(Path(args.snapshot).read_text())
    envelope = snap["snapshot"]
    entries = snap["entries"]
    excluded = snap.get("excluded", [])
    tc_source = snap.get("tool_classes_source")
    prior_entries = {}
    if args.prior:
        prior = json.loads(Path(args.prior).read_text())
        prior_entries = {e["slug"]: e for e in prior["entries"]}

    # --- §4.2 gates -------------------------------------------------
    for entry in entries:
        if not NAME_RE.match(entry.get("name", "")):
            return fail(
                f"scope filter: entry '{entry.get('name')}' is outside the ai.qompass/* namespace (Bloch scope gate)"
            )
    problems = []
    for entry in entries:
        problems.extend(validate_server_json(entry))
    if problems:
        return fail("unvalidated server.json: " + "; ".join(problems))
    for entry in entries:
        mc = entry.get("member_class")
        if mc is not None and mc not in ("direct", "gateway"):
            return fail(
                f"member class: entry '{entry.get('name')}' carries unknown member_class '{mc}'"
            )
        if mc == "gateway" and not (entry.get("gateway") or {}).get("backends"):
            return fail(
                f"member class: gateway entry '{entry.get('name')}' carries no gateway.backends list"
            )
    removed = sorted(set(prior_entries) - {e["slug"] for e in entries})
    unnamed = [s for s in removed if s not in args.allow_removal]
    if unnamed:
        return fail(
            "removal guard: snapshot would remove previously published entries "
            + ", ".join(unnamed)
            + " — a human must name each removal (--allow-removal)"
        )

    # --- per-entry derivation --------------------------------------
    registry_root = out / "public" / "registry" / "v0.1" / "servers"
    index_entries = []
    report_withholdings = []
    matrix = []
    cards_made, cards_withheld = [], []
    diff_rows = []
    feed_changes = []
    rust_entries = []

    for entry in sorted(entries, key=lambda e: e["slug"]):
        slug = entry["slug"]
        doc = json.loads(entry["server_json_raw"])
        install, buttons, withholdings = derive_install(entry, doc)
        for platform, missing in withholdings:
            report_withholdings.append((entry["name"], platform, missing))
        matrix.append(
            (
                entry["name"],
                "button" if "linux" in buttons else "—",
                "button" if "windows" in buttons else "—",
                "command" if ("linux_cmd" in buttons or "linux_bundle_cmd" in buttons) else "—",
                "command" if "windows_bundle_cmd" in buttons else "—",
                "command" if "termux_cmd" in buttons else "—",
            )
        )

        # history[]: prior history carried forward + this snapshot (§4.3)
        history = list(entry.get("history", []))
        prior = prior_entries.get(slug)
        if prior is not None:
            history = list(prior.get("history", []))
            if not any(h["version"] == prior["currency"]["published"] for h in history):
                history.append(
                    {"version": prior["currency"]["published"], "snapshot_date": prior.get("snapshot_date", "prior snapshot")}
                )
        if not any(h["version"] == doc["version"] for h in history):
            history.append({"version": doc["version"], "snapshot_date": envelope["generated_at"]})

        # A3 manifest-diff audit + A1 feed changes
        if prior is None:
            diff_rows.append((entry["name"], "added", "new entry in this snapshot"))
            feed_changes.append((entry, "added", f"{entry['name']} added at version {doc['version']}"))
        else:
            pdoc = json.loads(prior["server_json_raw"])
            classes = []
            if pdoc["version"] != doc["version"]:
                classes.append("version-bump")
            if (prior.get("verification", {}).get("tool_count") != entry.get("verification", {}).get("tool_count")) or (
                prior.get("verification", {}).get("surface_tokens") != entry.get("verification", {}).get("surface_tokens")
            ):
                classes.append("surface-change")
            if pdoc.get("packages", []) != doc.get("packages", []):
                classes.append("package-change (flagged for human review)")
            if classes:
                diff_rows.append((entry["name"], ", ".join(classes), f"{pdoc['version']} -> {doc['version']}"))
                feed_changes.append((entry, "changed", f"{entry['name']} changed ({', '.join(classes)}): {pdoc['version']} -> {doc['version']}"))
            if prior.get("currency", {}).get("status") != entry.get("currency", {}).get("status"):
                feed_changes.append((entry, "currency-flipped", f"{entry['name']} currency status: {prior.get('currency', {}).get('status')} -> {entry.get('currency', {}).get('status')}"))
            if prior.get("verification", {}).get("card_verdict") != entry.get("verification", {}).get("card_verdict"):
                feed_changes.append((entry, "card-verdict-flipped", f"{entry['name']} card verdict: {prior.get('verification', {}).get('card_verdict')} -> {entry.get('verification', {}).get('card_verdict')}"))
        # --- machine endpoints (§3.3) -------------------------------
        member_dir = registry_root / slug
        member_dir.mkdir(parents=True, exist_ok=True)
        (member_dir / "server.json").write_bytes(entry["server_json_raw"].encode("utf-8"))
        enriched = {
            "name": entry["name"],
            "slug": slug,
            "snapshot": envelope,
            "currency": entry["currency"],
            # verification passes through whole, including
            # tool_classes when the snapshot carries it: the
            # classifier of record (toolclass, RATINGS §4.8) exists,
            # and the merge that populates the key is the only
            # source that can (the toolclass crate's CONSUMPTION.md).
            # Unmerged snapshots keep the key absent — a field with
            # no named source does not ship.
            "verification": dict(entry["verification"]),
            "install_state": entry.get("install_state"),
            "install": install,
            "published_official": entry.get("published_official"),
            # member_class + gateway pass through when the snapshot
            # carries them (gateway members, Owner ruling
            # 2026-12-14): the entry describes the route — endpoint,
            # auth, backend members — and never re-publishes the
            # backends' tools as the gateway's own.
            **({"member_class": entry["member_class"]} if entry.get("member_class") else {}),
            **({"gateway": entry["gateway"]} if entry.get("gateway") else {}),
            "history": history,
            "ratings": {
                "provenance": {
                    "package_sha256": next(
                        (p.get("fileSha256") for p in doc.get("packages", []) if p.get("fileSha256")), None
                    ),
                    "server_json_sha256": entry.get("server_json_sha256"),
                    "slsa_build_level": "L1",
                    "basis": "provenance exists: build record + pinned hash of record (RATINGS.md §4.1)",
                    "checked_at": envelope["generated_at"],
                }
            },
        }
        (member_dir / "entry.json").write_text(json.dumps(enriched, indent=1, ensure_ascii=False) + "\n")
        (member_dir / "versions").write_text(
            json.dumps({"name": entry["name"], "versions": history}, indent=1) + "\n"
        )
        card = server_card(entry, doc)
        if card is not None:
            (member_dir / "server-card.json").write_text(json.dumps(card, indent=1) + "\n")
            cards_made.append(entry["name"])
        else:
            cards_withheld.append((entry["name"], "no remote endpoint in server.json (stdio member) — no card generated"))

        index_entries.append(
            {
                "name": entry["name"],
                "title": doc.get("title"),
                "description": doc.get("description"),
                "version": doc["version"],
                "server_json": f"/registry/v0.1/servers/{slug}/server.json",
                "entry": f"/registry/v0.1/servers/{slug}/entry.json",
                "versions": f"/registry/v0.1/servers/{slug}/versions",
                **({"member_class": entry["member_class"]} if entry.get("member_class") else {}),
                **({"server_card": f"/registry/v0.1/servers/{slug}/server-card.json"} if card else {}),
            }
        )
        ver = entry["verification"]
        rust_entries.append(
            "    RegistryEntry {\n"
            f"        slug: {rust_str(slug)},\n"
            f"        name: {rust_str(entry['name'])},\n"
            f"        version: {rust_str(doc['version'])},\n"
            f"        currency_status: {rust_str(entry['currency']['status'])},\n"
            f"        card_verdict: {rust_opt(ver.get('card_verdict'))},\n"
            f"        tool_count: {'Some(%d)' % ver['tool_count'] if ver.get('tool_count') is not None else 'None'},\n"
            f"        linux_button_url: {rust_opt(buttons.get('linux', {}).get('url'))},\n"
            f"        linux_button_sha256: {rust_opt(buttons.get('linux', {}).get('sha256'))},\n"
            f"        windows_button_url: {rust_opt(buttons.get('windows', {}).get('url'))},\n"
            f"        windows_button_sha256: {rust_opt(buttons.get('windows', {}).get('sha256'))},\n"
            f"        linux_command: {rust_opt(buttons.get('linux_cmd'))},\n"
            f"        linux_bundle_command: {rust_opt(buttons.get('linux_bundle_cmd'))},\n"
            f"        windows_bundle_command: {rust_opt(buttons.get('windows_bundle_cmd'))},\n"
            f"        termux_command: {rust_opt(buttons.get('termux_cmd'))},\n"
            "    },"
        )

    for slug_r in removed:
        if slug_r in args.allow_removal:
            feed_changes.append(
                (
                    {"name": prior_entries[slug_r]["name"], "slug": slug_r},
                    "removed-by-ruling",
                    f"{prior_entries[slug_r]['name']} removed by ruling",
                )
            )

    index_doc = {
        "format": "qompass-mcp-registry-index/0.1",
        "divergence": "Full index in one document; no cursor/limit pagination (DESIGN §3.3).",
        "snapshot": envelope,
        "servers": index_entries,
    }
    registry_root.mkdir(parents=True, exist_ok=True)
    # A static tree cannot hold both a file `servers` and the
    # directory `servers/<slug>/`; the full index is the directory's
    # index document (served for /registry/v0.1/servers by the
    # static host's directory-index rule).
    (registry_root / "index.json").write_text(
        json.dumps(index_doc, indent=1, ensure_ascii=False) + "\n"
    )

    # --- Atom change feed (A1) --------------------------------------
    feed_items = []
    for entry, kind, summary in feed_changes:
        feed_items.append(
            "  <entry>\n"
            f"    <title>{entry['name']} — {kind}</title>\n"
            f"    <id>urn:qompass-registry:{envelope['source_snapshot_id']}:{entry['slug']}:{kind}</id>\n"
            f"    <updated>{envelope['generated_at']}</updated>\n"
            f"    <summary>{summary}</summary>\n"
            f'    <link href="https://qompass.ai/solutions/mcp/{entry["slug"]}" />\n'
            "  </entry>"
        )
    atom = (
        '<?xml version="1.0" encoding="utf-8"?>\n'
        '<feed xmlns="http://www.w3.org/2005/Atom">\n'
        "  <title>Qompass MCP Registry — changes</title>\n"
        f"  <id>urn:qompass-registry:changes:{envelope['source_snapshot_id']}</id>\n"
        f"  <updated>{envelope['generated_at']}</updated>\n"
        + "\n".join(feed_items)
        + "\n</feed>\n"
    )
    (out / "public" / "registry" / "changes.atom").write_text(atom)

    # --- Rust data module -------------------------------------------
    roster = json.loads(Path(args.roster).read_text())["servers"]
    roster_rows = []
    for s in roster:
        roster_rows.append(
            "    mcp(\n"
            f"        {rust_str(s['name'])},\n"
            f"        {rust_str(s['role'])},\n"
            f"        {rust_str(s['status'])},\n"
            f"        {rust_str(s['detail'])},\n"
            f"        {rust_opt(s['href'])},\n"
            f"        {rust_opt(s['registry'])},\n"
            "    ),"
        )
    module = f"""//! GENERATED by scripts/generate-registry.py — do not hand-edit.
//! Source snapshot: {envelope['source_snapshot_id']}
//! Generated at: {envelope['generated_at']}
//! Roster input: registry/roster.json (the retired MCP_SERVERS
//! constant, as data). Registry entries: the census snapshot the
//! generator consumed (DESIGN §2.3 envelope). A wrong entry is fixed
//! at its source of truth and regenerated — never edited here.

use crate::pages::compass_services::{{mcp, McpServer}};

/// The census snapshot this build's registry data speaks for.
pub const REGISTRY_SNAPSHOT_ID: &str = "{envelope['source_snapshot_id']}";
/// When the snapshot was generated (the census run's timestamp).
pub const REGISTRY_GENERATED_AT: &str = "{envelope['generated_at']}";

/// Every MCP server in the estate roster, alphabetical — generated
/// from registry/roster.json; the hand-maintained MCP_SERVERS
/// constant in compass_services.rs is retired as a data source.
pub const MCP_SERVERS: [McpServer; {len(roster)}] = [
{chr(10).join(roster_rows)}
];

/// One registry entry's page-facing facts (the full enrichment is
/// served as entry.json; this is what the human pages render).
pub struct RegistryEntry {{
    pub slug: &'static str,
    pub name: &'static str,
    pub version: &'static str,
    pub currency_status: &'static str,
    pub card_verdict: Option<&'static str>,
    pub tool_count: Option<u32>,
    pub linux_button_url: Option<&'static str>,
    pub linux_button_sha256: Option<&'static str>,
    pub windows_button_url: Option<&'static str>,
    pub windows_button_sha256: Option<&'static str>,
    pub linux_command: Option<&'static str>,
    pub linux_bundle_command: Option<&'static str>,
    pub windows_bundle_command: Option<&'static str>,
    pub termux_command: Option<&'static str>,
}}

/// Registry entries from the current snapshot, by slug.
pub const REGISTRY_ENTRIES: &[RegistryEntry] = &[
{chr(10).join(rust_entries)}
];

/// The registry entry for a roster slug, if the snapshot carries it.
pub fn registry_entry(slug: &str) -> Option<&'static RegistryEntry> {{
    REGISTRY_ENTRIES.iter().find(|e| e.slug == slug)
}}
"""
    (out / "src" / "pages").mkdir(parents=True, exist_ok=True)
    (out / "src" / "pages" / "registry_data.rs").write_text(module)

    # --- generation report ------------------------------------------
    lines = [
        "# Registry generation report",
        "",
        f"- Snapshot id: `{envelope['source_snapshot_id']}`",
        f"- Generated at: {envelope['generated_at']}",
        f"- Census tool: {envelope['census_tool']} {envelope['census_version']}",
        f"- Entries published: {len(entries)}",
        "",
        "## Appearance gates (§4.2)",
        "",
        "- Namespace scope filter (ai.qompass/*): PASS for all entries.",
        "- server.json structural validation: PASS for all entries "
        "(mcp-publisher is not installed on this host; the staging "
        "programme's mcp-publisher validation is carried in each "
        "entry's checks).",
        f"- Removal guard: {'no prior snapshot (first snapshot)' if not prior_entries else 'PASS — removals named: ' + (', '.join(removed) if removed else 'none')}.",
        "- Card verdict and currency do NOT gate appearance; they are displayed.",
        f"- Census members withheld at snapshot build: {len(excluded)} (named in the section below; §4.2 — failures are named, never silently dropped).",
        "",
    ]
    if excluded:
        lines += ["## Withheld census members (§4.2)", ""]
        for x in excluded:
            lines.append(f"- {x['member']}: {x['reason']}")
        lines += [""]
    lines += [
        "## Install withholdings (§3.5 — named, with the missing piece)",
        "",
    ]
    if report_withholdings:
        for name, platform, missing in report_withholdings:
            lines.append(f"- {name} — {platform}: withheld ({missing})")
    else:
        lines.append("- none")
    lines += [
        "",
        "## Installer artefact (§6 TI)",
        "",
        f"Note: {INSTALLER_NOTE}",
        "",
        f"- Artefact: `{INSTALLER_REPO}` v{INSTALLER_VERSION} "
        f"(fetch base `{INSTALLER_BASE}`).",
    ]
    for script, sha in INSTALLER_SHA256.items():
        lines.append(f"- `{script}` sha256 `{sha}`")
    lines += [
        "",
        "## Per-platform package matrix (§3.5)",
        "",
        "| Member | Linux bundle | Windows bundle | Linux terminal | Windows terminal | Termux terminal |",
        "|---|---|---|---|---|---|",
    ]
    for row in matrix:
        lines.append("| " + " | ".join(row) + " |")
    lines += ["", "## Manifest-diff audit (A3)", ""]
    if diff_rows:
        for name, cls, note in diff_rows:
            lines.append(f"- {name}: {cls} — {note}")
    else:
        lines.append("- No entry-level changes vs the prior snapshot.")
    lines += ["", "## Server Cards (ext-server-card, SEP-2127 shape)", ""]
    for name in cards_made:
        lines.append(f"- {name}: card generated (remote endpoint present)")
    for name, why in cards_withheld:
        lines.append(f"- {name}: no card — {why}")
    lines += [
        "",
        "## Change feed (A1)",
        "",
        f"- /registry/changes.atom carries {len(feed_changes)} entr(ies) for this snapshot.",
        "",
    ]
    if tc_source:
        # CONSUMPTION.md (toolclass crate), Versioning: a posted
        # class is traceable to the ruleset that produced it — the
        # report records instrument + ruleset beside the snapshot id.
        census_line = next(i for i, l in enumerate(lines) if l.startswith("- Census tool:"))
        lines.insert(
            census_line + 1,
            f"- Tool classes: {tc_source['instrument']} {tc_source['instrument_version']}, "
            f"ruleset {tc_source['ruleset_version']} (classifier document sha256 "
            f"{tc_source['classes_sha256']}; merged per the toolclass crate's CONSUMPTION.md)",
        )
    (out / "registry").mkdir(parents=True, exist_ok=True)
    (out / "registry" / "generation-report.md").write_text("\n".join(lines))
    print(
        f"generate-registry: {len(entries)} entries, {len(report_withholdings)} install withholdings, "
        f"{len(cards_made)} server cards -> {out}"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
