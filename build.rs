// Copyright (c) 2026 Mr-Aurevo-X. All rights reserved.
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0

//! Intègre l'icône (assets/voidblob.ico, générée depuis le dessin du blob) dans l'exécutable Windows.

fn main() {
    println!("cargo:rerun-if-changed=assets/voidblob.rc");
    println!("cargo:rerun-if-changed=assets/voidblob.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_resource::compile("assets/voidblob.rc", embed_resource::NONE).manifest_optional().unwrap();
    }
}
