// Copyright (c) 2026 Mr-Aurevo-X. All rights reserved.
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0

//! Rendu de la scène en pixels avec tiny-skia : le blob, la bulle et l'icône. Tout est dessiné en code.

use ab_glyph::{point, Font, FontVec, PxScale, ScaleFont};
use tiny_skia::{
    Color, FillRule, GradientStop, LineCap, LineJoin, Mask, Paint, Path, PathBuilder, Pixmap, PixmapPaint, Point,
    PremultipliedColorU8, RadialGradient, Rect, SpreadMode, Stroke, Transform,
};

use crate::couleur::{hex, Rvb, NUIT, ROUGE};
use crate::eclairage::{eclairer, normale_dome_h, Matiere};
use crate::scene::{Scene, CX, CY};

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

fn chemin_corps(s: &Scene) -> Option<Path> {
    let mut pb = PathBuilder::new();
    pb.move_to(s.corps_depart.x, s.corps_depart.y);
    for c in &s.corps {
        pb.cubic_to(c.0.x, c.0.y, c.1.x, c.1.y, c.2.x, c.2.y);
    }
    pb.close();
    pb.finish()
}

/// Dessine le blob dans `cadre`, dans un carré de côté `cote` pixels dont le coin haut gauche est (x0, y0).
/// `calque` (même taille que `cadre`) sert quand le corps est translucide : il est d'abord dessiné à part
/// puis posé avec son opacité, pour que les yeux ne laissent pas voir le corps au travers.
pub fn dessiner_blob(cadre: &mut Pixmap, calque: &mut Pixmap, s: &Scene, x0: f32, y0: f32, cote: f32) {
    dessiner_blob_style(cadre, calque, s, x0, y0, cote, &Style::VOID_GLOW);
}

/// Réglages de l'allure du blob.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Style {
    /// Taille du blob dans sa fenêtre (1 = rayon 28 sur 100).
    pub taille: f32,
    /// Force et étendue du halo.
    pub halo: f32,
    pub halo_rayon: f32,
    /// Matière du corps éclairé : reflet, lueur de bord et cœur clair (0 = aucun).
    pub matiere: Matiere,
}

impl Style {
    /// Allure retenue : gelée éclairée (reflet, bord lumineux, cœur clair) et halo marqué.
    pub const VOID_GLOW: Style = Style {
        taille: 1.15,
        halo: 1.9,
        halo_rayon: 1.15,
        matiere: Matiere { speculaire: 0.85, bord: 0.85, noyau: 0.9 },
    };
}

pub fn dessiner_blob_style(
    cadre: &mut Pixmap,
    calque: &mut Pixmap,
    s: &Scene,
    x0: f32,
    y0: f32,
    cote: f32,
    st: &Style,
) {
    let k = cote / 100.0;
    let base = Transform::from_row(k, 0.0, 0.0, k, x0 + s.decalage.x * k, y0 + s.decalage.y * k);
    let tr = base.pre_translate(CX, CY).pre_scale(st.taille, st.taille).pre_translate(-CX, -CY);

    // Halo : un dégradé radial qui s'éteint vers le bord.
    if s.halo_opacite > 0.005 {
        // Le halo doit s'éteindre avant le bord de la fenêtre, sinon on voit un carré.
        let rayon_halo = (s.halo_r * st.halo_rayon).min((100.0 - CY - 1.0) / st.taille);
        let stops = vec![
            GradientStop::new(0.0, couleur(s.couleur, 0.55 * s.halo_opacite * st.halo)),
            GradientStop::new(1.0, couleur(s.couleur, 0.0)),
        ];
        let centre = Point::from_xy(CX, CY);
        if let (Some(shader), Some(cercle)) = (
            RadialGradient::new(centre, centre, rayon_halo, stops, SpreadMode::Pad, Transform::identity()),
            PathBuilder::from_circle(CX, CY, rayon_halo),
        ) {
            let p = Paint { shader, anti_alias: true, ..Paint::default() };
            cadre.fill_path(&cercle, &p, FillRule::Winding, tr, None);
        }
    }

    let translucide = s.opacite < 0.995;
    let cible: &mut Pixmap = if translucide {
        calque.fill(Color::TRANSPARENT);
        calque
    } else {
        cadre
    };
    dessiner_corps(cible, s, tr, st);
    if translucide {
        let p = PixmapPaint { opacity: s.opacite.clamp(0.0, 1.0), ..PixmapPaint::default() };
        cadre.draw_pixmap(0, 0, calque.as_ref(), &p, Transform::identity(), None);
    }

    // « z z z » : des Z tracés au trait, qui montent et s'effacent.
    for z in &s.zzz {
        if z.opacite < 0.01 {
            continue;
        }
        let (w, h) = (z.taille * 0.42, z.taille * 0.5);
        let mut pb = PathBuilder::new();
        pb.move_to(z.x - w / 2.0, z.y - h);
        pb.line_to(z.x + w / 2.0, z.y - h);
        pb.line_to(z.x - w / 2.0, z.y);
        pb.line_to(z.x + w / 2.0, z.y);
        if let Some(chemin) = pb.finish() {
            let trait_z = Stroke {
                width: z.taille * 0.13,
                line_cap: LineCap::Square,
                line_join: LineJoin::Miter,
                ..Stroke::default()
            };
            // Les « z » ne grossissent pas avec le blob : ils doivent rester dans la fenêtre.
            cadre.stroke_path(&chemin, &pinceau(s.couleur_claire, z.opacite), &trait_z, base, None);
        }
    }
}

