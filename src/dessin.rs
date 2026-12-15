// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mr-Aurevo-X

//! Rendu de la scène en pixels avec tiny-skia : le blob, la bulle et l'icône. Tout est dessiné en code.

use ab_glyph::{point, Font, FontVec, PxScale, ScaleFont};
use tiny_skia::{
    Color, FillRule, FilterQuality, GradientStop, LineCap, LineJoin, Paint, Path, PathBuilder, Pixmap, PixmapPaint,
    Point, PremultipliedColorU8, RadialGradient, Rect, SpreadMode, Stroke, Transform,
};

use crate::couleur::{hex, melanger, Rvb, BLANC, NUIT};
use crate::spectre::{grille, poser, Case, Pose, CASES_FENETRE, COLONNES, LIGNES};

fn couleur(c: Rvb, a: f32) -> Color {
    Color::from_rgba(c.0, c.1, c.2, a.clamp(0.0, 1.0)).unwrap_or(Color::TRANSPARENT)
}

fn pinceau(c: Rvb, a: f32) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color(couleur(c, a));
    p.anti_alias = true;
    p
}

fn trait_rond(largeur: f32) -> Stroke {
    Stroke { width: largeur, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Stroke::default() }
}

/// Couleur d'une case du Spectre, d'après sa couleur de base.
fn teinte(c: Case, couleur: Rvb) -> Option<Rvb> {
    Some(match c {
        Case::Vide => return None,
        Case::Contour => melanger(couleur, NUIT, 0.75),
        Case::Fonce => melanger(couleur, NUIT, 0.35),
        Case::Corps => couleur,
        Case::Clair => melanger(couleur, BLANC, 0.4),
        Case::Reflet | Case::Sueur => melanger(couleur, BLANC, 0.85),
        Case::Nuit => NUIT,
        Case::Joue => JOUE,
    })
}

const JOUE: Rvb = hex(0xe86b7a);

/// Peint la grille du Spectre, une case = un carré plein de `c` pixels, coin haut gauche en (ox, oy).
/// Les cases ne se chevauchent pas : un corps translucide ne laisse rien voir au travers.
fn peindre_grille(px: &mut Pixmap, p: &Pose, ox: i32, oy: i32, c: i32) {
    let g = grille(p);
    for y in 0..LIGNES {
        for x in 0..COLONNES {
            let Some(rvb) = teinte(g.case(x, y), p.couleur) else { continue };
            if let Some(r) = Rect::from_xywh((ox + x * c) as f32, (oy + y * c) as f32, c as f32, c as f32) {
                let mut pinceau = pinceau(rvb, p.opacite);
                pinceau.anti_alias = false;
                px.fill_rect(r, &pinceau, Transform::identity(), None);
            }
        }
    }
}

