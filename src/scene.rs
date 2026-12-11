// Copyright (c) 2026 Mr-Aurevo-X. All rights reserved.
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0

//! Calcul pur de tout ce qu'il faut dessiner, dans un repère 100 × 100 (le côté de la fenêtre du blob).

use std::f32::consts::PI;

use crate::apparence::Apparence;
use crate::couleur::{couleur_stress, melanger, Rvb, BLANC};

pub const RAYON: f32 = 28.0;
pub const CX: f32 = 50.0;
pub const CY: f32 = 54.0;
/// Nombre de points du contour du corps.
const POINTS: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

const fn p(x: f32, y: f32) -> Point {
    Point { x, y }
}

/// Une courbe de Bézier cubique : deux points de contrôle puis le point d'arrivée.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cubique(pub Point, pub Point, pub Point);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Oeil {
    pub cx: f32,
    pub cy: f32,
    pub rx: f32,
    pub ry: f32,
}

/// Bouche : deux courbes quadratiques de `gauche` à `droite`, l'une par `haut`, l'autre par `bas`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bouche {
    pub gauche: Point,
    pub droite: Point,
    pub haut: Point,
    pub bas: Point,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Z {
    pub x: f32,
    pub y: f32,
    pub taille: f32,
    pub opacite: f32,
}

/// Forme du corps : centre, rayon de base, amplitude d'ondulation et temps,
/// de quoi retrouver le rayon déformé à n'importe quel angle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Forme {
    pub cx: f32,
    pub cy: f32,
    pub r: f32,
    pub ondulation: f32,
    pub t: f32,
}

impl Forme {
    /// Rayon du contour à l'angle `angle` : r·(1 + ondulation·déformation).
    #[cfg(test)]
    pub fn rayon_a(&self, angle: f32) -> f32 {
        self.r * (1.0 + self.ondulation * deformation(angle, self.t))
    }

    /// Version par direction de `rayon_a`, à préparer une fois par image.
    pub fn rayon_rapide(&self) -> RayonRapide {
        let (s2, c2) = (1.3 * self.t).sin_cos();
        let (s3, c3) = (-0.9 * self.t + 1.7).sin_cos();
        RayonRapide { r: self.r, ondulation: self.ondulation, c2: 0.6 * c2, s2: 0.6 * s2, c3: 0.4 * c3, s3: 0.4 * s3 }
    }
}

/// Rayon du contour par direction (cos, sin), sans `atan2` ni `sin` par appel.
/// Les identités sin 2a = 2·s·c, cos 2a = c² − s², sin 3a = 3s − 4s³, cos 3a = 4c³ − 3c
/// développent `deformation` : sin(ka + φ) = sin ka·cos φ + cos ka·sin φ, avec cos φ et sin φ
/// calculés une seule fois ici. Exact (à l'arrondi flottant près), pas une approximation.
#[derive(Clone, Copy, Debug)]
pub struct RayonRapide {
    r: f32,
    ondulation: f32,
    /// 0,6·cos φ₂, 0,6·sin φ₂, 0,4·cos φ₃, 0,4·sin φ₃.
    c2: f32,
    s2: f32,
    c3: f32,
    s3: f32,
}

