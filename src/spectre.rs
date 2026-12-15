// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mr-Aurevo-X

//! Le Spectre en pixel art : pose discrète tirée de l'apparence, puis grille de cases à peindre.
//!
//! Le sprite fait 16 colonnes ; la grille ajoute une case de contour tout autour.

use std::f32::consts::PI;

use crate::apparence::Apparence;
use crate::couleur::{couleur_stress, Rvb};

/// Largeur et hauteur de la grille, contour compris.
pub const COLONNES: i32 = 18;
pub const LIGNES: i32 = 14;
/// Côté de la fenêtre du blob, en cases, à échelle 1.
pub const CASES_FENETRE: f32 = 24.0;

/// Corps fixe du Spectre (`#` = corps), sans l'ourlet.
const CORPS: [&str; 10] = [
    ".....######.....",
    "...##########...",
    "..############..",
    ".##############.",
    ".##############.",
    ".##############.",
    ".##############.",
    ".##############.",
    ".##############.",
    ".##############.",
];

/// Ourlet : deux images de deux lignes, en alternance.
const OURLET: [[&str; 2]; 2] = [[".##.###.###.###.", ".#...#...#...#.."], [".###.###.###.##.", "..#...#...#...#."]];

/// Durée d'un clignement, en secondes.
const DUREE_CLIGNEMENT: f32 = 0.16;

