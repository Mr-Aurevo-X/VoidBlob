// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mr-Aurevo-X

//! Fenêtre « À propos » : version, licence, absence de garantie et lien vers le code source,
//! comme la GPL le demande. Une simple boîte de dialogue Windows, rien qui tourne en fond.

use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, IDYES, MB_ICONINFORMATION, MB_YESNO, SW_SHOWNORMAL};

use crate::notification::texte;

/// Page du code source (obligatoire avec la GPL).
pub const CODE_SOURCE: &str = "https://github.com/Mr-Aurevo-X/VoidBlob";

/// Origine de cette version, affichée telle quelle dans « À propos ».
const ORIGINE_BUILD: &str = "mr-aurevo-x/voidblob";

pub fn texte_a_propos() -> String {
    format!(
        "VoidBlob {version}\n\
         Le blob veille sur ta machine, ne touche à rien, et rougit quand le processeur s'essouffle.\n\n\
         Copyright (C) 2026 Mr-Aurevo-X\n\
         Logiciel libre sous licence GNU GPL version 3 ou ultérieure.\n\
         Fourni tel quel, sans aucune garantie.\n\n\
         Code source : {CODE_SOURCE}\n\
         Build : {ORIGINE_BUILD}\n\n\
         Ouvrir la page du code source dans le navigateur ?",
        version = env!("CARGO_PKG_VERSION"),
    )
}

/// Montre la boîte « À propos ». Le navigateur ne s'ouvre que si l'utilisateur clique « Oui ».
pub fn montrer(hwnd: HWND) {
    let (corps, titre) = (texte(&texte_a_propos()), texte("À propos de VoidBlob"));
    // SAFETY : textes terminés par un zéro, vivants pendant l'appel ; `hwnd` est notre fenêtre.
    let choix = unsafe { MessageBoxW(hwnd, corps.as_ptr(), titre.as_ptr(), MB_YESNO | MB_ICONINFORMATION) };
    if choix == IDYES {
        let (verbe, adresse) = (texte("open"), texte(CODE_SOURCE));
        // SAFETY : textes terminés par un zéro ; les autres pointeurs sont nuls, comme le permet l'API.
        unsafe {
            ShellExecuteW(hwnd, verbe.as_ptr(), adresse.as_ptr(), std::ptr::null(), std::ptr::null(), SW_SHOWNORMAL)
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_texte_donne_version_licence_garantie_et_source() {
        let t = texte_a_propos();
        assert!(t.contains(env!("CARGO_PKG_VERSION")));
        assert!(t.contains("GPL version 3 ou ultérieure"));
        assert!(t.contains("sans aucune garantie"));
        assert!(t.contains("https://github.com/Mr-Aurevo-X/VoidBlob"));
    }
}
