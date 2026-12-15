# Spectre pixel art — plan d'implémentation

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** remplacer le blob « gelée » par le Spectre, un fantôme en pixel art, partout (fenêtre, icône, `.ico`, capture).

**Architecture:** un nouveau module pur `src/spectre.rs` traduit l'`Apparence` déjà interpolée (inchangée) en
une `Pose` discrète, puis la `Pose` en une `Grille` de cases (contour et ombrage calculés depuis un masque).
`src/dessin.rs` peint chaque case en rectangle plein aligné sur des pixels entiers, plus un halo léger.
`src/scene.rs` (courbes, Bézier) et `src/eclairage.rs` disparaissent à la fin.

**Tech Stack:** Rust 2021, tiny-skia, windows-sys ; tests `cargo test`.

**Spec:** `docs/superpowers/specs/2026-12-15-spectre-pixelart-design.md`

## Global Constraints

- En-tête `// SPDX-License-Identifier: GPL-3.0-or-later` + `// Copyright (C) 2026 Mr-Aurevo-X` sur tout nouveau fichier.
- Code, noms et commentaires en français, comme le reste du dépôt.
- Couleurs : cyan `#6a9bb8` → rouge `#e03545` via `couleur_stress(a.stress)` ; `NUIT` = `#0e161e`.
- Pixels nets : chaque case = rectangle plein sans anticrénelage, coin et côté en pixels entiers.
- CPU : pas plus qu'aujourd'hui (~0,3 %) ; jamais plus de 10 images/s.
- Ne pas toucher : humeurs, seuils, phrases, bulle, capteurs, veille jeu, position, langue, `apparence()`.
- `cargo fmt` (rustfmt.toml du dépôt) et `cargo clippy --all-targets -- -D warnings` propres à chaque commit.

## Review Focus

1. **Petite taille** (côté 112 px à 96 ppp, humeur Affamé, échelle 0,84) : la case fait au moins 1 px et le Spectre reste lisible → test `petite_fenetre_cases_d_au_moins_3_px` (Tâche 2).
2. **Gonflé + saut + flottement** : rien ne sort de la fenêtre (bords transparents hors halo) → test `rien_ne_sort_de_la_fenetre` (Tâche 2).
3. **Côté non multiple** (DPI 125 % : 200 px, 275 px) : cases toujours nettes → test `les_cases_sont_nettes` sur 173 px (Tâche 2).
4. **Corps translucide** (Endormi 0,75, Veille jeu 0,3) : les yeux ne laissent pas voir le corps au travers (une seule couche par pixel) → test `translucide_une_seule_couche` (Tâche 2).
5. **Clignement pendant l'ennui ou la sueur** : clignement ferme les yeux quelle que soit l'humeur → test `le_clignement_ferme_les_yeux` (Tâche 1).

---

### Task 1: modèle pur du Spectre (`src/spectre.rs`)

**Files:**
- Create: `src/spectre.rs`
- Modify: `src/main.rs` (ajouter `mod spectre;`)

**Interfaces:**
- Consumes: `crate::apparence::Apparence` (champs `stress, echelle, resp_vitesse, resp_amplitude, eclat, opacite, yeux, tristesse, regard, sourire, bouche, joues, tremblement, halete, baille, zzz`), `crate::scene::bailler(t) -> f32`, `crate::couleur::{couleur_stress, Rvb}`.
- Produces :
  ```rust
  pub const COLONNES: i32 = 18;          // 16 + 1 case de contour de chaque côté
  pub const LIGNES: i32 = 14;            // 12 + contour
  pub const CASES_FENETRE: f32 = 24.0;   // côté de la fenêtre, en cases, à échelle 1
  #[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum Yeux { Ouverts, MiClos, Fermes, Plisses }
  #[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum Bouche { Sourire, Neutre, Ouverte, Triste }
  #[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum Case { Vide, Contour, Clair, Corps, Fonce, Reflet, Nuit, Joue, Sueur }
  #[derive(Clone, Copy, Debug, PartialEq)] pub struct Zp { pub x: i32, pub y: i32, pub opacite: f32 } // en cases de grille, peut être < 0 (au-dessus)
  #[derive(Clone, Copy, Debug, PartialEq)]
  pub struct Pose {
      pub image: usize,            // 0 ou 1 : image de l'ourlet
      pub dx: i32, pub dy: i32,    // décalage en cases (tremblement, flottement, saut ; dy < 0 = vers le haut)
      pub regard: i32,             // -1, 0 ou 1
      pub yeux: Yeux, pub bouche: Bouche,
      pub joues: bool, pub sourcils: bool,
      pub sueur: Option<i32>,      // ligne (grille) de la goutte
      pub zzz: [Zp; 3],
      pub couleur: Rvb, pub opacite: f32, pub echelle: f32, pub halo: f32,
  }
  pub fn poser(a: &Apparence, t: f32, clignement: f32, sursaut: f32) -> Pose;
  pub struct Grille { cases: Vec<Case> }   // COLONNES × LIGNES
  impl Grille { pub fn case(&self, x: i32, y: i32) -> Case; } // Vide hors grille
  pub fn grille(p: &Pose) -> Grille;
  ```

