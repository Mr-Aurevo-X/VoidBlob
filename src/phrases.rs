// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mr-Aurevo-X

//! Les phrases du blob, rangées par catégorie, dans `phrases.json` que l'utilisateur peut modifier
//! (à la main ou depuis la fenêtre « Phrases »). Une phrase peut contenir des variables
//! entre accolades, remplacées au moment de parler : voir [`VARIABLES`].

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::langue::Langue;
use crate::textes;

/// Une catégorie : quand le blob choisit ses phrases dedans. `nom` et `quand` sont des clés de `textes.rs`.
pub struct Categorie {
    pub cle: &'static str,
    nom: &'static str,
    quand: &'static str,
}

impl Categorie {
    pub fn nom(&self) -> &'static str {
        textes::t(self.nom)
    }

    pub fn quand(&self) -> &'static str {
        textes::t(self.quand)
    }
}

pub const CATEGORIES: &[Categorie] = &[
    Categorie { cle: "content", nom: "cat.content.nom", quand: "cat.content.quand" },
    Categorie { cle: "matin", nom: "cat.matin.nom", quand: "cat.matin.quand" },
    Categorie { cle: "weekend_matin", nom: "cat.weekend_matin.nom", quand: "cat.weekend_matin.quand" },
    Categorie { cle: "midi", nom: "cat.midi.nom", quand: "cat.midi.quand" },
    Categorie { cle: "apres_midi", nom: "cat.apres_midi.nom", quand: "cat.apres_midi.quand" },
    Categorie { cle: "vendredi", nom: "cat.vendredi.nom", quand: "cat.vendredi.quand" },
    Categorie { cle: "soir", nom: "cat.soir.nom", quand: "cat.soir.quand" },
    Categorie { cle: "tard", nom: "cat.tard.nom", quand: "cat.tard.quand" },
    Categorie { cle: "nuit", nom: "cat.nuit.nom", quand: "cat.nuit.quand" },
    Categorie { cle: "nuit_debout", nom: "cat.nuit_debout.nom", quand: "cat.nuit_debout.quand" },
    Categorie { cle: "sieste", nom: "cat.sieste.nom", quand: "cat.sieste.quand" },
    Categorie { cle: "ennui", nom: "cat.ennui.nom", quand: "cat.ennui.quand" },
    Categorie { cle: "ram", nom: "cat.ram.nom", quand: "cat.ram.quand" },
    Categorie { cle: "cpu", nom: "cat.cpu.nom", quand: "cat.cpu.quand" },
    Categorie { cle: "disque", nom: "cat.disque.nom", quand: "cat.disque.quand" },
    Categorie { cle: "pause", nom: "cat.pause.nom", quand: "cat.pause.quand" },
    Categorie { cle: "pause_nuit", nom: "cat.pause_nuit.nom", quand: "cat.pause_nuit.quand" },
    Categorie { cle: "jeu", nom: "cat.jeu.nom", quand: "cat.jeu.quand" },
];

/// Variables reconnues dans une phrase, avec la clé de leur description.
pub const VARIABLES: &[(&str, &str)] = &[
    ("{cpu}", "var.cpu"),
    ("{ram}", "var.ram"),
    ("{disque}", "var.disque"),
    ("{inactif}", "var.inactif"),
    ("{heure}", "var.heure"),
    ("{du_matin}", "var.du_matin"),
    ("{jour}", "var.jour"),
    ("{session}", "var.session"),
];

/// Phrases par défaut d'une catégorie, dans la langue donnée.
fn defaut_de(cle: &str, l: Langue) -> &'static [&'static str] {
    match l {
        Langue::Fr => defaut_fr(cle),
        Langue::En => defaut_en(cle),
    }
}

