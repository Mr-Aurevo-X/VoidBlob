// Copyright (c) 2026 Mr-Aurevo-X. All rights reserved.
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0

//! Ce que dit le blob quand on clique dessus : une phrase, avec le vrai chiffre.

use crate::humeur::Humeur;
use crate::mesure::Instantane;

/// Espace insécable, pour qu'un nombre ne soit jamais séparé de son unité.
const INS: char = '\u{a0}';

/// Pourcentage arrondi, avec l'espace insécable française.
pub fn pct(v: Option<f32>) -> String {
    match v {
        Some(v) if v.is_finite() => format!("{}{INS}%", v.round() as i64),
        _ => format!("?{INS}%"),
    }
}

/// Durée lisible : « 7 min », « 1 h 05 ».
pub fn duree(secondes: Option<u64>) -> String {
    let Some(s) = secondes else { return "un moment".into() };
    let min = s / 60;
    if min < 1 {
        "quelques secondes".into()
    } else if min < 60 {
        format!("{min}{INS}min")
    } else {
        format!("{}{INS}h{INS}{:02}", min / 60, min % 60)
    }
}

/// Nombre de variantes pour une humeur.
pub fn nombre_phrases(h: Humeur) -> usize {
    match h {
        Humeur::Endormi => 2,
        Humeur::VeilleJeu => 1,
        _ => 3,
    }
}

/// `alea` entre 0 et 1 choisit la variante ; `heure` (0 à 23) sert à l'humeur endormie.
pub fn texte_bulle(e: &Instantane, heure: u8, alea: f32) -> String {
    let n = nombre_phrases(e.humeur);
    let i = ((alea.max(0.0) * n as f32) as usize).min(n - 1);
    let (cpu, ram, disque, inactif) = (pct(e.cpu), pct(e.ram), pct(e.disque), duree(e.inactif_s));
    let nuit = heure < 6;
    match (e.humeur, i) {
        (Humeur::Content, 0) => format!("Tout roule ! CPU à {cpu}, RAM à {ram}."),
        (Humeur::Content, 1) => format!("Je me sens léger comme une bulle : RAM à {ram}."),
        (Humeur::Content, _) => format!("Rien à signaler, chef. Le CPU se promène à {cpu}."),
        (Humeur::Gonfle, 0) => format!("J'ai trop mangé : RAM à {ram}."),
        (Humeur::Gonfle, 1) => format!("Je vais éclater… la RAM est à {ram}."),
        (Humeur::Gonfle, _) => format!("Un onglet de moins, peut-être ? RAM à {ram}."),
        (Humeur::Essouffle, 0) => format!("Pfiou… CPU à {cpu}, je cours un marathon."),
        (Humeur::Essouffle, 1) => format!("Ça chauffe là-dedans : CPU à {cpu}."),
        (Humeur::Essouffle, _) => format!("Laisse-moi souffler, le CPU est à {cpu}."),
        (Humeur::Affame, 0) => format!("J'ai faim de place : disque à {disque}."),
        (Humeur::Affame, 1) => format!("Plus une miette d'espace, disque plein à {disque}."),
        (Humeur::Affame, _) => format!("Un petit ménage ? Le disque est à {disque}."),
        (Humeur::Ennuye, 0) => format!("Ça fait {inactif} que tu ne bouges plus… je compte les pixels."),
        (Humeur::Ennuye, 1) => format!("{inactif} sans toi. Je regarde le mur."),
        (Humeur::Ennuye, _) => format!("Bâiller, c'est un sport ? {inactif} d'entraînement."),
        (Humeur::Endormi, 0) if nuit => format!("Zzz… il est {heure}{INS}h, même les processeurs dorment."),
        (Humeur::Endormi, 0) => format!("Zzz… {inactif} de calme, je fais la sieste."),
        (Humeur::Endormi, _) if nuit => format!("Mmh ? {heure}{INS}h du matin… on se couche ?"),
        (Humeur::Endormi, _) => format!("Hein ? Je rêvais de RAM vide. {inactif} de sieste."),
        (Humeur::VeilleJeu, _) => "Chut, je dors pendant ton jeu.".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn etat(humeur: Humeur) -> Instantane {
        Instantane { humeur, cpu: Some(91.4), ram: Some(87.6), disque: Some(93.0), inactif_s: Some(420) }
    }

    #[test]
    fn pourcentages_et_durees_a_la_francaise() {
        assert_eq!(pct(Some(87.6)), "88\u{a0}%");
        assert_eq!(pct(None), "?\u{a0}%");
        assert_eq!(pct(Some(f32::NAN)), "?\u{a0}%");
        assert_eq!(duree(Some(30)), "quelques secondes");
        assert_eq!(duree(Some(420)), "7\u{a0}min");
        assert_eq!(duree(Some(3900)), "1\u{a0}h\u{a0}05");
        assert_eq!(duree(None), "un moment");
    }

    #[test]
    fn chaque_phrase_donne_le_vrai_chiffre() {
        for i in 0..3 {
            let a = i as f32 / 3.0 + 0.01;
            assert!(texte_bulle(&etat(Humeur::Gonfle), 14, a).contains("88\u{a0}%"));
            assert!(texte_bulle(&etat(Humeur::Essouffle), 14, a).contains("91\u{a0}%"));
            assert!(texte_bulle(&etat(Humeur::Affame), 14, a).contains("93\u{a0}%"));
            assert!(texte_bulle(&etat(Humeur::Ennuye), 14, a).contains("7\u{a0}min"));
        }
    }

    #[test]
    fn endormi_parle_de_la_nuit_seulement_la_nuit() {
        assert!(texte_bulle(&etat(Humeur::Endormi), 3, 0.0).contains("3\u{a0}h"));
        assert!(texte_bulle(&etat(Humeur::Endormi), 15, 0.0).contains("7\u{a0}min"));
    }

    #[test]
    fn toutes_les_variantes_existent_et_alea_est_borne() {
        for h in Humeur::TOUTES {
            let n = nombre_phrases(h);
            let mut vues = std::collections::HashSet::new();
            for i in 0..n {
                vues.insert(texte_bulle(&etat(h), 14, (i as f32 + 0.5) / n as f32));
            }
            assert_eq!(vues.len(), n, "{h:?}");
            assert!(!texte_bulle(&etat(h), 14, 1.0).is_empty());
            assert!(!texte_bulle(&etat(h), 14, -2.0).is_empty());
        }
    }
}