/// Dessine le Spectre dans `cadre`, dans un carré de côté `cote` pixels dont le coin haut gauche est (x0, y0).
pub fn dessiner_spectre(cadre: &mut Pixmap, p: &Pose, x0: f32, y0: f32, cote: f32) {
    let c = ((cote / CASES_FENETRE) * p.echelle).floor().max(1.0) as i32;
    let ox = (x0 + cote / 2.0).round() as i32 - COLONNES * c / 2 + p.dx * c;
    // Bas du Spectre à 86 % du côté, comme l'ancien blob : la bulle placée dessous commence à 90 %.
    // Rien ne monte au-dessus de 17 % : la bulle placée dessus finit à 12 %, plus sa queue (7 px à 96 ppp).
    let plafond = (y0 + cote * 0.17).round() as i32;
    let oy = ((y0 + cote * 0.86).round() as i32 - LIGNES * c + p.dy * c).max(plafond);

    // Halo : un dégradé radial qui s'éteint avant le bord de la fenêtre.
    if p.halo >= 0.005 {
        let (hx, hy) = ((ox + COLONNES * c / 2) as f32, (oy + LIGNES * c / 2) as f32);
        let bord = (hx - x0).min(x0 + cote - hx).min(hy - y0).min(y0 + cote - hy) - 1.0;
        let rayon = (0.62 * (COLONNES * c) as f32).min(bord);
        let stops = vec![
            GradientStop::new(0.0, couleur(p.couleur, 0.35 * p.halo)),
            GradientStop::new(1.0, couleur(p.couleur, 0.0)),
        ];
        let centre = Point::from_xy(hx, hy);
        if rayon > 1.0 {
            if let (Some(shader), Some(cercle)) = (
                RadialGradient::new(centre, centre, rayon, stops, SpreadMode::Pad, Transform::identity()),
                PathBuilder::from_circle(hx, hy, rayon),
            ) {
                let pinceau = Paint { shader, anti_alias: true, ..Paint::default() };
                cadre.fill_path(&cercle, &pinceau, FillRule::Winding, Transform::identity(), None);
            }
        }
    }

    peindre_grille(cadre, p, ox, oy, c);

    // « z » : un Z de 3 × 3 demi-cases, qui monte et s'efface.
    let d = (c / 2).max(1);
    let clair = teinte(Case::Clair, p.couleur).unwrap_or(p.couleur);
    for z in &p.zzz {
        if z.opacite < 0.01 || oy + z.y * c < plafond {
            continue;
        }
        let mut pinceau = pinceau(clair, z.opacite);
        pinceau.anti_alias = false;
        for (i, j) in [(0, 0), (1, 0), (2, 0), (1, 1), (0, 2), (1, 2), (2, 2)] {
            if let Some(r) =
                Rect::from_xywh((ox + z.x * c + i * d) as f32, (oy + z.y * c + j * d) as f32, d as f32, d as f32)
            {
                cadre.fill_rect(r, &pinceau, Transform::identity(), None);
            }
        }
    }
}

/// Où poser la bulle dans la fenêtre agrandie, en pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlanBulle {
    /// Taille de la fenêtre.
    pub largeur: u32,
    pub hauteur: u32,
    /// Coin haut gauche et côté du blob dans la fenêtre.
    pub blob_x: f32,
    pub blob_y: f32,
    pub cote: f32,
    /// Bulle sous le blob (pas la place au-dessus).
    pub en_bas: bool,
    /// Échelle d'affichage (1 = 96 ppp).
    pub k: f32,
}

const TEXTE: Rvb = hex(0xdce8ef);
const TAILLE_TEXTE: f32 = 12.5;
const INTERLIGNE: f32 = 1.35;

fn largeur_mot<F: Font, S: ScaleFont<F>>(f: &S, mot: &str) -> f32 {
    let mut l = 0.0;
    let mut avant = None;
    for c in mot.chars() {
        let id = f.glyph_id(c);
        if let Some(a) = avant {
            l += f.kern(a, id);
        }
        l += f.h_advance(id);
        avant = Some(id);
    }
    l
}

/// Coupe le texte en lignes d'au plus `max` pixels, aux espaces ordinaires seulement
/// (l'espace insécable garde « 88 % » ensemble).
pub fn couper(texte: &str, max: f32, mesure: impl Fn(&str) -> f32) -> Vec<String> {
    let mut lignes: Vec<String> = Vec::new();
    let mut ligne = String::new();
    for mot in texte.split(' ').filter(|m| !m.is_empty()) {
        let essai = if ligne.is_empty() { mot.to_string() } else { format!("{ligne} {mot}") };
        if !ligne.is_empty() && mesure(&essai) > max {
            lignes.push(std::mem::replace(&mut ligne, mot.to_string()));
        } else {
            ligne = essai;
        }
    }
    if !ligne.is_empty() {
        lignes.push(ligne);
    }
    lignes
}

fn rectangle_arrondi(x: f32, y: f32, w: f32, h: f32, r: f32) -> Option<Path> {
    let r = r.min(w / 2.0).min(h / 2.0);
    let mut pb = PathBuilder::new();
    pb.move_to(x + r, y);
    pb.line_to(x + w - r, y);
    pb.quad_to(x + w, y, x + w, y + r);
    pb.line_to(x + w, y + h - r);
    pb.quad_to(x + w, y + h, x + w - r, y + h);
    pb.line_to(x + r, y + h);
    pb.quad_to(x, y + h, x, y + h - r);
    pb.line_to(x, y + r);
    pb.quad_to(x, y, x + r, y);
    pb.close();
    pb.finish()
}

