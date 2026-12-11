// Copyright (c) 2026 Mr-Aurevo-X. All rights reserved.
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0

//! Les phrases du blob, rangées par catégorie, dans `phrases.json` que l'utilisateur peut modifier
//! (à la main ou depuis la fenêtre « Phrases »). Une phrase peut contenir des variables
//! entre accolades, remplacées au moment de parler : voir [`VARIABLES`].

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// Une catégorie : quand le blob choisit ses phrases dedans.
pub struct Categorie {
    pub cle: &'static str,
    pub nom: &'static str,
    pub quand: &'static str,
}

pub const CATEGORIES: &[Categorie] = &[
    Categorie {
        cle: "content",
        nom: "Tout va bien",
        quand: "Le PC va bien, à toute heure (mélangé avec la catégorie du moment).",
    },
    Categorie { cle: "matin", nom: "Matin (5 h – 10 h)", quand: "Le PC va bien, le matin en semaine." },
    Categorie {
        cle: "weekend_matin",
        nom: "Matin du week-end",
        quand: "Le PC va bien, le samedi ou le dimanche matin.",
    },
    Categorie { cle: "midi", nom: "Midi (11 h – 13 h)", quand: "Le PC va bien, autour du repas de midi." },
    Categorie { cle: "apres_midi", nom: "Après-midi (14 h – 17 h)", quand: "Le PC va bien, l'après-midi." },
    Categorie { cle: "vendredi", nom: "Vendredi après-midi", quand: "En plus de l'après-midi, le vendredi." },
    Categorie { cle: "soir", nom: "Soir (18 h – 21 h)", quand: "Le PC va bien, en soirée." },
    Categorie {
        cle: "tard",
        nom: "Tard (22 h et après)",
        quand: "Le PC va bien, tard le soir, avant la plage de nuit.",
    },
    Categorie {
        cle: "nuit", nom: "Nuit, tu dors", quand: "Plage de nuit de seuils.json, sans activité depuis 2 min."
    },
    Categorie {
        cle: "nuit_debout",
        nom: "Nuit, tu es encore là",
        quand: "Plage de nuit, et tu as bougé la souris ou tapé il y a moins de 2 min.",
    },
    Categorie {
        cle: "sieste", nom: "Sieste", quand: "Le jour, après une longue inactivité : le blob s'est endormi."
    },
    Categorie { cle: "ennui", nom: "Ennui", quand: "Personne ne touche au PC depuis un moment." },
    Categorie { cle: "ram", nom: "RAM pleine", quand: "La mémoire vive reste haute." },
    Categorie { cle: "cpu", nom: "CPU chargé", quand: "Le processeur reste très occupé." },
    Categorie { cle: "disque", nom: "Disque plein", quand: "Le disque système est presque plein." },
    Categorie {
        cle: "pause",
        nom: "Longue session",
        quand: "Plus de 2 h devant l'écran sans pause (une fois sur deux).",
    },
    Categorie { cle: "pause_nuit", nom: "Longue session, tard", quand: "Pareil, mais tard le soir ou la nuit." },
    Categorie { cle: "jeu", nom: "Pendant un jeu", quand: "Un jeu ou une app plein écran est au premier plan." },
];

/// Variables reconnues dans une phrase.
pub const VARIABLES: &[(&str, &str)] = &[
    ("{cpu}", "CPU en %"),
    ("{ram}", "RAM en %"),
    ("{disque}", "disque en %"),
    ("{inactif}", "durée sans activité"),
    ("{heure}", "heure exacte, ex. 3 h 12"),
    ("{du_matin}", "« du matin » avant midi, sinon rien"),
    ("{jour}", "jour de la semaine"),
    ("{session}", "temps devant l'écran sans pause"),
];

