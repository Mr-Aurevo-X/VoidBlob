//! La fenêtre du blob : placement, taille, position retenue et agrandissement pour la bulle.
//!
//! Les zones transparentes de la fenêtre ne laissent pas passer les clics : elle reste donc
//! serrée autour du blob et ne s'agrandit que le temps d'afficher la bulle.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use serde::Serialize;
use tauri::{AppHandle, Emitter, LogicalSize, Manager, PhysicalPosition, State, WebviewWindow};

use crate::config::{self, EtatFenetre, Taille};
use crate::position::{self, Rect};

/// Taille de la zone de la bulle, en pixels logiques.
const LARGEUR_BULLE: f64 = 250.0;
const HAUTEUR_BULLE: f64 = 84.0;

pub struct Fenetre {
    pub dossier: PathBuf,
    pub etat: Mutex<EtatFenetre>,
    pub modifie: AtomicBool,
    /// Rectangle du blob seul pendant que la bulle est ouverte.
    pub bulle: Mutex<Option<Rect>>,
}

impl Fenetre {
    pub fn new(dossier: PathBuf) -> Self {
        let etat = config::charger_etat(&dossier);
        Self { dossier, etat: Mutex::new(etat), modifie: AtomicBool::new(false), bulle: Mutex::new(None) }
    }

    pub fn taille(&self) -> Taille {
        self.etat.lock().map(|e| e.taille).unwrap_or_default()
    }
}

/// Disposition renvoyée à l'interface, en pixels logiques.
#[derive(Serialize, Clone, Copy, Debug)]
pub struct DispositionBulle {
    pub dx: f64,
    pub dy: f64,
    pub cote: f64,
    pub en_bas: bool,
}

fn rect_de(f: &WebviewWindow) -> tauri::Result<Rect> {
    let p = f.outer_position()?;
    let s = f.outer_size()?;
    Ok(Rect { x: p.x, y: p.y, w: s.width as i32, h: s.height as i32 })
}

fn zone_de(f: &WebviewWindow) -> Option<Rect> {
    let m = f.current_monitor().ok().flatten().or_else(|| f.primary_monitor().ok().flatten())?;
    let z = m.work_area();
    Some(Rect { x: z.position.x, y: z.position.y, w: z.size.width as i32, h: z.size.height as i32 })
}

/// Déplace et redimensionne en un seul appel, pour éviter un saut visible entre les deux.
#[cfg(windows)]
fn poser(f: &WebviewWindow, r: Rect) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{SetWindowPos, SWP_NOACTIVATE, SWP_NOZORDER};
    if let Ok(hwnd) = f.hwnd() {
        // SAFETY : `hwnd` est la fenêtre vivante de l'app ; aucun pointeur n'est conservé.
        unsafe { SetWindowPos(hwnd.0 as _, std::ptr::null_mut(), r.x, r.y, r.w, r.h, SWP_NOZORDER | SWP_NOACTIVATE) };
    }
}

#[cfg(not(windows))]
fn poser(f: &WebviewWindow, r: Rect) {
    let _ = f.set_size(tauri::PhysicalSize::new(r.w as u32, r.h as u32));
    let _ = f.set_position(PhysicalPosition::new(r.x, r.y));
}

/// Taille et position au lancement : celles retenues si l'écran existe encore, sinon le coin bas droit.
pub fn placer_au_demarrage(f: &WebviewWindow, etat: &Fenetre) -> tauri::Result<()> {
    let (taille, retenue) = etat.etat.lock().map(|e| (e.taille, e.position)).unwrap_or_default();
    f.set_size(LogicalSize::new(taille.cote(), taille.cote()))?;
    let cote = f.outer_size()?.width as i32;
    let zones: Vec<Rect> = f
        .available_monitors()?
        .iter()
        .map(|m| {
            let z = m.work_area();
            Rect { x: z.position.x, y: z.position.y, w: z.size.width as i32, h: z.size.height as i32 }
        })
        .collect();
    let pos = match retenue {
        Some(p) if position::position_valide(p, cote, &zones) => p,
        _ => match f.primary_monitor()? {
            Some(ecran) => {
                let z = ecran.work_area();
                position::coin_bas_droite(
                    (z.position.x, z.position.y),
                    (z.size.width, z.size.height),
                    (cote as u32, cote as u32),
                    (16.0 * ecran.scale_factor()) as i32,
                )
            }
            None => (0, 0),
        },
    };
    f.set_position(PhysicalPosition::new(pos.0, pos.1))
}

