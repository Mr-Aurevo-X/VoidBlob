# Blob « Gelée » 3D Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Remplir le corps du blob pixel par pixel avec un éclairage de volume (diffus, spéculaire, Fresnel, cœur clair), sans changer la silhouette ni le reste.

**Architecture:** Une fonction pure `eclairer` (nouveau `src/eclairage.rs`) donne la couleur d'un point de surface à partir de sa normale. La `Scene` expose la forme (centre, rayon, ondulation, temps) pour retrouver le rayon déformé à chaque angle, donc la normale d'un dôme. `dessin.rs` remplit le corps avec un masque tiny-skia du chemin actuel (bord anti-aliasé et zone cliquable inchangés) et colore chaque pixel couvert.

**Tech Stack:** Rust, tiny-skia 0.11 (`Mask`, `Pixmap`), windows-sys.

**Spec:** `docs/superpowers/specs/2026-12-11-blob-gelee-3d-design.md` (et `docs/SPEC.md` pour le budget).

## Global Constraints

- Budget : moins de 1 % de CPU au total, 30 à 60 Mo de RAM max, aucun FPS perdu en jeu.
- Pas de GPU, pas de nouvelle dépendance, pas d'image : tout en code.
- Couleurs : cyan `#6a9bb8`, rouge `#e03545` (via `couleur_stress`), fond transparent ; pixel entièrement transparent = clic traversant.
- Chaque nouveau `src/*.rs` commence par l'en-tête de copyright et `SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0`.
- Code et commentaires en français, messages de commit en anglais, pas de push.
- Vérification finale : `cargo test` puis `cargo clippy --all-targets`, mesure CPU/RAM réelle notée dans le README.

## Review Focus

1. Tremblement et sursaut (`decalage`, échelle `Style::taille`) : l'éclairage doit suivre le corps, pas rester figé dans la fenêtre → test « le reflet suit le décalage » (tâche 3).
2. Bord du corps : pixels du bord partiellement couverts, jamais de pixel opaque hors du chemin → test « hors du chemin tout reste transparent » (tâche 3).
3. Rayon nul ou ondulation extrême : pas de division par zéro ni de NaN → test « normale finie au centre et au bord » (tâche 1).
4. Mode translucide (veille de jeu, `opacite < 0.995`) : le corps passe toujours par `calque` → inchangé, vérifié à l'œil (tâche 4).
5. Grande taille à 150 % d'échelle (≈ 330 px de côté) au rythme de 30 i/s : coût CPU → mesure humeur « Essoufflé » en taille Grand (tâche 4).

---

### Task 1: Éclairage pur

**Files:**
- Create: `src/eclairage.rs`
- Modify: `src/main.rs` (déclarer `mod eclairage;`)

**Interfaces:**
- Produces:
  - `pub struct Matiere { pub speculaire: f32, pub bord: f32, pub noyau: f32 }` (Clone, Copy, Debug, PartialEq)
  - `pub fn normale_dome(dx: f32, dy: f32, r: f32) -> [f32; 3]` : normale unitaire d'un dôme de rayon `r` au point (dx, dy) relatif au centre ; `[0,0,1]` si `r <= 0` ; au-delà du bord, `d` est borné à 1.
  - `pub fn eclairer(n: [f32; 3], couleur: Rvb, claire: Rvb, m: &Matiere) -> Rvb`, composantes bornées à [0, 1].

Valeurs fixées (calées sur la maquette A, repère écran, y vers le bas) : lumière `L = normaliser(-0.45, -0.55, 0.7)`, demi-vecteur `H = normaliser(L + (0,0,1))`.
`couleur·(0.28 + 0.7·max(0, n·L)) + (1 − couleur)·noyau·0.35·nz² + claire·bord·(1 − max(0,nz))^2.4 + blanc·speculaire·max(0, n·H)^46`.

- [ ] **Step 1: Write the failing tests** (dans `src/eclairage.rs`, module `tests`)

```rust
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
```

- [ ] **Step 2: Run** `cargo test eclairage` — Expected: échec de compilation (`eclairer` introuvable).
- [ ] **Step 3: Implement** `Matiere`, `normale_dome`, `eclairer` dans `src/eclairage.rs` (en-tête SPDX, doc `//!` en français), `mod eclairage;` dans `src/main.rs`.
- [ ] **Step 4: Run** `cargo test eclairage` — Expected: 4 tests PASS.
- [ ] **Step 5: Commit** `git add src/eclairage.rs src/main.rs && git commit -m "Add per-pixel volume lighting for the blob body"`

---

### Task 2: La scène expose sa forme

**Files:**
- Modify: `src/scene.rs` (struct `Scene`, `calculer_scene`, tests)

**Interfaces:**
- Consumes: `deformation(angle, t)` existant.
- Produces:
  - `pub struct Forme { pub cx: f32, pub cy: f32, pub r: f32, pub ondulation: f32, pub t: f32 }` (Clone, Copy, Debug, PartialEq) avec `pub fn rayon_a(&self, angle: f32) -> f32` = `r·(1 + ondulation·deformation(angle, t))`.
  - Nouveau champ `pub forme: Forme` dans `Scene`, rempli dans `calculer_scene` avec les mêmes valeurs que l'appel `contour(CX, CY, r, t, a.ondulation)`.

- [ ] **Step 1: Write the failing test**

