mod position;

use tauri::{Manager, PhysicalPosition};

pub fn run() {
    tauri::Builder::default()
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
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("erreur au lancement de VoidBlob");
}
