<#
.SYNOPSIS
  Starts the fake chat model (`server.mjs`) and OpenCode (Rune) pointed at it, so the interface can
  be tried without loading a real model.

.DESCRIPTION
  The app's own server (the OpenCode CLI sidecar) reads `OPENCODE_CONFIG_CONTENT`, an inline config
  that sits on top of the user's: it adds a "Faux modèle" provider and makes `fake/fake-agent` the
  default and small model. Nothing is written to the user's own config files. Quitting the app stops
  the fake model.

  If OpenCode is already running, its server is reused and does not see the new config: quit it
  first (or pass -Isolated, which uses an empty profile of its own under a scratch folder).

.EXAMPLE
  pwsh scripts/fake-model/launch.ps1
  pwsh scripts/fake-model/launch.ps1 -Mode ok -Isolated
#>
param(
  [ValidateSet('mixed', 'ok', 'unknown')] [string] $Mode = 'mixed',
  [int] $Port = 11499,
  [string] $Exe = '',
  [switch] $Isolated
)

$ErrorActionPreference = 'Stop'
$root = Resolve-Path (Join-Path $PSScriptRoot '..\..')
if (-not $Exe) {
  $Exe = Join-Path $root 'target\release\opencode-desktop.exe'
}
if (-not (Test-Path $Exe)) {
  throw "Application introuvable : $Exe (cargo build -p opencode-desktop --release)"
}

$node = (Get-Command node -ErrorAction Stop).Source
$server = Join-Path $PSScriptRoot 'server.mjs'

# The model, then the app.
$model = Start-Process -FilePath $node -ArgumentList @("`"$server`"", '--port', $Port, '--mode', $Mode) -PassThru -WindowStyle Hidden
Start-Sleep -Milliseconds 800
if ($model.HasExited) {
  throw "Le faux modèle n'a pas démarré (le port $Port est peut-être déjà pris)."
}
Write-Host "Faux modèle : http://127.0.0.1:$Port/v1 (pid $($model.Id), mode $Mode)"

$config = @{
  provider    = @{
    fake = @{
      npm     = '@ai-sdk/openai-compatible'
      name    = 'Faux modèle'
      options = @{ baseURL = "http://127.0.0.1:$Port/v1"; apiKey = 'fake' }
      models  = @{ 'fake-agent' = @{ name = 'Faux agent (réponses préparées)'; limit = @{ context = 200000; output = 8192 } } }
    }
  }
  model       = 'fake/fake-agent'
  small_model = 'fake/fake-agent'
} | ConvertTo-Json -Depth 8 -Compress
$env:OPENCODE_CONFIG_CONTENT = $config

if ($Isolated) {
  $scratch = Join-Path ([IO.Path]::GetTempPath()) 'opencode-rune-fake-model'
  New-Item -ItemType Directory -Force $scratch | Out-Null
  $env:RUNE_DIRS_ROOT = $scratch
  Write-Host "Profil isolé : $scratch"
}

try {
  $app = Start-Process -FilePath $Exe -PassThru
  Write-Host "Application lancée (pid $($app.Id)). Fermez-la pour arrêter le faux modèle."
  Write-Host "Mots-clés : lent, raisonne, long, tableau, erreur (voir server.mjs)."
  $app.WaitForExit()
}
finally {
  if (-not $model.HasExited) {
    Stop-Process -Id $model.Id -Force
    Write-Host 'Faux modèle arrêté.'
  }
}
