// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mr-Aurevo-X

//! La fenêtre du blob : une fenêtre Win32 « superposée » (layered) dont chaque pixel porte sa propre
//! transparence. Les pixels entièrement transparents laissent passer les clics vers ce qui est dessous.
//!
//! Tout se passe dans le thread de l'interface : minuteries Windows pour l'animation, la bulle et
//! l'enregistrement ; le thread de mesure ne fait que poster un message quand l'humeur change.

use std::cell::RefCell;
use std::path::PathBuf;
use std::ptr::null_mut;
use std::time::Instant;

use ab_glyph::FontVec;
use tiny_skia::{Color, Pixmap, PixmapPaint, Transform};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, EnumDisplayMonitors, GetMonitorInfoW,
    MonitorFromPoint, SelectObject, AC_SRC_ALPHA, AC_SRC_OVER, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, BLENDFUNCTION,
    DIB_RGB_COLORS, HBITMAP, HDC, HGDIOBJ, HMONITOR, MONITORINFO, MONITOR_DEFAULTTONEAREST, MONITOR_DEFAULTTOPRIMARY,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::HiDpi::GetDpiForWindow;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{ReleaseCapture, SetCapture};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GetCursorPos, GetMessageW, IsDialogMessageW, KillTimer,
    LoadCursorW, PostMessageW, PostQuitMessage, RegisterClassExW, RegisterWindowMessageW, SetTimer, SetWindowPos,
    ShowWindow, TranslateMessage, UpdateLayeredWindow, HICON, HWND_TOPMOST, IDC_HAND, MSG, SWP_NOACTIVATE, SWP_NOMOVE,
    SWP_NOSIZE, SWP_NOZORDER, SW_HIDE, SW_SHOWNOACTIVATE, ULW_ALPHA, WM_CAPTURECHANGED, WM_CLOSE, WM_CONTEXTMENU,
    WM_DESTROY, WM_DPICHANGED, WM_ENDSESSION, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_RBUTTONUP, WM_TIMER,
    WNDCLASSEXW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};

use crate::apparence::{apparence, ecart, ips, rapprocher, Apparence};
use crate::bulle::{remplir, texte_bulle};
use crate::capteurs::moment_local;
use crate::config::{self, EtatFenetre, Taille};
use crate::dessin::{self, PlanBulle};
use crate::editeur::{self, WM_ESSAYER};
use crate::humeur::Humeur;
use crate::langue::{self, Langue};
use crate::mesure::Partage;
use crate::notification::{self, texte};
use crate::phrases;
use crate::position::{self, Rect};
use crate::scene::{calculer_scene, fermeture_clignement};
use crate::visibilite::visible_voulue;

/// Message posté par le thread de mesure : `wParam` = rang de la nouvelle humeur.
pub const WM_HUMEUR: u32 = 0x8000 + 1;

const MINUTERIE_IMAGE: usize = 1;
const MINUTERIE_CACHER: usize = 2;
const MINUTERIE_BULLE: usize = 3;
const MINUTERIE_ENREGISTRER: usize = 4;

/// Constante de temps des transitions : 95 % du chemin en ~550 ms.
const TAU: f32 = 0.18;
const DUREE_SURSAUT: f32 = 0.45;
const DUREE_BULLE_MS: u32 = 6000;
const FONDU_BULLE: f32 = 0.22;
/// Délai avant de cacher la fenêtre en veille de jeu : le blob s'endort d'abord en fondu.
const DELAI_CACHER_MS: u32 = 900;
/// Zone de la bulle et marge au coin de l'écran, en pixels logiques.
const LARGEUR_BULLE: f32 = 250.0;
const HAUTEUR_BULLE: f32 = 84.0;
const MARGE_COIN: f32 = 16.0;
const SEUIL_GLISSER: f32 = 4.0;

