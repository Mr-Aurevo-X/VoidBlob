// Copyright (c) 2026 Mr-Aurevo-X. All rights reserved.
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0

//! VoidBlob : un Tamagotchi pour PC, une petite boule lumineuse qui réagit à l'état réel de l'ordinateur.
//! 100 % local, lecture seule, aucune requête réseau.

#![cfg_attr(not(test), windows_subsystem = "windows")]

mod apparence;
mod bulle;
mod capteurs;
mod config;
mod couleur;
mod dessin;
mod eclairage;
mod editeur;
mod fenetre;
mod humeur;
mod mesure;
mod notification;
mod phrases;
mod position;
mod scene;
mod visibilite;

use std::sync::{Arc, Mutex};

use windows_sys::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::HiDpi::{SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2};

fn main() {
    // Un seul blob à la fois : un second lancement s'arrête tout de suite.
    let nom = notification::texte(r"Local\VoidBlob.UneSeuleInstance");
    // SAFETY : le verrou nommé vit jusqu'à la fin du processus ; on ne le ferme pas exprès.
    let _verrou = unsafe { CreateMutexW(std::ptr::null(), 0, nom.as_ptr()) };
    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        return;
    }
    // SAFETY : réglage du processus avant toute fenêtre.
    unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };

    let dossier = config::dossier();
    let seuils = config::charger_seuils(&dossier);
    phrases::installer(phrases::charger(&dossier));
    let partage: mesure::Partage = Arc::new(Mutex::new(mesure::Instantane::default()));
    let pour_mesures = partage.clone();
    fenetre::lancer(dossier, partage, move |hwnd| {
        mesure::demarrer(seuils, pour_mesures, move |h| fenetre::signaler_humeur(hwnd, h));
    });
}
