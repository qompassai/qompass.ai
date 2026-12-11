#!/bin/sh
# install-mcp.sh — the qompass.ai registry installer artefact (Linux).
#
# Copyright 2026 Qompass AI. Apache License 2.0 (see LICENSE).
# Artefact: qompassai/mcp-installer, version 0.1.0 (pinned by the
# registry's generated commands; never fetched from a floating ref).
#
# Contract (registry DESIGN §3.5, DECISION-RULED
# registry-install-amendment):
#   bundle mode — fetch exactly the named .mcpb bundle, verify its
#     SHA-256 against the registry-served hash BEFORE anything is
#     unpacked or run; a mismatch aborts with nothing installed.
#   cargo mode — install the named crate at the pinned version
#     through cargo's own checksum-verified path, then probe the
#     installed binary's version report (D-1543, visitor-side): it
#     must answer as the pinned version, else the install is
#     removed and the run fails.
#   Both modes land rootless under the per-user root
#     ${XDG_DATA_HOME:-~/.local/share}/qompass/mcp/<name>/<version>/
#   and PRINT the client configuration snippet. This script never
#   opens, parses, or modifies any client configuration file.
#
# Usage:
#   install-mcp.sh bundle NAME VERSION BUNDLE_URL SHA256
#   install-mcp.sh cargo  NAME VERSION CRATE
set -eu

die() { printf 'install-mcp: FAIL: %s\n' "$*" >&2; exit 1; }
note() { printf 'install-mcp: %s\n' "$*"; }

[ $# -ge 1 ] || die "usage: install-mcp.sh bundle NAME VERSION BUNDLE_URL SHA256 | install-mcp.sh cargo NAME VERSION CRATE"
MODE=$1; shift

need() { command -v "$1" >/dev/null 2>&1 || die "required tool not found on PATH: $1"; }

sha256_of() {
    if command -v sha256sum >/dev/null 2>&1; then
        sha256sum "$1" | awk '{print $1}'
    elif command -v shasum >/dev/null 2>&1; then
        shasum -a 256 "$1" | awk '{print $1}'
    else
        die "no SHA-256 tool found (need sha256sum or shasum)"
    fi
}

fetch() { # fetch URL DEST
    if command -v curl >/dev/null 2>&1; then
        curl -fsSL "$1" -o "$2"
    elif command -v wget >/dev/null 2>&1; then
        wget -q "$1" -o "$2"
    else
        die "no fetch tool found (need curl or wget)"
    fi
}

lower() { printf '%s' "$1" | tr 'ABCDEFGHIJKLMNOPQRSTUVWXYZ' 'abcdefghijklmnopqrstuvwxyz'; }

print_snippet() { # print_snippet ROOT NAME
    python3 - "$1" "$2" <<'PYEOF'
import json, sys
from pathlib import Path

root = Path(sys.argv[1])
name = sys.argv[2]
manifest_path = root / "manifest.json"
command = None
args = []
env = None
if manifest_path.is_file():
    manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    server = manifest.get("server") or {}
    cfg = server.get("mcp_config") or {}

    def sub(value):
        return value.replace("${__dirname}", str(root))

    if cfg.get("command"):
        command = sub(str(cfg["command"]))
        args = [sub(str(a)) for a in (cfg.get("args") or [])]
        if cfg.get("env"):
            env = {str(k): sub(str(v)) for k, v in cfg["env"].items()}
    elif server.get("entry_point"):
        command = str(root / str(server["entry_point"]))
if command is None:
    sys.stderr.write(
        "install-mcp: FAIL: bundle manifest carries neither "
        "server.mcp_config.command nor server.entry_point\n"
    )
    raise SystemExit(1)
entry = {"command": command, "args": args}
if env:
    entry["env"] = env
print(json.dumps({"mcpServers": {name: entry}}, indent=2))
PYEOF
}

user_root() { printf '%s/qompass/mcp/%s/%s' "${XDG_DATA_HOME:-$HOME/.local/share}" "$1" "$2"; }

# Remove a failed install's version root and prune the parents
# that are now empty (rmdir only ever removes empty directories,
# so a sibling install under the same name is never touched).
prune_root() {
    rm -rf "$ROOT"
    rmdir "$(dirname "$ROOT")" \
          "$(dirname "$(dirname "$ROOT")")" \
          "$(dirname "$(dirname "$(dirname "$ROOT")")")" 2>/dev/null || true
}

case "$MODE" in
bundle)
    [ $# -eq 4 ] || die "usage: install-mcp.sh bundle NAME VERSION BUNDLE_URL SHA256"
    NAME=$1; VERSION=$2; URL=$3; EXPECTED=$4
    need python3; need unzip
    ROOT=$(user_root "$NAME" "$VERSION")
    TMP=$(mktemp -d)
    trap 'rm -rf "$TMP"' EXIT INT TERM
    note "fetching $URL"
    fetch "$URL" "$TMP/bundle.mcpb" || die "fetch failed: $URL"
    ACTUAL=$(sha256_of "$TMP/bundle.mcpb")
    [ "$(lower "$ACTUAL")" = "$(lower "$EXPECTED")" ] \
        || die "SHA-256 mismatch (expected $EXPECTED, got $ACTUAL) — nothing installed"
    note "SHA-256 verified: $ACTUAL"
    mkdir -p "$TMP/unpacked"
    unzip -q "$TMP/bundle.mcpb" -d "$TMP/unpacked" || die "bundle did not unpack as a zip archive"
    [ -f "$TMP/unpacked/manifest.json" ] || die "bundle carries no manifest.json — nothing installed"
    mkdir -p "$(dirname "$ROOT")"
    STAGE="$ROOT.unpack.$$"
    rm -rf "$STAGE"
    mv "$TMP/unpacked" "$STAGE"
    rm -rf "$ROOT"
    mv "$STAGE" "$ROOT"
    note "installed under $ROOT"
    note "add this to your MCP client configuration yourself:"
    print_snippet "$ROOT" "$NAME"
    ;;
cargo)
    [ $# -eq 3 ] || die "usage: install-mcp.sh cargo NAME VERSION CRATE"
    NAME=$1; VERSION=$2; CRATE=$3
    need cargo
    ROOT=$(user_root "$NAME" "$VERSION")
    note "installing $CRATE $VERSION via cargo (checksum-verified path)"
    if ! cargo install "$CRATE" --version "$VERSION" --root "$ROOT"; then
        prune_root
        die "cargo install failed — nothing installed"
    fi
    set -- "$ROOT"/bin/*
    [ $# -eq 1 ] && [ -f "$1" ] \
        || { prune_root; die "expected exactly one installed binary under $ROOT/bin — nothing installed"; }
    LAUNCHER=$1
    REPORT=$("$LAUNCHER" --version 2>/dev/null || true)
    case "$REPORT" in
        *"$VERSION"*) note "version probe (D-1543): $REPORT" ;;
        *) prune_root; die "version probe failed: '$LAUNCHER --version' answered '$REPORT', not the pinned $VERSION — nothing installed" ;;
    esac
    note "installed under $ROOT"
    note "add this to your MCP client configuration yourself:"
    printf '{\n  "mcpServers": {\n    "%s": {\n      "command": "%s",\n      "args": []\n    }\n  }\n}\n' "$NAME" "$LAUNCHER"
    ;;
*)
    die "unknown mode: $MODE (expected bundle or cargo)"
    ;;
esac