fn dessiner_corps(px: &mut Pixmap, s: &Scene, tr: Transform, st: &Style) {
    let Some(corps) = chemin_corps(s) else { return };
    remplir_corps_eclaire(px, s, &corps, tr, st);

    if s.joues_opacite > 0.01 {
        let rouge = pinceau(ROUGE, s.joues_opacite);
        for x in [CX - s.joues_dx, CX + s.joues_dx] {
            if let Some(c) = PathBuilder::from_circle(x, s.joues_cy, s.joues_r) {
                px.fill_path(&c, &rouge, FillRule::Winding, tr, None);
            }
        }
    }

    if s.sourcils_opacite > 0.01 {
        let mut pb = PathBuilder::new();
        for (a, b) in s.sourcils {
            pb.move_to(a.x, a.y);
            pb.line_to(b.x, b.y);
        }
        if let Some(c) = pb.finish() {
            px.stroke_path(&c, &pinceau(NUIT, s.sourcils_opacite), &trait_rond(1.3), tr, None);
        }
    }

    let nuit = pinceau(NUIT, 1.0);
    for o in &s.yeux {
        if let Some(c) =
            Rect::from_ltrb(o.cx - o.rx, o.cy - o.ry, o.cx + o.rx, o.cy + o.ry).and_then(PathBuilder::from_oval)
        {
            px.fill_path(&c, &nuit, FillRule::Winding, tr, None);
        }
    }
    if s.reflets > 0.01 {
        let blanc = pinceau(hex(0xffffff), s.reflets);
        for o in &s.yeux {
            if let Some(c) = PathBuilder::from_circle(o.cx - o.rx * 0.3, o.cy - o.ry * 0.4, o.rx * 0.38) {
                px.fill_path(&c, &blanc, FillRule::Winding, tr, None);
            }
        }
    }

    let m = &s.bouche;
    let mut pb = PathBuilder::new();
    pb.move_to(m.gauche.x, m.gauche.y);
    pb.quad_to(m.haut.x, m.haut.y, m.droite.x, m.droite.y);
    pb.quad_to(m.bas.x, m.bas.y, m.gauche.x, m.gauche.y);
    pb.close();
    if let Some(c) = pb.finish() {
        px.fill_path(&c, &nuit, FillRule::Winding, tr, None);
        px.stroke_path(&c, &nuit, &trait_rond(1.3), tr, None);
    }
}

