// Copyright (c) 2026 Mr-Aurevo-X. All rights reserved.
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0

//! Boucle de mesure : toutes les 5 s, dans un thread à part qui dort le reste du temps.

use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use crate::capteurs::Capteurs;
use crate::humeur::{est_nuit, evaluer, Humeur, Lissage, Mesure, Seuils};

pub const PERIODE: Duration = Duration::from_secs(5);

/// Une inactivité au moins aussi longue compte comme une pause : la session repart de zéro.
pub const PAUSE_S: u64 = 5 * 60;

/// Dernier état connu, lu au clic pour la bulle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Instantane {
    pub humeur: Humeur,
    pub cpu: Option<f32>,
    pub ram: Option<f32>,
    pub disque: Option<f32>,
    pub inactif_s: Option<u64>,
    /// Dans la plage de nuit de `seuils.json`.
    pub nuit: bool,
    /// Temps passé devant le PC depuis la dernière pause, en secondes.
    pub session_s: Option<u64>,
}

impl Default for Instantane {
    fn default() -> Self {
        Self {
            humeur: Humeur::Content,
            cpu: None,
            ram: None,
            disque: None,
            inactif_s: None,
            nuit: false,
            session_s: None,
        }
    }
}

impl Instantane {
    /// Met à jour avec une mesure ; une valeur non mesurée garde la précédente.
    pub fn avec(self, humeur: Humeur, m: &Mesure) -> Self {
        Self {
            humeur,
            cpu: m.cpu_pct.or(self.cpu),
            ram: m.ram_pct.or(self.ram),
            disque: m.disque_pct.or(self.disque),
            inactif_s: m.inactif_s.or(self.inactif_s),
            ..self
        }
    }
}

pub type Partage = Arc<Mutex<Instantane>>;

/// Démarre la boucle dans un thread à part. `changement` est appelé (dans ce thread) à chaque
/// nouvelle humeur.
pub fn demarrer(seuils: Seuils, partage: Partage, changement: impl Fn(Humeur) + Send + 'static) {
    thread::Builder::new()
        .name("mesures".into())
        .stack_size(256 * 1024)
        .spawn(move || {
            let mut capteurs = Capteurs::new(seuils.jeux.clone());
            let mut lissage = Lissage::default();
            let mut humeur = Humeur::Content;
            let mut precedent = Instant::now();
            let mut premier = true;
            let mut debut_session: Option<Instant> = None;
            loop {
                // Après une mise en veille du PC, on ne compte pas les heures passées comme une durée d'alerte.
                let ecoule = precedent.elapsed().as_secs();
                let dt = if premier { 0 } else { ecoule.min(3 * PERIODE.as_secs()) };
                precedent = Instant::now();

                let m = if humeur == Humeur::VeilleJeu { capteurs.mesurer_en_jeu() } else { capteurs.mesurer() };
                let (l, nouvelle) = evaluer(lissage, &m, dt, &seuils);
                lissage = l;
                // Une mise en veille, ou une inactivité assez longue, est une pause.
                let pause = ecoule > 3 * PERIODE.as_secs() || m.inactif_s.is_some_and(|s| s >= PAUSE_S);
                if pause {
                    debut_session = None;
                } else if m.inactif_s.is_some() {
                    debut_session.get_or_insert_with(Instant::now);
                }
                let nuit = est_nuit(m.heure, seuils.nuit_debut_h, seuils.nuit_fin_h);
                let session_s = debut_session.map(|d| d.elapsed().as_secs());
                if let Ok(mut i) = partage.lock() {
                    *i = Instantane { nuit, session_s, ..i.avec(nouvelle, &m) };
                }
                if nouvelle != humeur || premier {
                    humeur = nouvelle;
                    changement(humeur);
                }
                premier = false;
                thread::sleep(PERIODE);
            }
        })
        .expect("impossible de lancer le thread de mesure");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn une_mesure_absente_garde_le_dernier_chiffre() {
        let i = Instantane::default().avec(
            Humeur::Content,
            &Mesure { cpu_pct: Some(12.0), ram_pct: Some(40.0), ..Mesure::default() },
        );
        let j = i.avec(Humeur::VeilleJeu, &Mesure { plein_ecran: true, ..Mesure::default() });
        assert_eq!(j.cpu, Some(12.0));
        assert_eq!(j.ram, Some(40.0));
        assert_eq!(j.humeur, Humeur::VeilleJeu);
    }
}
