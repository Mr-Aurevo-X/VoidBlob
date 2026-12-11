// Copyright (c) 2026 Mr-Aurevo-X. All rights reserved.
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0

//! Ce que dit le blob quand on clique dessus : une phrase, avec le vrai chiffre.

use crate::capteurs::Moment;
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

/// Heure exacte, à la française : « 3 h 12 ».
pub fn heure_txt(m: Moment) -> String {
    format!("{}{INS}h{INS}{:02}", m.heure, m.minute)
}

/// Au-delà, le blob propose une pause.
pub const SESSION_LONGUE_S: u64 = 2 * 3600;

/// Moment de la journée, pour choisir le ton.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Periode {
    Nuit,
    Matin,
    Midi,
    ApresMidi,
    Soir,
    Tard,
}

fn periode(m: Moment, nuit: bool) -> Periode {
    if nuit {
        return Periode::Nuit;
    }
    match m.heure {
        5..=10 => Periode::Matin,
        11..=13 => Periode::Midi,
        14..=17 => Periode::ApresMidi,
        18..=21 => Periode::Soir,
        _ => Periode::Tard,
    }
}

/// Nombre de variantes pour une humeur.
pub fn nombre_phrases(h: Humeur) -> usize {
    match h {
        Humeur::Content => 4,
        Humeur::Endormi => 2,
        Humeur::VeilleJeu => 1,
        _ => 3,
    }
}

/// Phrase liée à l'heure qu'il est vraiment, quand tout va bien.
fn phrase_du_moment(e: &Instantane, m: Moment, cpu: &str, ram: &str) -> String {
    let h = heure_txt(m);
    let jour = [
        "dimanche", "lundi", "mardi", "mercredi", "jeudi", "vendredi", "samedi",
    ][m.jour as usize % 7];
    match periode(m, e.nuit) {
        Periode::Matin if m.week_end() => {
            format!("Bon {jour} matin ! {h}, rien ne presse aujourd'hui.")
        }
        Periode::Matin => format!("Bonjour ! Il est {h}, CPU à {cpu}. On attaque la journée ?"),
        Periode::Midi => format!("{h}, l'heure de manger ! Moi je grignote {ram} de RAM."),
        Periode::ApresMidi if m.jour == 5 => {
            format!("{h}, vendredi après-midi : le week-end approche !")
        }
        Periode::ApresMidi => format!("{h}, l'après-midi file. CPU tranquille à {cpu}."),
        Periode::Soir => format!("Déjà {h}. Bonne soirée ! Le CPU se repose à {cpu}."),
        Periode::Tard => {
            format!("Il est {h}, ça commence à se faire tard. Pense à dormir bientôt.")
        }
        Periode::Nuit => format!("Il est {h}… tu ne dors pas ?"),
    }
}

