// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mr-Aurevo-X

//! Icône dans la zone de notification : afficher / cacher, taille, langue, à propos, quitter. Win32 pur.

use std::ptr::null_mut;

use windows_sys::Win32::Foundation::{HWND, POINT};
use windows_sys::Win32::Graphics::Gdi::{
    CreateBitmap, CreateDIBSection, DeleteObject, GetDC, ReleaseDC, BITMAPINFO, BITMAPINFOHEADER, BI_RGB,
    DIB_RGB_COLORS,
};
use windows_sys::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_SHOWTIP, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_SETVERSION,
    NOTIFYICONDATAW, NOTIFYICON_VERSION_4,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreateIconIndirect, CreatePopupMenu, DestroyIcon, DestroyMenu, GetCursorPos, GetSystemMetrics,
    PostMessageW, SetForegroundWindow, TrackPopupMenu, HICON, ICONINFO, MF_CHECKED, MF_POPUP, MF_SEPARATOR, MF_STRING,
    SM_CXSMICON, TPM_BOTTOMALIGN, TPM_RETURNCMD, TPM_RIGHTBUTTON, WM_NULL,
};

use crate::config::Taille;
use crate::dessin;
use crate::langue::Langue;
use crate::textes::t;

/// Message envoyé à la fenêtre par l'icône.
pub const WM_ICONE: u32 = 0x8000 + 2;
const ID_ICONE: u32 = 1;

/// Commandes du menu.
pub const CMD_AFFICHER: u32 = 1;
pub const CMD_QUITTER: u32 = 2;
pub const CMD_PHRASES: u32 = 3;
pub const CMD_A_PROPOS: u32 = 4;
pub const CMD_PETIT: u32 = 11;
pub const CMD_MOYEN: u32 = 12;
pub const CMD_GRAND: u32 = 13;
pub const CMD_FRANCAIS: u32 = 21;
pub const CMD_ANGLAIS: u32 = 22;

pub fn texte(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

/// Icône dessinée en code : le blob lui-même.
pub fn creer_icone() -> HICON {
    // SAFETY : appels GDI sur des objets créés ici et libérés avant de sortir.
    unsafe {
        let n = GetSystemMetrics(SM_CXSMICON).max(16) as u32 * 2;
        let Some(px) = dessin::dessiner_icone(n) else { return null_mut() };
        let mut info: BITMAPINFO = std::mem::zeroed();
        info.bmiHeader = BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: n as i32,
            biHeight: -(n as i32),
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            ..std::mem::zeroed()
        };
        let mut bits = null_mut();
        let dc = GetDC(null_mut());
        let couleur = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        ReleaseDC(null_mut(), dc);
        if couleur.is_null() || bits.is_null() {
            return null_mut();
        }
        // Les icônes 32 bits attendent un alpha non prémultiplié, en BVRA.
        let dst = std::slice::from_raw_parts_mut(bits as *mut u8, (n * n * 4) as usize);
        for (d, p) in dst.chunks_exact_mut(4).zip(px.pixels()) {
            let c = p.demultiply();
            d.copy_from_slice(&[c.blue(), c.green(), c.red(), c.alpha()]);
        }
        let masque_bits = vec![0u8; (n.div_ceil(16) * 2 * n) as usize];
        let masque = CreateBitmap(n as i32, n as i32, 1, 1, masque_bits.as_ptr() as _);
        let icone =
            CreateIconIndirect(&ICONINFO { fIcon: 1, xHotspot: 0, yHotspot: 0, hbmMask: masque, hbmColor: couleur });
        DeleteObject(couleur);
        DeleteObject(masque);
        icone
    }
}

fn donnees(hwnd: HWND, icone: HICON) -> NOTIFYICONDATAW {
    let mut d = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: ID_ICONE,
        uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP | NIF_SHOWTIP,
        uCallbackMessage: WM_ICONE,
        hIcon: icone,
        ..Default::default()
    };
    for (d, c) in d.szTip.iter_mut().zip("VoidBlob".encode_utf16()) {
        *d = c;
    }
    d
}