Masque (16 colonnes, `#` = corps), identique au prototype validé ; lignes 0–9 fixes, puis 2 lignes d'ourlet selon `image` :
```
.....######.....
...##########...
..############..
.##############.
.##############.
.##############.
.##############.
.##############.
.##############.
.##############.
image 0 : .##.###.###.###.   puis   .#...#...#...#..
image 1 : .###.###.###.##.   puis   ..#...#...#...#.
```
Coordonnées de grille = masque + (1, 1). Visage, en coordonnées de masque, `ey = 4`, `r = regard` :
- yeux Ouverts : (5+r, ey), (5+r, ey+1), (10+r, ey), (10+r, ey+1) ; MiClos et Fermes : (4+r, ey+1), (5+r, ey+1), (10+r, ey+1), (11+r, ey+1) ;
  Plisses : (4, ey), (5, ey+1), (4, ey+2), (11, ey), (10, ey+1), (11, ey+2).
- bouche Sourire : (6, ey+3), (7, ey+4), (8, ey+4), (9, ey+3) ; Neutre : (7, ey+3), (8, ey+3) ;
  Ouverte : (7..=8, ey+3..=ey+4) ; Triste : (6, ey+4), (7, ey+3), (8, ey+3), (9, ey+4).
- joues `Joue` : (3, ey+2), (12, ey+2) ; sourcils `Nuit` : (4, ey-1), (11, ey-1) ; sueur `Sueur` : (13, ligne de masque),
  toujours sur le corps (lignes 3 à 5).
- Reflet : (L+2, 1), (L+1, 2) où L = première colonne `#` de la ligne 0 ; `Clair` à (L+2, 2).

Ombrage d'une case de corps (dans cet ordre) : `Fonce` si la case du dessous est vide, ou si la case de droite est vide et ligne > 2 ;
sinon `Clair` si la case du dessus est vide et colonne < 9 ; sinon `Corps`. `Contour` = case vide 4-voisine d'une case de corps.
Le reflet puis le visage sont posés après l'ombrage et le remplacent.