/// Remplit le corps pixel par pixel, éclairé comme un dôme de gelée (voir `eclairage`).
/// La couverture vient d'un masque limité au rectangle englobant du corps ; chaque pixel couvert
/// est ramené dans le repère de la scène par l'inverse de `tr`, pour suivre décalage et taille.
fn remplir_corps_eclaire(px: &mut Pixmap, s: &Scene, corps: &Path, tr: Transform, st: &Style) {
    let Some(inv) = tr.invert() else { return };
    // Rectangle englobant en pixels : `tr` n'est qu'échelle et translation, deux coins suffisent.
    let b = corps.bounds();
    let (mut a, mut z) = (Point::from_xy(b.left(), b.top()), Point::from_xy(b.right(), b.bottom()));
    tr.map_point(&mut a);
    tr.map_point(&mut z);
    let (w, h) = (px.width() as i32, px.height() as i32);
    let x0 = (a.x.min(z.x).floor() as i32 - 1).clamp(0, w);
    let y0 = (a.y.min(z.y).floor() as i32 - 1).clamp(0, h);
    let x1 = (a.x.max(z.x).ceil() as i32 + 1).clamp(0, w);
    let y1 = (a.y.max(z.y).ceil() as i32 + 1).clamp(0, h);
    let (mw, mh) = ((x1 - x0) as u32, (y1 - y0) as u32);
    let Some(mut masque) = Mask::new(mw, mh) else { return };
    masque.fill_path(corps, FillRule::Winding, true, tr.post_translate(-x0 as f32, -y0 as f32));

    let f = &s.forme;
    let rayon = f.rayon_rapide();
    let largeur = px.width() as usize;
    let pixels = px.pixels_mut();
    for (my, ligne) in masque.data().chunks_exact(mw as usize).enumerate() {
        let y = y0 + my as i32;
        for (mx, &couverture) in ligne.iter().enumerate() {
            if couverture == 0 {
                continue;
            }
            let x = x0 + mx as i32;
            let mut q = Point::from_xy(x as f32 + 0.5, y as f32 + 0.5);
            inv.map_point(&mut q);
            let (dx, dy) = (q.x - f.cx, q.y - f.cy);
            let h = dx.hypot(dy);
            // Au centre exact la direction est indéfinie, mais le rayon n'y sert pas (normale vers nous).
            let r = if h > f32::EPSILON {
                {
                    let inv = 1.0 / h;
                    rayon.rayon(dx * inv, dy * inv)
                }
            } else {
                f.r
            };
            let c = eclairer(normale_dome_h(dx, dy, h, r), s.couleur, s.couleur_claire, &st.matiere);
            let i = y as usize * largeur + x as usize;
            pixels[i] = composer(pixels[i], c, couverture as f32 / 255.0);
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

/// Image carrée du blob content, sans halo, pour l'icône de la zone de notification.
pub fn dessiner_icone(n: u32) -> Option<Pixmap> {
    use crate::apparence::apparence;
    use crate::humeur::Humeur;
    let mut a = apparence(Humeur::Content);
    a.eclat = 0.0;
    a.ondulation = 0.03;
    let s = crate::scene::calculer_scene(&a, 0.8, 0.0, 0.0);
    let mut px = Pixmap::new(n, n)?;
    let mut calque = Pixmap::new(n, n)?;
    // Le corps (rayon 28 sur 100) doit remplir l'icône.
    let cote = n as f32 * 100.0 / (60.0 * Style::VOID_GLOW.taille);
    let k = cote / 100.0;
    dessiner_blob(&mut px, &mut calque, &s, n as f32 / 2.0 - CX * k, n as f32 / 2.0 - CY * k, cote);
    Some(px)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apparence::apparence;
    use crate::eclairage::normale_dome;
    use crate::humeur::Humeur;
    use crate::scene::calculer_scene;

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
    fn chaque_humeur_se_dessine_et_les_coins_restent_transparents() {
        for h in Humeur::TOUTES {
            let mut px = Pixmap::new(160, 160).unwrap();
            let mut calque = Pixmap::new(160, 160).unwrap();
            dessiner_blob(&mut px, &mut calque, &calculer_scene(&apparence(h), 2.0, 0.0, 0.0), 0.0, 0.0, 160.0);
            if h != Humeur::VeilleJeu {
                assert!(opaques(&px) > 3000, "{h:?} : corps trop petit");
            }
            for (x, y) in [(0, 0), (159, 0)] {
                assert_eq!(px.pixel(x, y).unwrap().alpha(), 0, "{h:?} : coin ({x}, {y}) non transparent");
            }
        }
    }

    #[test]
    fn en_veille_de_jeu_le_blob_est_pale() {
        let mut px = Pixmap::new(160, 160).unwrap();
        let mut calque = Pixmap::new(160, 160).unwrap();
        let s = calculer_scene(&apparence(Humeur::VeilleJeu), 2.0, 0.0, 0.0);
        dessiner_blob(&mut px, &mut calque, &s, 0.0, 0.0, 160.0);
        let centre = px.pixel(80, 86).unwrap();
        assert!(centre.alpha() > 40 && centre.alpha() < 120, "alpha {}", centre.alpha());
    }

    #[test]
    fn l_icone_est_remplie_par_le_blob() {
        let px = dessiner_icone(32).unwrap();
        assert!(opaques(&px) > 32 * 32 / 2);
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

    /// Scène de référence des tests d'éclairage, sans reflets dans les yeux (ils seraient blancs).
    fn scene_eclairage() -> Scene {
        let mut s = calculer_scene(&apparence(Humeur::Content), 1.0, 0.0, 0.0);
        s.reflets = 0.0;
        s
    }

    /// Dessine `s` dans un carré de 200 px et rend l'image et le centre du corps en pixels.
    fn rendre_200(s: &Scene) -> (Pixmap, f32, f32) {
        let mut px = Pixmap::new(200, 200).unwrap();
        let mut calque = Pixmap::new(200, 200).unwrap();
        dessiner_blob(&mut px, &mut calque, s, 0.0, 0.0, 200.0);
        let k = 2.0;
        // Suppose `forme.cx == CX` et `forme.cy == CY` : l'échelle `taille` se fait autour de (CX, CY).
        (px, (s.forme.cx + s.decalage.x) * k, (s.forme.cy + s.decalage.y) * k)
    }

    /// Pixel opaque le plus lumineux du disque du corps, yeux exclus.
    fn le_plus_clair(px: &Pixmap, s: &Scene, centre: (f32, f32)) -> (u32, u32) {
        let k = 2.0 * Style::VOID_GLOW.taille;
        let r = s.forme.r * k * 0.95;
        // Un œil en pixels : boîte autour de son centre, élargie d'un pixel.
        let dans_un_oeil = |x: f32, y: f32| {
            s.yeux.iter().any(|o| {
                let (ox, oy) = (centre.0 + (o.cx - s.forme.cx) * k, centre.1 + (o.cy - s.forme.cy) * k);
                (x - ox).abs() <= o.rx * k + 1.0 && (y - oy).abs() <= o.ry * k + 1.0
            })
        };
        let mut meilleur = (0u32, 0u32, -1.0f32);
        for y in 0..px.height() {
            for x in 0..px.width() {
                let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
                let p = px.pixel(x, y).unwrap();
                if p.alpha() < 255 || (fx - centre.0).hypot(fy - centre.1) > r || dans_un_oeil(fx, fy) {
                    continue;
                }
                let l = 0.2126 * p.red() as f32 + 0.7152 * p.green() as f32 + 0.0722 * p.blue() as f32;
                if l > meilleur.2 {
                    meilleur = (x, y, l);
                }
            }
        }
        assert!(meilleur.2 >= 0.0, "aucun pixel de corps trouvé");
        (meilleur.0, meilleur.1)
    }

    #[test]
    fn le_point_le_plus_clair_est_en_haut_a_gauche_du_corps() {
        let s = scene_eclairage();
        let (px, cx, cy) = rendre_200(&s);
        let (x, y) = le_plus_clair(&px, &s, (cx, cy));
        assert!((x as f32) < cx && (y as f32) < cy, "maximum en ({x}, {y}), centre ({cx}, {cy})");
    }

    #[test]
    fn hors_du_chemin_tout_reste_transparent_sauf_le_halo() {
        let mut s = scene_eclairage();
        s.halo_opacite = 0.0;
        let (px, cx, cy) = rendre_200(&s);
        let r = s.forme.r * 2.0 * Style::VOID_GLOW.taille;
        let loin = ((cx + 1.3 * r) as u32, cy as u32);
        for (x, y) in [(0, 0), (199, 0), (0, 199), (199, 199), loin] {
            assert_eq!(px.pixel(x, y).unwrap().alpha(), 0, "({x}, {y}) non transparent");
        }
    }

    #[test]
    fn le_reflet_suit_le_decalage() {
        let s = scene_eclairage();
        let (px, cx, cy) = rendre_200(&s);
        let (x0, _) = le_plus_clair(&px, &s, (cx, cy));
        let mut s2 = s.clone();
        s2.decalage.x += 8.0;
        let (px2, cx2, cy2) = rendre_200(&s2);
        let (x1, _) = le_plus_clair(&px2, &s2, (cx2, cy2));
        let ecart = x1 as f32 - x0 as f32;
        assert!((ecart - 16.0).abs() <= 2.0, "décalage de {ecart} px au lieu de 16");
    }

    fn luminance(c: Rvb) -> f32 {
        255.0 * (0.2126 * c.0 + 0.7152 * c.1 + 0.0722 * c.2)
    }

    #[test]
    fn chaque_pixel_du_corps_recoit_l_eclairage_de_son_point() {
        let mut s = scene_eclairage();
        s.halo_opacite = 0.0;
        s.joues_opacite = 0.0;
        s.decalage.x += 8.0;
        let (px, cx, cy) = rendre_200(&s);
        let (k, t) = (2.0, Style::VOID_GLOW.taille);
        // Rayon en bas à droite, loin des yeux et de la bouche : à 0,7·r, puis près du bord (0,93·r),
        // où la couleur change vite d'un pixel à l'autre (un demi-pixel de travers s'y voit).
        for f in [0.7, 0.93] {
            let d = f * s.forme.r * k * t * std::f32::consts::FRAC_1_SQRT_2;
            let (x, y) = ((cx + d) as u32, (cy + d) as u32);
            // Centre du pixel ramené dans le repère de la scène.
            let dx = ((x as f32 + 0.5) / k - s.decalage.x - CX) / t;
            let dy = ((y as f32 + 0.5) / k - s.decalage.y - CY) / t;
            let n = normale_dome(dx, dy, s.forme.rayon_a(dy.atan2(dx)));
            let attendu = eclairer(n, s.couleur, s.couleur_claire, &Style::VOID_GLOW.matiere);
            let p = px.pixel(x, y).unwrap();
            assert_eq!(p.alpha(), 255, "({x}, {y}) pas entièrement couvert");
            for (v, e) in [(p.red(), attendu.0), (p.green(), attendu.1), (p.blue(), attendu.2)] {
                assert!((v as f32 - e * 255.0).abs() <= 2.0, "({x}, {y}) : {p:?} au lieu de {attendu:?}");
            }
        }
    }

    #[test]
    fn le_pixel_le_plus_clair_atteint_le_pic_du_reflet() {
        let s = scene_eclairage();
        let (px, cx, cy) = rendre_200(&s);
        let (x, y) = le_plus_clair(&px, &s, (cx, cy));
        let p = px.pixel(x, y).unwrap();
        let obtenu = luminance(Rvb(p.red() as f32 / 255.0, p.green() as f32 / 255.0, p.blue() as f32 / 255.0));
        // Pic attendu : maximum de l'éclairage sur toutes les normales du dôme (grille fine).
        let mut pic = 0.0f32;
        for i in -100..=100 {
            for j in -100..=100 {
                let (dx, dy) = (i as f32 / 100.0, j as f32 / 100.0);
                if dx.hypot(dy) <= 1.0 {
                    let c = eclairer(normale_dome(dx, dy, 1.0), s.couleur, s.couleur_claire, &Style::VOID_GLOW.matiere);
                    pic = pic.max(luminance(c));
                }
            }
        }
        assert!(obtenu >= pic - 4.0, "pixel le plus clair {obtenu}, pic attendu {pic}");
    }

    #[test]
    fn le_style_porte_une_matiere() {
        let m = Style::VOID_GLOW.matiere;
        assert_eq!(m, Matiere { speculaire: 0.85, bord: 0.85, noyau: 0.9 });
    }

    /// Durée d'un rendu du blob à 330 px : `cargo test --release chrono_blob -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn chrono_blob() {
        let s = calculer_scene(&apparence(Humeur::Content), 1.0, 0.0, 0.0);
        let mut px = Pixmap::new(330, 330).unwrap();
        let mut calque = Pixmap::new(330, 330).unwrap();
        let n = 300;
        let debut = std::time::Instant::now();
        for _ in 0..n {
            px.fill(Color::TRANSPARENT);
            dessiner_blob(&mut px, &mut calque, &s, 0.0, 0.0, 330.0);
        }
        println!("dessiner_blob 330 px : {:.3} ms", debut.elapsed().as_secs_f64() * 1000.0 / n as f64);
    }

    /// Planche de variantes d'allure : `cargo test variantes -- --ignored`, écrit `target/variantes.bmp`.
    #[test]
    #[ignore]
    fn variantes() {
        let styles = [
            (
                "A",
                Style {
                    taille: 1.0,
                    halo: 1.0,
                    halo_rayon: 1.0,
                    matiere: Matiere { speculaire: 0.0, bord: 0.0, noyau: 0.0 },
                },
            ),
            (
                "B",
                Style {
                    taille: 1.15,
                    halo: 1.3,
                    halo_rayon: 1.0,
                    matiere: Matiere { speculaire: 0.5, bord: 0.5, noyau: 0.5 },
                },
            ),
            ("C", Style::VOID_GLOW),
        ];
        let humeurs = [Humeur::Content, Humeur::Essouffle, Humeur::Gonfle];
        let c = 160u32;
        let fonds = [Color::from_rgba8(22, 24, 30, 255), Color::from_rgba8(150, 160, 170, 255)];
        let mut planche = Pixmap::new(c * 6, c * 3).unwrap();
        for (ligne, (_, st)) in styles.iter().enumerate() {
            for (f, fond) in fonds.iter().enumerate() {
                for (i, h) in humeurs.iter().enumerate() {
                    let (x, y) = (((f * 3 + i) as u32 * c) as i32, (ligne as u32 * c) as i32);
                    let mut px = Pixmap::new(c, c).unwrap();
                    px.fill(*fond);
                    let mut blob = Pixmap::new(c, c).unwrap();
                    let mut calque = Pixmap::new(c, c).unwrap();
                    dessiner_blob_style(
                        &mut blob,
                        &mut calque,
                        &calculer_scene(&apparence(*h), 10.1, 0.0, 0.0),
                        0.0,
                        0.0,
                        c as f32,
                        st,
                    );
                    px.draw_pixmap(0, 0, blob.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
                    planche.draw_pixmap(x, y, px.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
                }
            }
        }
        ecrire_bmp(&planche, "variantes.bmp");
    }

    fn ecrire_bmp(planche: &Pixmap, nom: &str) {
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
        std::fs::write(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target").join(nom), o).unwrap();
    }

    /// Planche de contrôle visuel : `cargo test apercu -- --ignored`, écrit `target/apercu.bmp`.
    #[test]
    #[ignore]
    fn apercu() {
        let (c, n) = (160u32, Humeur::TOUTES.len() as u32);
        let mut planche = Pixmap::new(c * n, c + 250).unwrap();
        planche.fill(Color::from_rgba8(40, 44, 52, 255));
        let poser = |planche: &mut Pixmap, x: i32, y: i32, px: &Pixmap| {
            planche.draw_pixmap(x, y, px.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
        };
        let blob = |h: Humeur| {
            let mut px = Pixmap::new(c, c).unwrap();
            let mut calque = Pixmap::new(c, c).unwrap();
            dessiner_blob(&mut px, &mut calque, &calculer_scene(&apparence(h), 10.1, 0.0, 0.0), 0.0, 0.0, c as f32);
            px
        };
        for (i, h) in Humeur::TOUTES.iter().enumerate() {
            poser(&mut planche, (i as u32 * c) as i32, 0, &blob(*h));
        }
        if let Some(police) = charger_police() {
            for (j, en_bas) in [false, true].into_iter().enumerate() {
                let blob_y = if en_bas { 0.0 } else { 84.0 };
                let plan = PlanBulle { largeur: 250, hauteur: 244, blob_x: 45.0, blob_y, cote: 160.0, en_bas, k: 1.0 };
                let texte = "Ça fait 7\u{a0}min que tu ne bouges plus… je compte les pixels.";
                let b = dessiner_bulle(&police, texte, &plan).unwrap();
                let x0 = 20 + j as i32 * 300;
                poser(&mut planche, x0, c as i32, &b);
                poser(&mut planche, x0 + 45, c as i32 + blob_y as i32, &blob(Humeur::Content));
            }
        }
        poser(&mut planche, 640, c as i32 + 20, &dessiner_icone(32).unwrap());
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