/// Ligne des yeux, en coordonnées du masque.
const EY: i32 = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Yeux {
    Ouverts,
    MiClos,
    Fermes,
    /// `> <` : yeux plissés sous l'effort.
    Plisses,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bouche {
    Sourire,
    Neutre,
    Ouverte,
    Triste,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Case {
    Vide,
    Contour,
    Clair,
    Corps,
    Fonce,
    Reflet,
    Nuit,
    Joue,
    Sueur,
}

/// Un « z » du sommeil, en cases de grille (peut sortir de la grille vers le haut).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Zp {
    pub x: i32,
    pub y: i32,
    pub opacite: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    /// Image de l'ourlet : 0 ou 1.
    pub image: usize,
    /// Décalage en cases (tremblement, flottement, saut ; `dy < 0` = vers le haut).
    pub dx: i32,
    pub dy: i32,
    /// Regard : -1, 0 ou 1 case.
    pub regard: i32,
    pub yeux: Yeux,
    pub bouche: Bouche,
    pub joues: bool,
    pub sourcils: bool,
    /// Ligne (du masque) de la goutte de sueur.
    pub sueur: Option<i32>,
    pub zzz: [Zp; 3],
    pub couleur: Rvb,
    pub opacite: f32,
    pub echelle: f32,
    pub halo: f32,
}

/// Fermeture des paupières pendant un clignement (0 ouvert → 1 fermé → 0), durée en secondes.
pub fn fermeture_clignement(t: f32, debut: f32) -> f32 {
    let q = (t - debut) / DUREE_CLIGNEMENT;
    if q <= 0.0 || q >= 1.0 {
        0.0
    } else {
        1.0 - (2.0 * q - 1.0).abs()
    }
}

/// Début à donner à un clignement lancé à l'image de l'instant `t` : cette image tombe au milieu du
/// clignement (yeux fermés), sinon à 6 images/s aucune image ne tomberait dans ses 0,16 s.
pub fn debut_clignement(t: f32) -> f32 {
    t - DUREE_CLIGNEMENT / 2.0
}

/// Intensité du bâillement (0 à 1), un bâillement d'environ 2 s toutes les 11 s.
pub fn bailler(t: f32) -> f32 {
    let phase = t.rem_euclid(11.0) / 11.0;
    if phase < 0.82 {
        0.0
    } else {
        (PI * (phase - 0.82) / 0.18).sin()
    }
}

/// `a` : apparence courante (déjà interpolée) ; `t` : temps en secondes ;
/// `clignement` : fermeture due au clignement (0 à 1) ; `sursaut` : réaction au clic (0 à 1, décroît).
pub fn poser(a: &Apparence, t: f32, clignement: f32, sursaut: f32) -> Pose {
    let baille = a.baille * bailler(t);
    let flotte = a.resp_amplitude > 0.005 && (2.0 * PI * a.resp_vitesse * t).sin() > 0.0;
    let dy = -(3.0 * (PI * sursaut).sin()).round() as i32 - flotte as i32;
    let dx = if a.tremblement > 0.5 {
        if (t * 12.0).floor() as i64 % 2 == 0 {
            1
        } else {
            -1
        }
    } else {
        0
    };

    let o = a.yeux * (1.0 - clignement) * (1.0 - 0.7 * baille);
    let yeux = if o < 0.15 {
        Yeux::Fermes
    } else if a.stress > 0.7 && a.halete > 0.5 {
        Yeux::Plisses
    } else if o < 0.7 {
        Yeux::MiClos
    } else {
        Yeux::Ouverts
    };

    let ouverture = a.bouche + a.halete * 0.35 * (0.5 + 0.5 * (2.0 * PI * 2.2 * t).sin()) + 0.8 * baille;
    let bouche = if ouverture > 0.3 {
        Bouche::Ouverte
    } else if a.sourire > 0.3 {
        Bouche::Sourire
    } else if a.sourire < -0.3 {
        Bouche::Triste
    } else {
        Bouche::Neutre
    };

    let zzz = std::array::from_fn(|k| {
        let q = (t * 0.22 + k as f32 / 3.0).rem_euclid(1.0);
        Zp { x: 14 + (3.0 * q).round() as i32, y: 1 - (6.0 * q).round() as i32, opacite: a.zzz * (PI * q).sin() }
    });

    Pose {
        image: (t * (1.0 + 3.0 * a.resp_vitesse)).floor().rem_euclid(2.0) as usize,
        dx,
        dy,
        regard: a.regard.round().clamp(-1.0, 1.0) as i32,
        yeux,
        bouche,
        joues: a.joues > 0.5,
        sourcils: a.tristesse > 0.5,
        sueur: (a.halete > 0.5).then(|| 3 + ((t * 3.0).floor() as i64).rem_euclid(3) as i32),
        zzz,
        couleur: couleur_stress(a.stress),
        opacite: a.opacite,
        echelle: a.echelle,
        halo: a.eclat,
    }
}

/// Cases du sprite, contour compris : `COLONNES × LIGNES`.
pub struct Grille {
    cases: Vec<Case>,
}

impl Grille {
    /// Case en (x, y) ; `Vide` hors de la grille.
    pub fn case(&self, x: i32, y: i32) -> Case {
        if (0..COLONNES).contains(&x) && (0..LIGNES).contains(&y) {
            self.cases[(y * COLONNES + x) as usize]
        } else {
            Case::Vide
        }
    }

    fn poser(&mut self, x: i32, y: i32, c: Case) {
        if (0..COLONNES).contains(&x) && (0..LIGNES).contains(&y) {
            self.cases[(y * COLONNES + x) as usize] = c;
        }
    }

    /// Pose une case du visage, en coordonnées du masque.
    fn visage(&mut self, x: i32, y: i32, c: Case) {
        self.poser(x + 1, y + 1, c);
    }
}

pub fn grille(p: &Pose) -> Grille {
    let masque: Vec<&str> = CORPS.iter().chain(OURLET[p.image % 2].iter()).copied().collect();
    let corps = |x: i32, y: i32| {
        y >= 0 && x >= 0 && (y as usize) < masque.len() && masque[y as usize].as_bytes().get(x as usize) == Some(&b'#')
    };
    let mut g = Grille { cases: vec![Case::Vide; (COLONNES * LIGNES) as usize] };
    for gy in 0..LIGNES {
        for gx in 0..COLONNES {
            let (x, y) = (gx - 1, gy - 1);
            let c = if corps(x, y) {
                if !corps(x, y + 1) || (!corps(x + 1, y) && y > 2) {
                    Case::Fonce
                } else if !corps(x, y - 1) && x < 9 {
                    Case::Clair
                } else {
                    Case::Corps
                }
            } else if corps(x - 1, y) || corps(x + 1, y) || corps(x, y - 1) || corps(x, y + 1) {
                Case::Contour
            } else {
                Case::Vide
            };
            g.poser(gx, gy, c);
        }
    }

    // Reflet en haut à gauche.
    let l = CORPS[0].find('#').unwrap_or(0) as i32;
    g.visage(l + 2, 1, Case::Reflet);
    g.visage(l + 1, 2, Case::Reflet);
    g.visage(l + 2, 2, Case::Clair);

    let r = p.regard;
    match p.yeux {
        Yeux::Ouverts => {
            for (x, y) in [(5 + r, EY), (5 + r, EY + 1), (10 + r, EY), (10 + r, EY + 1)] {
                g.visage(x, y, Case::Nuit);
            }
        }
        Yeux::MiClos => {
            // Paupière lourde en haut, pupille dessous.
            for (x, y) in [(4 + r, EY), (5 + r, EY), (5 + r, EY + 1), (10 + r, EY), (11 + r, EY), (10 + r, EY + 1)] {
                g.visage(x, y, Case::Nuit);
            }
        }
        Yeux::Fermes => {
            for x in [4 + r, 5 + r, 10 + r, 11 + r] {
                g.visage(x, EY + 1, Case::Nuit);
            }
        }
        Yeux::Plisses => {
            for (x, y) in [(4, EY), (5, EY + 1), (4, EY + 2), (11, EY), (10, EY + 1), (11, EY + 2)] {
                g.visage(x, y, Case::Nuit);
            }
        }
    }
    let bouche: &[(i32, i32)] = match p.bouche {
        Bouche::Sourire => &[(6, EY + 3), (7, EY + 4), (8, EY + 4), (9, EY + 3)],
        Bouche::Neutre => &[(7, EY + 3), (8, EY + 3)],
        Bouche::Ouverte => &[(7, EY + 3), (8, EY + 3), (7, EY + 4), (8, EY + 4)],
        Bouche::Triste => &[(6, EY + 4), (7, EY + 3), (8, EY + 3), (9, EY + 4)],
    };
    for &(x, y) in bouche {
        g.visage(x, y, Case::Nuit);
    }
    if p.joues {
        g.visage(3, EY + 2, Case::Joue);
        g.visage(12, EY + 2, Case::Joue);
    }
    if p.sourcils {
        g.visage(4, EY - 1, Case::Nuit);
        g.visage(11, EY - 1, Case::Nuit);
    }
    if let Some(ligne) = p.sueur {
        g.visage(13, ligne, Case::Sueur);
    }
    g
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apparence::apparence;
    use crate::couleur::couleur_stress;
    use crate::humeur::Humeur;

    fn proche(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    fn pose(h: Humeur) -> Pose {
        poser(&apparence(h), 1.0, 0.0, 0.0)
    }

    #[test]
    fn chaque_humeur_a_sa_pose() {
        let c = pose(Humeur::Content);
        assert_eq!((c.yeux, c.bouche), (Yeux::Ouverts, Bouche::Sourire));
        assert!(pose(Humeur::Gonfle).joues);
        let e = pose(Humeur::Essouffle);
        assert_eq!(e.yeux, Yeux::Plisses);
        assert!(e.sueur.is_some());
        assert_eq!(e.couleur, couleur_stress(1.0));
        let a = pose(Humeur::Affame);
        assert!(a.sourcils);
        assert!(a.echelle < 1.0);
        assert_eq!(pose(Humeur::Ennuye).yeux, Yeux::MiClos);
        let d = pose(Humeur::Endormi);
        assert_eq!(d.yeux, Yeux::Fermes);
        assert!(d.zzz.iter().any(|z| z.opacite > 0.3));
        assert!(pose(Humeur::VeilleJeu).opacite < 0.5);
    }

    #[test]
    fn le_clignement_ferme_les_yeux() {
        for h in [Humeur::Content, Humeur::Ennuye, Humeur::Gonfle] {
            assert_eq!(poser(&apparence(h), 1.0, 1.0, 0.0).yeux, Yeux::Fermes, "{h:?}");
        }
    }

    #[test]
    fn l_ourlet_a_deux_images() {
        let mut p = pose(Humeur::Content);
        p.image = 0;
        let g0 = grille(&p);
        p.image = 1;
        let g1 = grille(&p);
        assert!((0..LIGNES).any(|y| (0..COLONNES).any(|x| g0.case(x, y) != g1.case(x, y))));
    }

    #[test]
    fn le_contour_entoure_tout_le_corps() {
        for h in Humeur::TOUTES {
            let g = grille(&pose(h));
            for y in 0..LIGNES {
                for x in 0..COLONNES {
                    let c = g.case(x, y);
                    if c != Case::Vide && c != Case::Contour {
                        for (vx, vy) in [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)] {
                            assert_ne!(g.case(vx, vy), Case::Vide, "{h:?} ({x},{y})");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn le_visage_est_dans_le_corps() {
        let g = grille(&pose(Humeur::Content));
        assert_eq!(g.case(6, 5), Case::Nuit);
        assert_eq!(g.case(11, 5), Case::Nuit);
        assert_eq!(g.case(0, 0), Case::Vide);
    }

    #[test]
    fn le_clignement_se_voit_a_la_cadence_reelle() {
        // L'image qui lance le clignement le montre ; la suivante (6 ips) rouvre les yeux.
        let t = 3.0;
        let debut = debut_clignement(t);
        assert!(proche(fermeture_clignement(t, debut), 1.0));
        assert_eq!(poser(&apparence(Humeur::Content), t, fermeture_clignement(t, debut), 0.0).yeux, Yeux::Fermes);
        assert_eq!(fermeture_clignement(t + 1.0 / 6.0, debut), 0.0);
    }

    #[test]
    fn mi_clos_et_fermes_se_dessinent_differemment() {
        let mut p = pose(Humeur::Content);
        p.yeux = Yeux::MiClos;
        let g1 = grille(&p);
        p.yeux = Yeux::Fermes;
        let g2 = grille(&p);
        assert!((0..LIGNES).any(|y| (0..COLONNES).any(|x| g1.case(x, y) != g2.case(x, y))));
    }

    #[test]
    fn le_saut_monte_le_spectre() {
        assert!(poser(&apparence(Humeur::Content), 1.0, 0.0, 0.5).dy <= -3);
    }

    #[test]
    fn le_clignement_ferme_puis_rouvre() {
        assert_eq!(fermeture_clignement(0.0, 1.0), 0.0);
        assert!(proche(fermeture_clignement(1.08, 1.0), 1.0));
        assert_eq!(fermeture_clignement(1.2, 1.0), 0.0);
    }

    #[test]
    fn le_baillement_est_rare() {
        assert_eq!(bailler(3.0), 0.0);
        assert!(bailler(10.0) > 0.9);
    }
}