/// Pose une couleur `c` d'opacité `a` (0 à 1) sur le pixel prémultiplié `d` (source-over).
fn composer(d: PremultipliedColorU8, c: Rvb, a: f32) -> PremultipliedColorU8 {
    let a = a.min(1.0);
    let melange = |s: f32, d: u8| ((s * a * 255.0) + d as f32 * (1.0 - a)).round().clamp(0.0, 255.0) as u8;
    let alpha = melange(1.0, d.alpha());
    let (r, g, b) = (melange(c.0, d.red()), melange(c.1, d.green()), melange(c.2, d.blue()));
    PremultipliedColorU8::from_rgba(r.min(alpha), g.min(alpha), b.min(alpha), alpha).unwrap_or(d)
}

/// Ajoute une couleur `c` d'opacité `a` sur un pixel prémultiplié.
fn poser_pixel(px: &mut Pixmap, x: i32, y: i32, c: Rvb, a: f32) {
    if x < 0 || y < 0 || x >= px.width() as i32 || y >= px.height() as i32 || a <= 0.0 {
        return;
    }
    let i = (y as u32 * px.width() + x as u32) as usize;
    let d = px.pixels()[i];
    px.pixels_mut()[i] = composer(d, c, a);
}

/// Place qu'il faut au-dessus (ou au-dessous) du blob pour ce texte, queue et marge comprises,
/// dans une fenêtre de `largeur` pixels.
pub fn hauteur_bulle(police: &FontVec, texte: &str, largeur: u32, k: f32) -> f32 {
    let f = police.as_scaled(PxScale::from(TAILLE_TEXTE * k));
    let marge = 6.0 * k;
    let (pad_x, pad_y, bord) = (11.0 * k, 7.0 * k, 1.0 * k);
    let w = largeur as f32 - 2.0 * marge;
    let n = couper(texte, w - 2.0 * (pad_x + bord), |l| largeur_mot(&f, l)).len().max(1);
    n as f32 * TAILLE_TEXTE * INTERLIGNE * k + 2.0 * (pad_y + bord) + 7.0 * k + marge
}