```rust
#[test]
fn la_forme_redonne_le_contour() {
    let s = calculer_scene(&apparence(Humeur::Essouffle), 2.7, 0.0, 0.0);
    let pts = contour(s.forme.cx, s.forme.cy, s.forme.r, s.forme.t, s.forme.ondulation);
    for q in pts {
        let a = (q.y - s.forme.cy).atan2(q.x - s.forme.cx);
        let d = ((q.x - s.forme.cx).powi(2) + (q.y - s.forme.cy).powi(2)).sqrt();
        assert!(proche(d, s.forme.rayon_a(a)));
    }
}
```

(Vérifier le nom exact de la variante d'humeur la plus ondulante dans `src/humeur.rs`.)

- [ ] **Step 2: Run** `cargo test scene` — Expected: échec de compilation (`forme` absent).
- [ ] **Step 3: Implement** `Forme`, `rayon_a` et le champ `forme`.
- [ ] **Step 4: Run** `cargo test` — Expected: tout PASS.
- [ ] **Step 5: Commit** `git commit -am "Expose the blob shape so the body can be lit"`

---

### Task 3: Corps éclairé dans le rendu

**Files:**
- Modify: `src/dessin.rs` (`Style`, `dessiner_corps`, tests)
- Modify: `docs/SPEC.md` (section Rendu, une phrase)

**Interfaces:**
- Consumes: `Matiere`, `normale_dome`, `eclairer` (tâche 1) ; `Scene::forme`, `Forme::rayon_a` (tâche 2).
- Produces: `Style { taille, halo, halo_rayon, matiere: Matiere }` ; `Style::VOID_GLOW` garde `taille 1.15, halo 1.9, halo_rayon 1.15` et prend `matiere: Matiere { speculaire: 0.85, bord: 0.85, noyau: 0.9 }` (à retoucher à l'œil en tâche 4). Les champs `reflet` et `lisere` disparaissent, ainsi que le dégradé radial, le liseré tracé et l'ellipse de reflet de `dessiner_corps`.

Algorithme du remplissage (dans `dessiner_corps`, avant joues, sourcils, yeux et bouche, qui ne changent pas) :
1. `Mask::new(px.width(), px.height())`, puis `mask.fill_path(&corps, FillRule::Winding, true, tr)`.
2. Rectangle englobant : `corps.bounds()` transformé par `tr`, élargi d'1 px, borné à l'image.
3. `inv = tr.invert()` ; pour chaque pixel couvert (`couverture > 0`) : centre du pixel → repère scène via `inv`, `(dx, dy)` relatif à `(forme.cx, forme.cy)`, `r = forme.rayon_a(dy.atan2(dx))`, `c = eclairer(normale_dome(dx, dy, r), s.couleur, s.couleur_claire, &st.matiere)`, puis composer en source-over avec l'alpha `couverture/255` (même calcul prémultiplié que `poser_pixel`, à réutiliser).

- [ ] **Step 1: Write the failing tests** (module de tests de `dessin.rs`, scène `calculer_scene(&apparence(Humeur::Content), 1.0, 0.0, 0.0)`, `Pixmap` 200×200, `dessiner_blob(…, 0.0, 0.0, 200.0)`)

```rust
#[test]
fn le_point_le_plus_clair_est_en_haut_a_gauche_du_corps() { /* cherche le pixel de luminance max dans le
   disque du corps hors des yeux (sous la ligne des yeux exclue) ; assert x < centre_x && y < centre_y */ }

#[test]
fn hors_du_chemin_tout_reste_transparent_sauf_le_halo() { /* avec une scène dont halo_opacite = 0.0 :
   les quatre coins et un point à 1.3·r du centre ont alpha == 0 */ }

#[test]
fn le_reflet_suit_le_decalage() { /* même scène avec decalage.x += 8.0 : la colonne du pixel le plus clair
   se déplace d'environ 8·2 px (±2) */ }
```

- [ ] **Step 2: Run** `cargo test dessin` — Expected: les tests échouent (le dégradé actuel place le maximum ailleurs ou `Style` ne compile pas).
- [ ] **Step 3: Implement** le nouveau `Style` et le remplissage décrit ci-dessus ; dans `docs/SPEC.md` § Rendu, ajouter : « Corps éclairé pixel par pixel comme un volume (reflet, bord lumineux, cœur clair), sans GPU. »
- [ ] **Step 4: Run** `cargo test` puis `cargo clippy --all-targets` — Expected: tout PASS, aucun avertissement.
- [ ] **Step 5: Commit** `git commit -am "Light the blob body as a 3D jelly"`

---

### Task 4: Vérifier dans l'app, régler, mesurer

**Files:**
- Modify: `src/dessin.rs` (valeurs de `Style::VOID_GLOW` seulement, si besoin)
- Modify: `README.md` (section « Measured footprint », et la description du rendu si elle parle du dégradé)

- [ ] **Step 1:** `cargo build --release`, lancer l'app, regarder chaque humeur (Content, Gonflé, Essoufflé, Affamé, Ennuyé, Endormi) et le mode translucide, en tailles Petit et Grand. Ajuster seulement `matiere` si le reflet brûle ou si le bord est trop fort.
- [ ] **Step 2:** Mesurer comme le 10 décembre (taille Moyen, 15 s de chauffe, 1 min), plus une ligne Essoufflé en taille Grand. Expected: CPU < 1 % de la machine, RAM privée ≈ 9 Mo.
- [ ] **Step 3:** Mettre à jour le tableau du README (date 11 December 2026, nouvelles valeurs, ligne « Out of breath, large size »).
- [ ] **Step 4: Run** `cargo test` puis `cargo clippy --all-targets` — Expected: PASS, aucun avertissement.
- [ ] **Step 5: Commit** `git add README.md src/dessin.rs docs/superpowers && git commit -m "Measure the lit blob and document it"`
