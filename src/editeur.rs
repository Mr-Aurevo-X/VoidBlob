// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mr-Aurevo-X

//! Fenêtre « Phrases » : voir, ajouter, modifier, supprimer et essayer ce que dit le blob.
//! Win32 pur, contrôles standard de Windows. Chaque changement est enregistré tout de suite
//! dans le fichier de phrases de la langue en cours et pris en compte au clic suivant sur le blob.

use std::cell::RefCell;
use std::path::PathBuf;
use std::ptr::null_mut;

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{CreateFontW, DeleteObject, GetSysColorBrush, COLOR_BTNFACE, HFONT};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::HiDpi::GetDpiForWindow;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetFocus, SetFocus};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AdjustWindowRectEx, CreateWindowExW, DefWindowProcW, DestroyWindow, GetWindowTextLengthW, GetWindowTextW, IsIconic,
    LoadCursorW, PostMessageW, RegisterClassExW, SendMessageW, SetForegroundWindow, SetWindowTextW, ShowWindow,
    CW_USEDEFAULT, IDC_ARROW, MB_ICONQUESTION, SW_RESTORE, SW_SHOW, WM_CLOSE, WM_COMMAND, WM_DESTROY, WM_SETFONT,
    WNDCLASSEXW, WS_CAPTION, WS_CHILD, WS_EX_CLIENTEDGE, WS_MINIMIZEBOX, WS_OVERLAPPED, WS_SYSMENU, WS_TABSTOP,
    WS_VISIBLE, WS_VSCROLL,
};

use crate::langue;
use crate::notification::texte;
use crate::phrases::{self, CATEGORIES, VARIABLES};
use crate::question;
use crate::textes::{t, tf};

/// Message posté au blob : montrer la phrase d'essai (voir [`phrases::proposer_essai`]).
pub const WM_ESSAYER: u32 = 0x8000 + 3;

// Messages et styles des contrôles standard (valeurs fixes de l'API Windows).
const CB_ADDSTRING: u32 = 0x0143;
const CB_GETCURSEL: u32 = 0x0147;
const CB_SETCURSEL: u32 = 0x014E;
const LB_ADDSTRING: u32 = 0x0180;
const LB_RESETCONTENT: u32 = 0x0184;
const LB_SETCURSEL: u32 = 0x0186;
const LB_GETCURSEL: u32 = 0x0188;
const EM_LIMITTEXT: u32 = 0x00C5;
const CBS_DROPDOWNLIST: u32 = 0x0003;
const LBS_NOTIFY: u32 = 0x0001;
const LBS_NOINTEGRALHEIGHT: u32 = 0x0100;
const ES_AUTOHSCROLL: u32 = 0x0080;
const SS_NOPREFIX: u32 = 0x0080;
const SS_LEFTNOWORDWRAP: u32 = 0x000C;
const SS_PATHELLIPSIS: u32 = 0x8000;
const SELCHANGE: u32 = 1;
const LBN_DBLCLK: u32 = 2;
const IDOK: usize = 1;
const IDCANCEL: usize = 2;

const ID_COMBO: usize = 100;
const ID_LISTE: usize = 101;
const ID_SAISIE: usize = 102;
const ID_AJOUTER: usize = 110;
const ID_REMPLACER: usize = 111;
const ID_SUPPRIMER: usize = 112;
const ID_ESSAYER: usize = 113;
const ID_DEFAUT: usize = 114;

/// Longueur maximale d'une phrase : la bulle doit rester lisible.
pub const LONGUEUR_MAX: usize = 160;

struct Editeur {
    hwnd: HWND,
    blob: HWND,
    dossier: PathBuf,
    police: HFONT,
    combo: HWND,
    quand: HWND,
    liste: HWND,
    saisie: HWND,
    etat: HWND,
}

thread_local! {
    static EDITEUR: RefCell<Option<Editeur>> = const { RefCell::new(None) };
}

fn avec<R>(f: impl FnOnce(&mut Editeur) -> R) -> Option<R> {
    EDITEUR.with(|c| c.try_borrow_mut().ok().and_then(|mut e| e.as_mut().map(f)))
}

/// Fenêtre ouverte, pour que la boucle de messages lui passe Tab, Entrée et Échap.
pub fn fenetre() -> HWND {
    EDITEUR.with(|c| c.try_borrow().ok().and_then(|e| e.as_ref().map(|e| e.hwnd)).unwrap_or(null_mut()))
}