Règles de `poser` (seuils ; la logique d'humeur ne change pas) :
- `image = floor(t · (1 + 3·resp_vitesse)) mod 2`.
- `dy = -round(3·sin(π·sursaut)) - (resp_amplitude > 0.005 && sin(2π·resp_vitesse·t) > 0) as i32` ; `dx = ±1` en alternance (`floor(t·12) mod 2`) si `tremblement > 0.5`, sinon 0.
- `regard = round(a.regard)` borné à [-1, 1].
- `o = a.yeux · (1 − clignement) · (1 − 0,7·a.baille·bailler(t))` : `o < 0,15` → Fermes ; sinon `stress > 0,7 && halete > 0,5` → Plisses ; sinon `o < 0,7` → MiClos ; sinon Ouverts.
- `ouv = a.bouche + a.halete·0,35·(0,5+0,5·sin(2π·2,2·t)) + 0,8·a.baille·bailler(t)` : `ouv > 0,3` → Ouverte ; sinon `sourire > 0,3` → Sourire ; `sourire < −0,3` → Triste ; sinon Neutre.
- `joues = a.joues > 0,5` ; `sourcils = a.tristesse > 0,5` ; `sueur = Some(3 + floor(t·3) mod 3)` (ligne de masque) si `halete > 0,5`.
- `zzz[k]` : `q = (t·0,22 + k/3) mod 1`, `x = 14 + round(3q)`, `y = 1 − round(6q)`, `opacite = a.zzz · sin(π·q)`.
- `couleur = couleur_stress(a.stress)`, `opacite = a.opacite`, `echelle = a.echelle`, `halo = a.eclat`.

- [ ] **Step 1: écrire les tests (dans `spectre.rs`, `mod tests`)**

```rust
fn pose(h: Humeur) -> Pose { poser(&apparence(h), 1.0, 0.0, 0.0) }

#[test] fn chaque_humeur_a_sa_pose() {
    let c = pose(Humeur::Content); assert_eq!((c.yeux, c.bouche), (Yeux::Ouverts, Bouche::Sourire));
    assert!(pose(Humeur::Gonfle).joues);
    let e = pose(Humeur::Essouffle); assert_eq!(e.yeux, Yeux::Plisses); assert!(e.sueur.is_some());
    assert_eq!(e.couleur, couleur_stress(1.0));
    let a = pose(Humeur::Affame); assert!(a.sourcils); assert!(a.echelle < 1.0);
    assert_eq!(pose(Humeur::Ennuye).yeux, Yeux::MiClos);
    let d = pose(Humeur::Endormi); assert_eq!(d.yeux, Yeux::Fermes); assert!(d.zzz.iter().any(|z| z.opacite > 0.3));
    assert!(pose(Humeur::VeilleJeu).opacite < 0.5);
}
#[test] fn le_clignement_ferme_les_yeux() {
    for h in [Humeur::Content, Humeur::Ennuye, Humeur::Gonfle] {
        assert_eq!(poser(&apparence(h), 1.0, 1.0, 0.0).yeux, Yeux::Fermes, "{h:?}");
    }
}
#[test] fn l_ourlet_a_deux_images() {
    let mut p = pose(Humeur::Content); p.image = 0; let g0 = grille(&p);
    p.image = 1; let g1 = grille(&p);
    assert!((0..LIGNES).any(|y| (0..COLONNES).any(|x| g0.case(x, y) != g1.case(x, y))));
}
#[test] fn le_contour_entoure_tout_le_corps() {
    for h in Humeur::TOUTES { let g = grille(&pose(h));
        for y in 0..LIGNES { for x in 0..COLONNES { if g.case(x, y) != Case::Vide && g.case(x, y) != Case::Contour {
            for (vx, vy) in [(x-1,y),(x+1,y),(x,y-1),(x,y+1)] { assert_ne!(g.case(vx, vy), Case::Vide, "{h:?} ({x},{y})"); }
        }}}
    }
}
#[test] fn le_visage_est_dans_le_corps() {
    let g = grille(&pose(Humeur::Content));
    assert_eq!(g.case(6, 5), Case::Nuit); assert_eq!(g.case(11, 5), Case::Nuit);   // yeux (masque 5,4 et 10,4 + 1)
    assert_eq!(g.case(0, 0), Case::Vide);
}
#[test] fn le_saut_monte_le_spectre() { assert!(poser(&apparence(Humeur::Content), 1.0, 0.0, 0.5).dy <= -3); }
```

- [ ] **Step 2:** `cargo test spectre` → échec de compilation (`poser`, `grille` absents).
- [ ] **Step 3:** implémenter `src/spectre.rs` selon les interfaces et règles ci-dessus ; `mod spectre;` dans `src/main.rs`.
- [ ] **Step 4:** `cargo test spectre` → 6 tests PASS ; `cargo clippy --all-targets -- -D warnings` propre (le module peut porter `#[allow(dead_code)]` temporaire jusqu'à la Tâche 2).
- [ ] **Step 5: commit** — `git add src/spectre.rs src/main.rs` puis `git commit -m "Spectre : pose et grille pixel art"`.

---

### Task 2: dessin du Spectre et branchement dans la fenêtre et l'icône

**Files:**
- Modify: `src/dessin.rs` (nouvelle `dessiner_spectre`, `dessiner_icone` réécrite, tests du blob remplacés)
- Modify: `src/fenetre.rs` (`poser` + `dessiner_spectre` à la place de `calculer_scene` + `dessiner_blob` ; champ `calque` supprimé)
- Modify: `src/apparence.rs` (`ips`)

**Interfaces:**
- Consumes: `spectre::{poser, grille, Pose, Case, COLONNES, LIGNES, CASES_FENETRE}`.
- Produces: `pub fn dessiner_spectre(cadre: &mut Pixmap, p: &Pose, x0: f32, y0: f32, cote: f32)` ; `pub fn dessiner_icone(n: u32) -> Option<Pixmap>` (même signature).

Règles de dessin :
- Case : `c = ((cote / CASES_FENETRE) · p.echelle).floor().max(1.0) as i32`.
- Origine du sprite (pixels entiers) : `ox = round(x0 + cote/2) − (COLONNES·c)/2 + p.dx·c` ;
  `oy = round(y0 + cote·0,95) − LIGNES·c + p.dy·c` (bas du Spectre à 95 % du côté : Gonflé à 160 px, case 8,
  saut −3 et flottement −1 laissent encore 8 px en haut ; place pour les « z » au-dessus).
- Teintes (`couleur` = `p.couleur`) : Contour `melanger(couleur, NUIT, 0,75)`, Fonce `melanger(couleur, NUIT, 0,35)`, Corps `couleur`,
  Clair `melanger(couleur, BLANC, 0,4)`, Reflet et Sueur `melanger(couleur, BLANC, 0,85)`, Nuit `NUIT`, Joue `hex(0xe86b7a)`.
- Chaque case non vide : `fill_rect` plein, `anti_alias = false`, alpha `p.opacite` — une seule couche par pixel, donc plus de `calque`.
- « z » : un Z de 3×3 demi-cases (`max(c/2, 1)`) à `(ox + z.x·c, oy + z.y·c)`, couleur Clair, alpha `z.opacite`, ignoré si `< 0,01`.
- Halo (avant le corps) : dégradé radial centré sur le milieu du sprite, rayon `min(0,62·COLONNES·c, distance au bord de la fenêtre − 1)`,
  alpha centre `0,35 · p.halo`, 0 au bord ; ignoré si `p.halo < 0,005`.
- `dessiner_icone(n)` : pose Content à `t = 0,8`, `halo = 0`, `dx = dy = 0` ; grille peinte à 1 px par case dans une image
  `COLONNES × COLONNES` (sprite centré verticalement), puis agrandie à `n × n` par `draw_pixmap` avec `FilterQuality::Nearest`
  (à 16 et 32 px une case entière par pixel ne remplirait pas l'icône).
- `ips` : Essoufflé 10, Endormi 4, VeilleJeu 0, autres 6.

- [ ] **Step 1: remplacer les tests du blob dans `dessin.rs`** (supprimer ceux qui visent l'éclairage : `le_point_le_plus_clair…`, `hors_du_chemin…`, `le_reflet_suit…`, `chaque_pixel_du_corps…`, `le_pixel_le_plus_clair…`, `le_style_porte…`, `variantes` ; garder `la_coupure…`, `la_bulle…`, `apercu`, `ecrire_icone`, `chrono_blob` adaptés à `dessiner_spectre`) :

```rust
fn rendre(h: Humeur, cote: u32, sursaut: f32, halo: bool) -> Pixmap {
    let mut p = poser(&apparence(h), 2.0, 0.0, sursaut); if !halo { p.halo = 0.0; }
    let mut px = Pixmap::new(cote, cote).unwrap(); dessiner_spectre(&mut px, &p, 0.0, 0.0, cote as f32); px
}
#[test] fn chaque_humeur_se_dessine_et_les_coins_restent_transparents() {
    for h in Humeur::TOUTES { let px = rendre(h, 160, 0.0, true);
        if h != Humeur::VeilleJeu { assert!(opaques(&px) > 3000, "{h:?}"); }
        for (x, y) in [(0, 0), (159, 0)] { assert_eq!(px.pixel(x, y).unwrap().alpha(), 0, "{h:?}"); } }
}
#[test] fn rien_ne_sort_de_la_fenetre() {
    for h in Humeur::TOUTES { for s in [0.0, 0.5, 1.0] { let px = rendre(h, 160, s, false);
        for i in 0..160 { for (x, y) in [(i, 0), (i, 159), (0, i), (159, i)] {
            assert_eq!(px.pixel(x, y).unwrap().alpha(), 0, "{h:?} saut {s} ({x},{y})"); } } } }
}
#[test] fn les_cases_sont_nettes() {   // côté 173 : pas un multiple de 24
    let px = rendre(Humeur::Content, 173, 0.0, false);
    let alphas: std::collections::HashSet<u8> = px.pixels().iter().map(|p| p.alpha()).collect();
    assert!(alphas.iter().all(|a| *a == 0 || *a == 255), "{alphas:?}");
}
#[test] fn petite_fenetre_cases_d_au_moins_3_px() {
    let p = poser(&apparence(Humeur::Affame), 2.0, 0.0, 0.0);
    assert!(((112.0 / CASES_FENETRE) * p.echelle).floor() >= 3.0);
    assert!(opaques(&rendre(Humeur::Affame, 112, 0.0, false)) > 1000);
}
#[test] fn translucide_une_seule_couche() {
    let px = rendre(Humeur::VeilleJeu, 160, 0.0, false);
    let alphas: std::collections::HashSet<u8> = px.pixels().iter().map(|p| p.alpha()).filter(|a| *a > 0).collect();
    assert_eq!(alphas.len(), 1, "{alphas:?}");
}
#[test] fn l_icone_est_remplie_par_le_spectre() { assert!(opaques(&dessiner_icone(32).unwrap()) > 32 * 32 / 3); }
```
et dans `apparence.rs`, remplacer `jamais_plus_de_30…` par `jamais_plus_de_10_images_par_seconde_et_rien_en_jeu` (`ips(h) <= 10`, `ips(VeilleJeu) == 0`).

- [ ] **Step 2:** `cargo test` → échecs attendus (`dessiner_spectre` absent, `ips` à 20/30).
- [ ] **Step 3:** implémenter `dessiner_spectre` et `dessiner_icone` ; dans `fenetre.rs::dessiner`, `let pose = spectre::poser(&a, t, fermeture_clignement(t, self.debut_clignement), sursaut);` puis `dessin::dessiner_spectre(cadre, &pose, bx, by, self.blob.w as f32)` ; retirer le champ `calque` et son allocation ; `ips` aux nouvelles valeurs.
- [ ] **Step 4:** `cargo test` → tout PASS ; `cargo clippy --all-targets -- -D warnings` propre ; `cargo test --release chrono_blob -- --ignored --nocapture` → durée par image ≤ celle d'avant (noter les deux chiffres dans le message de commit).
- [ ] **Step 5: vérif visuelle** : `cargo test apercu -- --ignored` puis ouvrir `target/apercu.bmp` : 7 humeurs lisibles, bulle, icône ; `cargo run --release` : le Spectre apparaît en bas à droite, clic = saut + bulle, clic droit = menu, zones vides laissent passer les clics.
- [ ] **Step 6: commit** — `git add src/dessin.rs src/fenetre.rs src/apparence.rs` puis `git commit -m "Le blob devient le Spectre pixel art"`.

---

### Task 3: nettoyage de l'ancien rendu

**Files:**
- Delete: `src/eclairage.rs`
- Modify: `src/scene.rs` → ne garder que `fermeture_clignement` et `bailler` (et leurs tests) ; ou les déplacer dans `spectre.rs` et supprimer `scene.rs` (au choix de l'implémenteur, une seule source).
- Modify: `src/main.rs`, `src/dessin.rs` (retirer `Style`, `dessiner_blob*`, `remplir_corps_eclaire`, `chemin_corps`, `composer`/`poser_pixel` s'ils ne servent plus qu'au corps).

- [ ] **Step 1:** supprimer le code mort listé ; `cargo build` sans avertissement `dead_code`, `#[allow(dead_code)]` de la Tâche 1 retiré.
- [ ] **Step 2:** `cargo test` → tout PASS ; `cargo clippy --all-targets -- -D warnings` propre ; `cargo fmt --check` propre.
- [ ] **Step 3: commit** — `git add -A src` puis `git commit -m "Retire l'ancien rendu gelée"`.

---

### Task 4: icône, capture et documentation

**Files:**
- Modify: `assets/voidblob.ico`, `docs/screenshots/ui.png`, `README.md`, `docs/SPEC.md`, `CHANGELOG.md`

- [ ] **Step 1:** `cargo test --release -- --ignored ecrire_icone` → `assets/voidblob.ico` régénéré ; vérifier qu'il montre le Spectre (aperçu Windows).
- [ ] **Step 2:** `cargo test apercu -- --ignored`, puis convertir `target/apercu.bmp` en `docs/screenshots/ui.png` :
  `Add-Type -AssemblyName System.Drawing; [System.Drawing.Image]::FromFile("$PWD\target\apercu.bmp").Save("$PWD\docs\screenshots\ui.png", [System.Drawing.Imaging.ImageFormat]::Png)`.
- [ ] **Step 3:** README, puce « A living blob » : remplacer « breathing body lit like a 3D jelly » par une description du Spectre
  (« a small pixel-art ghost from the Void: wavy hem, soft halo, blinking eyes, mouth, eyebrows, cheeks, sweat drop and « z z z » »).
  `docs/SPEC.md` ligne 55 : décrire le rendu pixel art (grille 16 colonnes, cases nettes, plus d'éclairage par pixel).
  `CHANGELOG.md` : nouvelle section `## Unreleased` en tête : « The blob is now the Spectre, a pixel-art ghost (window, notification-area icon and app icon). Fewer frames per second: lighter on the CPU. » — pas de changement de version dans `Cargo.toml` (la release passe par Shipyard).
- [ ] **Step 4:** `cargo build --release` (l'exe embarque le nouvel `.ico`) ; `cargo test` → PASS.
- [ ] **Step 5: commit** — `git add assets/voidblob.ico docs/screenshots/ui.png README.md docs/SPEC.md CHANGELOG.md` puis `git commit -m "Icône, capture et docs du Spectre"`.