/// Image en mémoire partagée avec Windows, que `UpdateLayeredWindow` affiche.
struct Surface {
    dc: HDC,
    bitmap: HBITMAP,
    ancien: HGDIOBJ,
    bits: *mut u8,
    largeur: u32,
    hauteur: u32,
}

impl Surface {
    fn new(largeur: u32, hauteur: u32) -> Option<Self> {
        // SAFETY : objets GDI créés ici, libérés dans `drop`.
        unsafe {
            let mut info: BITMAPINFO = std::mem::zeroed();
            info.bmiHeader = BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: largeur as i32,
                biHeight: -(hauteur as i32),
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                ..std::mem::zeroed()
            };
            let dc = CreateCompatibleDC(null_mut());
            let mut bits = null_mut();
            let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            if bitmap.is_null() || bits.is_null() {
                DeleteDC(dc);
                return None;
            }
            let ancien = SelectObject(dc, bitmap);
            Some(Self { dc, bitmap, ancien, bits: bits as *mut u8, largeur, hauteur })
        }
    }

    /// Copie une image tiny-skia (RVBA prémultiplié) en BVRA prémultiplié.
    fn copier(&mut self, px: &Pixmap) {
        let n = (self.largeur * self.hauteur * 4) as usize;
        // SAFETY : `bits` pointe sur `largeur × hauteur` pixels de 4 octets, alloués par CreateDIBSection.
        let dst = unsafe { std::slice::from_raw_parts_mut(self.bits, n) };
        for (d, s) in dst.chunks_exact_mut(4).zip(px.data().chunks_exact(4)) {
            d.copy_from_slice(&[s[2], s[1], s[0], s[3]]);
        }
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        // SAFETY : on rend au DC son ancien objet avant de libérer les nôtres.
        unsafe {
            SelectObject(self.dc, self.ancien);
            DeleteObject(self.bitmap);
            DeleteDC(self.dc);
        }
    }
}

/// Petit générateur pseudo-aléatoire (xorshift), assez bon pour des clignements.
struct Alea(u64);

impl Alea {
    fn suivant(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
}

struct Bulle {
    image: Pixmap,
    debut: f32,
}

struct Glisser {
    curseur: POINT,
    origine: (i32, i32),
    actif: bool,
    /// Ce clic a fermé une bulle : il n'en rouvre pas une au relâchement.
    fermait_bulle: bool,
}

struct App {
    hwnd: HWND,
    dossier: PathBuf,
    etat: EtatFenetre,
    modifie: bool,
    echelle: f32,
    /// Rectangle du blob seul, et de la fenêtre (agrandie quand la bulle est ouverte), en pixels physiques.
    blob: Rect,
    fenetre: Rect,
    surface: Option<Surface>,
    cadre: Option<Pixmap>,
    calque: Option<Pixmap>,
    humeur: Humeur,
    apparence: Apparence,
    t0: Instant,
    derniere_image: f32,
    prochain_clignement: f32,
    debut_clignement: f32,
    debut_sursaut: f32,
    alea: Alea,
    visible: bool,
    anime: bool,
    cache_par_utilisateur: bool,
    en_jeu: bool,
    bulle: Option<Bulle>,
    derniere_phrase: String,
    police: Option<FontVec>,
    glisser: Option<Glisser>,
    partage: Partage,
    icone: HICON,
    msg_barre_des_taches: u32,
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

/// Accès à l'état depuis la procédure de fenêtre. Renvoie `None` si l'état est déjà emprunté :
/// c'est le cas des messages que Windows envoie pendant un de nos propres appels (ShowWindow…),
/// qui partent alors au traitement par défaut.
fn avec<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> {
    APP.with(|c| c.try_borrow_mut().ok().and_then(|mut a| a.as_mut().map(f)))
}

fn zone_de_travail(m: HMONITOR) -> Option<Rect> {
    let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    // SAFETY : `info` est valide et sa taille est renseignée.
    (unsafe { GetMonitorInfoW(m, &mut info) } != 0).then(|| {
        let r = info.rcWork;
        Rect { x: r.left, y: r.top, w: r.right - r.left, h: r.bottom - r.top }
    })
}

fn zone_autour(r: Rect) -> Option<Rect> {
    // SAFETY : simple requête.
    zone_de_travail(unsafe { MonitorFromPoint(POINT { x: r.x + r.w / 2, y: r.y + r.h / 2 }, MONITOR_DEFAULTTONEAREST) })
}

fn zones_de_travail() -> Vec<Rect> {
    unsafe extern "system" fn rappel(m: HMONITOR, _: HDC, _: *mut RECT, donnees: LPARAM) -> i32 {
        // SAFETY : `donnees` est le `Vec` passé ci-dessous, vivant pendant toute l'énumération.
        let zones = unsafe { &mut *(donnees as *mut Vec<Rect>) };
        zones.extend(zone_de_travail(m));
        1
    }
    let mut zones: Vec<Rect> = Vec::new();
    // SAFETY : le rappel ne garde pas le pointeur après l'appel.
    unsafe { EnumDisplayMonitors(null_mut(), null_mut(), Some(rappel), &mut zones as *mut _ as LPARAM) };
    zones
}

impl App {
    fn t(&self) -> f32 {
        self.t0.elapsed().as_secs_f32()
    }

