//! Qui décide si la fenêtre est visible : l'utilisateur (icône de notification) et la veille de jeu.

use std::sync::atomic::{AtomicBool, Ordering};

use tauri::{AppHandle, Emitter, Manager};

use crate::humeur::Humeur;

/// En veille de jeu, la fenêtre est cachée : une fenêtre « toujours au-dessus » posée sur
/// un jeu en plein écran peut lui faire perdre son mode d'affichage direct, donc des images.
pub fn visible_voulue(cache_par_utilisateur: bool, humeur: Humeur) -> bool {
    !cache_par_utilisateur && humeur != Humeur::VeilleJeu
}

#[derive(Default)]
pub struct Visibilite {
    pub cache_par_utilisateur: AtomicBool,
    pub en_jeu: AtomicBool,
}

/// Montre ou cache la fenêtre selon l'état courant, et prévient l'interface pour qu'elle
/// arrête ou reprenne l'animation.
pub fn appliquer(app: &AppHandle) {
    let Some(v) = app.try_state::<Visibilite>() else { return };
    let humeur = if v.en_jeu.load(Ordering::Relaxed) { Humeur::VeilleJeu } else { Humeur::Content };
    let voulue = visible_voulue(v.cache_par_utilisateur.load(Ordering::Relaxed), humeur);
    if let Some(f) = app.get_webview_window("main") {
        let _ = if voulue { f.show() } else { f.hide() };
    }
    let _ = app.emit("visible", voulue);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_fenetre_se_cache_en_jeu_ou_sur_demande() {
        assert!(visible_voulue(false, Humeur::Content));
        assert!(visible_voulue(false, Humeur::Endormi));
        assert!(!visible_voulue(false, Humeur::VeilleJeu));
        assert!(!visible_voulue(true, Humeur::Content));
        assert!(!visible_voulue(true, Humeur::VeilleJeu));
    }
}