fn defaut_fr(cle: &str) -> &'static [&'static str] {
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

fn defaut_en(cle: &str) -> &'static [&'static str] {
    match cle {
        "content" => &[
            "All good! CPU at {cpu}, RAM at {ram}.",
            "I feel light as a bubble: RAM at {ram}.",
            "Nothing to report, boss. The CPU is strolling at {cpu}.",
            "Your PC is breathing easy: CPU {cpu}, RAM {ram}.",
            "All quiet. I'll take the chance to glow a little.",
            "The disk is at {disque}, there's still room for your nonsense.",
            "Floating, floating… CPU at {cpu}, the good life.",
            "If you're looking for trouble, it's not here: RAM at {ram}.",
            "I keep an eye on everything. Well, mostly the CPU: {cpu}.",
            "Click received! All good on my side.",
            "Good news: nothing is overheating. CPU at {cpu}.",
            "I'm a ball of happiness at {ram} of RAM.",
        ],
        "matin" => &[
            "Good morning! It's {heure}, CPU at {cpu}. Ready for the day?",
            "Sleep well? It's {heure}, and I'm wide awake.",
            "{heure}, coffee time. I'll have a byte, thanks.",
            "Happy {jour} morning! Shall we start slowly?",
            "It's {heure}. Stretching… my pixels are still crumpled.",
        ],
        "weekend_matin" => &[
            "Happy {jour} morning! {heure}, no rush today.",
            "It's the weekend and it's {heure}. Sleeping in is allowed.",
            "{heure} on a {jour}? You're an early bird for a weekend.",
        ],
        "midi" => &[
            "{heure}, lunchtime! I'm nibbling {ram} of RAM.",
            "It's {heure}. Lunch break? I'll watch the PC.",
            "{heure}: is that your stomach growling or the fan?",
            "It's {heure}. Don't forget to eat something.",
        ],
        "apres_midi" => &[
            "{heure}, the afternoon is flying by. CPU calm at {cpu}.",
            "It's {heure}. Feeling sluggish? A glass of water helps.",
            "{heure}, {jour} afternoon. Keep it up!",
            "It's {heure}, almost snack time.",
        ],
        "vendredi" => &[
            "{heure}, Friday afternoon: the weekend is coming!",
            "Friday, {heure}. One last push before the weekend.",
            "I can smell the weekend… it's {heure} on a Friday!",
        ],
        "soir" => &[
            "Already {heure}. Have a nice evening! The CPU rests at {cpu}.",
            "It's {heure}. You worked hard, time to slow down?",
            "{heure}, dinner time is getting close.",
            "Good evening! {heure}, I glow brighter in the dark.",
        ],
        "tard" => &[
            "It's {heure}, it's getting late. Think about bed soon.",
            "{heure}… one more episode and then bed?",
            "It's {heure}. Tomorrow you'll thank me for going to sleep.",
            "{heure}: screens keep you awake. Just saying.",
        ],
        "nuit" => &[
            "Zzz… it's {heure}{du_matin}, even processors sleep.",
            "Mmh? {heure}{du_matin}… bedtime?",
            "Zzz… {heure}. I'm dreaming of empty RAM.",
            "Shh… it's {heure}, everyone is asleep.",
        ],
        "nuit_debout" => &[
            "It's {heure}{du_matin} and you're still up? I'm half asleep.",
            "{heure}{du_matin}… can't sleep?",
            "It's {heure}. Your bed is waiting, you know.",
            "{heure}{du_matin}, still at the screen. Hang in there… or bed?",
            "Still here at {heure}? I'm yawning just looking at you.",
        ],
        "sieste" => &[
            "Zzz… {inactif} of calm, I'm taking a nap.",
            "Huh? I was dreaming of empty RAM. {inactif} of napping.",
            "You were gone {inactif}, so I had a snooze.",
            "Mmh… back already? I've been asleep for {inactif}.",
        ],
        "ennui" => &[
            "You haven't moved for {inactif}… I'm counting pixels.",
            "{inactif} without you. I'm staring at the wall.",
            "Is yawning a sport? {inactif} of training.",
            "It's {heure} and nothing has moved for {inactif}. Hello?",
            "I'm going in circles waiting for you. {inactif} already.",
        ],
        "ram" => &[
            "I ate too much: RAM at {ram}.",
            "I'm going to burst… RAM is at {ram}.",
            "One tab less, maybe? RAM at {ram}.",
            "Too many tabs open? RAM at {ram}, I'm overflowing.",
            "I'm stuffed: {ram} of RAM.",
        ],
        "cpu" => &[
            "Phew… CPU at {cpu}, I'm running a marathon.",
            "It's getting hot in here: CPU at {cpu}.",
            "Let me catch my breath, the CPU is at {cpu}.",
            "The processor is sweating: {cpu}. Something is working hard.",
            "Vroom! CPU at {cpu}, it's grinding away.",
        ],
        "disque" => &[
            "I'm hungry for space: disk at {disque}.",
            "Not a crumb of space left, disk full at {disque}.",
            "A bit of cleaning? The disk is at {disque}.",
            "Your disk is at {disque}. A trip through Downloads?",
            "No more room to store my dreams: {disque}.",
        ],
        "pause" => &[
            "You've been at the screen for {session}. A little break?",
            "{session} without a break! Get up, stretch, I'll watch everything.",
            "Your eyes deserve a break: {session} of screen in a row.",
            "{session} non-stop. A glass of water and the PC is yours again.",
        ],
        "pause_nuit" => &[
            "{heure}, and you've been on the PC for {session}. Bed?",
            "{session} of screen and it's {heure}… bed is nice too.",
        ],
        "jeu" => &["Shh, I'm sleeping during your game.", "Have a good game! I'm playing dead."],
        _ => &[],
    }
}

