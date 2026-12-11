# Construit la version portable de VoidBlob : dist\VoidBlob-<version>-portable.zip
# Contenu : VoidBlob.exe + LICENSE, NOTICE, TRADEMARK.md, THIRD_PARTY_NOTICES.md.
# Aucune donnée utilisateur (%APPDATA%\be.voidblob.desktop) n'est embarquée.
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

$dist = Join-Path $racine 'dist'
$etape = Join-Path $dist "VoidBlob-$version"
if (Test-Path $etape) { Remove-Item -Recurse -Force $etape }
New-Item -ItemType Directory -Force $etape | Out-Null
Copy-Item $exe (Join-Path $etape 'VoidBlob.exe')
Copy-Item 'LICENSE', 'NOTICE', 'TRADEMARK.md', 'THIRD_PARTY_NOTICES.md' $etape

$zip = Join-Path $dist "VoidBlob-$version-portable.zip"
if (Test-Path $zip) { Remove-Item -Force $zip }
Compress-Archive -Path (Join-Path $etape '*') -DestinationPath $zip
Remove-Item -Recurse -Force $etape

$taille = [math]::Round((Get-Item $zip).Length / 1KB)
Write-Host "OK : $zip ($taille Ko)"
