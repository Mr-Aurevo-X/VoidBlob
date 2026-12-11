// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mr-Aurevo-X

//! Fichiers locaux de VoidBlob, dans le dossier de configuration de l'app
//! (%APPDATA%\be.voidblob.desktop) : les seuils, l'état de la fenêtre et la langue choisie.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::humeur::Seuils;
use crate::langue::Langue;

/// Dossier des fichiers de l'utilisateur (le même que celui de la version Tauri, pour garder ses réglages).
pub fn dossier() -> PathBuf {
    let base = std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    base.join("be.voidblob.desktop")
}

pub const SEUILS_DEFAUT: &str = include_str!("../seuils.json");

/// Lit `seuils.json`, ou le crée avec les valeurs par défaut s'il n'existe pas.
/// En cas d'erreur de lecture, on garde les valeurs par défaut : le blob ne doit jamais planter pour ça.
pub fn charger_seuils(dossier: &Path) -> Seuils {
    let chemin = dossier.join("seuils.json");
    match fs::read_to_string(&chemin) {
        Ok(texte) => lire_seuils(&texte).unwrap_or_else(|e| {
            eprintln!("seuils.json illisible ({e}), valeurs par défaut utilisées");
            Seuils::default()
        }),
        Err(_) => {
            let _ = fs::create_dir_all(dossier).and_then(|_| fs::write(&chemin, SEUILS_DEFAUT));
            Seuils::default()
        }
    }
}

/// Lit des seuils JSON, en tolérant la marque d'ordre d'octets (BOM) que certains éditeurs
/// Windows ajoutent en début de fichier.
pub fn lire_seuils(texte: &str) -> serde_json::Result<Seuils> {
    serde_json::from_str(texte.trim_start_matches('\u{feff}'))
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "snake_case")]
pub enum Taille {
    Petit,
    #[default]
    Moyen,
    Grand,
}

impl Taille {
    /// Côté de la fenêtre du blob, en pixels logiques.
    pub fn cote(self) -> f64 {
        match self {
            Taille::Petit => 112.0,
            Taille::Moyen => 160.0,
            Taille::Grand => 220.0,
        }
    }
}

/// Ce qui est retenu d'un lancement à l'autre.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug, Default)]
#[serde(default)]
pub struct EtatFenetre {
    /// Position physique du coin haut gauche du blob.
    pub position: Option<(i32, i32)>,
    pub taille: Taille,
    /// Langue choisie dans le menu de VoidBlob (la langue commune des apps passe avant).
    pub langue: Option<Langue>,
}

pub fn chemin_etat(dossier: &Path) -> PathBuf {
    dossier.join("fenetre.json")
}

pub fn charger_etat(dossier: &Path) -> EtatFenetre {
    fs::read_to_string(chemin_etat(dossier)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

pub fn enregistrer_etat(dossier: &Path, etat: &EtatFenetre) {
    if let Ok(texte) = serde_json::to_string_pretty(etat) {
        let _ = fs::create_dir_all(dossier).and_then(|_| fs::write(chemin_etat(dossier), texte));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_etat_absent_ou_abime_donne_les_valeurs_par_defaut() {
        let dossier = std::env::temp_dir().join("voidblob-test-inexistant-42");
        assert_eq!(charger_etat(&dossier), EtatFenetre::default());
        let e: EtatFenetre = serde_json::from_str(r#"{"taille":"grand"}"#).unwrap();
        assert_eq!(e.taille, Taille::Grand);
        assert_eq!(e.position, None);
        assert_eq!(e.langue, None);
    }

    #[test]
    fn le_modele_seuils_json_donne_les_valeurs_par_defaut() {
        assert_eq!(lire_seuils(SEUILS_DEFAUT).unwrap(), Seuils::default());
    }

    #[test]
    fn un_ancien_fichier_sans_jeux_garde_la_liste_par_defaut() {
        let s = lire_seuils(r#"{"cpu_pct": 70}"#).unwrap();
        assert_eq!(s.jeux, Seuils::default().jeux);
        let vide = lire_seuils(r#"{"jeux": []}"#).unwrap();
        assert!(vide.jeux.is_empty());
    }

    #[test]
    fn des_seuils_avec_bom_sont_lus() {
        let s = lire_seuils("\u{feff}{\"cpu_pct\": 50}").unwrap();
        assert_eq!(s.cpu_pct, 50.0);
    }

    #[test]
    fn aller_retour_de_l_etat() {
        let dossier = std::env::temp_dir().join(format!("voidblob-test-{}", std::process::id()));
        let e = EtatFenetre { position: Some((10, -20)), taille: Taille::Petit, langue: Some(Langue::En) };
        enregistrer_etat(&dossier, &e);
        assert_eq!(charger_etat(&dossier), e);
        let _ = fs::remove_dir_all(dossier);
    }
}
