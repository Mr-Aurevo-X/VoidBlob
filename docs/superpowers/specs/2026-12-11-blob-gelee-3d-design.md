# Blob « Gelée » : éclairage en volume — design court

Date : 11 décembre 2026. Taille : petit changement (rendu du corps seulement).

## Intention

Donner au blob un vrai aspect 3D, sans changer ce qu'il est ni ce qu'il fait. On garde la forme, les animations, les humeurs, la bulle et les clics. Seule change la manière de remplir le corps : au lieu d'un dégradé plat, chaque pixel est éclairé comme la surface d'une gelée.

## Objectifs

- Volume lisible : reflet spéculaire net en haut à gauche, bord lumineux (effet Fresnel), cœur clair translucide, ombre douce en bas à droite.
- Toutes les humeurs gardent leurs couleurs (cyan `#6a9bb8` → rouge `#e03545`) et leurs mouvements (souffle, ondulation, tremblement, sursaut).
- Rester dans le budget : moins de 1 % de CPU au total, RAM quasi inchangée.

## Hors champ

- Pas de moteur 3D, pas de GPU (Direct3D, wgpu) : RAM et FPS en jeu hors budget.
- Le visage, les joues, les sourcils, les « z » et la bulle restent dessinés comme aujourd'hui, par-dessus le corps.
- Pas de nouvelle option de menu.

## Anti-objectifs

- Un blob qui perd des FPS en jeu ou qui dépasse 1 % de CPU.
- Un bord crénelé : le contour doit rester aussi lisse qu'aujourd'hui.
- Des clics captés en dehors du blob visible.

## Approches envisagées

| Piste | Idée | Pourquoi pas retenue |
| --- | --- | --- |
| **A. Gelée** (retenue) | Éclairage par pixel du corps actuel | — |
| B. Goutte liquide | Métaballes, gouttelettes satellites | Plus coûteuse, change la zone cliquable |
| C. Orbe et noyau | Sphère de verre, créature en noyau | Visage petit, coût le plus élevé |
| D. Cristal | Maillage 3D à facettes qui tourne | Style « pierre » loin du blob mou |

Aurélien a choisi A le 11 décembre 2026 après les maquettes animées.

## Le comment

- **Scène** (`src/scene.rs`, calcul pur) : la `Scene` garde en plus ce qu'il faut pour connaître le rayon à chaque angle : centre, rayon, ondulation, temps de l'ondulation, aplatissement du souffle.
- **Éclairage** : une fonction pure `eclairer(normale, couleurs, …) -> Rvb` (diffus + spéculaire Blinn + Fresnel + cœur translucide), lumière fixe en haut à gauche et devant. Normale d'un pixel : celle d'un dôme, `(dx/r, dy/r, √(1 − d²))` où `d` est la distance au centre divisée par le rayon déformé à cet angle.
- **Dessin** (`src/dessin.rs`) : le corps est rempli pixel par pixel dans le rectangle englobant du contour. Le bord anti-aliasé vient d'un masque tiny-skia du chemin actuel (`Mask::fill_path`), donc la silhouette et la zone cliquable ne bougent pas. Le reflet en ellipse et le liseré tracé disparaissent : le spéculaire et le Fresnel les remplacent. Le halo reste.
- Le mode translucide (calque puis opacité) reste tel quel.
- `docs/SPEC.md`, section Rendu : mention de l'éclairage par pixel.

## Ce qui reste au choix du constructeur (mes décisions, modifiables)

- Réglages exacts (puissance du reflet, force du bord) : calés à l'œil sur la maquette A, dans `Style::VOID_GLOW`.
- Tests : `eclairer` (le reflet est le point le plus clair, le bord plus clair que le flanc, couleur d'humeur conservée au centre) et le rayon par angle cohérent avec le contour existant.
- Vérification : `cargo test`, `cargo clippy --all-targets`, coup d'œil dans l'app réelle, puis mesure CPU/RAM refaite et notée dans le README.

## Note après réalisation (11 décembre 2026)

- `Forme` n'a pas de champ « aplatissement du souffle » : le souffle met le rayon à l'échelle de façon uniforme.
- Retirer le liseré tracé réduit la silhouette d'environ 0,7 unité de scène ; la zone cliquable change à peine, car le halo la domine.