/// Toutes les phrases d'une langue, par clé de catégorie.
#[derive(Clone, Debug, PartialEq)]
pub struct Phrases {
    langue: Langue,
    table: BTreeMap<String, Vec<String>>,
}

impl Phrases {
    pub fn defaut(l: Langue) -> Self {
        let mut p = Phrases { langue: l, table: BTreeMap::new() };
        p.completer();
        p
    }

    /// Ajoute les catégories absentes (fichier d'une ancienne version), avec leurs phrases par défaut.
    fn completer(&mut self) {
        let l = self.langue;
        for c in CATEGORIES {
            self.table
                .entry(c.cle.to_string())
                .or_insert_with(|| defaut_de(c.cle, l).iter().map(|s| s.to_string()).collect());
        }
    }

    pub fn langue(&self) -> Langue {
        self.langue
    }

    pub fn de(&self, cle: &str) -> &[String] {
        self.table.get(cle).map(Vec::as_slice).unwrap_or(&[])
    }

    pub fn de_mut(&mut self, cle: &str) -> &mut Vec<String> {
        self.table.entry(cle.to_string()).or_default()
    }

    pub fn remettre_par_defaut(&mut self, cle: &str) {
        let l = self.langue;
        *self.de_mut(cle) = defaut_de(cle, l).iter().map(|s| s.to_string()).collect();
    }

    /// Phrases des catégories données ; une catégorie vidée par l'utilisateur reprend ses phrases par défaut.
    pub fn reserve(&self, cles: &[&str]) -> Vec<String> {
        let mut v = Vec::new();
        for cle in cles {
            let a_soi: Vec<&String> = self.de(cle).iter().filter(|s| !s.trim().is_empty()).collect();
            if a_soi.is_empty() {
                v.extend(defaut_de(cle, self.langue).iter().map(|s| s.to_string()));
            } else {
                v.extend(a_soi.into_iter().cloned());
            }
        }
        v
    }
}

/// Un fichier par langue : `phrases.json` (français, le nom des versions précédentes) et `phrases.en.json`.
pub fn chemin(dossier: &Path, l: Langue) -> PathBuf {
    dossier.join(match l {
        Langue::Fr => "phrases.json",
        Langue::En => "phrases.en.json",
    })
}

/// Lit le fichier de phrases de la langue, ou le crée avec les phrases par défaut. Un fichier illisible
/// est mis de côté (`….illisible.json`) plutôt qu'écrasé, pour ne pas perdre ce que l'utilisateur a écrit.
pub fn charger(dossier: &Path, l: Langue) -> Phrases {
    let fichier = chemin(dossier, l);
    match fs::read_to_string(&fichier) {
        Ok(texte) => match lire(&texte, l) {
            Ok(p) => p,
            Err(_) => {
                let _ = fs::rename(&fichier, fichier.with_extension("illisible.json"));
                let p = Phrases::defaut(l);
                enregistrer(dossier, &p);
                p
            }
        },
        Err(_) => {
            let p = Phrases::defaut(l);
            enregistrer(dossier, &p);
            p
        }
    }
}

pub fn lire(texte: &str, l: Langue) -> serde_json::Result<Phrases> {
    let table = serde_json::from_str(texte.trim_start_matches('\u{feff}'))?;
    let mut p = Phrases { langue: l, table };
    p.completer();
    Ok(p)
}

