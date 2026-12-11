# Construit l'installateur de VoidBlob : dist\VoidBlob-Setup-<version>.exe (Inno Setup 6).
# Contenu installé : VoidBlob.exe + LICENSE, NOTICE, TRADEMARK.md, THIRD_PARTY_NOTICES.md, par utilisateur, sans droits administrateur.
# Option proposée : lancer VoidBlob à l'ouverture de session. Aucune donnée utilisateur n'est embarquée.
$ErrorActionPreference = 'Stop'
$racine = Split-Path -Parent $PSScriptRoot
Set-Location $racine

$version = (Select-String -Path 'Cargo.toml' -Pattern '^version\s*=\s*"([^"]+)"' |
    Select-Object -First 1).Matches[0].Groups[1].Value

cargo build --release
if ($LASTEXITCODE -ne 0) { throw 'cargo build a échoué' }

$exe = Join-Path $racine 'target\release\voidblob.exe'
$texte = [Text.Encoding]::ASCII.GetString([IO.File]::ReadAllBytes($exe))
if ($texte -match 'VCRUNTIME140\.dll') {
    throw "L'exe dépend encore de VCRUNTIME140.dll : vérifier .cargo\config.toml (crt-static)"
}

& (Join-Path $racine 'installer\Build-Installer.ps1') -Version $version
if ($LASTEXITCODE -and $LASTEXITCODE -ne 0) { throw "Build-Installer a échoué ($LASTEXITCODE)" }
