// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mr-Aurevo-X

//! Éclairage par pixel du corps du blob : un dôme éclairé par le haut à gauche.

use crate::couleur::Rvb;

/// Réglages de matière : intensité du reflet, de la lueur de bord et du noyau.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Matiere {
    pub speculaire: f32,
    pub bord: f32,
    pub noyau: f32,
}

#[cfg(test)]
fn normaliser(v: [f32; 3]) -> [f32; 3] {
    let n = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    [v[0] / n, v[1] / n, v[2] / n]
}

fn produit(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Direction de la lumière (repère écran, y vers le bas) : en haut à gauche, vers nous, comme une
/// lampe de bureau penchée sur un bocal de gelée : le reflet se pose donc en haut à gauche du corps.
/// C'est (-0,45, -0,55, 0,7) normalisé ; un test vérifie la valeur.
const LUMIERE: [f32; 3] = [-0.451_129_2, -0.551_380_2, 0.701_756_6];

/// Demi-vecteur entre la lumière et l'oeil (0, 0, 1), pour le reflet : (L + (0, 0, 1)) normalisé.
const DEMI_VECTEUR: [f32; 3] = [-0.244_532_9, -0.298_873_5, 0.922_430_7];

/// En dessous de n·H = 0,88, le reflet vaut moins de 1/255 et ne change aucun octet :
/// seuil = (1/255/speculaire)^(1/46) ≈ 0,8896 pour 0,85 et 0,8866 pour 1 ; 0,88 reste en dessous
/// pour toute intensité jusqu'à 1,4 (0,88^46 ≈ 0,0028 < 1/255).
const SEUIL_REFLET: f32 = 0.88;

/// Normale unitaire d'un dôme de rayon `r` au point (`dx`, `dy`) relatif au centre.
/// Au-delà du bord, la distance est bornée à 1 ; `[0, 0, 1]` si `r <= 0`.
#[cfg(test)]
pub fn normale_dome(dx: f32, dy: f32, r: f32) -> [f32; 3] {
    normale_dome_h(dx, dy, dx.hypot(dy), r)
}

/// Comme `normale_dome`, avec la distance `h = hypot(dx, dy)` déjà calculée par l'appelant.
pub fn normale_dome_h(dx: f32, dy: f32, h: f32, r: f32) -> [f32; 3] {
    if r <= 0.0 {
        return [0.0, 0.0, 1.0];
    }
    if h <= f32::EPSILON {
        return [0.0, 0.0, 1.0];
    }
    let d = (h / r).min(1.0);
    let nz = (1.0 - d * d).max(0.0).sqrt();
    [dx / h * d, dy / h * d, nz]
}

/// x^2,4 sur [0, 1] par table de 513 valeurs et interpolation linéaire (écart < 2e-6) :
/// évite un `powf` par pixel. Au-delà de [0, 1], x est borné.
fn puissance_2_4(x: f32) -> f32 {
    static TABLE: std::sync::LazyLock<[f32; 513]> =
        std::sync::LazyLock::new(|| std::array::from_fn(|i| (i as f32 / 512.0).powf(2.4)));
    let p = x.clamp(0.0, 1.0) * 512.0;
    let i = (p as usize).min(511);
    let f = p - i as f32;
    TABLE[i] + (TABLE[i + 1] - TABLE[i]) * f
}

/// x^46 par carrés successifs : 46 = 32 + 8 + 4 + 2.
fn puissance_46(x: f32) -> f32 {
    let x2 = x * x;
    let x4 = x2 * x2;
    let x8 = x4 * x4;
    let x16 = x8 * x8;
    let x32 = x16 * x16;
    x32 * x8 * x4 * x2
}

/// Couleur d'un pixel du corps : diffus, noyau, lueur de bord et reflet spéculaire.
/// Les composantes sont bornées à [0, 1].
pub fn eclairer(n: [f32; 3], couleur: Rvb, claire: Rvb, m: &Matiere) -> Rvb {
    let nz = n[2];
    let diffus = 0.28 + 0.7 * produit(n, LUMIERE).max(0.0);
    let noyau = m.noyau * 0.35 * nz * nz;
    let bord = m.bord * puissance_2_4(1.0 - nz.max(0.0));
    let nh = produit(n, DEMI_VECTEUR);
    let spec = if nh > SEUIL_REFLET { m.speculaire * puissance_46(nh) } else { 0.0 };
    let canal = |c: f32, cl: f32| (c * diffus + (1.0 - c) * noyau + cl * bord + spec).clamp(0.0, 1.0);
    Rvb(canal(couleur.0, claire.0), canal(couleur.1, claire.1), canal(couleur.2, claire.2))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::couleur::{Rvb, BLANC, CYAN, ROUGE};

    const M: Matiere = Matiere { speculaire: 0.85, bord: 0.85, noyau: 0.9 };
    fn lum(c: Rvb) -> f32 {
        c.0 + c.1 + c.2
    }

    #[test]
    fn les_constantes_de_lumiere_sont_les_vecteurs_normalises() {
        let l = normaliser([-0.45, -0.55, 0.7]);
        let h = normaliser([l[0], l[1], l[2] + 1.0]);
        for i in 0..3 {
            assert!((LUMIERE[i] - l[i]).abs() < 1e-6, "L[{i}]");
            assert!((DEMI_VECTEUR[i] - h[i]).abs() < 1e-6, "H[{i}]");
        }
    }

    #[test]
    fn la_puissance_2_4_tabulee_reste_exacte() {
        for i in 0..=2000 {
            let x = i as f32 / 2000.0;
            assert!((puissance_2_4(x) - x.powf(2.4)).abs() < 1e-5, "x = {x}");
        }
    }

    #[test]
    fn la_puissance_46_et_le_seuil_du_reflet_sont_exacts() {
        for i in 0..=100 {
            let x = i as f32 / 100.0;
            assert!((puissance_46(x) - x.powf(46.0)).abs() < 1e-5, "x = {x}");
        }
        assert!(M.speculaire * SEUIL_REFLET.powf(46.0) < 1.0 / 255.0);
    }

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
