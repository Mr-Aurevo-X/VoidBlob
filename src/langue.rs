// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mr-Aurevo-X

//! Langue de l'interface : français ou anglais.
//!
//! Au démarrage, VoidBlob suit la langue commune des apps Mr-Aurevo-X, rangée dans
//! `%LOCALAPPDATA%\Mr-Aurevo-X\user-settings.json` (clé `language`), puis son propre choix,
//! puis la langue de Windows. Un choix fait dans le menu est écrit aux deux endroits.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU8, Ordering};

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Langue {
    Fr,
    En,
}

impl Langue {
    pub fn code(self) -> &'static str {
        match self {
            Langue::Fr => "fr",
            Langue::En => "en",
        }
    }

    pub fn depuis_code(code: &str) -> Option<Langue> {
        match code.trim().to_ascii_lowercase().as_str() {
            "fr" => Some(Langue::Fr),
            "en" => Some(Langue::En),
            _ => None,
        }
    }
}

static ACTUELLE: AtomicU8 = AtomicU8::new(0);

pub fn actuelle() -> Langue {
    if ACTUELLE.load(Ordering::Relaxed) == 1 {
        Langue::En
    } else {
        Langue::Fr
    }
}

pub fn definir(l: Langue) {
    ACTUELLE.store(if l == Langue::En { 1 } else { 0 }, Ordering::Relaxed);
}

/// Réglages partagés par toutes les apps Mr-Aurevo-X (le même fichier que Dashboard).
pub fn fichier_commun() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(|| {
        std::env::var_os("USERPROFILE").map(|p| PathBuf::from(p).join("AppData").join("Local")).unwrap_or_default()
    });
    base.join("Mr-Aurevo-X").join("user-settings.json")
}

/// Langue commune, si le fichier existe, se lit, et contient `fr` ou `en`.
pub fn lire_commune(chemin: &Path) -> Option<Langue> {
    let texte = fs::read_to_string(chemin).ok()?;
    let valeur: serde_json::Value = serde_json::from_str(texte.trim_start_matches('\u{feff}')).ok()?;
    Langue::depuis_code(valeur.get("language")?.as_str()?)
}

/// Écrit la langue commune sans toucher aux autres réglages du fichier. Un fichier illisible
/// n'est pas remplacé (il appartient aussi aux autres apps) : la fonction renvoie `false`.
pub fn ecrire_commune(chemin: &Path, l: Langue) -> bool {
    let mut reglages = match fs::read_to_string(chemin) {
        Ok(texte) => match serde_json::from_str::<serde_json::Value>(texte.trim_start_matches('\u{feff}')) {
            Ok(serde_json::Value::Object(m)) => m,
            _ => return false,
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => serde_json::Map::new(),
        Err(_) => return false,
    };
    reglages.insert("language".into(), serde_json::Value::String(l.code().into()));
    let Ok(texte) = serde_json::to_string_pretty(&reglages) else { return false };
    let Some(dossier) = chemin.parent() else { return false };
    // Fichier temporaire puis renommage : un arrêt brutal ne laisse jamais un fichier à moitié écrit.
    let provisoire = dossier.join(format!("user-settings.json.{}.tmp", std::process::id()));
    let ok = fs::create_dir_all(dossier)
        .and_then(|_| fs::write(&provisoire, texte + "\n"))
        .and_then(|_| fs::rename(&provisoire, chemin))
        .is_ok();
    if !ok {
        let _ = fs::remove_file(&provisoire);
    }
    ok
}

/// Langue d'affichage de Windows : français si c'en est une variante, anglais sinon.
pub fn de_windows() -> Langue {
    // SAFETY : simple lecture d'un réglage du système.
    let id = unsafe { windows_sys::Win32::Globalization::GetUserDefaultUILanguage() };
    // 0x0C = LANG_FRENCH, quel que soit le pays (France, Belgique, Canada, Suisse…).
    if id & 0x3ff == 0x0c {
        Langue::Fr
    } else {
        Langue::En
    }
}

/// Langue à utiliser au démarrage : la langue commune, puis celle choisie dans VoidBlob, puis celle de Windows.
pub fn au_demarrage(commune: Option<Langue>, propre: Option<Langue>) -> Langue {
    commune.or(propre).unwrap_or_else(de_windows)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dossier_test(nom: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("voidblob-langue-{nom}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn les_codes_sont_ceux_de_la_suite() {
        assert_eq!(Langue::depuis_code(" EN "), Some(Langue::En));
        assert_eq!(Langue::depuis_code("fr"), Some(Langue::Fr));
        assert_eq!(Langue::depuis_code("de"), None);
        assert_eq!(serde_json::to_string(&Langue::En).unwrap(), "\"en\"");
    }

    #[test]
    fn la_langue_commune_passe_avant_le_choix_propre() {
        assert_eq!(au_demarrage(Some(Langue::En), Some(Langue::Fr)), Langue::En);
        assert_eq!(au_demarrage(None, Some(Langue::Fr)), Langue::Fr);
    }

    #[test]
    fn ecrire_garde_les_autres_reglages() {
        let d = dossier_test("garde");
        let f = d.join("user-settings.json");
        assert_eq!(lire_commune(&f), None);
        fs::create_dir_all(&d).unwrap();
        fs::write(&f, "\u{feff}{\"checkGithubUpdates\": false, \"language\": \"fr\"}").unwrap();
        assert_eq!(lire_commune(&f), Some(Langue::Fr));
        assert!(ecrire_commune(&f, Langue::En));
        let v: serde_json::Value = serde_json::from_str(&fs::read_to_string(&f).unwrap()).unwrap();
        assert_eq!(v["language"], "en");
        assert_eq!(v["checkGithubUpdates"], false);
        assert_eq!(fs::read_dir(&d).unwrap().count(), 1, "pas de fichier temporaire oublié");
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn ecrire_cree_le_fichier_absent_mais_ne_remplace_pas_un_fichier_abime() {
        let d = dossier_test("abime");
        let f = d.join("user-settings.json");
        assert!(ecrire_commune(&f, Langue::Fr));
        assert_eq!(lire_commune(&f), Some(Langue::Fr));
        fs::write(&f, "{ pas du json").unwrap();
        assert!(!ecrire_commune(&f, Langue::En));
        assert_eq!(fs::read_to_string(&f).unwrap(), "{ pas du json");
        assert_eq!(lire_commune(&f), None);
        let _ = fs::remove_dir_all(d);
    }
}
