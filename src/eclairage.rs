// Copyright (c) 2026 Mr-Aurevo-X. All rights reserved.
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0

//! Éclairage par pixel du corps du blob : un dôme éclairé par le haut à gauche.

use crate::couleur::Rvb;

/// Réglages de matière : intensité du reflet, de la lueur de bord et du noyau.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(not(test), allow(dead_code))]
pub struct Matiere {
    pub speculaire: f32,
    pub bord: f32,
    pub noyau: f32,
}

fn normaliser(v: [f32; 3]) -> [f32; 3] {
    let n = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    [v[0] / n, v[1] / n, v[2] / n]
}

fn produit(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Direction de la lumière (repère écran, y vers le bas) : en haut à gauche, vers nous.
fn lumiere() -> [f32; 3] {
    normaliser([-0.45, -0.55, 0.7])
}

/// Demi-vecteur entre la lumière et l'oeil (0, 0, 1), pour le reflet.
fn demi_vecteur() -> [f32; 3] {
    let l = lumiere();
    normaliser([l[0], l[1], l[2] + 1.0])
}

/// Normale unitaire d'un dôme de rayon `r` au point (`dx`, `dy`) relatif au centre.
/// Au-delà du bord, la distance est bornée à 1 ; `[0, 0, 1]` si `r <= 0`.
#[cfg_attr(not(test), allow(dead_code))]
pub fn normale_dome(dx: f32, dy: f32, r: f32) -> [f32; 3] {
    if r <= 0.0 {
        return [0.0, 0.0, 1.0];
    }
    let h = dx.hypot(dy);
    if h <= f32::EPSILON {
        return [0.0, 0.0, 1.0];
    }
    let d = (h / r).min(1.0);
    let nz = (1.0 - d * d).max(0.0).sqrt();
    [dx / h * d, dy / h * d, nz]
}

/// Couleur d'un pixel du corps : diffus, noyau, lueur de bord et reflet spéculaire.
/// Les composantes sont bornées à [0, 1].
#[cfg_attr(not(test), allow(dead_code))]
pub fn eclairer(n: [f32; 3], couleur: Rvb, claire: Rvb, m: &Matiere) -> Rvb {
    let nz = n[2];
    let diffus = 0.28 + 0.7 * produit(n, lumiere()).max(0.0);
    let noyau = m.noyau * 0.35 * nz * nz;
    let bord = m.bord * (1.0 - nz.max(0.0)).powf(2.4);
    let spec = m.speculaire * produit(n, demi_vecteur()).max(0.0).powf(46.0);
    let canal = |c: f32, cl: f32| (c * diffus + (1.0 - c) * noyau + cl * bord + spec).clamp(0.0, 1.0);
    Rvb(
        canal(couleur.0, claire.0),
        canal(couleur.1, claire.1),
        canal(couleur.2, claire.2),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::couleur::{Rvb, BLANC, CYAN, ROUGE};

    const M: Matiere = Matiere { speculaire: 0.85, bord: 0.85, noyau: 0.9 };
    fn lum(c: Rvb) -> f32 { c.0 + c.1 + c.2 }

    #[test]
    fn le_reflet_est_en_haut_a_gauche() {
        let r = 30.0;
        let haut_gauche = eclairer(normale_dome(-9.0, -11.0, r), CYAN, BLANC, &M);
        for (dx, dy) in [(9.0, 11.0), (0.0, 0.0), (20.0, -5.0), (-5.0, 20.0)] {
            assert!(lum(haut_gauche) > lum(eclairer(normale_dome(dx, dy, r), CYAN, BLANC, &M)));
        }
    }

    #[test]
    fn le_bord_est_plus_clair_que_le_flanc() {
        let flanc = eclairer(normale_dome(20.0, 12.0, 30.0), CYAN, BLANC, &M);
        let bord = eclairer(normale_dome(25.5, 15.3, 30.0), CYAN, BLANC, &M);
        assert!(lum(bord) > lum(flanc));
    }

    #[test]
    fn la_couleur_d_humeur_reste_dominante() {
        let c = eclairer(normale_dome(8.0, 8.0, 30.0), ROUGE, BLANC, &M);
        assert!(c.0 > c.1 && c.0 > c.2, "le rouge reste rouge : {c:?}");
    }

    #[test]
    fn normale_finie_au_centre_et_au_bord() {
        for (dx, dy, r) in [(0.0, 0.0, 30.0), (30.0, 0.0, 30.0), (45.0, 0.0, 30.0), (1.0, 1.0, 0.0)] {
            let n = normale_dome(dx, dy, r);
            assert!(n.iter().all(|v| v.is_finite()));
            assert!(((n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt() - 1.0).abs() < 1e-4);
        }
    }
}
