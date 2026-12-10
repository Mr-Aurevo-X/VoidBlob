# VoidBlob

Un Tamagotchi pour PC : une petite boule lumineuse Void Glow qui vit dans un coin de l'écran et réagit à l'état réel de l'ordinateur. Elle gonfle quand la RAM est pleine, rougit quand ça chauffe, s'ennuie quand tu pars, et dort pendant les jeux. 100 % local.

Cahier des charges : `docs/SPEC.md`. Nom provisoire, à changer librement.

## État : v0.1

- Fenêtre sans bordure, transparente, toujours au-dessus, en bas à droite. On la déplace en la glissant ; la position et la taille sont retenues.
- Blob dessiné en SVG : corps organique qui respire, yeux qui clignent, bouche, sourcils, joues, « z z z ». Couleur interpolée entre cyan `#6a9bb8` et rouge `#e03545`.
- 7 humeurs : content, gonflé (RAM), essoufflé (CPU), affamé (disque), ennuyé (inactif), endormi (inactif longtemps ou la nuit), veille de jeu (plein écran). Transitions douces (~550 ms).
- Mesures toutes les 5 s dans un thread Rust. Humeur calculée par une fonction pure avec lissage (une alerte doit durer pour s'allumer, et retomber sous le seuil moins une marge pour s'éteindre). L'interface ne reçoit un événement que quand l'humeur change.
- Clic : sursaut et bulle d'une phrase avec le vrai chiffre. Elle se ferme après 6 s ou au clic suivant.
- Icône de notification : afficher / cacher (aussi au clic gauche sur l'icône), taille petit / moyen / grand, quitter.

## Fichiers de l'utilisateur

Dans `%APPDATA%\be.voidblob.desktop\` :

- `seuils.json` : les seuils des humeurs, créé au premier lancement (modèle : `src-tauri/seuils.json`). Un champ absent prend sa valeur par défaut ; un fichier illisible est ignoré.
- `fenetre.json` : position et taille du blob.

## Commandes

| Commande | Rôle |
| --- | --- |
| `npm run dev` | lance l'app en développement (Tauri + Vite sur le port 1430) ; les touches 1 à 7 forcent une humeur |
| `npm run build` | vérifie les types et construit l'interface dans `dist/` |
| `npm run desktop` | construit l'exécutable et l'installateur NSIS |
| `npm run typecheck` / `lint` / `test` | vérifications séparées |
| `npm run check` | les trois à la suite |
| `cargo test` (dans `src-tauri`) | tests Rust ; `cargo test -- --ignored --nocapture` lit en plus les vrais capteurs |

L'icône de l'app (`src-tauri/icons/`) est dessinée en code puis déclinée par `npx tauri icon src-tauri/icons/source/icone.png -o src-tauri/icons`.

## Consommation mesurée

Mesuré le 10 décembre 2026 sur l'exécutable release (`tauri build --no-bundle`), Windows 11, 16 cœurs logiques, écran 3440 × 1440, taille moyenne. Chiffres pour l'app entière : `voidblob.exe` **et** ses 6 processus WebView2. Une minute de mesure après 15 s de chauffe (40 s en veille de jeu).

- **CPU** : temps processeur cumulé de tous les processus, en pourcentage de la machine entière, comme le Gestionnaire des tâches.
- **RAM** : « jeu de travail privé », la colonne Mémoire du Gestionnaire des tâches.

| État | Images/s | CPU | RAM privée | dont `voidblob.exe` |
| --- | --- | --- | --- | --- |
| Endormi | 12 | 0,31 % | 96 Mo | 11 Mo |
| Content | 20 | 0,51 % | 96 Mo | 11 Mo |
| Essoufflé (le plus animé) | 30 | 0,51 % | 99 Mo | 12 Mo |
| Veille de jeu (fenêtre cachée) | 0 | 0,00 % | 89 Mo | 11 Mo |

- **CPU : dans le budget** (< 1 %), et nul en veille de jeu.
- **RAM : hors budget.** La spec demande 30 à 60 Mo ; on est à environ 96 Mo. Le binaire Rust ne pèse que 11 Mo, le reste (~85 Mo) vient de WebView2 (processus navigateur, GPU, rendu, utilitaires).
- Essai non retenu : avec des options de lancement WebView2 (`--disable-gpu --renderer-process-limit=1 --js-flags=--lite-mode`…), la RAM descend à **74 Mo** et le CPU à 0,28 %, transparence intacte. C'est mieux, mais encore au-dessus de 60 Mo.

## Limites connues

- Les zones transparentes de la fenêtre ne laissent pas passer les clics (constaté sous WebView2). La fenêtre est donc serrée autour du blob et ne s'agrandit que le temps de la bulle.
- Les jeux en « fenêtré sans bordure » ne sont pas toujours vus comme plein écran par Windows. La liste de processus de jeux réglable (SPEC, risque 3) n'est pas encore faite.
- Le menu de l'icône de notification a été vérifié par les tests et la compilation, et l'icône est bien inscrite par Windows. Il n'a pas été cliqué automatiquement : à vérifier à la main.