impl RayonRapide {
    /// Rayon du contour dans la direction unitaire (`c`, `s`) = (cos θ, sin θ).
    pub fn rayon(&self, c: f32, s: f32) -> f32 {
        let (sin2, cos2) = (2.0 * s * c, c * c - s * s);
        let (sin3, cos3) = (s * (3.0 - 4.0 * s * s), c * (4.0 * c * c - 3.0));
        let d = sin2 * self.c2 + cos2 * self.s2 + sin3 * self.c3 + cos3 * self.s3;
        self.r * (1.0 + self.ondulation * d)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Scene {
    pub forme: Forme,
    /// Contour du corps : point de départ puis courbes fermées.
    pub corps_depart: Point,
    pub corps: [Cubique; POINTS],
    pub couleur: Rvb,
    pub couleur_claire: Rvb,
    pub opacite: f32,
    pub halo_r: f32,
    pub halo_opacite: f32,
    pub decalage: Point,
    pub yeux: [Oeil; 2],
    pub reflets: f32,
    /// Deux segments, un par sourcil.
    pub sourcils: [(Point, Point); 2],
    pub sourcils_opacite: f32,
    pub bouche: Bouche,
    pub joues_opacite: f32,
    pub joues_dx: f32,
    pub joues_cy: f32,
    pub joues_r: f32,
    pub zzz: [Z; 3],
}

/// Facteur de déformation (entre -1 et 1) du rayon à l'angle `angle` et au temps `t` (s).
pub fn deformation(angle: f32, t: f32) -> f32 {
    0.6 * (2.0 * angle + 1.3 * t).sin() + 0.4 * (3.0 * angle - 0.9 * t + 1.7).sin()
}

/// Points du contour autour de (cx, cy), rayon r ± r·ondulation.
pub fn contour(cx: f32, cy: f32, r: f32, t: f32, ondulation: f32) -> [Point; POINTS] {
    std::array::from_fn(|i| {
        let a = 2.0 * PI * i as f32 / POINTS as f32;
        let ri = r * (1.0 + ondulation * deformation(a, t));
        p(cx + ri * a.cos(), cy + ri * a.sin())
    })
}

/// Courbe fermée passant par tous les points (Catmull-Rom converti en Bézier cubiques).
pub fn courbe_fermee(pts: &[Point; POINTS]) -> [Cubique; POINTS] {
    let n = POINTS;
    std::array::from_fn(|i| {
        let (p0, p1, p2, p3) = (pts[(i + n - 1) % n], pts[i], pts[(i + 1) % n], pts[(i + 2) % n]);
        Cubique(
            p(p1.x + (p2.x - p0.x) / 6.0, p1.y + (p2.y - p0.y) / 6.0),
            p(p2.x - (p3.x - p1.x) / 6.0, p2.y - (p3.y - p1.y) / 6.0),
            p2,
        )
    })
}

/// Fermeture des paupières pendant un clignement (0 ouvert → 1 fermé → 0), durée en secondes.
pub fn fermeture_clignement(t: f32, debut: f32) -> f32 {
    const DUREE: f32 = 0.16;
    let q = (t - debut) / DUREE;
    if q <= 0.0 || q >= 1.0 {
        0.0
    } else {
        1.0 - (2.0 * q - 1.0).abs()
    }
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
pub fn calculer_scene(a: &Apparence, t: f32, clignement: f32, sursaut: f32) -> Scene {
    let souffle = 1.0 + a.resp_amplitude * (2.0 * PI * a.resp_vitesse * t).sin();
    let bond = (PI * sursaut).sin();
    let r = RAYON * a.echelle * souffle * (1.0 + 0.06 * bond);

    let tremble = a.tremblement * 0.7;
    let decalage =
        p(tremble * ((t * 47.0).sin() + 0.5 * (t * 83.0).sin()), tremble * 0.5 * (t * 61.0).sin() - 6.0 * bond);

    let baille = a.baille * bailler(t);
    let halete = a.halete * 0.35 * (0.5 + 0.5 * (2.0 * PI * 2.2 * t).sin());
    let ouverture_bouche = (a.bouche + halete + baille * 0.8 + 0.3 * bond).min(1.0);

    // Les yeux se plissent quand il bâille, se ferment quand il cligne, s'écarquillent au sursaut.
    let ouverture_yeux = (a.yeux * (1.0 - clignement) * (1.0 - 0.7 * baille) + 0.25 * bond).clamp(0.06, 1.25);
    let regard = a.regard * r * 0.14;
    let ex = r * 0.32;
    let ey = CY - r * 0.12;
    let (rx, ry) = (r * 0.085, r * 0.13 * ouverture_yeux);
    let yeux = [Oeil { cx: CX - ex + regard, cy: ey, rx, ry }, Oeil { cx: CX + ex + regard, cy: ey, rx, ry }];

    // Sourcils tristes : l'extrémité intérieure remonte.
    let sy = ey - r * 0.26;
    let sw = r * 0.13;
    let pente = r * 0.07 * a.tristesse;
    let sourcils = [
        (p(CX - ex - sw + regard, sy + pente), p(CX - ex + sw + regard, sy - pente)),
        (p(CX + ex - sw + regard, sy - pente), p(CX + ex + sw + regard, sy + pente)),
    ];

    // Bouche : deux courbes, confondues quand elle est fermée, écartées quand elle s'ouvre.
    let mx = CX + regard * 0.6;
    let my = CY + r * 0.28;
    let mw = r * 0.17 * (1.0 - 0.35 * ouverture_bouche);
    let courbe = a.sourire * r * 0.12;
    let h = ouverture_bouche * r * 0.2;
    let bouche = Bouche {
        gauche: p(mx - mw, my),
        droite: p(mx + mw, my),
        haut: p(mx, my + courbe - h),
        bas: p(mx, my + courbe + h),
    };

    let zzz = std::array::from_fn(|k| {
        let q = (t * 0.22 + k as f32 / 3.0).rem_euclid(1.0);
        Z {
            x: CX + r * 0.75 + q * 10.0,
            y: CY - r * 0.9 - q * 16.0,
            taille: 5.0 + q * 4.0,
            opacite: a.zzz * (PI * q).sin(),
        }
    });

    let pts = contour(CX, CY, r, t, a.ondulation);
    let couleur = couleur_stress(a.stress);
    Scene {
        forme: Forme { cx: CX, cy: CY, r, ondulation: a.ondulation, t },
        corps_depart: pts[0],
        corps: courbe_fermee(&pts),
        couleur,
        couleur_claire: melanger(couleur, BLANC, 0.45),
        opacite: a.opacite,
        halo_r: r * 1.6,
        halo_opacite: a.eclat,
        decalage,
        yeux,
        reflets: ((ouverture_yeux - 0.3) / 0.5).clamp(0.0, 1.0),
        sourcils,
        sourcils_opacite: a.tristesse,
        bouche,
        joues_opacite: a.joues * 0.55,
        joues_dx: r * 0.58,
        joues_cy: CY + r * 0.12,
        joues_r: r * 0.14,
        zzz,
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn le_rayon_par_direction_egale_rayon_a() {
        let f = Forme { cx: 0.0, cy: 0.0, r: 57.0, ondulation: 0.11, t: 12.34 };
        let rapide = f.rayon_rapide();
        for i in 0..2000 {
            let a = -PI + 2.0 * PI * i as f32 / 2000.0;
            let (s, c) = a.sin_cos();
            let ecart = (rapide.rayon(c, s) - f.rayon_a(a)).abs();
            assert!(ecart < 1e-3, "angle {a} : écart {ecart}");
        }
    }

    use super::*;
    use crate::apparence::apparence;
    use crate::humeur::Humeur;

    fn proche(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    #[test]
    fn sans_ondulation_le_contour_est_un_cercle() {
        for q in contour(50.0, 50.0, 20.0, 3.0, 0.0) {
            assert!(proche(((q.x - 50.0).powi(2) + (q.y - 50.0).powi(2)).sqrt(), 20.0));
        }
    }

    #[test]
    fn la_forme_redonne_le_contour() {
        let s = calculer_scene(&apparence(Humeur::Essouffle), 2.7, 0.0, 0.0);
        let pts = contour(s.forme.cx, s.forme.cy, s.forme.r, s.forme.t, s.forme.ondulation);
        for q in pts {
            let a = (q.y - s.forme.cy).atan2(q.x - s.forme.cx);
            let d = ((q.x - s.forme.cx).powi(2) + (q.y - s.forme.cy).powi(2)).sqrt();
            assert!(proche(d, s.forme.rayon_a(a)), "{d} contre {}", s.forme.rayon_a(a));
        }
    }

    #[test]
    fn la_deformation_reste_bornee() {
        for i in 0..200 {
            let d = deformation(i as f32 * 0.37, i as f32 * 0.11);
            assert!((-1.0..=1.0).contains(&d));
        }
    }

    #[test]
    fn la_courbe_passe_par_chaque_point_et_se_referme() {
        let pts = contour(50.0, 54.0, 28.0, 1.0, 0.05);
        let c = courbe_fermee(&pts);
        for i in 0..POINTS {
            assert_eq!(c[i].2, pts[(i + 1) % POINTS]);
        }
        assert_eq!(c[POINTS - 1].2, pts[0]);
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

    #[test]
    fn le_blob_tient_dans_sa_fenetre() {
        for h in Humeur::TOUTES {
            for i in 0..50 {
                let s = calculer_scene(&apparence(h), i as f32 * 0.13, 0.0, 1.0 - i as f32 / 50.0);
                for c in s.corps {
                    let (x, y) = (c.2.x + s.decalage.x, c.2.y + s.decalage.y);
                    assert!((0.0..=100.0).contains(&x) && (0.0..=100.0).contains(&y), "{h:?} sort : {x} {y}");
                }
            }
        }
    }

    #[test]
    fn endormi_les_zzz_montent_et_le_sourire_reste() {
        let s = calculer_scene(&apparence(Humeur::Endormi), 1.0, 0.0, 0.0);
        assert!(s.zzz.iter().any(|z| z.opacite > 0.3));
        let c = calculer_scene(&apparence(Humeur::Content), 1.0, 0.0, 0.0);
        assert!(c.zzz.iter().all(|z| z.opacite == 0.0));
        assert!(c.bouche.haut.y > c.bouche.gauche.y, "sourire : la courbe descend au milieu");
    }
}