/// La fenêtre a bougé (glisser) : on retient la position, sauf pendant la bulle.
pub fn deplacee(etat: &Fenetre, x: i32, y: i32) {
    if etat.bulle.lock().map(|b| b.is_some()).unwrap_or(true) {
        return;
    }
    if let Ok(mut e) = etat.etat.lock() {
        if e.position != Some((x, y)) {
            e.position = Some((x, y));
            etat.modifie.store(true, Ordering::Relaxed);
        }
    }
}

/// Écrit `fenetre.json` si quelque chose a changé (appelé toutes les 5 s et à la fermeture).
pub fn enregistrer_si_modifie(app: &AppHandle) {
    let Some(etat) = app.try_state::<Fenetre>() else { return };
    if etat.modifie.swap(false, Ordering::Relaxed) {
        if let Ok(e) = etat.etat.lock() {
            config::enregistrer_etat(&etat.dossier, &e);
        }
    }
}

#[tauri::command]
pub fn ouvrir_bulle(fenetre: WebviewWindow, etat: State<'_, Fenetre>) -> Result<DispositionBulle, String> {
    let echelle = fenetre.scale_factor().map_err(|e| e.to_string())?;
    let mut bulle = etat.bulle.lock().map_err(|e| e.to_string())?;
    let blob = match *bulle {
        Some(b) => b,
        None => rect_de(&fenetre).map_err(|e| e.to_string())?,
    };
    let zone = zone_de(&fenetre).unwrap_or(blob);
    let (r, en_bas) =
        position::rect_avec_bulle(blob, zone, (LARGEUR_BULLE * echelle) as i32, (HAUTEUR_BULLE * echelle) as i32);
    *bulle = Some(blob);
    drop(bulle);
    poser(&fenetre, r);
    Ok(DispositionBulle {
        dx: f64::from(blob.x - r.x) / echelle,
        dy: f64::from(blob.y - r.y) / echelle,
        cote: f64::from(blob.w) / echelle,
        en_bas,
    })
}

#[tauri::command]
pub fn fermer_bulle(fenetre: WebviewWindow, etat: State<'_, Fenetre>) {
    let blob = etat.bulle.lock().ok().and_then(|mut b| b.take());
    if let Some(blob) = blob {
        poser(&fenetre, blob);
    }
}

/// Change la taille du blob en gardant son coin bas droit en place.
pub fn changer_taille(app: &AppHandle, taille: Taille) {
    let (Some(f), Some(etat)) = (app.get_webview_window("main"), app.try_state::<Fenetre>()) else { return };
    // Une bulle ouverte est refermée d'abord.
    let blob = etat.bulle.lock().ok().and_then(|mut b| b.take());
    if blob.is_some() {
        let _ = app.emit("bulle_fermee", ());
    }
    let Some(actuel) = blob.or_else(|| rect_de(&f).ok()) else { return };
    let echelle = f.scale_factor().unwrap_or(1.0);
    let cote = (taille.cote() * echelle).round() as i32;
    let (x, y) = position::garder_coin_bas_droite((actuel.x, actuel.y), actuel.w, cote);
    poser(&f, Rect { x, y, w: cote, h: cote });
    if let Ok(mut e) = etat.etat.lock() {
        e.taille = taille;
        e.position = Some((x, y));
    }
    etat.modifie.store(true, Ordering::Relaxed);
}
