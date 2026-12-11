// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mr-Aurevo-X

//! Tous les textes de l'interface, en français et en anglais. Les deux dictionnaires ont
//! exactement les mêmes clés (vérifié par un test). Les phrases par défaut du blob sont
//! dans `phrases.rs`, car l'utilisateur peut les modifier.

use crate::langue::{self, Langue};

/// Texte de la clé dans la langue en cours.
pub fn t(cle: &'static str) -> &'static str {
    t_en(langue::actuelle(), cle)
}

/// Texte de la clé dans la langue donnée ; une clé inconnue s'affiche telle quelle.
pub fn t_en(l: Langue, cle: &'static str) -> &'static str {
    let dico = match l {
        Langue::Fr => FR,
        Langue::En => EN,
    };
    dico.iter().find(|(k, _)| *k == cle).map(|(_, v)| *v).unwrap_or(cle)
}

/// Texte de la clé avec ses variables `{nom}` remplacées.
pub fn tf(cle: &'static str, vars: &[(&str, &str)]) -> String {
    vars.iter().fold(t(cle).to_string(), |s, (nom, valeur)| s.replace(&format!("{{{nom}}}"), valeur))
}

const FR: &[(&str, &str)] = &[
    ("menu.afficher", "Afficher le blob"),
    ("menu.cacher", "Cacher le blob"),
    ("menu.taille", "Taille"),
    ("menu.petit", "Petit"),
    ("menu.moyen", "Moyen"),
    ("menu.grand", "Grand"),
    ("menu.phrases", "Phrases…"),
    ("menu.langue", "Langue"),
    ("menu.francais", "Français"),
    ("menu.anglais", "English"),
    ("menu.a_propos", "À propos de VoidBlob…"),
    ("menu.quitter", "Quitter"),
    ("question.oui", "&Oui"),
    ("question.non", "&Non"),
    ("apropos.titre", "À propos de VoidBlob"),
    ("apropos.devise", "Le blob veille sur ta machine, ne touche à rien, et rougit quand le processeur s'essouffle."),
    ("apropos.licence", "Logiciel libre sous licence GNU GPL version 3 ou ultérieure."),
    ("apropos.garantie", "Fourni tel quel, sans aucune garantie."),
    ("apropos.source", "Code source : {url}"),
    ("apropos.build", "Build : {origine}"),
    ("apropos.ouvrir", "Ouvrir la page du code source dans le navigateur ?"),
    ("editeur.titre", "VoidBlob – Phrases"),
    ("editeur.categorie", "Catégorie :"),
    ("editeur.phrase", "Phrase :"),
    ("editeur.ajouter", "Ajouter"),
    ("editeur.remplacer", "Remplacer"),
    ("editeur.supprimer", "Supprimer"),
    ("editeur.essayer", "Essayer sur le blob"),
    ("editeur.defaut", "Par défaut"),
    ("editeur.variables", "Variables : {liste}"),
    ("editeur.fichier", "Fichier : {chemin}"),
    ("editeur.aucune", "aucune phrase à toi : le blob utilise celles par défaut"),
    ("editeur.une", "1 phrase"),
    ("editeur.plusieurs", "{n} phrases"),
    ("editeur.enregistre", "Enregistré. Le blob utilise déjà ces phrases."),
    ("editeur.echec", "Impossible d'enregistrer {fichier}."),
    ("editeur.ecris_d_abord", "Écris d'abord une phrase dans le champ."),
    ("editeur.choisis_remplacer", "Choisis d'abord la phrase à remplacer dans la liste."),
    ("editeur.choisis_supprimer", "Choisis d'abord la phrase à supprimer dans la liste."),
    ("editeur.choisis_essai", "Choisis une phrase dans la liste, ou écris-en une."),
    ("editeur.regarde", "Regarde le blob : la bulle montre la phrase avec les vraies valeurs."),
    (
        "editeur.question_defaut",
        "Remettre les phrases par défaut pour « {nom} » ?\n\nTes phrases de cette catégorie seront remplacées.",
    ),
    ("bulle.un_moment", "un moment"),
    ("bulle.secondes", "quelques secondes"),
    ("bulle.du_matin", " du matin"),
    ("jour.0", "dimanche"),
    ("jour.1", "lundi"),
    ("jour.2", "mardi"),
    ("jour.3", "mercredi"),
    ("jour.4", "jeudi"),
    ("jour.5", "vendredi"),
    ("jour.6", "samedi"),
    ("var.cpu", "CPU en %"),
    ("var.ram", "RAM en %"),
    ("var.disque", "disque en %"),
    ("var.inactif", "durée sans activité"),
    ("var.heure", "heure exacte, ex. 3 h 12"),
    ("var.du_matin", "« du matin » avant midi, sinon rien"),
    ("var.jour", "jour de la semaine"),
    ("var.session", "temps devant l'écran sans pause"),
    ("cat.content.nom", "Tout va bien"),
    ("cat.content.quand", "Le PC va bien, à toute heure (mélangé avec la catégorie du moment)."),
    ("cat.matin.nom", "Matin (5 h – 10 h)"),
    ("cat.matin.quand", "Le PC va bien, le matin en semaine."),
    ("cat.weekend_matin.nom", "Matin du week-end"),
    ("cat.weekend_matin.quand", "Le PC va bien, le samedi ou le dimanche matin."),
    ("cat.midi.nom", "Midi (11 h – 13 h)"),
    ("cat.midi.quand", "Le PC va bien, autour du repas de midi."),
    ("cat.apres_midi.nom", "Après-midi (14 h – 17 h)"),
    ("cat.apres_midi.quand", "Le PC va bien, l'après-midi."),
    ("cat.vendredi.nom", "Vendredi après-midi"),
    ("cat.vendredi.quand", "En plus de l'après-midi, le vendredi."),
    ("cat.soir.nom", "Soir (18 h – 21 h)"),
    ("cat.soir.quand", "Le PC va bien, en soirée."),
    ("cat.tard.nom", "Tard (22 h et après)"),
    ("cat.tard.quand", "Le PC va bien, tard le soir, avant la plage de nuit."),
    ("cat.nuit.nom", "Nuit, tu dors"),
    ("cat.nuit.quand", "Plage de nuit de seuils.json, sans activité depuis 2 min."),
    ("cat.nuit_debout.nom", "Nuit, tu es encore là"),
    ("cat.nuit_debout.quand", "Plage de nuit, et tu as bougé la souris ou tapé il y a moins de 2 min."),
    ("cat.sieste.nom", "Sieste"),
    ("cat.sieste.quand", "Le jour, après une longue inactivité : le blob s'est endormi."),
    ("cat.ennui.nom", "Ennui"),
    ("cat.ennui.quand", "Personne ne touche au PC depuis un moment."),
    ("cat.ram.nom", "RAM pleine"),
    ("cat.ram.quand", "La mémoire vive reste haute."),
    ("cat.cpu.nom", "CPU chargé"),
    ("cat.cpu.quand", "Le processeur reste très occupé."),
    ("cat.disque.nom", "Disque plein"),
    ("cat.disque.quand", "Le disque système est presque plein."),
    ("cat.pause.nom", "Longue session"),
    ("cat.pause.quand", "Plus de 2 h devant l'écran sans pause (une fois sur deux)."),
    ("cat.pause_nuit.nom", "Longue session, tard"),
    ("cat.pause_nuit.quand", "Pareil, mais tard le soir ou la nuit."),
    ("cat.jeu.nom", "Pendant un jeu"),
    ("cat.jeu.quand", "Un jeu ou une app plein écran est au premier plan."),
];

const EN: &[(&str, &str)] = &[
    ("menu.afficher", "Show the blob"),
    ("menu.cacher", "Hide the blob"),
    ("menu.taille", "Size"),
    ("menu.petit", "Small"),
    ("menu.moyen", "Medium"),
    ("menu.grand", "Large"),
    ("menu.phrases", "Phrases…"),
    ("menu.langue", "Language"),
    ("menu.francais", "Français"),
    ("menu.anglais", "English"),
    ("menu.a_propos", "About VoidBlob…"),
    ("menu.quitter", "Quit"),
    ("question.oui", "&Yes"),
    ("question.non", "&No"),
    ("apropos.titre", "About VoidBlob"),
    (
        "apropos.devise",
        "The blob watches over your machine, touches nothing, and blushes when the processor runs out of breath.",
    ),
    ("apropos.licence", "Free software under the GNU GPL, version 3 or later."),
    ("apropos.garantie", "Provided as is, without any warranty."),
    ("apropos.source", "Source code: {url}"),
    ("apropos.build", "Build: {origine}"),
    ("apropos.ouvrir", "Open the source code page in your browser?"),
    ("editeur.titre", "VoidBlob – Phrases"),
    ("editeur.categorie", "Category:"),
    ("editeur.phrase", "Phrase:"),
    ("editeur.ajouter", "Add"),
    ("editeur.remplacer", "Replace"),
    ("editeur.supprimer", "Delete"),
    ("editeur.essayer", "Try on the blob"),
    ("editeur.defaut", "Defaults"),
    ("editeur.variables", "Variables: {liste}"),
    ("editeur.fichier", "File: {chemin}"),
    ("editeur.aucune", "none of your own: the blob uses the default ones"),
    ("editeur.une", "1 phrase"),
    ("editeur.plusieurs", "{n} phrases"),
    ("editeur.enregistre", "Saved. The blob already uses these phrases."),
    ("editeur.echec", "Could not save {fichier}."),
    ("editeur.ecris_d_abord", "Type a phrase in the field first."),
    ("editeur.choisis_remplacer", "First pick the phrase to replace in the list."),
    ("editeur.choisis_supprimer", "First pick the phrase to delete in the list."),
    ("editeur.choisis_essai", "Pick a phrase in the list, or type one."),
    ("editeur.regarde", "Look at the blob: the bubble shows the phrase with the real values."),
    (
        "editeur.question_defaut",
        "Restore the default phrases for “{nom}”?\n\nYour phrases in this category will be replaced.",
    ),
    ("bulle.un_moment", "a while"),
    ("bulle.secondes", "a few seconds"),
    ("bulle.du_matin", ""),
    ("jour.0", "Sunday"),
    ("jour.1", "Monday"),
    ("jour.2", "Tuesday"),
    ("jour.3", "Wednesday"),
    ("jour.4", "Thursday"),
    ("jour.5", "Friday"),
    ("jour.6", "Saturday"),
    ("var.cpu", "CPU in %"),
    ("var.ram", "RAM in %"),
    ("var.disque", "disk in %"),
    ("var.inactif", "time without activity"),
    ("var.heure", "exact time, e.g. 3:12 AM"),
    ("var.du_matin", "empty in English (the time says AM)"),
    ("var.jour", "day of the week"),
    ("var.session", "screen time without a break"),
    ("cat.content.nom", "All is well"),
    ("cat.content.quand", "The PC is fine, at any time (mixed with the category of the moment)."),
    ("cat.matin.nom", "Morning (5 – 10 AM)"),
    ("cat.matin.quand", "The PC is fine, on a weekday morning."),
    ("cat.weekend_matin.nom", "Weekend morning"),
    ("cat.weekend_matin.quand", "The PC is fine, on Saturday or Sunday morning."),
    ("cat.midi.nom", "Midday (11 AM – 1 PM)"),
    ("cat.midi.quand", "The PC is fine, around lunchtime."),
    ("cat.apres_midi.nom", "Afternoon (2 – 5 PM)"),
    ("cat.apres_midi.quand", "The PC is fine, in the afternoon."),
    ("cat.vendredi.nom", "Friday afternoon"),
    ("cat.vendredi.quand", "On top of the afternoon ones, on Fridays."),
    ("cat.soir.nom", "Evening (6 – 9 PM)"),
    ("cat.soir.quand", "The PC is fine, in the evening."),
    ("cat.tard.nom", "Late (10 PM and after)"),
    ("cat.tard.quand", "The PC is fine, late in the evening, before the night hours."),
    ("cat.nuit.nom", "Night, you are asleep"),
    ("cat.nuit.quand", "Night hours from seuils.json, no activity for 2 min."),
    ("cat.nuit_debout.nom", "Night, you are still up"),
    ("cat.nuit_debout.quand", "Night hours, and you moved the mouse or typed less than 2 min ago."),
    ("cat.sieste.nom", "Nap"),
    ("cat.sieste.quand", "During the day, after a long idle time: the blob fell asleep."),
    ("cat.ennui.nom", "Boredom"),
    ("cat.ennui.quand", "Nobody has touched the PC for a while."),
    ("cat.ram.nom", "RAM full"),
    ("cat.ram.quand", "Memory use stays high."),
    ("cat.cpu.nom", "CPU busy"),
    ("cat.cpu.quand", "The processor stays very busy."),
    ("cat.disque.nom", "Disk full"),
    ("cat.disque.quand", "The system disk is almost full."),
    ("cat.pause.nom", "Long session"),
    ("cat.pause.quand", "Over 2 hours at the screen without a break (one time out of two)."),
    ("cat.pause_nuit.nom", "Long session, late"),
    ("cat.pause_nuit.quand", "Same, but late in the evening or at night."),
    ("cat.jeu.nom", "During a game"),
    ("cat.jeu.quand", "A game or a full-screen app is in the foreground."),
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn cles(d: &[(&'static str, &str)]) -> BTreeSet<&'static str> {
        let set: BTreeSet<_> = d.iter().map(|(k, _)| *k).collect();
        assert_eq!(set.len(), d.len(), "clé en double");
        set
    }

    #[test]
    fn fr_et_en_ont_exactement_les_memes_cles() {
        let (fr, en) = (cles(FR), cles(EN));
        let manque_en: Vec<_> = fr.difference(&en).collect();
        let manque_fr: Vec<_> = en.difference(&fr).collect();
        assert!(
            manque_en.is_empty() && manque_fr.is_empty(),
            "absentes en anglais : {manque_en:?}, en français : {manque_fr:?}"
        );
    }

    #[test]
    fn les_variables_d_un_texte_sont_les_memes_dans_les_deux_langues() {
        let vars = |s: &str| -> BTreeSet<String> {
            s.split('{').skip(1).filter_map(|r| r.split_once('}').map(|(v, _)| v.to_string())).collect()
        };
        for (k, fr) in FR {
            assert_eq!(vars(fr), vars(t_en(Langue::En, k)), "{k}");
        }
    }

    #[test]
    fn seul_du_matin_est_vide() {
        for (k, v) in FR.iter().chain(EN) {
            assert!(!v.trim().is_empty() || *k == "bulle.du_matin", "{k} vide");
        }
    }

    #[test]
    fn une_cle_inconnue_reste_visible() {
        assert_eq!(t_en(Langue::En, "pas.une.cle"), "pas.une.cle");
        assert_eq!(t_en(Langue::En, "menu.quitter"), "Quit");
        assert_eq!(t_en(Langue::Fr, "menu.quitter"), "Quitter");
    }
}
