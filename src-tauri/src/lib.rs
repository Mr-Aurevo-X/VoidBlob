mod capteurs;
mod config;
mod fenetre;
mod humeur;
mod mesure;
mod notification;
mod position;
mod visibilite;

use std::sync::atomic::Ordering;

use tauri::{AppHandle, Manager, RunEvent, State, WindowEvent};

use fenetre::Fenetre;
use humeur::Humeur;
use mesure::{EtatPartage, Instantane};
use visibilite::Visibilite;

#[tauri::command]
fn etat_actuel(etat: State<'_, EtatPartage>) -> Instantane {
    etat.instantane.lock().map(|i| *i).unwrap_or_default()
}

/// Appelé dans le thread de mesure quand l'humeur change.
fn humeur_changee(app: &AppHandle, ancienne: Humeur, nouvelle: Humeur) {
    let en_jeu = nouvelle == Humeur::VeilleJeu;
    if en_jeu == (ancienne == Humeur::VeilleJeu) {
        return;
    }
    if let Some(v) = app.try_state::<Visibilite>() {
        v.en_jeu.store(en_jeu, Ordering::Relaxed);
    }
    if en_jeu {
        // On laisse le blob s'endormir en fondu avant de cacher la fenêtre.
        std::thread::sleep(std::time::Duration::from_millis(900));
    }
    visibilite::appliquer(app);
}

pub fn run() {
    let app = tauri::Builder::default()
        .manage(EtatPartage::default())
        .manage(Visibilite::default())
        .invoke_handler(tauri::generate_handler![etat_actuel, fenetre::ouvrir_bulle, fenetre::fermer_bulle])
        .setup(|app| {
            let dossier = app.path().app_config_dir()?;
            let seuils = config::charger_seuils(&dossier);
            let etat_fenetre = Fenetre::new(dossier);
            let taille = etat_fenetre.taille();

            let f = app.get_webview_window("main").expect("la fenêtre principale est déclarée dans tauri.conf.json");
            fenetre::placer_au_demarrage(&f, &etat_fenetre)?;
            app.manage(etat_fenetre);
            f.show()?;

            notification::installer(app.handle(), taille)?;
            mesure::demarrer(app.handle().clone(), seuils, humeur_changee, fenetre::enregistrer_si_modifie);
            Ok(())
        })
        .on_window_event(|f, ev| {
            if let WindowEvent::Moved(p) = ev {
                if let Some(etat) = f.try_state::<Fenetre>() {
                    fenetre::deplacee(&etat, p.x, p.y);
                }
            }
        })
        .build(tauri::generate_context!())
        .expect("erreur au lancement de VoidBlob");

    app.run(|app, ev| {
        if let RunEvent::Exit = ev {
            fenetre::enregistrer_si_modifie(app);
        }
    });
}
