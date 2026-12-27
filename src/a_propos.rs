// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mr-Aurevo-X

//! Fenêtre « À propos » : version, licence, absence de garantie et lien vers le code source,
//! comme la GPL le demande. Une simple boîte de dialogue Windows, rien qui tourne en fond.

use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONINFORMATION, SW_SHOWNORMAL};

use crate::notification::texte;
use crate::question;
use crate::textes::{t, tf};

/// Page du code source (obligatoire avec la GPL).
pub const CODE_SOURCE: &str = "https://github.com/Mr-Aurevo-X/VoidBlob";

/// Origine de cette version, affichée telle quelle dans « À propos ».
const ORIGINE_BUILD: &str = "mr-aurevo-x/voidblob";

pub fn texte_a_propos() -> String {
    format!(
        "VoidBlob {version}\n{devise}\n\n\
         Copyright (C) 2026 Mr-Aurevo\n{licence}\n{garantie}\n\n{source}\n{build}\n\n{ouvrir}",
        version = env!("CARGO_PKG_VERSION"),
        devise = t("apropos.devise"),
        licence = t("apropos.licence"),
        garantie = t("apropos.garantie"),
        source = tf("apropos.source", &[("url", CODE_SOURCE)]),
        build = tf("apropos.build", &[("origine", ORIGINE_BUILD)]),
        ouvrir = t("apropos.ouvrir"),
    )
}

/// Montre la boîte « À propos ». Le navigateur ne s'ouvre que si l'utilisateur répond oui.
pub fn montrer(hwnd: HWND) {
    if question::demander(hwnd, &texte_a_propos(), t("apropos.titre"), MB_ICONINFORMATION) {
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
    use crate::langue::{self, Langue};

    #[test]
    fn le_texte_donne_version_licence_garantie_et_source_dans_les_deux_langues() {
        // Seul test qui change la langue globale : les autres passent la langue en paramètre.
        langue::definir(Langue::Fr);
        let fr = texte_a_propos();
        assert!(fr.contains("GPL version 3 ou ultérieure") && fr.contains("sans aucune garantie"));
        langue::definir(Langue::En);
        let en = texte_a_propos();
        langue::definir(Langue::Fr);
        assert!(en.contains("version 3 or later") && en.contains("without any warranty"));
        for t in [fr, en] {
            assert!(t.contains(env!("CARGO_PKG_VERSION")));
            assert!(t.contains("Copyright (C) 2026 Mr-Aurevo\n"));
            assert!(t.contains("https://github.com/Mr-Aurevo-X/VoidBlob"));
            assert!(t.contains(ORIGINE_BUILD));
        }
    }
}
