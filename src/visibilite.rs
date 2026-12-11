// Copyright (c) 2026 Mr-Aurevo-X. All rights reserved.
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0

//! Qui décide si la fenêtre est visible : l'utilisateur (icône de notification) et la veille de jeu.

use crate::humeur::Humeur;

/// En veille de jeu, la fenêtre est cachée : une fenêtre « toujours au-dessus » posée sur
/// un jeu en plein écran peut lui faire perdre son mode d'affichage direct, donc des images.
pub fn visible_voulue(cache_par_utilisateur: bool, humeur: Humeur) -> bool {
    !cache_par_utilisateur && humeur != Humeur::VeilleJeu
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_fenetre_se_cache_en_jeu_ou_sur_demande() {
        assert!(visible_voulue(false, Humeur::Content));
        assert!(visible_voulue(false, Humeur::Endormi));
        assert!(!visible_voulue(false, Humeur::VeilleJeu));
        assert!(!visible_voulue(true, Humeur::Content));
        assert!(!visible_voulue(true, Humeur::VeilleJeu));
    }
}