/// Dessine la bulle (sans le blob) dans une image de la taille de la fenêtre agrandie.
pub fn dessiner_bulle(police: &FontVec, texte: &str, plan: &PlanBulle) -> Option<Pixmap> {
    let k = plan.k;
    let mut px = Pixmap::new(plan.largeur, plan.hauteur)?;
    let f = police.as_scaled(PxScale::from(TAILLE_TEXTE * k));
    let marge = 6.0 * k;
    let (pad_x, pad_y, bord) = (11.0 * k, 7.0 * k, 1.0 * k);
    let w = plan.largeur as f32 - 2.0 * marge;
    let lignes = couper(texte, w - 2.0 * (pad_x + bord), |l| largeur_mot(&f, l));
    let lh = TAILLE_TEXTE * INTERLIGNE * k;
    let h = lignes.len() as f32 * lh + 2.0 * (pad_y + bord);
    let queue = 7.0 * k;
    let y = if plan.en_bas { plan.blob_y + plan.cote * 0.9 } else { (plan.blob_y + plan.cote * 0.12 - h).max(0.0) };
    let x = marge;
    let qx = (plan.blob_x + plan.cote / 2.0).clamp(x + 16.0 * k, x + w - 16.0 * k);

    let fond = Rvb(14.0 / 255.0, 22.0 / 255.0, 30.0 / 255.0);
    let cyan = hex(0x6a9bb8);
    let id = Transform::identity();
    let cadre = rectangle_arrondi(x, y, w, h, 12.0 * k)?;
    // Lueur douce autour de la bulle.
    for (largeur, a) in [(10.0, 0.05), (7.0, 0.06), (4.0, 0.07)] {
        px.stroke_path(&cadre, &pinceau(cyan, a), &trait_rond(largeur * k), id, None);
    }
    px.fill_path(&cadre, &pinceau(fond, 0.92), FillRule::Winding, id, None);
    px.stroke_path(&cadre, &pinceau(cyan, 0.75), &trait_rond(bord), id, None);

    // Petite queue qui pointe vers le blob.
    let (bordure, pointe) = if plan.en_bas { (y, y - queue) } else { (y + h, y + h + queue) };
    let dedans = if plan.en_bas { 1.5 * k } else { -1.5 * k };
    let mut pb = PathBuilder::new();
    pb.move_to(qx - queue, bordure + dedans);
    pb.line_to(qx, pointe);
    pb.line_to(qx + queue, bordure + dedans);
    pb.close();
    if let Some(c) = pb.finish() {
        px.fill_path(&c, &pinceau(fond, 0.92), FillRule::Winding, id, None);
    }
    let mut pb = PathBuilder::new();
    pb.move_to(qx - queue, bordure);
    pb.line_to(qx, pointe);
    pb.line_to(qx + queue, bordure);
    if let Some(c) = pb.finish() {
        px.stroke_path(&c, &pinceau(cyan, 0.75), &trait_rond(bord), id, None);
    }

    // Texte centré, ligne par ligne.
    let mut base = y + bord + pad_y + (lh - (f.ascent() - f.descent())) / 2.0 + f.ascent();
    for ligne in &lignes {
        let mut cx = x + (w - largeur_mot(&f, ligne)) / 2.0;
        let mut avant = None;
        for c in ligne.chars() {
            let gid = f.glyph_id(c);
            if let Some(a) = avant {
                cx += f.kern(a, gid);
            }
            let g = gid.with_scale_and_position(f.scale(), point(cx, base));
            if let Some(o) = police.outline_glyph(g) {
                let b = o.px_bounds();
                o.draw(|gx, gy, couverture| {
                    poser_pixel(&mut px, b.min.x as i32 + gx as i32, b.min.y as i32 + gy as i32, TEXTE, couverture);
                });
            }
            cx += f.h_advance(gid);
            avant = Some(gid);
        }
        base += lh;
    }
    Some(px)
}

/// Charge la police Segoe UI de Windows (rien n'est embarqué dans l'exécutable).
pub fn charger_police() -> Option<FontVec> {
    let windir = std::env::var_os("WINDIR").unwrap_or_else(|| "C:\\Windows".into());
    let base = std::path::PathBuf::from(windir).join("Fonts");
    ["segoeui.ttf", "arial.ttf"]
        .iter()
        .find_map(|nom| std::fs::read(base.join(nom)).ok().and_then(|o| FontVec::try_from_vec(o).ok()))
}

