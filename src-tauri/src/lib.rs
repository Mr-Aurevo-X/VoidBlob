mod capteurs;
mod config;
mod humeur;
mod mesure;
mod position;

use tauri::{AppHandle, Manager, PhysicalPosition, State};

use humeur::Humeur;
use mesure::{EtatPartage, Instantane};

#[tauri::command]
fn etat_actuel(etat: State<'_, EtatPartage>) -> Instantane {
    etat.instantane.lock().map(|i| *i).unwrap_or_default()
}

fn humeur_changee(_app: &AppHandle, _ancienne: Humeur, _nouvelle: Humeur) {}

pub fn run() {
    tauri::Builder::default()
        .manage(EtatPartage::default())
        .invoke_handler(tauri::generate_handler![etat_actuel])
        .setup(|app| {
            let fenetre = app
                .get_webview_window("main")
                .expect("la fenêtre principale est déclarée dans tauri.conf.json");
            if let Some(ecran) = fenetre.primary_monitor()? {
                let zone = ecran.work_area();
                let taille = fenetre.outer_size()?;
                let (x, y) = position::coin_bas_droite(
                    (zone.position.x, zone.position.y),
                    (zone.size.width, zone.size.height),
                    (taille.width, taille.height),
                    (16.0 * ecran.scale_factor()) as i32,
                );
                fenetre.set_position(PhysicalPosition::new(x, y))?;
            }
            fenetre.show()?;

            let dossier = app.path().app_config_dir()?;
            let seuils = config::charger_seuils(&dossier);
            mesure::demarrer(app.handle().clone(), seuils, humeur_changee);
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("erreur au lancement de VoidBlob");
}
