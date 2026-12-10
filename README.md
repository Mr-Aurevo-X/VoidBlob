# VoidBlob

Un Tamagotchi pour PC : une petite boule lumineuse Void Glow qui vit dans un coin de l'écran et réagit à l'état réel de l'ordinateur. Elle gonfle quand la RAM est pleine, rougit quand ça chauffe, s'ennuie quand tu pars, et dort pendant les jeux. 100 % local.

Cahier des charges : `docs/SPEC.md`. Nom provisoire, à changer librement.

## État : v0.1, rendu natif

- Un seul exécutable Rust d'environ 0,8 Mo, sans webview. La fenêtre est une fenêtre Windows « superposée » : chaque pixel a sa propre transparence, et les zones vides laissent passer les clics vers ce qui est dessous.
- La fenêtre est toujours au-dessus, en bas à droite. On la déplace en la glissant ; la position et la taille sont retenues. Un second lancement s'arrête tout seul.
- Blob dessiné en code avec tiny-skia (allure « Void Glow ») :
  - un cœur lumineux, un liseré clair, un reflet et un halo ;
  - un corps organique qui respire, des yeux qui clignent, une bouche, des sourcils, des joues, des « z z z ».
  - Sa couleur est interpolée entre le cyan `#6a9bb8` et le rouge `#e03545`.
- 7 humeurs : content, gonflé (RAM), essoufflé (CPU), affamé (disque), ennuyé (inactif), endormi (inactif longtemps ou la nuit), veille de jeu (plein écran). Les transitions sont douces (~550 ms).
- Les mesures sont prises toutes les 5 s dans un thread à part. L'humeur est calculée par une fonction pure avec lissage : une alerte doit durer pour s'allumer, et retomber sous le seuil moins une marge pour s'éteindre. La fenêtre n'est prévenue que quand l'humeur change.
- **Clic** : le blob sursaute et une bulle affiche une phrase avec le vrai chiffre. Elle se ferme après 6 s ou au clic suivant. Le texte utilise la police Segoe UI de Windows, chargée seulement pendant que la bulle est ouverte.
- **Veille de jeu** : quand une application est en plein écran, ou qu'un jeu de la liste `jeux` est au premier plan (même en « fenêtré sans bordure »), la fenêtre se cache et l'animation s'arrête. Seuls le plein écran et l'heure sont encore mesurés. Le blob revient 10 s après la sortie.
- **Icône de notification**, dessinée elle aussi en code : un clic gauche affiche ou cache le blob. Le clic droit ouvre un menu (afficher ou cacher, taille petit / moyen / grand, quitter).

## Fichiers de l'utilisateur

Dans `%APPDATA%\be.voidblob.desktop\` :

- `seuils.json` : les seuils des humeurs, créé au premier lancement (modèle : `seuils.json` à la racine). Un champ absent prend sa valeur par défaut ; un fichier illisible est ignoré. Les changements sont pris en compte au prochain lancement.
  - `jeux` : les noms de fichiers `.exe` qui déclenchent la veille de jeu quand leur fenêtre est au premier plan. Majuscules et `.exe` sont facultatifs. Une douzaine de jeux courants y sont déjà (Valorant, Fortnite, League of Legends, CS2…) ; ajoute les tiens, ou mets `[]` pour ne garder que le plein écran. Le nom du processus au premier plan est lu toutes les 5 s, comparé à la liste puis oublié : jamais le titre de la fenêtre.
- `fenetre.json` : position et taille du blob.

## Commandes

| Commande | Rôle |
| --- | --- |
| `cargo run --release` | lance VoidBlob |
| `cargo build --release` | construit `target/release/voidblob.exe` |
| `cargo test` | tests (humeurs, géométrie, couleurs, phrases, rendu) |
| `cargo clippy --all-targets` | vérification du code |
| `cargo test -- --ignored --nocapture` | lit en plus les vrais capteurs, et écrit `target/apercu.bmp` (les 7 humeurs et la bulle) et `target/variantes.bmp` (allures comparées) |

## Consommation mesurée

Mesures du 10 décembre 2026 sur l'exécutable release :
- machine : Windows 11, 16 cœurs logiques, écran 3440 × 1440 ;
- blob en taille moyenne ;
- une minute de mesure après 15 s de chauffe (40 s en veille de jeu).

Ce que mesurent les colonnes :
- **CPU** : temps processeur en pourcentage de la machine entière, comme dans le Gestionnaire des tâches.
- **RAM privée** : la colonne Mémoire du Gestionnaire des tâches.
- **Working set** : RAM privée plus les bibliothèques Windows partagées.

| État | Images/s | CPU | RAM privée | Working set |
| --- | --- | --- | --- | --- |
| Endormi | 12 | 0,20 % | 8,5 Mo | 21,6 Mo |
| Content | 20 | 0,27 % | 8,5 Mo | 21,6 Mo |
| Essoufflé (le plus animé) | 30 | 0,29 % | 8,5 Mo | 21,6 Mo |
| Veille de jeu (fenêtre cachée) | 0 | 0,00 % | 8,5 Mo | 21,6 Mo |

**Dans le budget** : la spec demande moins de 1 % de CPU et au plus 60 Mo de RAM.

Après l'ajout de la liste de jeux (lecture du processus au premier plan toutes les 5 s), l'état content mesure 0,24 % de CPU et 9,2 Mo de RAM privée : même ordre de grandeur.

À titre de comparaison, la première version (Tauri + React + WebView2) demandait 96 Mo de RAM privée répartis sur 7 processus, pour 0,3 à 0,5 % de CPU.

## Limites connues

- Un jeu en « fenêtré sans bordure » qui n'est pas dans la liste `jeux` n'est pas détecté : il faut l'y ajouter.
- L'exécutable n'a pas encore d'icône de fichier ni d'installateur : il se lance tel quel.
- Le menu de l'icône (taille, quitter) a été vérifié par les tests et la compilation, mais pas cliqué à la main. Le clic gauche sur l'icône, lui, a été vérifié en vrai.