    fn cote(&self) -> i32 {
        (self.etat.taille.cote() as f32 * self.echelle).round() as i32
    }

    /// Taille et position au lancement : celles retenues si l'écran existe encore, sinon le coin bas droit.
    fn placer_au_demarrage(&mut self) {
        let cote = self.cote();
        let pos = match self.etat.position {
            Some(p) if position::position_valide(p, cote, &zones_de_travail()) => p,
            _ => {
                // SAFETY : simple requête.
                let primaire = unsafe { MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY) };
                let z = zone_de_travail(primaire).unwrap_or(Rect { x: 0, y: 0, w: 800, h: 600 });
                position::coin_bas_droite(
                    (z.x, z.y),
                    (z.w as u32, z.h as u32),
                    (cote as u32, cote as u32),
                    (MARGE_COIN * self.echelle) as i32,
                )
            }
        };
        self.blob = Rect { x: pos.0, y: pos.1, w: cote, h: cote };
        self.fenetre = self.blob;
    }

    /// Calcule une image et l'affiche ; déplace et redimensionne la fenêtre au passage, en un seul appel.
    fn dessiner(&mut self) {
        let (w, h) = (self.fenetre.w.max(1) as u32, self.fenetre.h.max(1) as u32);
        if self.cadre.as_ref().is_none_or(|c| c.width() != w || c.height() != h) {
            self.cadre = Pixmap::new(w, h);
            self.calque = Pixmap::new(w, h);
            self.surface = Surface::new(w, h);
        }
        let t = self.t();
        let dt = (t - self.derniere_image).clamp(0.0, 0.25);
        self.derniere_image = t;
        self.apparence = rapprocher(self.apparence, apparence(self.humeur), dt, TAU);
        let a = self.apparence;

        if a.cligne > 0.5 && t >= self.prochain_clignement {
            self.debut_clignement = t;
            // Parfois un double clignement, sinon une pause de 2,5 à 6,5 s.
            let r = self.alea.suivant();
            self.prochain_clignement = t + if r < 0.15 { 0.3 } else { 2.5 + 4.0 * self.alea.suivant() };
        }
        let sursaut = 1.0 - ((t - self.debut_sursaut) / DUREE_SURSAUT);
        let sursaut = if (0.0..1.0).contains(&(t - self.debut_sursaut)) { sursaut.clamp(0.0, 1.0) } else { 0.0 };
        let scene = calculer_scene(&a, t, fermeture_clignement(t, self.debut_clignement), sursaut);

        let (Some(cadre), Some(calque), Some(surface)) = (&mut self.cadre, &mut self.calque, &mut self.surface) else {
            return;
        };
        cadre.fill(Color::TRANSPARENT);
        if let Some(b) = &self.bulle {
            let p = PixmapPaint { opacity: ((t - b.debut) / FONDU_BULLE).clamp(0.0, 1.0), ..PixmapPaint::default() };
            cadre.draw_pixmap(0, 0, b.image.as_ref(), &p, Transform::identity(), None);
        }
        let (bx, by) = ((self.blob.x - self.fenetre.x) as f32, (self.blob.y - self.fenetre.y) as f32);
        dessin::dessiner_blob(cadre, calque, &scene, bx, by, self.blob.w as f32);
        surface.copier(cadre);

        let pos = POINT { x: self.fenetre.x, y: self.fenetre.y };
        let taille = SIZE { cx: w as i32, cy: h as i32 };
        let source = POINT { x: 0, y: 0 };
        let melange = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        // SAFETY : la surface et la fenêtre sont vivantes ; tous les pointeurs visent des locales.
        unsafe {
            UpdateLayeredWindow(self.hwnd, null_mut(), &pos, &taille, surface.dc, &source, 0, &melange, ULW_ALPHA)
        };

        // Humeur immobile (veille de jeu) : on s'arrête une fois la transition et le sursaut finis.
        let bulle_finie = self.bulle.as_ref().is_none_or(|b| t - b.debut > FONDU_BULLE);
        if ips(self.humeur) == 0 && sursaut == 0.0 && bulle_finie && ecart(a, apparence(self.humeur)) < 0.005 {
            self.arreter_animation();
        }
    }