pub fn enregistrer(dossier: &Path, p: &Phrases) -> bool {
    match serde_json::to_string_pretty(&p.table) {
        Ok(texte) => fs::create_dir_all(dossier).and_then(|_| fs::write(chemin(dossier, p.langue), texte)).is_ok(),
        Err(_) => false,
    }
}

thread_local! {
    /// Phrases en cours, partagées par le blob et la fenêtre « Phrases » (même thread d'interface).
    static ACTUELLES: RefCell<Phrases> = RefCell::new(Phrases::defaut(Langue::Fr));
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

    const LANGUES: [Langue; 2] = [Langue::Fr, Langue::En];

    #[test]
    fn chaque_categorie_a_des_phrases_par_defaut_avec_des_variables_connues() {
        for l in LANGUES {
            for c in CATEGORIES {
                let v = defaut_de(c.cle, l);
                assert!(!v.is_empty(), "{l:?} {}", c.cle);
                for s in v {
                    let mut reste = s.to_string();
                    for (var, _) in VARIABLES {
                        reste = reste.replace(var, "");
                    }
                    assert!(!reste.contains('{') && !reste.contains('}'), "{l:?} : {s}");
                }
            }
        }
    }

    #[test]
    fn fr_et_en_ont_les_memes_categories_de_phrases() {
        for c in CATEGORIES {
            assert!(!defaut_fr(c.cle).is_empty() && !defaut_en(c.cle).is_empty(), "{}", c.cle);
        }
        assert!(defaut_fr("inconnue").is_empty() && defaut_en("inconnue").is_empty());
    }

    #[test]
    fn chaque_categorie_et_variable_est_traduite() {
        for l in LANGUES {
            for c in CATEGORIES {
                assert_ne!(textes::t_en(l, c.nom), c.nom, "{l:?} {}", c.nom);
                assert_ne!(textes::t_en(l, c.quand), c.quand, "{l:?} {}", c.quand);
            }
            for (_, d) in VARIABLES {
                assert_ne!(textes::t_en(l, d), *d, "{l:?} {d}");
            }
        }
    }

    #[test]
    fn un_fichier_ancien_recoit_les_categories_manquantes() {
        let p = lire("\u{feff}{\"content\": [\"Coucou\"]}", Langue::Fr).unwrap();
        assert_eq!(p.de("content"), ["Coucou"]);
        assert!(!p.de("nuit").is_empty());
    }

    #[test]
    fn une_categorie_videe_reprend_ses_phrases_par_defaut() {
        for l in LANGUES {
            let mut p = Phrases::defaut(l);
            p.de_mut("ram").clear();
            assert_eq!(p.reserve(&["ram"]), defaut_de("ram", l));
            p.de_mut("ram").push("Miam".into());
            assert_eq!(p.reserve(&["ram"]), ["Miam"]);
        }
    }

    #[test]
    fn aller_retour_et_fichier_abime_mis_de_cote() {
        let dossier = std::env::temp_dir().join(format!("voidblob-phrases-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dossier);
        let mut p = charger(&dossier, Langue::Fr);
        assert_eq!(p, Phrases::defaut(Langue::Fr));
        p.de_mut("jeu").push("GG".into());
        assert!(enregistrer(&dossier, &p));
        assert_eq!(charger(&dossier, Langue::Fr), p);
        fs::write(chemin(&dossier, Langue::Fr), "{ pas du json").unwrap();
        assert_eq!(charger(&dossier, Langue::Fr), Phrases::defaut(Langue::Fr));
        assert!(dossier.join("phrases.illisible.json").exists());
        let _ = fs::remove_dir_all(dossier);
    }

    #[test]
    fn chaque_langue_a_son_fichier() {
        let dossier = std::env::temp_dir().join(format!("voidblob-phrases-langues-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dossier);
        let mut fr = charger(&dossier, Langue::Fr);
        fr.de_mut("jeu").push("À toi !".into());
        assert!(enregistrer(&dossier, &fr));
        let en = charger(&dossier, Langue::En);
        assert_eq!(en, Phrases::defaut(Langue::En));
        assert!(dossier.join("phrases.en.json").exists());
        assert_eq!(charger(&dossier, Langue::Fr), fr);
        let _ = fs::remove_dir_all(dossier);
    }
}
