// Copyright (c) 2026 Mr-Aurevo-X. All rights reserved.
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0

//! Boucle de mesure : toutes les 5 s, dans un thread à part qui dort le reste du temps.

use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use crate::capteurs::Capteurs;
use crate::humeur::{evaluer, Humeur, Lissage, Mesure, Seuils};

pub const PERIODE: Duration = Duration::from_secs(5);

/// Dernier état connu, lu au clic pour la bulle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Instantane {
    pub humeur: Humeur,
    pub cpu: Option<f32>,
    pub ram: Option<f32>,
    pub disque: Option<f32>,
    pub inactif_s: Option<u64>,
}

impl Default for Instantane {
    fn default() -> Self {
        Self { humeur: Humeur::Content, cpu: None, ram: None, disque: None, inactif_s: None }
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
            loop {
                // Après une mise en veille du PC, on ne compte pas les heures passées comme une durée d'alerte.
                let dt = if premier { 0 } else { precedent.elapsed().as_secs().min(3 * PERIODE.as_secs()) };
                precedent = Instant::now();

                let m = if humeur == Humeur::VeilleJeu { capteurs.mesurer_en_jeu() } else { capteurs.mesurer() };
                let (l, nouvelle) = evaluer(lissage, &m, dt, &seuils);
                lissage = l;
                if let Ok(mut i) = partage.lock() {
                    *i = i.avec(nouvelle, &m);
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