    fn relancer_animation(&mut self) {
        if !self.visible {
            return;
        }
        let ips = match ips(self.humeur) {
            0 => 30,
            n => n,
        };
        // SAFETY : minuterie de notre fenêtre ; la redéfinir remplace la précédente.
        unsafe { SetTimer(self.hwnd, MINUTERIE_IMAGE, 1000 / ips, None) };
        self.anime = true;
    }

    fn arreter_animation(&mut self) {
        if self.anime {
            // SAFETY : minuterie de notre fenêtre.
            unsafe { KillTimer(self.hwnd, MINUTERIE_IMAGE) };
            self.anime = false;
        }
    }

    fn appliquer_visibilite(&mut self) {
        let humeur = if self.en_jeu { Humeur::VeilleJeu } else { Humeur::Content };
        let voulue = visible_voulue(self.cache_par_utilisateur, humeur);
        if voulue == self.visible {
            return;
        }
        self.visible = voulue;
        if voulue {
            self.derniere_image = self.t();
            self.dessiner();
            // SAFETY : notre fenêtre ; elle repasse au premier plan sans prendre le focus.
            unsafe {
                ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
                SetWindowPos(self.hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOSIZE | SWP_NOMOVE | SWP_NOACTIVATE);
            }
            self.relancer_animation();
        } else {
            self.fermer_bulle(false);
            self.arreter_animation();
            // SAFETY : notre fenêtre.
            unsafe { ShowWindow(self.hwnd, SW_HIDE) };
        }
    }

    fn humeur_changee(&mut self, nouvelle: Humeur) {
        let ancienne = self.humeur;
        self.humeur = nouvelle;
        if nouvelle == Humeur::VeilleJeu {
            if ancienne != Humeur::VeilleJeu {
                // SAFETY : minuterie de notre fenêtre.
                unsafe { SetTimer(self.hwnd, MINUTERIE_CACHER, DELAI_CACHER_MS, None) };
            }
        } else {
            // SAFETY : minuterie de notre fenêtre.
            unsafe { KillTimer(self.hwnd, MINUTERIE_CACHER) };
            if self.en_jeu {
                self.en_jeu = false;
                self.appliquer_visibilite();
            }
        }
        self.relancer_animation();
    }

