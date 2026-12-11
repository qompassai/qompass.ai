# install-mcp.ps1 — the qompass.ai registry installer artefact (Windows).
#
# Copyright 2026 Qompass AI. Apache License 2.0 (see LICENSE).
# Artefact: qompassai/mcp-installer, version 0.1.0 (pinned by the
# registry's generated commands; never fetched from a floating ref).
#
# Contract (registry DESIGN §3.5, DECISION-RULED
# registry-install-amendment): fetch exactly the named .mcpb
# bundle, verify its SHA-256 against the registry-served hash
# BEFORE anything is unpacked or run (a mismatch aborts with
# nothing installed), land it rootless under
#   %LOCALAPPDATA%\Qompass\mcp\<name>\<version>\
# — per-user only: no administrator prompt, no Program Files, no
# registry keys, no machine PATH — and PRINT the client
# configuration snippet. This script never opens, parses, or
# modifies any client configuration file.
#
# Usage:
#   install-mcp.ps1 -Name NAME -Version VERSION -BundleUrl URL -Sha256 HASH
[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)][string]$Name,
    [Parameter(Mandatory = $true)][string]$Version,
    [Parameter(Mandatory = $true)][string]$BundleUrl,
    [Parameter(Mandatory = $true)][string]$Sha256
)

$ErrorActionPreference = 'Stop'

function Fail([string]$Message) {
    Write-Error "install-mcp: FAIL: $Message"
    exit 1
}

if (-not $env:LOCALAPPDATA) {
    Fail 'LOCALAPPDATA is not set; cannot name the per-user root'
}

$root = Join-Path $env:LOCALAPPDATA "Qompass\mcp\$Name\$Version"
$tmp = Join-Path ([System.IO.Path]::GetTempPath()) ("qompass-install-" + [System.Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $tmp -Force | Out-Null

try {
    $bundle = Join-Path $tmp 'bundle.mcpb'
    Write-Output "install-mcp: fetching $BundleUrl"
    Invoke-WebRequest -Uri $BundleUrl -OutFile $bundle

    $actual = (Get-FileHash -Algorithm SHA256 -Path $bundle).Hash
    if ($actual -ine $Sha256) {
        Fail "SHA-256 mismatch (expected $Sha256, got $actual) - nothing installed"
    }
    Write-Output "install-mcp: SHA-256 verified: $actual"

    $stage = Join-Path $tmp 'unpacked'
    Expand-Archive -Path $bundle -DestinationPath $stage
    if (-not (Test-Path (Join-Path $stage 'manifest.json'))) {
        Fail 'bundle carries no manifest.json - nothing installed'
    }

    $parent = Split-Path $root -Parent
    New-Item -ItemType Directory -Path $parent -Force | Out-Null
    if (Test-Path $root) { Remove-Item -Recurse -Force $root }
    Move-Item $stage $root
    Write-Output "install-mcp: installed under $root"

    $manifest = Get-Content (Join-Path $root 'manifest.json') -Raw | ConvertFrom-Json
    $command = $null
    $args = @()
    $envMap = $null
    if ($manifest.server.mcp_config -and $manifest.server.mcp_config.command) {
        $command = $manifest.server.mcp_config.command -replace [regex]::Escape('${__dirname}'), $root
        $args = @($manifest.server.mcp_config.args | ForEach-Object { $_ -replace [regex]::Escape('${__dirname}'), $root })
        if ($manifest.server.mcp_config.env) {
            $envMap = [ordered]@{}
            $manifest.server.mcp_config.env.PSObject.Properties | ForEach-Object {
                $envMap[$_.Name] = ($_.Value -replace [regex]::Escape('${__dirname}'), $root)
            }
        }
    } elseif ($manifest.server.entry_point) {
        $command = Join-Path $root $manifest.server.entry_point
    }
    if (-not $command) {
        Fail 'bundle manifest carries neither server.mcp_config.command nor server.entry_point'
    }

    $entry = [ordered]@{ command = $command; args = $args }
    if ($envMap) { $entry['env'] = $envMap }
    $snippet = [ordered]@{ mcpServers = [ordered]@{ $Name = $entry } }
    Write-Output 'install-mcp: add this to your MCP client configuration yourself:'
    Write-Output ($snippet | ConvertTo-Json -Depth 6)
} finally {
    Remove-Item -Recurse -Force $tmp -ErrorAction SilentlyContinue
}
