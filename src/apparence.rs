// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mr-Aurevo-X

//! Apparence du blob : un jeu de paramètres numériques, interpolés en douceur d'une humeur à l'autre.

use crate::humeur::Humeur;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Apparence {
    /// 0 = cyan calme, 1 = rouge.
    pub stress: f32,
    /// Taille du corps (1 = normale).
    pub echelle: f32,
    /// Respiration : fréquence (Hz) et amplitude relative du rayon.
    pub resp_vitesse: f32,
    pub resp_amplitude: f32,
    /// Déformation organique du contour.
    pub ondulation: f32,
    /// Intensité de la lueur autour du corps.
    pub eclat: f32,
    /// Opacité du corps.
    pub opacite: f32,
    /// Ouverture des yeux (0 = fermés).
    pub yeux: f32,
    /// Sourcils tristes (0 à 1).
    pub tristesse: f32,
    /// Direction du regard (-1 gauche, 1 droite).
    pub regard: f32,
    /// Courbure de la bouche (-1 triste, 1 sourire).
    pub sourire: f32,
    /// Ouverture de la bouche (0 à 1).
    pub bouche: f32,
    /// Joues tendues (0 à 1).
    pub joues: f32,
    /// Tremblement (0 à 1).
    pub tremblement: f32,
    /// Halètement : la bouche s'ouvre et se ferme vite (0 à 1).
    pub halete: f32,
    /// Bâillements réguliers (0 à 1).
    pub baille: f32,
    /// « z z z » qui montent (0 à 1).
    pub zzz: f32,
    /// Clignements des yeux (0 = jamais).
    pub cligne: f32,
}

const NB: usize = 18;

impl Apparence {
    fn champs(&self) -> [f32; NB] {
        [
            self.stress,
            self.echelle,
            self.resp_vitesse,
            self.resp_amplitude,
            self.ondulation,
            self.eclat,
            self.opacite,
            self.yeux,
            self.tristesse,
            self.regard,
            self.sourire,
            self.bouche,
            self.joues,
            self.tremblement,
            self.halete,
            self.baille,
            self.zzz,
            self.cligne,
        ]
    }

    fn depuis(c: [f32; NB]) -> Self {
        Self {
            stress: c[0],
            echelle: c[1],
            resp_vitesse: c[2],
            resp_amplitude: c[3],
            ondulation: c[4],
            eclat: c[5],
            opacite: c[6],
            yeux: c[7],
            tristesse: c[8],
            regard: c[9],
            sourire: c[10],
            bouche: c[11],
            joues: c[12],
            tremblement: c[13],
            halete: c[14],
            baille: c[15],
            zzz: c[16],
            cligne: c[17],
        }
    }
}

const BASE: Apparence = Apparence {
    stress: 0.0,
    echelle: 1.0,
    resp_vitesse: 0.22,
    resp_amplitude: 0.03,
    ondulation: 0.04,
    eclat: 0.6,
    opacite: 1.0,
    yeux: 1.0,
    tristesse: 0.0,
    regard: 0.0,
    sourire: 0.6,
    bouche: 0.0,
    joues: 0.0,
    tremblement: 0.0,
    halete: 0.0,
    baille: 0.0,
    zzz: 0.0,
    cligne: 1.0,
};