    fn instantane(&self) -> crate::mesure::Instantane {
        let instantane = self.partage.lock().map(|i| *i).unwrap_or_default();
        crate::mesure::Instantane { humeur: self.humeur, ..instantane }
    }

    fn ouvrir_bulle(&mut self) {
        self.suivre_langue_commune();
        let e = self.instantane();
        let maintenant = moment_local();
        let mut phrase = phrases::avec(|p| texte_bulle(&e, maintenant, self.alea.suivant(), p));
        // Pas deux fois la même phrase de suite.
        for _ in 0..6 {
            if phrase != self.derniere_phrase {
                break;
            }
            phrase = phrases::avec(|p| texte_bulle(&e, maintenant, self.alea.suivant(), p));
        }
        self.derniere_phrase.clone_from(&phrase);
        self.montrer_bulle(phrase);
    }

    /// Bouton « Essayer » de la fenêtre Phrases : montre ce modèle avec les vraies valeurs.
    fn essayer_phrase(&mut self) {
        let Some(modele) = phrases::prendre_essai() else { return };
        self.fermer_bulle(false);
        self.debut_sursaut = self.t();
        let phrase = remplir(&modele, &self.instantane(), moment_local(), langue::actuelle());
        self.montrer_bulle(phrase);
    }

    fn montrer_bulle(&mut self, phrase: String) {
        if self.police.is_none() {
            self.police = dessin::charger_police();
        }
        let Some(police) = &self.police else { return };
        let k = self.echelle;
        let zone = zone_autour(self.blob).unwrap_or(self.blob);
        let largeur = ((LARGEUR_BULLE * k) as i32).max(self.blob.w);
        // Une phrase longue (écrite par l'utilisateur) agrandit la bulle au lieu d'être coupée.
        let hauteur = (HAUTEUR_BULLE * k).max(dessin::hauteur_bulle(police, &phrase, largeur as u32, k));
        let (r, en_bas) = position::rect_avec_bulle(self.blob, zone, largeur, hauteur.ceil() as i32);
        let plan = PlanBulle {
            largeur: r.w as u32,
            hauteur: r.h as u32,
            blob_x: (self.blob.x - r.x) as f32,
            blob_y: (self.blob.y - r.y) as f32,
            cote: self.blob.w as f32,
            en_bas,
            k,
        };
        let Some(image) = dessin::dessiner_bulle(police, &phrase, &plan) else { return };
        self.bulle = Some(Bulle { image, debut: self.t() });
        self.fenetre = r;
        self.dessiner();
        // SAFETY : minuterie de notre fenêtre.
        unsafe { SetTimer(self.hwnd, MINUTERIE_BULLE, DUREE_BULLE_MS, None) };
        self.relancer_animation();
    }

    fn fermer_bulle(&mut self, redessiner: bool) {
        if self.bulle.take().is_none() {
            return;
        }
        // SAFETY : minuterie de notre fenêtre.
        unsafe { KillTimer(self.hwnd, MINUTERIE_BULLE) };
        self.fenetre = self.blob;
        // La police n'est plus utile : on rend sa mémoire.
        self.police = None;
        if redessiner {
            self.dessiner();
        }
    }

    fn changer_taille(&mut self, taille: Taille) {
        self.fermer_bulle(false);
        self.etat.taille = taille;
        let cote = self.cote();
        let (x, y) = position::garder_coin_bas_droite((self.blob.x, self.blob.y), self.blob.w, cote);
        self.blob = Rect { x, y, w: cote, h: cote };
        self.fenetre = self.blob;
        self.etat.position = Some((x, y));
        self.modifie = true;
        self.dessiner();
    }

    /// Change la langue de toute l'interface, la retient, et la partage avec les autres apps.
    fn changer_langue(&mut self, l: Langue) {
        self.etat.langue = Some(l);
        self.modifie = true;
        self.enregistrer();
        let _ = langue::ecrire_commune(&langue::fichier_commun(), l);
        self.appliquer_langue(l);
    }

