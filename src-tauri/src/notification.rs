//! Icône dans la zone de notification : afficher / cacher, taille, quitter.

use std::sync::atomic::Ordering;

use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Wry};

use crate::config::Taille;
use crate::fenetre;
use crate::visibilite::{self, Visibilite};

struct Entrees {
    afficher: MenuItem<Wry>,
    tailles: [(Taille, CheckMenuItem<Wry>); 3],
}

pub fn installer(app: &AppHandle, taille: Taille) -> tauri::Result<()> {
    let afficher = MenuItem::with_id(app, "afficher", "Cacher le blob", true, None::<&str>)?;
    let case = |id: &str, texte: &str, t: Taille| CheckMenuItem::with_id(app, id, texte, true, t == taille, None::<&str>);
    let petit = case("taille_petit", "Petit", Taille::Petit)?;
    let moyen = case("taille_moyen", "Moyen", Taille::Moyen)?;
    let grand = case("taille_grand", "Grand", Taille::Grand)?;
    let sous_menu = Submenu::with_items(app, "Taille", true, &[&petit, &moyen, &grand])?;
    let quitter = MenuItem::with_id(app, "quitter", "Quitter", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&afficher, &sous_menu, &PredefinedMenuItem::separator(app)?, &quitter])?;

    let mut constructeur = TrayIconBuilder::with_id("voidblob")
        .tooltip("VoidBlob")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, ev| match ev.id().as_ref() {
            "afficher" => basculer(app),
            "taille_petit" => choisir_taille(app, Taille::Petit),
            "taille_moyen" => choisir_taille(app, Taille::Moyen),
            "taille_grand" => choisir_taille(app, Taille::Grand),
            "quitter" => {
                fenetre::enregistrer_si_modifie(app);
                app.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|icone, ev| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = ev {
                basculer(icone.app_handle());
            }
        });
    if let Some(icone) = app.default_window_icon() {
        constructeur = constructeur.icon(icone.clone());
    }
    constructeur.build(app)?;
    app.manage(Entrees { afficher, tailles: [(Taille::Petit, petit), (Taille::Moyen, moyen), (Taille::Grand, grand)] });
    Ok(())
}

/// Clic gauche sur l'icône ou « Afficher / Cacher » dans le menu.
fn basculer(app: &AppHandle) {
    let Some(v) = app.try_state::<Visibilite>() else { return };
    let cache = !v.cache_par_utilisateur.load(Ordering::Relaxed);
    v.cache_par_utilisateur.store(cache, Ordering::Relaxed);
    if let Some(e) = app.try_state::<Entrees>() {
        let _ = e.afficher.set_text(if cache { "Afficher le blob" } else { "Cacher le blob" });
    }
    visibilite::appliquer(app);
}

fn choisir_taille(app: &AppHandle, taille: Taille) {
    if let Some(e) = app.try_state::<Entrees>() {
        for (t, case) in &e.tailles {
            let _ = case.set_checked(*t == taille);
        }
    }
    fenetre::changer_taille(app, taille);
}
