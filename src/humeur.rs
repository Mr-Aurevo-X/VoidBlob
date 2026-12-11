// Copyright (c) 2026 Mr-Aurevo-X. All rights reserved.
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0

//! Calcul de l'humeur : fonction pure, sans aucune lecture du système.
//!
//! Chaque alerte (CPU, RAM, disque, plein écran) passe par un [`Declencheur`] :
//! elle ne s'allume qu'après avoir dépassé son seuil pendant une durée donnée,
//! et ne s'éteint qu'après être retombée sous le seuil (moins une marge) pendant
//! une autre durée. Le blob ne change donc pas d'humeur à chaque mesure.

use serde::{Deserialize, Serialize};

#[derive(Serialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum Humeur {
    Content,
    Gonfle,
    Essouffle,
    Affame,
    Ennuye,
    Endormi,
    VeilleJeu,
}

impl Humeur {
    pub const TOUTES: [Humeur; 7] = [
        Humeur::Content,
        Humeur::Gonfle,
        Humeur::Essouffle,
        Humeur::Affame,
        Humeur::Ennuye,
        Humeur::Endormi,
        Humeur::VeilleJeu,
    ];

    /// Rang dans [`Humeur::TOUTES`], pour passer l'humeur dans un message Windows.
    pub fn rang(self) -> usize {
        Humeur::TOUTES.iter().position(|h| *h == self).unwrap_or(0)
    }

    pub fn depuis_rang(i: usize) -> Humeur {
        Humeur::TOUTES.get(i).copied().unwrap_or(Humeur::Content)
    }
}

/// Seuils réglables, lus depuis `seuils.json`. Un champ absent prend sa valeur par défaut.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Seuils {
    pub ram_pct: f32,
    pub ram_duree_s: u64,
    pub cpu_pct: f32,
    pub cpu_duree_s: u64,
    pub disque_pct: f32,
    pub disque_duree_s: u64,
    pub ennui_inactif_s: u64,
    pub sommeil_inactif_s: u64,
    pub nuit_debut_h: u8,
    pub nuit_fin_h: u8,
    /// Durée pendant laquelle une alerte doit être retombée avant de s'éteindre.
    pub retombee_s: u64,
    /// Marge sous le seuil pour considérer qu'une alerte est retombée.
    pub hysteresis_pct: f32,
    /// Délai avant de sortir de la veille de jeu (évite les réveils sur un Alt+Tab).
    pub sortie_jeu_s: u64,
    /// Processus de jeux (nom du fichier, `.exe` facultatif, sans tenir compte des majuscules).
    /// Au premier plan, ils mettent le blob en veille de jeu même hors plein écran
    /// (jeux en « fenêtré sans bordure »).
    pub jeux: Vec<String>,
}

/// Jeux souvent lancés en « fenêtré sans bordure », que Windows ne signale pas comme plein écran.
pub const JEUX_DEFAUT: [&str; 12] = [
    "VALORANT-Win64-Shipping.exe",
    "FortniteClient-Win64-Shipping.exe",
    "League of Legends.exe",
    "cs2.exe",
    "dota2.exe",
    "r5apex.exe",
    "Overwatch.exe",
    "RocketLeague.exe",
    "GTA5.exe",
    "eldenring.exe",
    "Minecraft.Windows.exe",
    "RobloxPlayerBeta.exe",
];

/// Vrai si `exe` (nom de fichier d'un processus) figure dans la liste de jeux.
pub fn est_un_jeu(exe: &str, jeux: &[String]) -> bool {
    let sans_ext = |n: &str| {
        let n = n.trim();
        let bas = n.to_lowercase();
        match bas.strip_suffix(".exe") {
            Some(b) => b.to_string(),
            None => bas,
        }
    };
    let exe = sans_ext(exe);
    !exe.is_empty() && jeux.iter().any(|j| sans_ext(j) == exe)
}

impl Default for Seuils {
    fn default() -> Self {
        Self {
            ram_pct: 85.0,
            ram_duree_s: 60,
            cpu_pct: 85.0,
            cpu_duree_s: 60,
            disque_pct: 90.0,
            disque_duree_s: 0,
            ennui_inactif_s: 300,
            sommeil_inactif_s: 1200,
            nuit_debut_h: 0,
            nuit_fin_h: 6,
            retombee_s: 30,
            hysteresis_pct: 5.0,
            sortie_jeu_s: 10,
            jeux: JEUX_DEFAUT.iter().map(|j| j.to_string()).collect(),
        }
    }
}