    /// Suit la langue commune si une autre app l'a changée pendant que le blob tournait.
    fn suivre_langue_commune(&mut self) {
        if let Some(l) = langue::lire_commune(&langue::fichier_commun()) {
            self.appliquer_langue(l);
        }
    }

    fn appliquer_langue(&mut self, l: Langue) {
        if l == langue::actuelle() {
            return;
        }
        langue::definir(l);
        phrases::installer(phrases::charger(&self.dossier, l));
        self.derniere_phrase.clear();
        self.fermer_bulle(true);
        // La fenêtre « Phrases » est rouverte pour afficher la nouvelle langue.
        if !editeur::fenetre().is_null() {
            editeur::fermer();
            editeur::ouvrir(self.hwnd, self.dossier.clone());
        }
    }

    /// Échelle d'affichage de l'écran où se trouve la fenêtre (elle change si on la glisse
    /// sur un écran réglé autrement).
    fn verifier_echelle(&mut self) {
        // SAFETY : notre fenêtre.
        let ppp = unsafe { GetDpiForWindow(self.hwnd) };
        let echelle = if ppp == 0 { 1.0 } else { ppp as f32 / 96.0 };
        if (echelle - self.echelle).abs() > 0.01 {
            self.echelle = echelle;
            let t = self.etat.taille;
            self.changer_taille(t);
        }
    }

    fn enregistrer(&mut self) {
        if std::mem::take(&mut self.modifie) {
            config::enregistrer_etat(&self.dossier, &self.etat);
        }
    }

    fn commande(&mut self, cmd: u32) {
        match cmd {
            notification::CMD_AFFICHER => {
                self.cache_par_utilisateur = !self.cache_par_utilisateur;
                self.appliquer_visibilite();
            }
            notification::CMD_PHRASES => editeur::ouvrir(self.hwnd, self.dossier.clone()),
            notification::CMD_A_PROPOS => crate::a_propos::montrer(self.hwnd),
            notification::CMD_PETIT => self.changer_taille(Taille::Petit),
            notification::CMD_MOYEN => self.changer_taille(Taille::Moyen),
            notification::CMD_GRAND => self.changer_taille(Taille::Grand),
            notification::CMD_FRANCAIS => self.changer_langue(Langue::Fr),
            notification::CMD_ANGLAIS => self.changer_langue(Langue::En),
            // Posté plutôt qu'appelé : la fermeture se fait hors de cet emprunt de l'état.
            // SAFETY : notre fenêtre.
            notification::CMD_QUITTER => unsafe {
                PostMessageW(self.hwnd, WM_CLOSE, 0, 0);
            },
            _ => {}
        }
    }

    fn souris_enfoncee(&mut self) {
        let mut curseur = POINT { x: 0, y: 0 };
        // SAFETY : requêtes sur notre fenêtre.
        unsafe {
            GetCursorPos(&mut curseur);
            SetCapture(self.hwnd);
        }
        let fermait_bulle = self.bulle.is_some();
        self.fermer_bulle(true);
        self.glisser = Some(Glisser { curseur, origine: (self.blob.x, self.blob.y), actif: false, fermait_bulle });
    }

    fn souris_deplacee(&mut self) {
        let Some(g) = &mut self.glisser else { return };
        let mut p = POINT { x: 0, y: 0 };
        // SAFETY : simple requête.
        unsafe { GetCursorPos(&mut p) };
        let (dx, dy) = (p.x - g.curseur.x, p.y - g.curseur.y);
        if !g.actif && ((dx * dx + dy * dy) as f32).sqrt() < SEUIL_GLISSER * self.echelle {
            return;
        }
        g.actif = true;
        let (x, y) = (g.origine.0 + dx, g.origine.1 + dy);
        self.blob.x = x;
        self.blob.y = y;
        self.fenetre = self.blob;
        // SAFETY : notre fenêtre.
        unsafe { SetWindowPos(self.hwnd, null_mut(), x, y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE) };
    }

