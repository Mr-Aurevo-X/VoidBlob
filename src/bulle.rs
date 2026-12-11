// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mr-Aurevo-X

//! Ce que dit le blob quand on clique dessus : une phrase, avec le vrai chiffre.

use crate::capteurs::Moment;
use crate::humeur::Humeur;
use crate::langue::Langue;
use crate::mesure::Instantane;
use crate::phrases::Phrases;
use crate::textes::t_en;

/// Espace insécable, pour qu'un nombre ne soit jamais séparé de son unité.
const INS: char = '\u{a0}';

/// Pourcentage arrondi : « 88 % » en français (espace insécable), « 88% » en anglais.
pub fn pct(v: Option<f32>, l: Langue) -> String {
    let espace = if l == Langue::Fr { INS.to_string() } else { String::new() };
    match v {
        Some(v) if v.is_finite() => format!("{}{espace}%", v.round() as i64),
        _ => format!("?{espace}%"),
    }
}

/// Durée lisible : « 7 min », « 1 h 05 » en français, « 1 h 5 min » en anglais.
pub fn duree(secondes: Option<u64>, l: Langue) -> String {
    let Some(s) = secondes else { return t_en(l, "bulle.un_moment").into() };
    let min = s / 60;
    if min < 1 {
        t_en(l, "bulle.secondes").into()
    } else if min < 60 {
        format!("{min}{INS}min")
    } else if l == Langue::Fr {
        format!("{}{INS}h{INS}{:02}", min / 60, min % 60)
    } else {
        format!("{}{INS}h{INS}{}{INS}min", min / 60, min % 60)
    }
}

/// Heure exacte : « 3 h 12 » en français, « 3:12 AM » en anglais.
pub fn heure_txt(m: Moment, l: Langue) -> String {
    match l {
        Langue::Fr => format!("{}{INS}h{INS}{:02}", m.heure, m.minute),
        Langue::En => {
            let h12 = if m.heure.is_multiple_of(12) { 12 } else { m.heure % 12 };
            let suffixe = if m.heure < 12 { "AM" } else { "PM" };
            format!("{h12}:{:02}{INS}{suffixe}", m.minute)
        }
    }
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

/// Catégories de phrases qui conviennent à cet instant, et le reste du tirage pour choisir dedans.
pub fn categories(e: &Instantane, m: Moment, alea: f32) -> (Vec<&'static str>, f32) {
    let alea = alea.clamp(0.0, 1.0);
    let p = periode(m, e.nuit);

    // Longue session sans pause : une fois sur deux, le blob le remarque.
    let longue = e.session_s.is_some_and(|s| s >= SESSION_LONGUE_S);
    let au_calme = matches!(e.humeur, Humeur::Content | Humeur::Ennuye | Humeur::Endormi);
    if longue && au_calme {
        if alea < 0.5 {
            let cle = if matches!(p, Periode::Nuit | Periode::Tard) { "pause_nuit" } else { "pause" };
            return (vec![cle], alea * 2.0);
        }
        return (categories_du_moment(e, m, p), (alea - 0.5) * 2.0);
    }
    (categories_du_moment(e, m, p), alea)
}

fn categories_du_moment(e: &Instantane, m: Moment, p: Periode) -> Vec<&'static str> {
    // La nuit, quelqu'un est encore actif : le blob ne fait pas semblant que tout le monde dort.
    let encore_debout = e.nuit && e.inactif_s.is_some_and(|s| s < 120);
    match e.humeur {
        Humeur::Gonfle => vec!["ram"],
        Humeur::Essouffle => vec!["cpu"],
        Humeur::Affame => vec!["disque"],
        Humeur::Ennuye => vec!["ennui"],
        Humeur::VeilleJeu => vec!["jeu"],
        Humeur::Endormi if encore_debout => vec!["nuit_debout"],
        Humeur::Endormi if e.nuit => vec!["nuit"],
        Humeur::Endormi => vec!["sieste"],
        Humeur::Content => match p {
            Periode::Matin if m.week_end() => vec!["content", "weekend_matin"],
            Periode::Matin => vec!["content", "matin"],
            Periode::Midi => vec!["content", "midi"],
            Periode::ApresMidi if m.jour == 5 => vec!["content", "apres_midi", "vendredi"],
            Periode::ApresMidi => vec!["content", "apres_midi"],
            Periode::Soir => vec!["content", "soir"],
            Periode::Tard => vec!["content", "tard"],
            Periode::Nuit => vec!["content", "nuit_debout"],
        },
    }
}

