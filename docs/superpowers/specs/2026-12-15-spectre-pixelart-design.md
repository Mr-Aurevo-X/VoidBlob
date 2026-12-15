# VoidBlob en Spectre pixel art — design

Date : 2026-12-15 · Taille : petit changement (seul le rendu change)

## Intention

Remplacer le blob actuel (gelée lisse éclairée en 3D) par **le Spectre** : un petit fantôme du Void en
pixel art, dans l'esprit des mascottes pixel (gros pixels, peu de couleurs, contour net), mais créature
originale. Choix de l'utilisateur parmi 4 propositions (Goutte, Pieuvre, Spectre, Bloc).

## Objectifs

- Le Spectre **remplace** la goutte partout : fenêtre du blob, icône de la zone de notification,
  `assets/voidblob.ico` (exe + installeur), capture `docs/screenshots/ui.png`.
- Toutes les humeurs existantes restent lisibles :
  - content : sourire ;
  - gonflé (RAM) : plus grand, joues roses ;
  - essoufflé (CPU) : rouge, yeux `> <`, bouche ouverte, goutte de sueur ;
  - affamé (disque) : plus petit, sourcils tristes ;
  - ennuyé : yeux mi-clos ;
  - endormi : yeux fermés, « z » en pixels ;
  - veille jeu : presque transparent (déjà invisible en jeu).
- Clignement des yeux, ourlet qui ondule en 2 images, flottement d'un pixel.
- Clic : le saut et la bulle restent tels quels.

## Hors périmètre

- Pas de choix d'apparence dans le menu (décision : remplacer, pas proposer).
- Pas de changement aux humeurs, seuils, phrases, bulle, capteurs, veille jeu, position, langue.
- Pas de renommage de l'app.

## À éviter (anti-objectifs)

- Copier la mascotte de Claude (forme, proportions) : le Spectre doit rester une créature à part.
- Pixels flous : le corps doit être net (agrandissement sans lissage, pixels entiers).
- Coûter plus de CPU qu'aujourd'hui (~0,3 %).

## Contraintes

- Rendu en code avec tiny-skia, comme aujourd'hui (pas d'image externe).
- Couleurs Void Glow : cyan `#6a9bb8` → rouge `#e03545` selon le stress, contour sombre, ton clair, ton
  foncé, reflet en haut à gauche.
- Licence GPL, en-têtes SPDX conservés.

## Approches envisagées

1. **Remplacer la goutte** (retenue par l'utilisateur) : un seul rendu à maintenir, identité nette.
2. Choix dans le menu (Spectre par défaut, Goutte en option) : écarté par l'utilisateur.
3. Garder la goutte et ajouter des détails pixel : écarté, ce n'est pas le changement voulu.

## Comment (décidé)

- **Grille** : sprite de 16 colonnes × ~12 lignes, dessiné case par case en rectangles pleins sur des pixels
  entiers ; la taille d'une case dépend de la taille de fenêtre (petit, moyen, grand) et de `echelle`.
- **Contour et ombrage automatiques** depuis le masque : contour = case vide voisine du corps ; ton clair
  sur le bord haut gauche ; ton foncé sur le bas et le bord droit.
- **Humeurs** : lire les valeurs déjà interpolées d'`Apparence` (`yeux`, `sourire`, `bouche`, `joues`,
  `tristesse`, `stress`, `echelle`, `opacite`, `halete`, `baille`…) et les ramener à des poses pixel par
  seuils. La logique d'humeur ne change pas.
- **Halo** : garder un halo léger autour du Spectre (signature « Void Glow »).
- **Animation** : 2 images d'ourlet + flottement, au pas de 6 à 8 images/s ; immobile quand rien ne bouge,
  comme aujourd'hui (la fenêtre ne redessine que si nécessaire).
- **Icône** : `dessiner_icone` dessine le Spectre (pose « content ») ; régénérer `assets/voidblob.ico`
  avec `cargo test --release -- --ignored ecrire_icone` et la planche de capture.

## Laissé au constructeur

- Le dessin exact du masque (le prototype validé sert de référence : dôme arrondi, corps de 14 de large,
  ourlet à 4 pointes en 2 images).
- Les seuils exacts qui transforment les valeurs continues d'`Apparence` en poses.
- Le sort de l'éclairage « gelée » (`eclairage.rs`) : le supprimer s'il ne sert plus.
- La mise à jour du README (texte « blob lit like a 3D jelly ») et du CHANGELOG.