/// Apparence visée pour chaque humeur.
pub fn apparence(h: Humeur) -> Apparence {
    match h {
        Humeur::Content => BASE,
        Humeur::Gonfle => Apparence {
            stress: 0.3,
            echelle: 1.2,
            resp_vitesse: 0.3,
            ondulation: 0.015,
            sourire: -0.1,
            joues: 1.0,
            eclat: 0.7,
            ..BASE
        },
        Humeur::Essouffle => Apparence {
            stress: 1.0,
            resp_vitesse: 1.1,
            resp_amplitude: 0.05,
            ondulation: 0.07,
            eclat: 0.85,
            sourire: -0.2,
            bouche: 0.35,
            halete: 1.0,
            tremblement: 1.0,
            tristesse: 0.4,
            ..BASE
        },
        Humeur::Affame => Apparence {
            stress: 0.2,
            echelle: 0.84,
            resp_vitesse: 0.18,
            eclat: 0.45,
            yeux: 0.85,
            tristesse: 1.0,
            sourire: -0.5,
            bouche: 0.55,
            ..BASE
        },
        Humeur::Ennuye => {
            Apparence { resp_vitesse: 0.15, eclat: 0.45, yeux: 0.55, regard: 0.8, sourire: 0.0, baille: 1.0, ..BASE }
        }
        Humeur::Endormi => Apparence {
            resp_vitesse: 0.12,
            resp_amplitude: 0.045,
            ondulation: 0.025,
            eclat: 0.22,
            opacite: 0.75,
            yeux: 0.0,
            sourire: 0.1,
            bouche: 0.12,
            zzz: 1.0,
            cligne: 0.0,
            ..BASE
        },
        Humeur::VeilleJeu => Apparence {
            resp_amplitude: 0.0,
            ondulation: 0.02,
            eclat: 0.08,
            opacite: 0.3,
            yeux: 0.0,
            sourire: 0.1,
            bouche: 0.0,
            zzz: 0.0,
            cligne: 0.0,
            ..BASE
        },
    }
}

/// Images par seconde selon l'humeur : le pixel art n'en demande pas plus de 10 (ourlet rapide quand il
/// s'essouffle), moins quand il est calme, 0 en veille de jeu.
pub fn ips(h: Humeur) -> u32 {
    match h {
        Humeur::Essouffle => 10,
        Humeur::Endormi => 4,
        Humeur::VeilleJeu => 0,
        _ => 6,
    }
}

/// Rapproche `actuel` de `cible` après `dt` secondes, avec une constante de temps `tau` :
/// au bout de 3·tau, il reste moins de 5 % de l'écart.
pub fn rapprocher(actuel: Apparence, cible: Apparence, dt: f32, tau: f32) -> Apparence {
    let k = if tau <= 0.0 { 1.0 } else { 1.0 - (-dt / tau).exp() };
    let (a, c) = (actuel.champs(), cible.champs());
    Apparence::depuis(std::array::from_fn(|i| a[i] * (1.0 - k) + c[i] * k))
}

/// Plus grand écart entre deux apparences : sert à savoir si une transition est finie.
pub fn ecart(a: Apparence, b: Apparence) -> f32 {
    a.champs().iter().zip(b.champs()).map(|(x, y)| (x - y).abs()).fold(0.0, f32::max)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chaque_humeur_a_une_apparence_distincte() {
        for (i, a) in Humeur::TOUTES.iter().enumerate() {
            for b in &Humeur::TOUTES[i + 1..] {
                assert!(ecart(apparence(*a), apparence(*b)) > 0.05, "{a:?} et {b:?} se ressemblent trop");
            }
        }
    }

    #[test]
    fn les_signes_attendus() {
        assert_eq!(apparence(Humeur::Essouffle).stress, 1.0);
        assert!(apparence(Humeur::Gonfle).echelle > 1.0);
        assert!(apparence(Humeur::Affame).echelle < 1.0);
        assert_eq!(apparence(Humeur::Endormi).yeux, 0.0);
        assert!(apparence(Humeur::VeilleJeu).opacite < 0.5);
    }

    #[test]
    fn jamais_plus_de_10_images_par_seconde_et_rien_en_jeu() {
        assert!(Humeur::TOUTES.iter().all(|h| ips(*h) <= 10));
        assert_eq!(ips(Humeur::VeilleJeu), 0);
    }

    #[test]
    fn la_transition_converge_en_environ_550_ms() {
        let (a, b) = (apparence(Humeur::Content), apparence(Humeur::Essouffle));
        let mut x = a;
        for _ in 0..11 {
            x = rapprocher(x, b, 0.05, 0.18);
        }
        assert!(ecart(x, b) < 0.05 * ecart(a, b) + 1e-4);
        let un_pas = rapprocher(a, b, 0.05, 0.18);
        assert!(ecart(un_pas, b) > 0.5 * ecart(a, b), "pas de saut brutal");
        assert_eq!(rapprocher(a, b, 0.05, 0.0), b);
    }
}