/// Remplace les variables d'une phrase par les vraies valeurs, dans la langue donnée.
pub fn remplir(modele: &str, e: &Instantane, m: Moment, l: Langue) -> String {
    const JOURS: [&str; 7] = ["jour.0", "jour.1", "jour.2", "jour.3", "jour.4", "jour.5", "jour.6"];
    modele
        .replace("{cpu}", &pct(e.cpu, l))
        .replace("{ram}", &pct(e.ram, l))
        .replace("{disque}", &pct(e.disque, l))
        .replace("{inactif}", &duree(e.inactif_s, l))
        .replace("{heure}", &heure_txt(m, l))
        .replace("{du_matin}", if m.heure < 12 { t_en(l, "bulle.du_matin") } else { "" })
        .replace("{jour}", t_en(l, JOURS[m.jour as usize % 7]))
        .replace("{session}", &duree(e.session_s, l))
}

/// `alea` entre 0 et 1 choisit la phrase ; `m` est l'heure locale exacte.
pub fn texte_bulle(e: &Instantane, m: Moment, alea: f32, phrases: &Phrases) -> String {
    let (cles, a) = categories(e, m, alea);
    let reserve = phrases.reserve(&cles);
    if reserve.is_empty() {
        return "…".into();
    }
    let i = ((a * reserve.len() as f32) as usize).min(reserve.len() - 1);
    remplir(&reserve[i], e, m, phrases.langue())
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
        Moment { heure, minute, jour: 3 }
    }

    /// Toutes les phrases possibles pour un état, en balayant le tirage.
    fn toutes(e: &Instantane, m: Moment) -> Vec<String> {
        let p = Phrases::defaut(Langue::Fr);
        let mut v: Vec<String> = (0..400).map(|i| texte_bulle(e, m, i as f32 / 400.0, &p)).collect();
        v.dedup();
        v
    }

    #[test]
    fn pourcentages_et_durees_a_la_francaise() {
        let fr = Langue::Fr;
        assert_eq!(pct(Some(87.6), fr), "88\u{a0}%");
        assert_eq!(pct(None, fr), "?\u{a0}%");
        assert_eq!(pct(Some(f32::NAN), fr), "?\u{a0}%");
        assert_eq!(duree(Some(30), fr), "quelques secondes");
        assert_eq!(duree(Some(420), fr), "7\u{a0}min");
        assert_eq!(duree(Some(3900), fr), "1\u{a0}h\u{a0}05");
        assert_eq!(duree(None, fr), "un moment");
        assert_eq!(heure_txt(a(3, 7), fr), "3\u{a0}h\u{a0}07");
    }

    #[test]
    fn pourcentages_durees_et_heures_en_anglais() {
        let en = Langue::En;
        assert_eq!(pct(Some(87.6), en), "88%");
        assert_eq!(duree(Some(30), en), "a few seconds");
        assert_eq!(duree(Some(3900), en), "1\u{a0}h\u{a0}5\u{a0}min");
        assert_eq!(duree(None, en), "a while");
        assert_eq!(heure_txt(a(3, 7), en), "3:07\u{a0}AM");
        assert_eq!(heure_txt(a(0, 5), en), "12:05\u{a0}AM");
        assert_eq!(heure_txt(a(12, 30), en), "12:30\u{a0}PM");
        assert_eq!(heure_txt(a(21, 4), en), "9:04\u{a0}PM");
    }

    #[test]
    fn les_variables_sont_remplacees() {
        let e = Instantane { session_s: Some(7500), ..etat(Humeur::Content) };
        let modele = "{cpu} {ram} {disque} {inactif} {heure}{du_matin} {jour} {session}";
        let t = remplir(modele, &e, a(3, 12), Langue::Fr);
        assert_eq!(t, "91\u{a0}% 88\u{a0}% 93\u{a0}% 7\u{a0}min 3\u{a0}h\u{a0}12 du matin mercredi 2\u{a0}h\u{a0}05");
        assert!(!remplir("{heure}{du_matin}", &e, a(23, 0), Langue::Fr).contains("matin"));
        let t = remplir(modele, &e, a(3, 12), Langue::En);
        assert_eq!(t, "91% 88% 93% 7\u{a0}min 3:12\u{a0}AM Wednesday 2\u{a0}h\u{a0}5\u{a0}min");
    }

    #[test]
    fn chaque_alerte_donne_le_vrai_chiffre() {
        for p in toutes(&etat(Humeur::Gonfle), a(14, 0)) {
            assert!(p.contains("88\u{a0}%"), "{p}");
        }
        for p in toutes(&etat(Humeur::Essouffle), a(14, 0)) {
            assert!(p.contains("91\u{a0}%"), "{p}");
        }
        for p in toutes(&etat(Humeur::Affame), a(14, 0)) {
            assert!(p.contains("93\u{a0}%"), "{p}");
        }
    }

    #[test]
    fn en_anglais_aussi_chaque_alerte_donne_le_vrai_chiffre() {
        let p = Phrases::defaut(Langue::En);
        let toutes_en = |e: &Instantane| -> Vec<String> {
            (0..400).map(|i| texte_bulle(e, a(14, 0), i as f32 / 400.0, &p)).collect()
        };
        assert!(toutes_en(&etat(Humeur::Gonfle)).iter().all(|t| t.contains("88%")));
        assert!(toutes_en(&etat(Humeur::Essouffle)).iter().all(|t| t.contains("91%")));
        assert!(toutes_en(&etat(Humeur::Affame)).iter().all(|t| t.contains("93%")));
    }

    #[test]
    fn la_nuit_il_donne_l_heure_exacte() {
        let nuit = Instantane { nuit: true, ..etat(Humeur::Endormi) };
        for p in toutes(&nuit, a(3, 12)) {
            assert!(p.contains("3\u{a0}h\u{a0}12"), "{p}");
        }
        // Le jour, il fait la sieste : il parle de la durée, pas de la nuit.
        for p in toutes(&etat(Humeur::Endormi), a(15, 0)) {
            assert!(p.contains("7\u{a0}min"), "{p}");
        }
    }

    #[test]
    fn la_nuit_il_voit_que_tu_es_encore_la() {
        let actif = Instantane { nuit: true, inactif_s: Some(10), ..etat(Humeur::Endormi) };
        assert_eq!(categories(&actif, a(2, 5), 0.3).0, ["nuit_debout"]);
        assert!(toutes(&actif, a(2, 5)).iter().all(|p| p.contains("2\u{a0}h\u{a0}05")));
    }

    #[test]
    fn la_categorie_du_moment_suit_l_heure_et_le_jour() {
        let c = etat(Humeur::Content);
        let cles = |m| categories(&c, m, 0.3).0;
        assert_eq!(cles(a(8, 5)), ["content", "matin"]);
        assert_eq!(cles(Moment { heure: 9, minute: 0, jour: 6 }), ["content", "weekend_matin"]);
        assert_eq!(cles(a(12, 30)), ["content", "midi"]);
        assert_eq!(cles(Moment { heure: 16, minute: 0, jour: 5 }), ["content", "apres_midi", "vendredi"]);
        assert_eq!(cles(a(19, 17)), ["content", "soir"]);
        assert_eq!(cles(a(23, 2)), ["content", "tard"]);
        assert!(toutes(&c, a(19, 17)).iter().any(|p| p.contains("19\u{a0}h\u{a0}17")));
    }

    #[test]
    fn longue_session_propose_une_pause() {
        let long = Instantane { session_s: Some(2 * 3600 + 600), ..etat(Humeur::Content) };
        assert_eq!(categories(&long, a(15, 0), 0.1).0, ["pause"]);
        assert_eq!(categories(&long, a(23, 30), 0.1).0, ["pause_nuit"]);
        // L'autre moitié du temps, il parle d'autre chose.
        assert_eq!(categories(&long, a(15, 0), 0.7).0, ["content", "apres_midi"]);
        // Une session courte ne déclenche rien, et une alerte passe avant la pause.
        let court = Instantane { session_s: Some(600), ..etat(Humeur::Content) };
        assert_eq!(categories(&court, a(15, 0), 0.1).0, ["content", "apres_midi"]);
        let chaud = Instantane { humeur: Humeur::Essouffle, ..long };
        assert_eq!(categories(&chaud, a(15, 0), 0.1).0, ["cpu"]);
    }

    #[test]
    fn les_phrases_de_l_utilisateur_sont_utilisees_et_le_tirage_est_borne() {
        let mut p = Phrases::defaut(Langue::Fr);
        *p.de_mut("jeu") = vec!["Vas-y champion, il est {heure}.".into()];
        let e = etat(Humeur::VeilleJeu);
        assert_eq!(texte_bulle(&e, a(21, 4), 0.5, &p), "Vas-y champion, il est 21\u{a0}h\u{a0}04.");
        for h in Humeur::TOUTES {
            assert!(!texte_bulle(&etat(h), a(14, 0), 1.0, &p).is_empty());
            assert!(!texte_bulle(&etat(h), a(14, 0), -2.0, &p).is_empty());
        }
    }
}