/// Ouvre la fenêtre, ou la ramène devant si elle l'est déjà.
pub fn ouvrir(blob: HWND, dossier: PathBuf) {
    let deja = fenetre();
    if !deja.is_null() {
        // SAFETY : notre fenêtre.
        unsafe {
            if IsIconic(deja) != 0 {
                ShowWindow(deja, SW_RESTORE);
            }
            SetForegroundWindow(deja);
        }
        return;
    }
    // SAFETY : création classique d'une fenêtre Win32 et de ses contrôles ; les textes vivent pendant les appels.
    unsafe {
        let instance = GetModuleHandleW(null_mut());
        let classe = texte("VoidBlob.Phrases");
        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(procedure),
            hInstance: instance,
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            hbrBackground: GetSysColorBrush(COLOR_BTNFACE),
            lpszClassName: classe.as_ptr(),
            ..Default::default()
        };
        // Échoue sans dommage à la deuxième ouverture : la classe existe déjà.
        RegisterClassExW(&wc);

        let ppp = GetDpiForWindow(blob);
        let k = if ppp == 0 { 1.0 } else { ppp as f32 / 96.0 };
        let px = |v: f32| (v * k).round() as i32;
        let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;
        let mut r = RECT { left: 0, top: 0, right: px(580.0), bottom: px(470.0) };
        AdjustWindowRectEx(&mut r, style, 0, 0);
        let titre = texte(t("editeur.titre"));
        let hwnd = CreateWindowExW(
            0,
            classe.as_ptr(),
            titre.as_ptr(),
            style,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            r.right - r.left,
            r.bottom - r.top,
            null_mut(),
            null_mut(),
            instance,
            null_mut(),
        );
        if hwnd.is_null() {
            return;
        }
        let nom_police = texte("Segoe UI");
        let police = CreateFontW(-px(12.0), 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, nom_police.as_ptr());

        let ctrl = |classe: &str, txt: &str, style: u32, ex: u32, id: usize, x: f32, y: f32, w: f32, h: f32| {
            let (c, t) = (texte(classe), texte(txt));
            let h_ctrl = CreateWindowExW(
                ex,
                c.as_ptr(),
                t.as_ptr(),
                WS_CHILD | WS_VISIBLE | style,
                px(x),
                px(y),
                px(w),
                px(h),
                hwnd,
                id as _,
                instance,
                null_mut(),
            );
            SendMessageW(h_ctrl, WM_SETFONT, police as WPARAM, 1);
            h_ctrl
        };

        ctrl("STATIC", t("editeur.categorie"), 0, 0, 0, 12.0, 15.0, 70.0, 20.0);
        let combo =
            ctrl("COMBOBOX", "", CBS_DROPDOWNLIST | WS_VSCROLL | WS_TABSTOP, 0, ID_COMBO, 84.0, 11.0, 300.0, 400.0);
        let quand = ctrl("STATIC", "", SS_NOPREFIX, 0, 0, 12.0, 42.0, 556.0, 20.0);
        let liste = ctrl(
            "LISTBOX",
            "",
            LBS_NOTIFY | LBS_NOINTEGRALHEIGHT | WS_VSCROLL | WS_TABSTOP,
            WS_EX_CLIENTEDGE,
            ID_LISTE,
            12.0,
            66.0,
            556.0,
            220.0,
        );
        ctrl("STATIC", t("editeur.phrase"), 0, 0, 0, 12.0, 298.0, 200.0, 18.0);
        let saisie =
            ctrl("EDIT", "", ES_AUTOHSCROLL | WS_TABSTOP, WS_EX_CLIENTEDGE, ID_SAISIE, 12.0, 316.0, 556.0, 24.0);
        SendMessageW(saisie, EM_LIMITTEXT, LONGUEUR_MAX, 0);
        let boutons = [
            (ID_AJOUTER, t("editeur.ajouter")),
            (ID_REMPLACER, t("editeur.remplacer")),
            (ID_SUPPRIMER, t("editeur.supprimer")),
            (ID_ESSAYER, t("editeur.essayer")),
            (ID_DEFAUT, t("editeur.defaut")),
        ];
        let mut x = 12.0;
        for (id, nom) in boutons {
            let w = if id == ID_ESSAYER { 140.0 } else { 96.0 };
            ctrl("BUTTON", nom, WS_TABSTOP, 0, id, x, 348.0, w, 28.0);
            x += w + 8.0;
        }
        let vars: Vec<String> = VARIABLES.iter().map(|(v, d)| format!("{v} {}", t(d))).collect();
        let aide = tf("editeur.variables", &[("liste", &vars.join(" · "))]);
        ctrl("STATIC", &aide, SS_NOPREFIX, 0, 0, 12.0, 386.0, 556.0, 52.0);
        // Une seule ligne : un chemin trop long est raccourci au milieu (« … »).
        let etat =
            ctrl("STATIC", "", SS_NOPREFIX | SS_LEFTNOWORDWRAP | SS_PATHELLIPSIS, 0, 0, 12.0, 442.0, 556.0, 20.0);

        for c in CATEGORIES {
            let nom = texte(c.nom());
            SendMessageW(combo, CB_ADDSTRING, 0, nom.as_ptr() as LPARAM);
        }
        SendMessageW(combo, CB_SETCURSEL, 0, 0);

        EDITEUR.with(|c| {
            *c.borrow_mut() = Some(Editeur { hwnd, blob, dossier, police, combo, quand, liste, saisie, etat });
        });
        avec(|e| {
            e.remplir_liste(None);
            let chemin = phrases::chemin(&e.dossier, langue::actuelle());
            e.dire(&tf("editeur.fichier", &[("chemin", &chemin.display().to_string())]));
        });
        ShowWindow(hwnd, SW_SHOW);
        SetForegroundWindow(hwnd);
        SetFocus(saisie);
    }
}