/// Image carrée du Spectre content, sans halo, pour les icônes.
/// Peint à 1 pixel par case sur 16 × 16 (le corps fait 16 colonnes ; le contour latéral est rogné), puis
/// agrandi sans lissage : à 16, 32, 48, 64, 96 et 128 px chaque case fait un nombre entier de pixels.
pub fn dessiner_icone(n: u32) -> Option<Pixmap> {
    use crate::apparence::apparence;
    use crate::humeur::Humeur;
    let mut p = poser(&apparence(Humeur::Content), 0.8, 0.0, 0.0);
    (p.halo, p.dx, p.dy) = (0.0, 0, 0);
    const COTE: u32 = 16;
    let mut petit = Pixmap::new(COTE, COTE)?;
    peindre_grille(&mut petit, &p, -1, (COTE as i32 - LIGNES) / 2, 1);
    let mut px = Pixmap::new(n, n)?;
    let k = n as f32 / COTE as f32;
    let peinture = PixmapPaint { quality: FilterQuality::Nearest, ..PixmapPaint::default() };
    px.draw_pixmap(0, 0, petit.as_ref(), &peinture, Transform::from_scale(k, k), None);
    Some(px)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apparence::apparence;
    use crate::humeur::Humeur;
    use crate::spectre::{poser, CASES_FENETRE};

    #[test]
    fn la_coupure_respecte_la_largeur_et_les_insecables() {
        let mesure = |l: &str| l.chars().count() as f32;
        let lignes = couper("Tout roule ! CPU à 12\u{a0}%, RAM à 40\u{a0}%.", 14.0, mesure);
        assert!(lignes.iter().all(|l| l.chars().count() <= 14), "{lignes:?}");
        assert!(lignes.iter().any(|l| l.contains("12\u{a0}%")));
        assert_eq!(couper("", 10.0, mesure), Vec::<String>::new());
        assert_eq!(couper("motbeaucouptroplong", 5.0, mesure), vec!["motbeaucouptroplong"]);
    }

    fn opaques(px: &Pixmap) -> usize {
        px.pixels().iter().filter(|p| p.alpha() > 150).count()
    }

    #[test]
    fn la_bulle_se_dessine_avec_du_texte() {
        let Some(police) = charger_police() else { return };
        let plan =
            PlanBulle { largeur: 250, hauteur: 244, blob_x: 45.0, blob_y: 84.0, cote: 160.0, en_bas: false, k: 1.0 };
        let px = dessiner_bulle(&police, "Tout roule ! CPU à 12\u{a0}%, RAM à 40\u{a0}%.", &plan).unwrap();
        // Du texte clair a bien été posé sur le fond sombre.
        let clairs = px.pixels().iter().filter(|p| p.alpha() > 200 && p.red() > 150).count();
        assert!(clairs > 30, "{clairs}");
        assert_eq!(px.pixel(125, 243).unwrap().alpha(), 0, "le bas de la fenêtre (le blob) reste libre");
    }

    fn rendre(h: Humeur, cote: u32, sursaut: f32, halo: bool) -> Pixmap {
        let mut p = poser(&apparence(h), 2.0, 0.0, sursaut);
        if !halo {
            p.halo = 0.0;
        }
        let mut px = Pixmap::new(cote, cote).unwrap();
        dessiner_spectre(&mut px, &p, 0.0, 0.0, cote as f32);
        px
    }

    #[test]
    fn chaque_humeur_se_dessine_et_les_coins_restent_transparents() {
        for h in Humeur::TOUTES {
            let px = rendre(h, 160, 0.0, true);
            if h != Humeur::VeilleJeu {
                assert!(opaques(&px) > 3000, "{h:?} : corps trop petit");
            }
            for (x, y) in [(0, 0), (159, 0)] {
                assert_eq!(px.pixel(x, y).unwrap().alpha(), 0, "{h:?} : coin ({x}, {y}) non transparent");
            }
        }
    }

    #[test]
    fn rien_ne_sort_de_la_fenetre() {
        for h in Humeur::TOUTES {
            for s in [0.0, 0.5, 1.0] {
                let px = rendre(h, 160, s, false);
                for i in 0..160 {
                    for (x, y) in [(i, 0), (i, 159), (0, i), (159, i)] {
                        assert_eq!(px.pixel(x, y).unwrap().alpha(), 0, "{h:?} saut {s} ({x},{y})");
                    }
                }
            }
        }
    }

    #[test]
    fn la_bulle_du_dessous_reste_libre() {
        // La bulle placée sous le blob commence à 90 % du côté (`dessiner_bulle`).
        for h in Humeur::TOUTES {
            let px = rendre(h, 160, 0.0, false);
            for y in 144..160 {
                for x in 0..160 {
                    assert_eq!(px.pixel(x, y).unwrap().alpha(), 0, "{h:?} ({x},{y})");
                }
            }
        }
    }

    #[test]
    fn la_bulle_du_dessus_reste_libre() {
        // La bulle placée au-dessus finit à 12 % du côté, plus une queue de 7 px (à 96 ppp).
        for h in Humeur::TOUTES {
            for s in [0.0, 0.5] {
                for t in [0.5, 2.0, 5.3] {
                    let mut p = poser(&apparence(h), t, 0.0, s);
                    p.halo = 0.0;
                    let mut px = Pixmap::new(160, 160).unwrap();
                    dessiner_spectre(&mut px, &p, 0.0, 0.0, 160.0);
                    for y in 0..27 {
                        for x in 0..160 {
                            assert_eq!(px.pixel(x, y).unwrap().alpha(), 0, "{h:?} saut {s} t {t} ({x},{y})");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn l_icone_a_des_pixels_reguliers() {
        // À 32 px, chaque case du sprite doit faire exactement 2 × 2 pixels.
        let px = dessiner_icone(32).unwrap();
        for j in 0..16 {
            for i in 0..16 {
                let a = px.pixel(2 * i, 2 * j).unwrap();
                for (x, y) in [(2 * i + 1, 2 * j), (2 * i, 2 * j + 1), (2 * i + 1, 2 * j + 1)] {
                    assert_eq!(px.pixel(x, y).unwrap(), a, "case ({i},{j})");
                }
            }
        }
    }

    #[test]
    fn les_cases_sont_nettes() {
        // Côté 173 : pas un multiple de 24.
        let px = rendre(Humeur::Content, 173, 0.0, false);
        let alphas: std::collections::HashSet<u8> = px.pixels().iter().map(|p| p.alpha()).collect();
        assert!(alphas.iter().all(|a| *a == 0 || *a == 255), "{alphas:?}");
    }

    #[test]
    fn petite_fenetre_cases_d_au_moins_3_px() {
        let p = poser(&apparence(Humeur::Affame), 2.0, 0.0, 0.0);
        assert!(((112.0 / CASES_FENETRE) * p.echelle).floor() >= 3.0);
        assert!(opaques(&rendre(Humeur::Affame, 112, 0.0, false)) > 1000);
    }

    #[test]
    fn translucide_une_seule_couche() {
        let px = rendre(Humeur::VeilleJeu, 160, 0.0, false);
        let alphas: std::collections::HashSet<u8> = px.pixels().iter().map(|p| p.alpha()).filter(|a| *a > 0).collect();
        assert_eq!(alphas.len(), 1, "{alphas:?}");
    }

    #[test]
    fn l_icone_est_remplie_par_le_spectre() {
        assert!(opaques(&dessiner_icone(32).unwrap()) > 32 * 32 / 3);
    }

    /// Durée d'un rendu du Spectre à 330 px : `cargo test --release chrono_blob -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn chrono_blob() {
        let p = poser(&apparence(Humeur::Content), 1.0, 0.0, 0.0);
        let mut px = Pixmap::new(330, 330).unwrap();
        let n = 300;
        let debut = std::time::Instant::now();
        for _ in 0..n {
            px.fill(Color::TRANSPARENT);
            dessiner_spectre(&mut px, &p, 0.0, 0.0, 330.0);
        }
        println!("dessiner_spectre 330 px : {:.3} ms", debut.elapsed().as_secs_f64() * 1000.0 / n as f64);
    }

    /// Planche de contrôle visuel : `cargo test apercu -- --ignored`, écrit `target/apercu.bmp`.
    #[test]
    #[ignore]
    fn apercu() {
        let (c, n) = (160u32, Humeur::TOUTES.len() as u32);
        let mut planche = Pixmap::new(c * n, c + 250).unwrap();
        planche.fill(Color::from_rgba8(40, 44, 52, 255));
        let coller = |planche: &mut Pixmap, x: i32, y: i32, px: &Pixmap| {
            planche.draw_pixmap(x, y, px.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
        };
        let blob = |h: Humeur| {
            let mut px = Pixmap::new(c, c).unwrap();
            dessiner_spectre(&mut px, &poser(&apparence(h), 10.1, 0.0, 0.0), 0.0, 0.0, c as f32);
            px
        };
        for (i, h) in Humeur::TOUTES.iter().enumerate() {
            coller(&mut planche, (i as u32 * c) as i32, 0, &blob(*h));
        }
        if let Some(police) = charger_police() {
            for (j, en_bas) in [false, true].into_iter().enumerate() {
                let blob_y = if en_bas { 0.0 } else { 84.0 };
                let plan = PlanBulle { largeur: 250, hauteur: 244, blob_x: 45.0, blob_y, cote: 160.0, en_bas, k: 1.0 };
                let texte = "Ça fait 7\u{a0}min que tu ne bouges plus… je compte les pixels.";
                let b = dessiner_bulle(&police, texte, &plan).unwrap();
                let x0 = 20 + j as i32 * 300;
                coller(&mut planche, x0, c as i32, &b);
                coller(&mut planche, x0 + 45, c as i32 + blob_y as i32, &blob(Humeur::Content));
            }
        }
        coller(&mut planche, 640, c as i32 + 20, &dessiner_icone(32).unwrap());
        // BMP 32 bits, lignes de bas en haut, BVRA.
        let (w, h) = (planche.width(), planche.height());
        let mut o: Vec<u8> = b"BM".to_vec();
        for v in [54 + w * h * 4, 0, 54, 40, w, h] {
            o.extend(v.to_le_bytes());
        }
        o.extend(1u16.to_le_bytes());
        o.extend(32u16.to_le_bytes());
        for v in [0u32, w * h * 4, 2835, 2835, 0, 0] {
            o.extend(v.to_le_bytes());
        }
        for y in (0..h).rev() {
            for x in 0..w {
                let p = planche.pixel(x, y).unwrap();
                o.extend([p.blue(), p.green(), p.red(), 255]);
            }
        }
        std::fs::write(concat!(env!("CARGO_MANIFEST_DIR"), "/target/apercu.bmp"), o).unwrap();
    }

    /// Régénère `assets/voidblob.ico` (exe, installateur) à partir du dessin de l'icône :
    /// `cargo test --release -- --ignored ecrire_icone`.
    #[test]
    #[ignore]
    fn ecrire_icone() {
        let tailles = [16u32, 20, 24, 32, 40, 48, 64, 96, 128];
        let mut images: Vec<Vec<u8>> = Vec::new();
        for n in tailles {
            let px = dessiner_icone(n).unwrap();
            // Entrée DIB 32 bits : en-tête, pixels BVRA de bas en haut, puis masque ET vide.
            let mut d = Vec::new();
            for v in [40u32, n, 2 * n] {
                d.extend_from_slice(&v.to_le_bytes());
            }
            d.extend_from_slice(&1u16.to_le_bytes());
            d.extend_from_slice(&32u16.to_le_bytes());
            d.extend_from_slice(&[0u8; 24]);
            for y in (0..n).rev() {
                for x in 0..n {
                    let c = px.pixel(x, y).unwrap().demultiply();
                    d.extend_from_slice(&[c.blue(), c.green(), c.red(), c.alpha()]);
                }
            }
            d.resize(d.len() + (n.div_ceil(32) * 4 * n) as usize, 0);
            images.push(d);
        }
        let mut ico = vec![0u8, 0, 1, 0];
        ico.extend_from_slice(&(tailles.len() as u16).to_le_bytes());
        let mut decalage = 6 + 16 * tailles.len() as u32;
        for (n, d) in tailles.iter().zip(&images) {
            let cote = if *n >= 256 { 0 } else { *n as u8 };
            ico.extend_from_slice(&[cote, cote, 0, 0]);
            ico.extend_from_slice(&1u16.to_le_bytes());
            ico.extend_from_slice(&32u16.to_le_bytes());
            ico.extend_from_slice(&(d.len() as u32).to_le_bytes());
            ico.extend_from_slice(&decalage.to_le_bytes());
            decalage += d.len() as u32;
        }
        for d in &images {
            ico.extend_from_slice(d);
        }
        let dossier = concat!(env!("CARGO_MANIFEST_DIR"), "/assets");
        std::fs::create_dir_all(dossier).unwrap();
        std::fs::write(format!("{dossier}/voidblob.ico"), ico).unwrap();
    }
}
