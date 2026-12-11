// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mr-Aurevo-X

//! Intègre l'icône (assets/voidblob.ico, générée depuis le dessin du blob) et les propriétés du fichier
//! (éditeur, copyright, version de Cargo.toml) dans l'exécutable Windows.

use std::path::Path;

fn main() {
    println!("cargo:rerun-if-changed=assets/voidblob.rc");
    println!("cargo:rerun-if-changed=assets/voidblob.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let racine = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let modele = std::fs::read_to_string(Path::new(&racine).join("assets/voidblob.rc")).unwrap();
    let icone = Path::new(&racine).join("assets").join("voidblob.ico");
    let version = std::env::var("CARGO_PKG_VERSION").unwrap();
    let partie = |nom: &str| std::env::var(nom).unwrap();
    let rc = modele
        // Les chaînes .rc traitent la barre oblique inverse comme un échappement.
        .replace("@ICONE@", &icone.display().to_string().replace('\\', "\\\\"))
        .replace("@VERSION@", &version)
        .replace("@V1@", &partie("CARGO_PKG_VERSION_MAJOR"))
        .replace("@V2@", &partie("CARGO_PKG_VERSION_MINOR"))
        .replace("@V3@", &partie("CARGO_PKG_VERSION_PATCH"));
    let sortie = Path::new(&std::env::var("OUT_DIR").unwrap()).join("voidblob.rc");
    std::fs::write(&sortie, rc).unwrap();
    embed_resource::compile(&sortie, embed_resource::NONE).manifest_optional().unwrap();
}