fn defaut_de(cle: &str) -> &'static [&'static str] {
    match cle {
        "content" => &[
            "Tout roule ! CPU à {cpu}, RAM à {ram}.",
            "Je me sens léger comme une bulle : RAM à {ram}.",
            "Rien à signaler, chef. Le CPU se promène à {cpu}.",
            "Ton PC respire tranquille : CPU {cpu}, RAM {ram}.",
            "Tout est calme. J'en profite pour briller un peu.",
            "Le disque est à {disque}, il reste de la place pour tes bêtises.",
            "Je flotte, je flotte… CPU à {cpu}, la belle vie.",
            "Si tu cherches un problème, ce n'est pas chez moi : RAM à {ram}.",
            "Je surveille tout. Enfin, surtout le CPU : {cpu}.",
            "Clic reçu ! Tout va bien de mon côté.",
            "Bonne nouvelle : rien ne chauffe. CPU à {cpu}.",
            "Je suis une boule de bonheur à {ram} de RAM.",
        ],
        "matin" => &[
            "Bonjour ! Il est {heure}, CPU à {cpu}. On attaque la journée ?",
            "Bien dormi ? Il est {heure}, moi je suis réveillé.",
            "{heure}, l'heure du café. Je prends un octet, merci.",
            "Bon {jour} matin ! On commence doucement ?",
            "Il est {heure}. Je m'étire, j'ai encore les pixels froissés.",
        ],
        "weekend_matin" => &[
            "Bon {jour} matin ! {heure}, rien ne presse aujourd'hui.",
            "C'est le week-end, il est {heure}. Grasse matinée autorisée.",
            "{heure} un {jour} ? Tu es bien matinal pour un week-end.",
        ],
        "midi" => &[
            "{heure}, l'heure de manger ! Moi je grignote {ram} de RAM.",
            "Il est {heure}. Pause déjeuner ? Je garde le PC.",
            "{heure} : c'est ton ventre qui gargouille ou le ventilateur ?",
            "Il est {heure}. N'oublie pas de manger quelque chose.",
        ],
        "apres_midi" => &[
            "{heure}, l'après-midi file. CPU tranquille à {cpu}.",
            "Il est {heure}. Petit coup de mou ? Un verre d'eau, ça aide.",
            "{heure}, {jour} après-midi. On tient le rythme !",
            "Il est {heure}, bientôt l'heure du goûter.",
        ],
        "vendredi" => &[
            "{heure}, vendredi après-midi : le week-end approche !",
            "Vendredi, {heure}. Encore un petit effort avant le week-end.",
            "Ça sent le week-end… il est {heure}, on est vendredi !",
        ],
        "soir" => &[
            "Déjà {heure}. Bonne soirée ! Le CPU se repose à {cpu}.",
            "Il est {heure}. Tu as bien bossé, on lève le pied ?",
            "{heure}, l'heure du dîner approche.",
            "Bonsoir ! {heure}, je brille plus fort quand il fait sombre.",
        ],
        "tard" => &[
            "Il est {heure}, ça commence à se faire tard. Pense à dormir bientôt.",
            "{heure}… encore un épisode et au lit ?",
            "Il est {heure}. Demain, tu me remercieras d'être allé dormir.",
            "{heure} : les écrans, ça empêche de dormir. Je dis ça, je dis rien.",
        ],
        "nuit" => &[
            "Zzz… il est {heure}{du_matin}, même les processeurs dorment.",
            "Mmh ? {heure}{du_matin}… on se couche ?",
            "Zzz… {heure}. Je rêve de RAM vide.",
            "Chut… il est {heure}, tout le monde dort.",
        ],
        "nuit_debout" => &[
            "Il est {heure}{du_matin} et tu es encore debout ? Moi je dors à moitié.",
            "{heure}{du_matin}… tu ne dors pas ?",
            "Il est {heure}. Ton lit t'attend, tu sais.",
            "{heure}{du_matin}, et toujours devant l'écran. Courage… ou dodo ?",
            "Encore là à {heure} ? Je bâille rien qu'en te regardant.",
        ],
        "sieste" => &[
            "Zzz… {inactif} de calme, je fais la sieste.",
            "Hein ? Je rêvais de RAM vide. {inactif} de sieste.",
            "Tu étais parti {inactif}, j'en ai profité pour roupiller.",
            "Mmh… déjà de retour ? Je dormais depuis {inactif}.",
        ],
        "ennui" => &[
            "Ça fait {inactif} que tu ne bouges plus… je compte les pixels.",
            "{inactif} sans toi. Je regarde le mur.",
            "Bâiller, c'est un sport ? {inactif} d'entraînement.",
            "Il est {heure} et rien ne bouge depuis {inactif}. Coucou ?",
            "Je fais des ronds en t'attendant. {inactif} déjà.",
        ],
        "ram" => &[
            "J'ai trop mangé : RAM à {ram}.",
            "Je vais éclater… la RAM est à {ram}.",
            "Un onglet de moins, peut-être ? RAM à {ram}.",
            "Trop d'onglets ouverts ? RAM à {ram}, je déborde.",
            "Je suis plein comme un œuf : {ram} de RAM.",
        ],
        "cpu" => &[
            "Pfiou… CPU à {cpu}, je cours un marathon.",
            "Ça chauffe là-dedans : CPU à {cpu}.",
            "Laisse-moi souffler, le CPU est à {cpu}.",
            "Le processeur transpire : {cpu}. Quelque chose tourne fort.",
            "Vroum ! CPU à {cpu}, ça mouline.",
        ],
        "disque" => &[
            "J'ai faim de place : disque à {disque}.",
            "Plus une miette d'espace, disque plein à {disque}.",
            "Un petit ménage ? Le disque est à {disque}.",
            "Ton disque est à {disque}. Un tour dans les Téléchargements ?",
            "Je n'ai plus de place pour ranger mes rêves : {disque}.",
        ],
        "pause" => &[
            "Ça fait {session} que tu es devant l'écran. Une petite pause ?",
            "{session} sans pause ! Lève-toi, étire-toi, je garde tout.",
            "Tes yeux méritent une pause : {session} d'écran d'affilée.",
            "{session} non-stop. Un verre d'eau et je te rends le PC.",
        ],
        "pause_nuit" => &[
            "{heure}, et ça fait {session} que tu es sur le PC. Au lit ?",
            "{session} d'écran et il est {heure}… le lit, c'est bien aussi.",
        ],
        "jeu" => &["Chut, je dors pendant ton jeu.", "Bonne partie ! Je fais le mort."],
        _ => &[],
    }
}