/// Pose l'icône (aussi après un redémarrage de l'Explorateur).
pub fn ajouter(hwnd: HWND, icone: HICON) -> bool {
    let mut d = donnees(hwnd, icone);
    // SAFETY : `d` est valide pendant l'appel.
    unsafe {
        let ok = Shell_NotifyIconW(NIM_ADD, &d) != 0;
        d.Anonymous.uVersion = NOTIFYICON_VERSION_4;
        Shell_NotifyIconW(NIM_SETVERSION, &d);
        ok
    }
}

pub fn retirer(hwnd: HWND, icone: HICON) {
    let d = donnees(hwnd, icone);
    // SAFETY : `d` est valide pendant l'appel ; l'icône n'est plus utilisée ensuite.
    unsafe {
        Shell_NotifyIconW(NIM_DELETE, &d);
        if !icone.is_null() {
            DestroyIcon(icone);
        }
    }
}

/// Ouvre le menu au curseur et renvoie la commande choisie (0 si aucune).
pub fn menu(hwnd: HWND, cache: bool, taille: Taille, langue: Langue) -> u32 {
    // SAFETY : menus créés et détruits ici ; les textes vivent jusqu'à la fin de la fonction.
    unsafe {
        let principal = CreatePopupMenu();
        let tailles = CreatePopupMenu();
        let langues = CreatePopupMenu();
        let coche = |oui: bool| if oui { MF_STRING | MF_CHECKED } else { MF_STRING };
        let (petit, moyen, grand) = (texte(t("menu.petit")), texte(t("menu.moyen")), texte(t("menu.grand")));
        AppendMenuW(tailles, coche(taille == Taille::Petit), CMD_PETIT as usize, petit.as_ptr());
        AppendMenuW(tailles, coche(taille == Taille::Moyen), CMD_MOYEN as usize, moyen.as_ptr());
        AppendMenuW(tailles, coche(taille == Taille::Grand), CMD_GRAND as usize, grand.as_ptr());
        let (francais, anglais) = (texte(t("menu.francais")), texte(t("menu.anglais")));
        AppendMenuW(langues, coche(langue == Langue::Fr), CMD_FRANCAIS as usize, francais.as_ptr());
        AppendMenuW(langues, coche(langue == Langue::En), CMD_ANGLAIS as usize, anglais.as_ptr());
        let afficher = texte(t(if cache { "menu.afficher" } else { "menu.cacher" }));
        let (taille_txt, langue_txt) = (texte(t("menu.taille")), texte(t("menu.langue")));
        let (phrases, a_propos, quitter) =
            (texte(t("menu.phrases")), texte(t("menu.a_propos")), texte(t("menu.quitter")));
        AppendMenuW(principal, MF_STRING, CMD_AFFICHER as usize, afficher.as_ptr());
        AppendMenuW(principal, MF_POPUP, tailles as usize, taille_txt.as_ptr());
        AppendMenuW(principal, MF_POPUP, langues as usize, langue_txt.as_ptr());
        AppendMenuW(principal, MF_STRING, CMD_PHRASES as usize, phrases.as_ptr());
        AppendMenuW(principal, MF_STRING, CMD_A_PROPOS as usize, a_propos.as_ptr());
        AppendMenuW(principal, MF_SEPARATOR, 0, null_mut());
        AppendMenuW(principal, MF_STRING, CMD_QUITTER as usize, quitter.as_ptr());

        let mut p = POINT { x: 0, y: 0 };
        GetCursorPos(&mut p);
        // Sans ça, le menu ne se ferme pas quand on clique ailleurs.
        SetForegroundWindow(hwnd);
        let choix =
            TrackPopupMenu(principal, TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_BOTTOMALIGN, p.x, p.y, 0, hwnd, null_mut());
        PostMessageW(hwnd, WM_NULL, 0, 0);
        DestroyMenu(principal); // détruit aussi les sous-menus
        choix as u32
    }
}
