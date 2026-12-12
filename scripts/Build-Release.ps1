# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Mr-Aurevo-X
# Author: Mr-Aurevo-X

# Compile target\release\voidblob.exe pour la distribution, appelé par Build-Setup.ps1 et Build-Portable.ps1.
# Les messages de panique d'un exe Rust portent le chemin des sources des crates
# (%USERPROFILE%\.cargo\registry\..., %USERPROFILE%\.rustup\...) : on les réécrit avec
# --remap-path-prefix pour que le nom d'utilisateur de la machine de build n'entre pas dans l'exe.
$ErrorActionPreference = 'Stop'
$racine = Split-Path -Parent $PSScriptRoot
Set-Location $racine

# CARGO_ENCODED_RUSTFLAGS remplace les rustflags de .cargo\config.toml : on y remet crt-static.
# Le séparateur 0x1f accepte les chemins qui contiennent des espaces.
$drapeaux = @('-C', 'target-feature=+crt-static')
$prefixes = [ordered]@{}
if ($env:USERPROFILE) { $prefixes[$env:USERPROFILE] = '~' }
if ($env:CARGO_HOME) { $prefixes[$env:CARGO_HOME] = 'cargo' }
if ($env:RUSTUP_HOME) { $prefixes[$env:RUSTUP_HOME] = 'rustup' }
$prefixes[$racine] = 'voidblob'
foreach ($p in $prefixes.Keys) { $drapeaux += "--remap-path-prefix=$p=$($prefixes[$p])" }

$avant = $env:CARGO_ENCODED_RUSTFLAGS
$env:CARGO_ENCODED_RUSTFLAGS = $drapeaux -join [char]0x1f
try {
    cargo build --release
    if ($LASTEXITCODE -ne 0) { throw 'cargo build a échoué' }
} finally {
    $env:CARGO_ENCODED_RUSTFLAGS = $avant
}

$exe = Join-Path $racine 'target\release\voidblob.exe'
$octets = [IO.File]::ReadAllBytes($exe)
$ascii = [Text.Encoding]::ASCII.GetString($octets)
$utf16 = [Text.Encoding]::Unicode.GetString($octets)
if ($ascii -match 'VCRUNTIME140\.dll') {
    throw "L'exe dépend encore de VCRUNTIME140.dll : vérifier les drapeaux crt-static"
}
$interdits = @($prefixes.Keys) + @('Dev Central Tree')
if ($env:USERNAME) { $interdits += "\$env:USERNAME\" }
foreach ($mot in $interdits) {
    if ($ascii.IndexOf($mot, [StringComparison]::OrdinalIgnoreCase) -ge 0 -or
        $utf16.IndexOf($mot, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        throw "L'exe contient encore un chemin de la machine de build"
    }
}
Write-Host "OK : $exe (sans chemin de la machine de build)"
