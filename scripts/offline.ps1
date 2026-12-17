<#
.SYNOPSIS
  Starts OpenCode (Rune) on Windows x64 from the files of this repository, without any network.

.DESCRIPTION
  Joins the archives of `offline/windows-x64`, checks them against SHA256SUMS, unpacks the app and
  its OpenCode server into `target\offline`, then starts the app. Later runs start it directly.
  Needs neither Rust nor Node.js. Written for Windows PowerShell 5.1 (the one Windows ships) and newer.

.EXAMPLE
  powershell -ExecutionPolicy Bypass -File scripts\offline.ps1
  powershell -ExecutionPolicy Bypass -File scripts\offline.ps1 -NoLaunch
#>
param([switch]$NoLaunch)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
$source = Join-Path $root 'offline\windows-x64'
$sumsPath = Join-Path $source 'SHA256SUMS'
if (-not (Test-Path -LiteralPath $sumsPath)) { throw "Missing $sumsPath" }

$sums = @{}
foreach ($line in Get-Content -LiteralPath $sumsPath) {
    if ($line -match '^([0-9a-f]{64})  (\S+)$') { $sums[$Matches[2]] = $Matches[1] }
}
foreach ($name in 'app.tar.gz', 'server.tgz') {
    if (-not $sums[$name]) { throw "No checksum for $name in $sumsPath" }
}
# One folder per content: an update never writes over an app that is running.
$out = Join-Path $root 'target\offline'
$dest = Join-Path $out ($sums['app.tar.gz'].Substring(0, 8) + '-' + $sums['server.tgz'].Substring(0, 8))
$exe = Join-Path $dest 'opencode-desktop.exe'

function Expand-Parts([string]$Name, [string]$To) {
    $parts = @(Get-ChildItem -LiteralPath $source -File | Where-Object { $_.Name -match ('^' + [regex]::Escape($Name) + '\.\d{3}$') } | Sort-Object Name)
    if ($parts.Count -eq 0) { throw "No part of $Name in $source" }
    Write-Host "offline: unpacking $Name"
    $archive = Join-Path $To $Name
    $write = [IO.File]::Create($archive)
    try {
        foreach ($part in $parts) {
            $read = [IO.File]::OpenRead($part.FullName)
            try { $read.CopyTo($write) } finally { $read.Dispose() }
        }
    } finally { $write.Dispose() }
    $actual = (Get-FileHash -LiteralPath $archive -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($actual -ne $sums[$Name]) { throw "$Name is damaged or incomplete: SHA-256 $actual, expected $($sums[$Name]). Fetch the repository again." }
    & (Join-Path $env:SystemRoot 'System32\tar.exe') -xzf $archive -C $To
    if ($LASTEXITCODE -ne 0) { throw "tar could not unpack $Name" }
    Remove-Item -LiteralPath $archive
}

if (-not (Test-Path -LiteralPath $exe)) {
    $work = Join-Path $out ('.work-' + $PID)
    $app = Join-Path $work 'app'
    $server = Join-Path $work 'server'
    New-Item -ItemType Directory -Force $app, $server | Out-Null
    try {
        Expand-Parts 'app.tar.gz' $app
        Expand-Parts 'server.tgz' $server
        Move-Item -LiteralPath (Join-Path $server 'package\bin\opencode.exe') -Destination (Join-Path $app 'opencode-cli.exe')
        Copy-Item -LiteralPath (Join-Path $source 'server.version') -Destination (Join-Path $app 'opencode-cli.version')
        # Last, so an interrupted run never passes for a complete one.
        Move-Item -LiteralPath $app -Destination $dest
    } finally {
        Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue
    }
}
Write-Host "offline: ready in $dest"
if (-not $NoLaunch) { Start-Process -FilePath $exe -WorkingDirectory $root }