fn lire_texte(h: HWND) -> String {
    // SAFETY : tampon de la bonne taille, contrôle à nous.
    unsafe {
        let n = GetWindowTextLengthW(h).max(0) as usize;
        let mut tampon = vec![0u16; n + 1];
        let lu = GetWindowTextW(h, tampon.as_mut_ptr(), tampon.len() as i32).max(0) as usize;
        String::from_utf16_lossy(&tampon[..lu])
    }
}

fn ecrire_texte(h: HWND, s: &str) {
    let t = texte(s);
    // SAFETY : texte terminé par zéro, contrôle à nous.
    unsafe { SetWindowTextW(h, t.as_ptr()) };
}

impl Editeur {
    fn categorie(&self) -> usize {
        // SAFETY : notre liste déroulante.
        let i = unsafe { SendMessageW(self.combo, CB_GETCURSEL, 0, 0) };
        (i.max(0) as usize).min(CATEGORIES.len() - 1)
    }

    fn cle(&self) -> &'static str {
        CATEGORIES[self.categorie()].cle
    }

    fn selection(&self) -> Option<usize> {
        // SAFETY : notre liste.
        let i = unsafe { SendMessageW(self.liste, LB_GETCURSEL, 0, 0) };
        (i >= 0).then_some(i as usize)
    }

    fn dire(&self, s: &str) {
        ecrire_texte(self.etat, s);
    }

    /// Recharge la liste de la catégorie choisie, et sélectionne `choix` s'il est donné.
    fn remplir_liste(&self, choix: Option<usize>) {
        let c = &CATEGORIES[self.categorie()];
        let lignes: Vec<String> = phrases::avec(|p| p.de(c.cle).to_vec());
        // SAFETY : notre liste ; textes terminés par zéro.
        unsafe {
            SendMessageW(self.liste, LB_RESETCONTENT, 0, 0);
            for l in &lignes {
                let t = texte(l);
                SendMessageW(self.liste, LB_ADDSTRING, 0, t.as_ptr() as LPARAM);
            }
            if let Some(i) = choix.filter(|_| !lignes.is_empty()) {
                SendMessageW(self.liste, LB_SETCURSEL, i.min(lignes.len() - 1), 0);
            }
        }
        let n = match lignes.len() {
            0 => t("editeur.aucune").to_string(),
            1 => t("editeur.une").to_string(),
            n => tf("editeur.plusieurs", &[("n", &n.to_string())]),
        };
        ecrire_texte(self.quand, &format!("{} ({n})", c.quand()));
    }

    fn enregistrer(&self) {
        let ok = phrases::avec(|p| phrases::enregistrer(&self.dossier, p));
        if ok {
            self.dire(t("editeur.enregistre"));
        } else {
            let fichier = phrases::chemin(&self.dossier, langue::actuelle());
            let nom = fichier.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            self.dire(&tf("editeur.echec", &[("fichier", &nom)]));
        }
    }

    fn saisie_propre(&self) -> Option<String> {
        let s = lire_texte(self.saisie).trim().to_string();
        if s.is_empty() {
            self.dire(t("editeur.ecris_d_abord"));
            return None;
        }
        Some(s)
    }

    fn ajouter(&self) {
        let Some(s) = self.saisie_propre() else { return };
        let cle = self.cle();
        let n = phrases::avec(|p| {
            let v = p.de_mut(cle);
            v.push(s);
            v.len()
        });
        self.remplir_liste(Some(n - 1));
        ecrire_texte(self.saisie, "");
        self.enregistrer();
    }

    fn remplacer(&self) {
        let Some(i) = self.selection() else {
            self.dire(t("editeur.choisis_remplacer"));
            return;
        };
        let Some(s) = self.saisie_propre() else { return };
        let cle = self.cle();
        phrases::avec(|p| {
            if let Some(l) = p.de_mut(cle).get_mut(i) {
                *l = s;
            }
        });
        self.remplir_liste(Some(i));
        self.enregistrer();
    }

    fn supprimer(&self) {
        let Some(i) = self.selection() else {
            self.dire(t("editeur.choisis_supprimer"));
            return;
        };
        let cle = self.cle();
        phrases::avec(|p| {
            let v = p.de_mut(cle);
            if i < v.len() {
                v.remove(i);
            }
        });
        self.remplir_liste(Some(i));
        self.enregistrer();
    }

    fn essayer(&self) {
        let s = lire_texte(self.saisie).trim().to_string();
        let modele = if !s.is_empty() {
            s
        } else if let Some(i) = self.selection() {
            phrases::avec(|p| p.de(self.cle()).get(i).cloned().unwrap_or_default())
        } else {
            self.dire(t("editeur.choisis_essai"));
            return;
        };
        phrases::proposer_essai(modele);
        // SAFETY : un handle mort fait juste échouer l'appel.
        unsafe { PostMessageW(self.blob, WM_ESSAYER, 0, 0) };
        self.dire(t("editeur.regarde"));
    }

    fn par_defaut(&self) {
        let c = &CATEGORIES[self.categorie()];
        let question = tf("editeur.question_defaut", &[("nom", c.nom())]);
        if question::demander(self.hwnd, &question, t("editeur.titre"), MB_ICONQUESTION) {
            phrases::avec(|p| p.remettre_par_defaut(c.cle));
            self.remplir_liste(None);
            self.enregistrer();
        }
    }

    fn commande(&self, id: usize, code: u32) {
        match (id, code) {
            (ID_COMBO, SELCHANGE) => {
                self.remplir_liste(None);
                ecrire_texte(self.saisie, "");
            }
            (ID_LISTE, SELCHANGE) => {
                if let Some(i) = self.selection() {
                    let s = phrases::avec(|p| p.de(self.cle()).get(i).cloned().unwrap_or_default());
                    ecrire_texte(self.saisie, &s);
                }
            }
            (ID_LISTE, LBN_DBLCLK) => self.essayer(),
            // Entrée : ajoute depuis le champ, essaie depuis la liste.
            (IDOK, _) => {
                // SAFETY : simple requête.
                if unsafe { GetFocus() } == self.liste {
                    self.essayer();
                } else {
                    self.ajouter();
                }
            }
            (ID_AJOUTER, 0) => self.ajouter(),
            (ID_REMPLACER, 0) => self.remplacer(),
            (ID_SUPPRIMER, 0) => self.supprimer(),
            (ID_ESSAYER, 0) => self.essayer(),
            (ID_DEFAUT, 0) => self.par_defaut(),
            // SAFETY : fermeture postée, traitée hors de cet emprunt.
            (IDCANCEL, _) => unsafe {
                PostMessageW(self.hwnd, WM_CLOSE, 0, 0);
            },
            _ => {}
        }
    }
}

unsafe extern "system" fn procedure(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_COMMAND => {
            let (id, code) = (wp & 0xFFFF, ((wp >> 16) & 0xFFFF) as u32);
            avec(|e| e.commande(id, code));
            0
        }
        WM_DESTROY => {
            if let Some(e) = EDITEUR.with(|c| c.try_borrow_mut().ok().and_then(|mut e| e.take())) {
                // SAFETY : la police n'est plus utilisée par les contrôles détruits.
                unsafe { DeleteObject(e.police) };
            }
            0
        }
        // SAFETY : traitement par défaut de Windows.
        _ => unsafe { DefWindowProcW(hwnd, msg, wp, lp) },
    }
}

/// Ferme la fenêtre si elle est ouverte (le blob quitte).
pub fn fermer() {
    let h = fenetre();
    if !h.is_null() {
        // SAFETY : notre fenêtre.
        unsafe { DestroyWindow(h) };
    }
}