/// Une mesure. `None` = non mesuré cette fois (en veille de jeu, on mesure le moins possible) :
/// l'alerte correspondante garde alors son état.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mesure {
    pub cpu_pct: Option<f32>,
    pub ram_pct: Option<f32>,
    pub disque_pct: Option<f32>,
    pub inactif_s: Option<u64>,
    /// Plein écran signalé par Windows, ou jeu de la liste au premier plan.
    pub plein_ecran: bool,
    /// Heure locale, de 0 à 23.
    pub heure: u8,
}

/// Alerte lissée : il faut que la condition dure pour qu'elle change d'état.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Declencheur {
    pub actif: bool,
    /// Depuis combien de secondes la condition contraire à `actif` tient.
    pub depuis_s: u64,
}

impl Declencheur {
    /// `haut` : la condition d'allumage est remplie ; `bas` : celle d'extinction.
    pub fn suivant(self, haut: bool, bas: bool, dt_s: u64, duree_on: u64, duree_off: u64) -> Self {
        let (bascule, duree) = if self.actif { (bas, duree_off) } else { (haut, duree_on) };
        if !bascule {
            return Self { actif: self.actif, depuis_s: 0 };
        }
        let depuis = self.depuis_s + dt_s;
        if depuis >= duree {
            Self { actif: !self.actif, depuis_s: 0 }
        } else {
            Self { actif: self.actif, depuis_s: depuis }
        }
    }

    fn avec_valeur(self, valeur: Option<f32>, seuil: f32, s: &Seuils, dt_s: u64, duree_on: u64) -> Self {
        match valeur {
            None => self,
            Some(v) => self.suivant(v >= seuil, v < seuil - s.hysteresis_pct, dt_s, duree_on, s.retombee_s),
        }
    }
}

/// Mémoire du lissage, transmise d'une mesure à la suivante.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Lissage {
    pub cpu: Declencheur,
    pub ram: Declencheur,
    pub disque: Declencheur,
    pub jeu: Declencheur,
}

/// Vrai si `heure` est dans la plage de nuit [debut, fin[, qui peut passer minuit.
pub fn est_nuit(heure: u8, debut: u8, fin: u8) -> bool {
    if debut == fin {
        false
    } else if debut < fin {
        heure >= debut && heure < fin
    } else {
        heure >= debut || heure < fin
    }
}

