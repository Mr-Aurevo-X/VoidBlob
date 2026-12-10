# VoidBlob

Un Tamagotchi pour PC : une petite boule lumineuse Void Glow qui vit dans un coin de l'écran et réagit à l'état réel de l'ordinateur. Elle gonfle quand la RAM est pleine, rougit quand ça chauffe, s'ennuie quand tu pars, et dort pendant les jeux. 100 % local.

Cahier des charges : `docs/SPEC.md`. Nom provisoire, à changer librement.

## État

v0.1 en cours. Étape 1 faite : fenêtre sans bordure, transparente, toujours au-dessus, placée en bas à droite de la zone de travail, déplaçable en glissant. Un rond cyan dedans.

## Commandes

| Commande | Rôle |
| --- | --- |
| `npm run dev` | lance l'app en développement (Tauri + Vite sur le port 1430) |
| `npm run build` | vérifie les types et construit l'interface dans `dist/` |
| `npm run desktop` | construit l'exécutable et l'installateur NSIS |
| `npm run typecheck` / `lint` / `test` | vérifications séparées |
| `npm run check` | les trois à la suite |
| `cargo test` (dans `src-tauri`) | tests Rust |

L'icône de l'app (`src-tauri/icons/`) est dessinée en code puis déclinée par `npx tauri icon src-tauri/icons/source/icone.png -o src-tauri/icons`.