    fn souris_relachee(&mut self) {
        let Some(g) = self.glisser.take() else { return };
        // SAFETY : on rend la souris ; le message de perte de capture qui suit trouve `glisser` vide.
        unsafe { ReleaseCapture() };
        if g.actif {
            self.etat.position = Some((self.blob.x, self.blob.y));
            self.modifie = true;
            self.verifier_echelle();
        } else if !g.fermait_bulle {
            self.debut_sursaut = self.t();
            self.ouvrir_bulle();
        }
    }

    fn fermer(&mut self) {
        self.enregistrer();
        editeur::fermer();
        notification::retirer(self.hwnd, std::mem::replace(&mut self.icone, null_mut()));
    }

    /// Traite un message ; `None` = traitement par défaut de Windows.
    fn message(&mut self, msg: u32, wp: WPARAM, _lp: LPARAM) -> Option<LRESULT> {
        match msg {
            WM_TIMER => match wp {
                MINUTERIE_IMAGE => self.dessiner(),
                MINUTERIE_CACHER => {
                    // SAFETY : minuterie de notre fenêtre.
                    unsafe { KillTimer(self.hwnd, MINUTERIE_CACHER) };
                    if self.humeur == Humeur::VeilleJeu {
                        self.en_jeu = true;
                        self.appliquer_visibilite();
                    }
                }
                MINUTERIE_BULLE => self.fermer_bulle(true),
                MINUTERIE_ENREGISTRER => self.enregistrer(),
                _ => return None,
            },
            WM_HUMEUR => self.humeur_changee(Humeur::depuis_rang(wp)),
            WM_ESSAYER => self.essayer_phrase(),
            WM_LBUTTONDOWN => self.souris_enfoncee(),
            WM_MOUSEMOVE => self.souris_deplacee(),
            WM_LBUTTONUP => self.souris_relachee(),
            WM_CAPTURECHANGED => {
                if self.glisser.is_some() {
                    self.souris_relachee();
                }
            }
            WM_DPICHANGED => self.verifier_echelle(),
            WM_ENDSESSION => self.enregistrer(),
            m if m == self.msg_barre_des_taches => {
                notification::ajouter(self.hwnd, self.icone);
            }
            _ => return None,
        }
        Some(0)
    }
}

/// Clic gauche et Entrée sur l'icône (NIN_SELECT, puis NIN_SELECT | NINF_KEY).
const NIN_SELECT: u32 = 0x400;
const NIN_KEYSELECT: u32 = 0x401;

unsafe extern "system" fn procedure(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        notification::WM_ICONE => {
            let evenement = (lp & 0xffff) as u32;
            match evenement {
                // Clic gauche (ou Entrée) sur l'icône : afficher / cacher.
                NIN_SELECT | NIN_KEYSELECT => {
                    avec(|a| a.commande(notification::CMD_AFFICHER));
                }
                WM_CONTEXTMENU => {
                    // Le menu tourne sa propre boucle de messages : on ne garde pas l'état emprunté pendant ce temps.
                    if let Some((cache, taille)) = avec(|a| {
                        a.suivre_langue_commune();
                        (a.cache_par_utilisateur, a.etat.taille)
                    }) {
                        let cmd = notification::menu(hwnd, cache, taille, langue::actuelle());
                        avec(|a| a.commande(cmd));
                    }
                }
                _ => {}
            }
            0
        }
        // Clic droit sur le blob : même menu que l'icône, qui reste souvent cachée sous « ^ » dans Windows 11.
        WM_RBUTTONUP => {
            if let Some((cache, taille)) = avec(|a| {
                a.suivre_langue_commune();
                (a.cache_par_utilisateur, a.etat.taille)
            }) {
                let cmd = notification::menu(hwnd, cache, taille, langue::actuelle());
                avec(|a| a.commande(cmd));
            }
            0
        }
        WM_DESTROY => {
            avec(|a| a.fermer());
            // SAFETY : fin de la boucle de messages.
            unsafe { PostQuitMessage(0) };
            0
        }
        _ => match avec(|a| a.message(msg, wp, lp)).flatten() {
            Some(r) => r,
            // SAFETY : traitement par défaut de Windows.
            None => unsafe { DefWindowProcW(hwnd, msg, wp, lp) },
        },
    }
}