/// Toutes les phrases, par clé de catégorie.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(transparent)]
pub struct Phrases(pub BTreeMap<String, Vec<String>>);

impl Phrases {
    pub fn defaut() -> Self {
        let mut p = Phrases::default();
        p.completer();
        p
    }

    /// Ajoute les catégories absentes (fichier d'une ancienne version), avec leurs phrases par défaut.
    fn completer(&mut self) {
        for c in CATEGORIES {
            self.0.entry(c.cle.to_string()).or_insert_with(|| defaut_de(c.cle).iter().map(|s| s.to_string()).collect());
        }
    }

    pub fn de(&self, cle: &str) -> &[String] {
        self.0.get(cle).map(Vec::as_slice).unwrap_or(&[])
    }

    pub fn de_mut(&mut self, cle: &str) -> &mut Vec<String> {
        self.0.entry(cle.to_string()).or_default()
    }

    pub fn remettre_par_defaut(&mut self, cle: &str) {
        *self.de_mut(cle) = defaut_de(cle).iter().map(|s| s.to_string()).collect();
    }

    /// Phrases des catégories données ; une catégorie vidée par l'utilisateur reprend ses phrases par défaut.
    pub fn reserve(&self, cles: &[&str]) -> Vec<String> {
        let mut v = Vec::new();
        for cle in cles {
            let a_soi: Vec<&String> = self.de(cle).iter().filter(|s| !s.trim().is_empty()).collect();
            if a_soi.is_empty() {
                v.extend(defaut_de(cle).iter().map(|s| s.to_string()));
            } else {
                v.extend(a_soi.into_iter().cloned());
            }
        }
        v
    }
}

pub fn chemin(dossier: &Path) -> PathBuf {
    dossier.join("phrases.json")
}

