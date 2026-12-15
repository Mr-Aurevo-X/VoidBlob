# VoidBlob — cahier des charges

Un « desktop pet » (compagnon de bureau) pour PC : une petite boule lumineuse Void Glow, avec des yeux, qui vit dans un coin de l'écran et réagit à l'état réel de l'ordinateur. Elle gonfle quand la RAM est pleine, rougit quand ça chauffe, ferme les yeux quand tu es inactif, et dort pendant les jeux. Drôle, léger, 100 % local.

Version « blob » : aucune image, la créature est entièrement dessinée en code. Du pixel art pourra venir plus tard.

## Budget de ressources (non négociable)

- RAM : 30 à 60 Mo.
- CPU : moins de 1 % en moyenne.
- **Aucun FPS perdu en jeu** : quand une application est en plein écran, le blob s'endort et arrête toute animation et toute mesure non indispensable.
- Mesures toutes les 5 s. Animation plafonnée à 30 images par seconde, et mise en pause quand rien ne bouge ou quand la fenêtre est cachée.

## Ce que le blob lit

| Donnée | Source | Fréquence |
| --- | --- | --- |
| CPU total, RAM, disque système | crate Rust `sysinfo` | 5 s |
| Inactivité de l'utilisateur | `GetLastInputInfo` (Win32) | 5 s |
| Plein écran / jeu | `SHQueryUserNotificationState` (`QUNS_RUNNING_D3D_FULL_SCREEN`, `QUNS_BUSY`) | 5 s |
| Heure locale | horloge | |
| Température CPU | **optionnel, pas en v0.1** (pilote noyau, voir BlackBox/SPEC) | |

Rien n'est envoyé nulle part. Aucune frappe, aucun titre de fenêtre, aucun contenu n'est lu.

## Humeurs

Une humeur est choisie à partir des mesures, avec des seuils **qui doivent durer** (lissage sur 30 s à 2 min) pour que le blob ne change pas d'état toutes les secondes.

| Humeur | Déclencheur (indicatif, à régler) | Apparence |
| --- | --- | --- |
| Content | tout est normal | cyan doux, respire lentement, cligne des yeux |
| Gonflé | RAM > 85 % pendant 1 min | grossit, joues tendues |
| Essoufflé | CPU > 85 % pendant 1 min | halète, tremble légèrement, vire au rouge |
| Affamé | disque système > 90 % | yeux tristes, bouche ouverte, plus petit |
| Ennuyé | inactif > 5 min | regarde ailleurs, bâille |
| Endormi | inactif > 20 min, ou la nuit (0 h – 6 h) | yeux fermés, « z z z », lueur très faible |
| En veille de jeu | plein écran détecté | endormi, **aucune animation**, quasi invisible |
| Joyeux | retour après une longue absence | saute, yeux en croissant, une seconde |

Les seuils sont dans un fichier de configuration, pas en dur dans le code.

## Interactions

- Fenêtre sans bordure, transparente, toujours au-dessus, dans un coin (bas droite par défaut).
- Glisser-déposer pour la déplacer. La position est retenue.
- **Clic** : il réagit (sursaut, rire) et une bulle affiche l'état en une phrase (« J'ai trop mangé : RAM à 91 % »).
- **Double-clic** : mini panneau avec les chiffres réels.
- Option « traversable » : les clics passent à travers le blob.
- Icône dans la zone de notification : afficher / cacher, mode traversable, taille (petit / moyen / grand), démarrer avec Windows, quitter.
- Interface en français et en anglais (menu « Langue ») : tous les textes passent par `src/textes.rs`, un test vérifie que les deux dictionnaires ont les mêmes clés. Par défaut, la langue commune des apps Mr-Aurevo-X (`%LOCALAPPDATA%\Mr-Aurevo-X\user-settings.json`, clé `language`), puis le choix propre à VoidBlob, puis la langue de Windows. Phrases du blob : `phrases.json` (fr) et `phrases.en.json` (en).

## Rendu

- Dessin natif en Rust (tiny-skia) dans une fenêtre Windows superposée, sans webview. Le blob est le Spectre, un fantôme en pixel art : grille de 16 colonnes (contour et ombrage calculés depuis un masque), cases nettes sans lissage, ourlet animé en 2 images, halo léger, sans GPU. Décision du 15 décembre 2026 : il remplace la gelée éclairée par pixel.
- Couleurs Void Glow : fond transparent, lueur cyan `#6a9bb8` au calme, rouge `#e03545` quand ça va mal, interpolation entre les deux.
- Toutes les transitions sont douces (300 à 800 ms).

## Architecture

- Rust seul, Win32 natif (`windows-sys`), rendu `tiny-skia`, texte `ab_glyph` avec la police Segoe UI de Windows. Décision du 10 décembre 2026 : la première version Tauri + React + WebView2 consommait environ 96 Mo de RAM, hors budget.
- Thread de mesure toutes les 5 s, calcul de l'humeur (fonction pure, testée), message à la fenêtre **seulement quand l'humeur change**.
- Thread de l'interface : rendu et animations, cadencés par des minuteries Windows.

## Feuille de route

- **v0.1** : fenêtre transparente, blob animé, humeurs Content, Gonflé, Essoufflé, Affamé, Ennuyé, Endormi, veille de jeu. Clic et bulle. Icône de notification.
- **v0.2** : double-clic et panneau, mode traversable, démarrage avec Windows, réglage des seuils.
- **v0.3** : journal de la journée (« aujourd'hui j'ai eu chaud 3 fois »), lien avec BlackBox (le blob est malade après un crash).
- **v0.4** : sprites en pixel art, au choix.

## Risques

1. Transparence et « toujours au-dessus » : validées avec une fenêtre superposée (`UpdateLayeredWindow`).
2. Les pixels entièrement transparents de la fenêtre laissent passer les clics vers ce qui est dessous : seul le blob et sa lueur les reçoivent.
3. Détection du plein écran : certains jeux en « fenêtré sans bordure » ne sont pas vus comme plein écran. Prévoir aussi une liste de processus de jeux réglable. Fait : champ `jeux` de `seuils.json`, comparé au processus de la fenêtre au premier plan.