/// Calcule la nouvelle humeur à partir de l'ancien lissage, d'une mesure et du temps écoulé.
///
/// Priorités, de la plus forte à la plus faible : veille de jeu, essoufflé (CPU),
/// gonflé (RAM), affamé (disque), endormi, ennuyé, content.
pub fn evaluer(l: Lissage, m: &Mesure, dt_s: u64, s: &Seuils) -> (Lissage, Humeur) {
    let suivant = Lissage {
        // Le plein écran s'allume tout de suite (aucune image perdue en jeu) et s'éteint après un délai.
        jeu: l.jeu.suivant(m.plein_ecran, !m.plein_ecran, dt_s, 0, s.sortie_jeu_s),
        cpu: l.cpu.avec_valeur(m.cpu_pct, s.cpu_pct, s, dt_s, s.cpu_duree_s),
        ram: l.ram.avec_valeur(m.ram_pct, s.ram_pct, s, dt_s, s.ram_duree_s),
        disque: l.disque.avec_valeur(m.disque_pct, s.disque_pct, s, dt_s, s.disque_duree_s),
    };

    let inactif = m.inactif_s.unwrap_or(0);
    let humeur = if suivant.jeu.actif {
        Humeur::VeilleJeu
    } else if suivant.cpu.actif {
        Humeur::Essouffle
    } else if suivant.ram.actif {
        Humeur::Gonfle
    } else if suivant.disque.actif {
        Humeur::Affame
    } else if inactif >= s.sommeil_inactif_s || est_nuit(m.heure, s.nuit_debut_h, s.nuit_fin_h) {
        Humeur::Endormi
    } else if inactif >= s.ennui_inactif_s {
        Humeur::Ennuye
    } else {
        Humeur::Content
    };
    (suivant, humeur)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAS: u64 = 5;

    fn calme() -> Mesure {
        Mesure {
            cpu_pct: Some(10.0),
            ram_pct: Some(40.0),
            disque_pct: Some(50.0),
            inactif_s: Some(0),
            plein_ecran: false,
            heure: 14,
        }
    }

    /// Répète la même mesure `n` fois toutes les 5 s et renvoie la dernière humeur.
    fn repeter(l: &mut Lissage, m: Mesure, n: usize, s: &Seuils) -> Humeur {
        let mut h = Humeur::Content;
        for _ in 0..n {
            let (nl, nh) = evaluer(*l, &m, PAS, s);
            *l = nl;
            h = nh;
        }
        h
    }

    #[test]
    fn tout_va_bien() {
        let (_, h) = evaluer(Lissage::default(), &calme(), PAS, &Seuils::default());
        assert_eq!(h, Humeur::Content);
    }

    #[test]
    fn le_cpu_doit_rester_haut_une_minute() {
        let s = Seuils::default();
        let mut l = Lissage::default();
        let chaud = Mesure { cpu_pct: Some(95.0), ..calme() };
        assert_eq!(repeter(&mut l, chaud, 11, &s), Humeur::Content, "55 s, pas encore");
        assert_eq!(repeter(&mut l, chaud, 1, &s), Humeur::Essouffle, "60 s, ça y est");
    }

    #[test]
    fn un_pic_isole_ne_change_rien() {
        let s = Seuils::default();
        let mut l = Lissage::default();
        let chaud = Mesure { cpu_pct: Some(99.0), ..calme() };
        for _ in 0..10 {
            repeter(&mut l, chaud, 6, &s);
            assert_eq!(repeter(&mut l, calme(), 1, &s), Humeur::Content);
        }
    }

    #[test]
    fn l_alerte_retombe_apres_le_delai_et_sous_l_hysteresis() {
        let s = Seuils::default();
        let mut l = Lissage::default();
        repeter(&mut l, Mesure { ram_pct: Some(92.0), ..calme() }, 12, &s);
        assert!(l.ram.actif);
        // Juste sous le seuil mais dans la marge : reste gonflé.
        assert_eq!(repeter(&mut l, Mesure { ram_pct: Some(83.0), ..calme() }, 20, &s), Humeur::Gonfle);
        // Nettement sous le seuil : 25 s pas encore, 30 s c'est fini.
        let bas = Mesure { ram_pct: Some(60.0), ..calme() };
        assert_eq!(repeter(&mut l, bas, 5, &s), Humeur::Gonfle);
        assert_eq!(repeter(&mut l, bas, 1, &s), Humeur::Content);
    }

    #[test]
    fn le_disque_plein_donne_faim_tout_de_suite() {
        let (_, h) =
            evaluer(Lissage::default(), &Mesure { disque_pct: Some(93.0), ..calme() }, PAS, &Seuils::default());
        assert_eq!(h, Humeur::Affame);
    }

    #[test]
    fn inactivite_ennui_puis_sommeil() {
        let s = Seuils::default();
        let h = |i| evaluer(Lissage::default(), &Mesure { inactif_s: Some(i), ..calme() }, PAS, &s).1;
        assert_eq!(h(299), Humeur::Content);
        assert_eq!(h(300), Humeur::Ennuye);
        assert_eq!(h(1199), Humeur::Ennuye);
        assert_eq!(h(1200), Humeur::Endormi);
    }

    #[test]
    fn la_nuit_il_dort() {
        let s = Seuils::default();
        let h = |heure| evaluer(Lissage::default(), &Mesure { heure, ..calme() }, PAS, &s).1;
        assert_eq!(h(0), Humeur::Endormi);
        assert_eq!(h(5), Humeur::Endormi);
        assert_eq!(h(6), Humeur::Content);
        assert_eq!(h(23), Humeur::Content);
    }

    #[test]
    fn plage_de_nuit_qui_passe_minuit() {
        assert!(est_nuit(23, 22, 7));
        assert!(est_nuit(3, 22, 7));
        assert!(!est_nuit(12, 22, 7));
        assert!(!est_nuit(3, 4, 4), "plage vide");
    }

    #[test]
    fn priorites_entre_humeurs() {
        let s = Seuils::default();
        let mut l = Lissage::default();
        let tout = Mesure {
            cpu_pct: Some(99.0),
            ram_pct: Some(99.0),
            disque_pct: Some(99.0),
            inactif_s: Some(5000),
            plein_ecran: false,
            heure: 3,
        };
        assert_eq!(repeter(&mut l, tout, 1, &s), Humeur::Affame, "disque immédiat, CPU et RAM pas encore");
        assert_eq!(repeter(&mut l, tout, 11, &s), Humeur::Essouffle, "le CPU passe avant la RAM");
        assert_eq!(repeter(&mut l, Mesure { cpu_pct: Some(5.0), ..tout }, 6, &s), Humeur::Gonfle);
        assert_eq!(repeter(&mut l, Mesure { cpu_pct: Some(5.0), ram_pct: Some(5.0), ..tout }, 6, &s), Humeur::Affame);
        let reste = Mesure { cpu_pct: Some(5.0), ram_pct: Some(5.0), disque_pct: Some(5.0), ..tout };
        assert_eq!(repeter(&mut l, reste, 6, &s), Humeur::Endormi, "les alertes passent avant le sommeil");
    }

    #[test]
    fn la_liste_de_jeux_ignore_majuscules_et_extension() {
        let jeux = vec!["cs2.exe".to_string(), "Mon Jeu".to_string()];
        assert!(est_un_jeu("CS2.EXE", &jeux));
        assert!(est_un_jeu("cs2", &jeux));
        assert!(est_un_jeu("mon jeu.exe", &jeux));
        assert!(!est_un_jeu("cs2go.exe", &jeux));
        assert!(!est_un_jeu("", &jeux));
        assert!(!est_un_jeu("explorer.exe", &[]));
    }

    #[test]
    fn les_jeux_par_defaut_sont_reconnus() {
        let s = Seuils::default();
        assert!(est_un_jeu("VALORANT-Win64-Shipping.exe", &s.jeux));
        assert!(!est_un_jeu("chrome.exe", &s.jeux));
    }

    #[test]
    fn le_plein_ecran_passe_avant_tout_et_tout_de_suite() {
        let s = Seuils::default();
        let mut l = Lissage::default();
        repeter(&mut l, Mesure { cpu_pct: Some(99.0), ..calme() }, 20, &s);
        let jeu = Mesure { cpu_pct: Some(99.0), plein_ecran: true, ..calme() };
        assert_eq!(repeter(&mut l, jeu, 1, &s), Humeur::VeilleJeu, "dès la première mesure");
    }

    #[test]
    fn la_veille_de_jeu_survit_a_un_alt_tab() {
        let s = Seuils::default();
        let mut l = Lissage::default();
        repeter(&mut l, Mesure { plein_ecran: true, ..calme() }, 3, &s);
        assert_eq!(repeter(&mut l, calme(), 1, &s), Humeur::VeilleJeu, "5 s hors du jeu : on reste en veille");
        assert_eq!(repeter(&mut l, Mesure { plein_ecran: true, ..calme() }, 1, &s), Humeur::VeilleJeu);
        assert_eq!(repeter(&mut l, calme(), 2, &s), Humeur::Content, "10 s hors du jeu : réveil");
    }

    #[test]
    fn une_mesure_absente_garde_l_etat_de_l_alerte() {
        let s = Seuils::default();
        let mut l = Lissage::default();
        repeter(&mut l, Mesure { ram_pct: Some(95.0), ..calme() }, 12, &s);
        let vide = Mesure { heure: 14, ..Mesure::default() };
        let (nl, h) = evaluer(l, &vide, PAS, &s);
        assert!(nl.ram.actif);
        assert_eq!(h, Humeur::Gonfle);
    }

    #[test]
    fn les_seuils_sont_lus_depuis_le_json_et_completes_par_defaut() {
        let s: Seuils = serde_json::from_str(r#"{ "cpu_pct": 70, "inconnu": 1 }"#).unwrap();
        assert_eq!(s.cpu_pct, 70.0);
        assert_eq!(s.ram_pct, 85.0);
        let fichier: Seuils = serde_json::from_str(include_str!("../seuils.json")).unwrap();
        assert_eq!(fichier, Seuils::default(), "seuils.json et les valeurs par défaut doivent concorder");
    }

    #[test]
    fn l_humeur_est_envoyee_en_snake_case() {
        assert_eq!(serde_json::to_string(&Humeur::VeilleJeu).unwrap(), "\"veille_jeu\"");
    }
}
