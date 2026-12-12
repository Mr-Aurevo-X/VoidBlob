# Construit l'installateur de VoidBlob : dist\VoidBlob-Setup-<version>.exe (Inno Setup 6).
# Contenu installé : VoidBlob.exe + LICENSE, NOTICE, TRADEMARK.md, THIRD_PARTY_NOTICES.md, par utilisateur, sans droits administrateur.
# Option proposée : lancer VoidBlob à l'ouverture de session. Aucune donnée utilisateur n'est embarquée.
$ErrorActionPreference = 'Stop'
$racine = Split-Path -Parent $PSScriptRoot
Set-Location $racine

$version = (Select-String -Path 'Cargo.toml' -Pattern '^version\s*=\s*"([^"]+)"' |
    Select-Object -First 1).Matches[0].Groups[1].Value

& (Join-Path $PSScriptRoot 'Build-Release.ps1')

& (Join-Path $racine 'installer\Build-Installer.ps1') -Version $version
if ($LASTEXITCODE -and $LASTEXITCODE -ne 0) { throw "Build-Installer a échoué ($LASTEXITCODE)" }
