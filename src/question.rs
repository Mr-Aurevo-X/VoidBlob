// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mr-Aurevo-X

//! Boîte Oui / Non de Windows, avec des boutons dans la langue de VoidBlob plutôt que dans
//! celle de Windows. Un crochet limité à notre thread renomme les deux boutons à l'ouverture.

use std::cell::Cell;
use std::ptr::null_mut;

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, MessageBoxW, SetDlgItemTextW, SetWindowsHookExW, UnhookWindowsHookEx, HCBT_ACTIVATE, HHOOK, IDNO,
    IDYES, MB_YESNO, MESSAGEBOX_STYLE, WH_CBT,
};

use crate::notification::texte;
use crate::textes::t;

thread_local! {
    static CROCHET: Cell<HHOOK> = const { Cell::new(null_mut()) };
}

fn decrocher() {
    let h = CROCHET.with(|c| c.replace(null_mut()));
    if !h.is_null() {
        // SAFETY : crochet posé par `demander` sur ce thread, retiré une seule fois.
        unsafe { UnhookWindowsHookEx(h) };
    }
}

unsafe extern "system" fn renommer_boutons(code: i32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if code == HCBT_ACTIVATE as i32 {
        let boite = wp as HWND;
        let (oui, non) = (texte(t("question.oui")), texte(t("question.non")));
        // SAFETY : `boite` est la boîte qui s'active ; textes terminés par un zéro.
        unsafe {
            SetDlgItemTextW(boite, IDYES, oui.as_ptr());
            SetDlgItemTextW(boite, IDNO, non.as_ptr());
        }
        decrocher();
        return 0;
    }
    // SAFETY : on passe la main au crochet suivant, comme le demande l'API.
    unsafe { CallNextHookEx(null_mut(), code, wp, lp) }
}

/// Pose une question ; `true` si l'utilisateur répond oui.
pub fn demander(parent: HWND, question: &str, titre: &str, icone: MESSAGEBOX_STYLE) -> bool {
    let (corps, titre) = (texte(question), texte(titre));
    // SAFETY : crochet local à notre thread, retiré dès la première activation ou après la boîte ;
    // textes terminés par un zéro, vivants pendant l'appel.
    let choix = unsafe {
        let h = SetWindowsHookExW(WH_CBT, Some(renommer_boutons), null_mut(), GetCurrentThreadId());
        CROCHET.with(|c| c.set(h));
        let choix = MessageBoxW(parent, corps.as_ptr(), titre.as_ptr(), MB_YESNO | icone);
        decrocher();
        choix
    };
    choix == IDYES
}