/// Crée la fenêtre, lance les mesures et fait tourner la boucle de messages jusqu'à « Quitter ».
pub fn lancer(dossier: PathBuf, partage: Partage, demarrer_mesures: impl FnOnce(isize)) {
    // SAFETY : création classique d'une fenêtre Win32 ; les textes vivent jusqu'à la fin de la fonction.
    unsafe {
        let instance = GetModuleHandleW(null_mut());
        let classe = texte("VoidBlob");
        let titre = texte("VoidBlob");
        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(procedure),
            hInstance: instance,
            hCursor: LoadCursorW(null_mut(), IDC_HAND),
            lpszClassName: classe.as_ptr(),
            ..Default::default()
        };
        RegisterClassExW(&wc);
        let hwnd = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            classe.as_ptr(),
            titre.as_ptr(),
            WS_POPUP,
            0,
            0,
            1,
            1,
            null_mut(),
            null_mut(),
            instance,
            null_mut(),
        );
        if hwnd.is_null() {
            return;
        }

        let ppp = GetDpiForWindow(hwnd);
        let graine = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(1);
        let etat = config::charger_etat(&dossier);
        let mut app = App {
            hwnd,
            dossier,
            etat,
            modifie: false,
            echelle: if ppp == 0 { 1.0 } else { ppp as f32 / 96.0 },
            blob: Rect { x: 0, y: 0, w: 1, h: 1 },
            fenetre: Rect { x: 0, y: 0, w: 1, h: 1 },
            surface: None,
            cadre: None,
            calque: None,
            humeur: Humeur::Content,
            apparence: apparence(Humeur::Content),
            t0: Instant::now(),
            derniere_image: 0.0,
            prochain_clignement: 1.5,
            debut_clignement: -10.0,
            debut_sursaut: -10.0,
            alea: Alea(graine | 1),
            visible: false,
            anime: false,
            cache_par_utilisateur: false,
            en_jeu: false,
            bulle: None,
            derniere_phrase: String::new(),
            police: None,
            glisser: None,
            partage,
            icone: notification::creer_icone(),
            msg_barre_des_taches: RegisterWindowMessageW(texte("TaskbarCreated").as_ptr()),
        };
        app.placer_au_demarrage();
        app.appliquer_visibilite();
        notification::ajouter(hwnd, app.icone);
        SetTimer(hwnd, MINUTERIE_ENREGISTRER, 5000, None);
        APP.with(|c| *c.borrow_mut() = Some(app));
        // L'écran choisi peut avoir une autre échelle que celui où la fenêtre est née.
        avec(|a| a.verifier_echelle());

        demarrer_mesures(hwnd as isize);

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            // Tab, Entrée et Échap dans la fenêtre Phrases.
            let phrases_ouverte = editeur::fenetre();
            if !phrases_ouverte.is_null() && IsDialogMessageW(phrases_ouverte, &msg) != 0 {
                continue;
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        APP.with(|c| c.borrow_mut().take());
    }
}

/// Prévient la fenêtre d'une nouvelle humeur (appelé depuis le thread de mesure).
pub fn signaler_humeur(hwnd: isize, h: Humeur) {
    // SAFETY : PostMessageW est sûr depuis n'importe quel thread ; un handle mort fait juste échouer l'appel.
    unsafe { PostMessageW(hwnd as HWND, WM_HUMEUR, h.rang(), 0) };
}