/// Lit `phrases.json`, ou le crée avec les phrases par défaut. Un fichier illisible est mis de côté
/// (`phrases.illisible.json`) plutôt qu'écrasé, pour ne pas perdre ce que l'utilisateur a écrit.
pub fn charger(dossier: &Path) -> Phrases {
    let fichier = chemin(dossier);
    match fs::read_to_string(&fichier) {
        Ok(texte) => match lire(&texte) {
            Ok(p) => p,
            Err(_) => {
                let _ = fs::rename(&fichier, dossier.join("phrases.illisible.json"));
                let p = Phrases::defaut();
                enregistrer(dossier, &p);
                p
            }
        },
        Err(_) => {
            let p = Phrases::defaut();
            enregistrer(dossier, &p);
            p
        }
    }
}

pub fn lire(texte: &str) -> serde_json::Result<Phrases> {
    let mut p: Phrases = serde_json::from_str(texte.trim_start_matches('\u{feff}'))?;
    p.completer();
    Ok(p)
}

pub fn enregistrer(dossier: &Path, p: &Phrases) -> bool {
    match serde_json::to_string_pretty(p) {
        Ok(texte) => fs::create_dir_all(dossier).and_then(|_| fs::write(chemin(dossier), texte)).is_ok(),
        Err(_) => false,
    }
}

thread_local! {
    /// Phrases en cours, partagées par le blob et la fenêtre « Phrases » (même thread d'interface).
    static ACTUELLES: RefCell<Phrases> = RefCell::new(Phrases::defaut());
    /// Phrase à montrer tout de suite dans la bulle (bouton « Essayer »).
    static ESSAI: RefCell<Option<String>> = const { RefCell::new(None) };
}

pub fn installer(p: Phrases) {
    ACTUELLES.with(|c| *c.borrow_mut() = p);
}

pub fn avec<R>(f: impl FnOnce(&mut Phrases) -> R) -> R {
    ACTUELLES.with(|c| f(&mut c.borrow_mut()))
}

pub fn proposer_essai(modele: String) {
    ESSAI.with(|c| *c.borrow_mut() = Some(modele));
}

pub fn prendre_essai() -> Option<String> {
    ESSAI.with(|c| c.borrow_mut().take())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chaque_categorie_a_des_phrases_par_defaut_avec_des_variables_connues() {
        for c in CATEGORIES {
            let v = defaut_de(c.cle);
            assert!(!v.is_empty(), "{}", c.cle);
            for s in v {
                let mut reste = s.to_string();
                for (var, _) in VARIABLES {
                    reste = reste.replace(var, "");
                }
                assert!(!reste.contains('{') && !reste.contains('}'), "{s}");
            }
        }
    }

    #[test]
    fn un_fichier_ancien_recoit_les_categories_manquantes() {
        let p = lire("\u{feff}{\"content\": [\"Coucou\"]}").unwrap();
        assert_eq!(p.de("content"), ["Coucou"]);
        assert!(!p.de("nuit").is_empty());
    }

    #[test]
    fn une_categorie_videe_reprend_ses_phrases_par_defaut() {
        let mut p = Phrases::defaut();
        p.de_mut("ram").clear();
        assert_eq!(p.reserve(&["ram"]).len(), defaut_de("ram").len());
        p.de_mut("ram").push("Miam".into());
        assert_eq!(p.reserve(&["ram"]), ["Miam"]);
    }

    #[test]
    fn aller_retour_et_fichier_abime_mis_de_cote() {
        let dossier = std::env::temp_dir().join(format!("voidblob-phrases-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dossier);
        let mut p = charger(&dossier);
        assert_eq!(p, Phrases::defaut());
        p.de_mut("jeu").push("GG".into());
        assert!(enregistrer(&dossier, &p));
        assert_eq!(charger(&dossier), p);
        fs::write(chemin(&dossier), "{ pas du json").unwrap();
        assert_eq!(charger(&dossier), Phrases::defaut());
        assert!(dossier.join("phrases.illisible.json").exists());
        let _ = fs::remove_dir_all(dossier);
    }
}