/// `alea` entre 0 et 1 choisit la variante ; `m` est l'heure locale exacte.
pub fn texte_bulle(e: &Instantane, m: Moment, alea: f32) -> String {
    let alea = alea.clamp(0.0, 1.0);
    let (cpu, ram, disque, inactif) = (pct(e.cpu), pct(e.ram), pct(e.disque), duree(e.inactif_s));
    let h = heure_txt(m);

    // Longue session sans pause : une fois sur deux, le blob le remarque.
    let session = e.session_s.filter(|&s| s >= SESSION_LONGUE_S);
    if let (Some(s), Humeur::Content | Humeur::Ennuye | Humeur::Endormi) = (session, e.humeur) {
        if alea < 0.5 {
            let d = duree(Some(s));
            return match periode(m, e.nuit) {
                Periode::Nuit | Periode::Tard => {
                    format!("{h}, et ça fait {d} que tu es sur le PC. Au lit ?")
                }
                _ => format!("Ça fait {d} que tu es devant l'écran. Une petite pause ?"),
            };
        }
    }

    let n = nombre_phrases(e.humeur);
    let i = ((alea * n as f32) as usize).min(n - 1);
    // La nuit, quelqu'un est encore actif : le blob ne fait pas semblant que tout le monde dort.
    let encore_debout = e.nuit && e.inactif_s.is_some_and(|s| s < 120);
    let du_matin = if m.heure < 12 { " du matin" } else { "" };
    match (e.humeur, i) {
        (Humeur::Content, 0) => format!("Tout roule ! CPU à {cpu}, RAM à {ram}."),
        (Humeur::Content, 1) => format!("Je me sens léger comme une bulle : RAM à {ram}."),
        (Humeur::Content, 2) => format!("Rien à signaler, chef. Le CPU se promène à {cpu}."),
        (Humeur::Content, _) => phrase_du_moment(e, m, &cpu, &ram),
        (Humeur::Gonfle, 0) => format!("J'ai trop mangé : RAM à {ram}."),
        (Humeur::Gonfle, 1) => format!("Je vais éclater… la RAM est à {ram}."),
        (Humeur::Gonfle, _) => format!("Un onglet de moins, peut-être ? RAM à {ram}."),
        (Humeur::Essouffle, 0) => format!("Pfiou… CPU à {cpu}, je cours un marathon."),
        (Humeur::Essouffle, 1) => format!("Ça chauffe là-dedans : CPU à {cpu}."),
        (Humeur::Essouffle, _) => format!("Laisse-moi souffler, le CPU est à {cpu}."),
        (Humeur::Affame, 0) => format!("J'ai faim de place : disque à {disque}."),
        (Humeur::Affame, 1) => format!("Plus une miette d'espace, disque plein à {disque}."),
        (Humeur::Affame, _) => format!("Un petit ménage ? Le disque est à {disque}."),
        (Humeur::Ennuye, 0) => {
            format!("Ça fait {inactif} que tu ne bouges plus… je compte les pixels.")
        }
        (Humeur::Ennuye, 1) => format!("{inactif} sans toi. Je regarde le mur."),
        (Humeur::Ennuye, _) => format!("Bâiller, c'est un sport ? {inactif} d'entraînement."),
        (Humeur::Endormi, _) if encore_debout => {
            format!("Il est {h}{du_matin} et tu es encore debout ? Moi je dors à moitié.")
        }
        (Humeur::Endormi, 0) if e.nuit => format!("Zzz… il est {h}, même les processeurs dorment."),
        (Humeur::Endormi, 0) => format!("Zzz… {inactif} de calme, je fais la sieste."),
        (Humeur::Endormi, _) if e.nuit => format!("Mmh ? {h}{du_matin}… on se couche ?"),
        (Humeur::Endormi, _) => format!("Hein ? Je rêvais de RAM vide. {inactif} de sieste."),
        (Humeur::VeilleJeu, _) => "Chut, je dors pendant ton jeu.".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn etat(humeur: Humeur) -> Instantane {
        Instantane {
            humeur,
            cpu: Some(91.4),
            ram: Some(87.6),
            disque: Some(93.0),
            inactif_s: Some(420),
            nuit: false,
            session_s: None,
        }
    }

    fn a(heure: u8, minute: u8) -> Moment {
        Moment {
            heure,
            minute,
            jour: 3,
        }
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
        assert_eq!(heure_txt(a(3, 7)), "3\u{a0}h\u{a0}07");
    }

    #[test]
    fn chaque_phrase_donne_le_vrai_chiffre() {
        for i in 0..3 {
            let x = i as f32 / 3.0 + 0.01;
            assert!(texte_bulle(&etat(Humeur::Gonfle), a(14, 0), x).contains("88\u{a0}%"));
            assert!(texte_bulle(&etat(Humeur::Essouffle), a(14, 0), x).contains("91\u{a0}%"));
            assert!(texte_bulle(&etat(Humeur::Affame), a(14, 0), x).contains("93\u{a0}%"));
            assert!(texte_bulle(&etat(Humeur::Ennuye), a(14, 0), x).contains("7\u{a0}min"));
        }
    }

    #[test]
    fn la_nuit_il_donne_l_heure_exacte() {
        let nuit = Instantane {
            nuit: true,
            ..etat(Humeur::Endormi)
        };
        assert!(texte_bulle(&nuit, a(3, 12), 0.0).contains("3\u{a0}h\u{a0}12"));
        assert!(texte_bulle(&nuit, a(3, 12), 0.9).contains("3\u{a0}h\u{a0}12 du matin"));
        // Plage de nuit qui commence avant minuit : pas de « du matin » à 23 h.
        assert!(!texte_bulle(&nuit, a(23, 40), 0.9).contains("du matin"));
        // Le jour, il ne parle pas de l'heure de la nuit.
        assert!(texte_bulle(&etat(Humeur::Endormi), a(15, 0), 0.0).contains("7\u{a0}min"));
    }

    #[test]
    fn la_nuit_il_voit_que_tu_es_encore_la() {
        let actif = Instantane {
            nuit: true,
            inactif_s: Some(10),
            ..etat(Humeur::Endormi)
        };
        let p = texte_bulle(&actif, a(2, 5), 0.0);
        assert!(
            p.contains("encore debout") && p.contains("2\u{a0}h\u{a0}05"),
            "{p}"
        );
    }

    #[test]
    fn la_phrase_du_moment_suit_l_heure_et_le_jour() {
        let c = etat(Humeur::Content);
        let du_moment = |m| texte_bulle(&c, m, 0.99);
        assert!(du_moment(a(8, 5)).starts_with("Bonjour ! Il est 8\u{a0}h\u{a0}05"));
        assert!(du_moment(Moment {
            heure: 9,
            minute: 0,
            jour: 6
        })
        .contains("samedi matin"));
        assert!(du_moment(a(12, 30)).contains("manger"));
        assert!(du_moment(Moment {
            heure: 16,
            minute: 0,
            jour: 5
        })
        .contains("week-end"));
        assert!(du_moment(a(19, 17)).contains("19\u{a0}h\u{a0}17"));
        assert!(du_moment(a(23, 2)).contains("dormir"));
    }

    #[test]
    fn longue_session_propose_une_pause() {
        let long = Instantane {
            session_s: Some(2 * 3600 + 600),
            ..etat(Humeur::Content)
        };
        assert!(texte_bulle(&long, a(15, 0), 0.1).contains("pause"));
        assert!(texte_bulle(&long, a(23, 30), 0.1).contains("Au lit"));
        // L'autre moitié du temps, il parle d'autre chose.
        assert!(!texte_bulle(&long, a(15, 0), 0.7).contains("pause"));
        // Une session courte ne déclenche rien.
        let court = Instantane {
            session_s: Some(600),
            ..etat(Humeur::Content)
        };
        assert!(!texte_bulle(&court, a(15, 0), 0.1).contains("pause"));
    }

    #[test]
    fn toutes_les_variantes_existent_et_alea_est_borne() {
        for h in Humeur::TOUTES {
            let n = nombre_phrases(h);
            let mut vues = std::collections::HashSet::new();
            for i in 0..n {
                vues.insert(texte_bulle(&etat(h), a(14, 0), (i as f32 + 0.5) / n as f32));
            }
            assert_eq!(vues.len(), n, "{h:?}");
            assert!(!texte_bulle(&etat(h), a(14, 0), 1.0).is_empty());
            assert!(!texte_bulle(&etat(h), a(14, 0), -2.0).is_empty());
        }
    }
}
