#!/bin/sh
# install-mcp-termux.sh — the qompass.ai registry installer artefact
# (Android, Termux form).
#
# Copyright 2026 Qompass AI. Apache License 2.0 (see LICENSE).
# Artefact: qompassai/mcp-installer, version 0.1.0 (pinned by the
# registry's generated commands; never fetched from a floating ref).
#
# Android scope, stated plainly (registry DESIGN §3.5): MCP servers
# are stdio subprocesses of a desktop-class client; Android has no
# general client install path for them, and this script does not
# invent one. What exists is Termux — a per-user, rootless terminal
# under the Termux prefix. The staged .mcpb bundles are glibc
# linux-x64 binaries and do not run under Termux's Bionic libc, so
# THERE IS NO BUNDLE MODE HERE, for any member: this script is the
# cargo route only (build from source under the prefix —
# heavyweight, and labelled as such on the registry pages).
#
# Contract: install the named crate at the pinned version through
# cargo's own checksum-verified path, land it under
#   $PREFIX/local/qompass/mcp/<name>/<version>/
# probe the installed binary's version report (D-1543,
# visitor-side — it must answer as the pinned version, else the
# install is removed and the run fails), and PRINT the client
# configuration snippet. This script never opens, parses, or
# modifies any client configuration file.
#
# Usage:
#   install-mcp-termux.sh NAME VERSION CRATE
set -eu

die() { printf 'install-mcp-termux: FAIL: %s\n' "$*" >&2; exit 1; }
note() { printf 'install-mcp-termux: %s\n' "$*"; }

[ $# -eq 3 ] || die "usage: install-mcp-termux.sh NAME VERSION CRATE"
NAME=$1; VERSION=$2; CRATE=$3

[ -n "${PREFIX:-}" ] || die "PREFIX is not set — this script runs inside Termux only"
command -v cargo >/dev/null 2>&1 || die "required tool not found on PATH: cargo (pkg install rust)"

ROOT="$PREFIX/local/qompass/mcp/$NAME/$VERSION"

# Remove a failed install's version root and prune the parents
# that are now empty (rmdir only ever removes empty directories,
# so a sibling install under the same name is never touched).
prune_root() {
    rm -rf "$ROOT"
    rmdir "$(dirname "$ROOT")" \
          "$(dirname "$(dirname "$ROOT")")" \
          "$(dirname "$(dirname "$(dirname "$ROOT")")")" 2>/dev/null || true
}

note "installing $CRATE $VERSION via cargo (checksum-verified path; builds from source under the Termux prefix)"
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
