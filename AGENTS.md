# VoidBlob — consignes pour les agents

Propriétaire : Aurélien (GitHub `Mr-Aurevo-X`), francophone, Belgique, fuseau `Europe/Brussels`. Seul développeur, pas de pull request externe.

- Le cahier des charges est `docs/SPEC.md`. Il fait foi, en particulier le **budget de ressources** : 30 à 60 Mo de RAM, moins de 1 % de CPU, aucun FPS perdu en jeu.
- 100 % local, aucune requête réseau. Aucune frappe, aucun titre de fenêtre, aucun contenu lu.
- Lecture seule sur le système : le blob observe, il ne ferme ni ne modifie rien.
- Couleurs Void Glow : cyan `#6a9bb8`, rouge `#e03545`, fond transparent. Sous WebView2, une zone entièrement transparente ne reçoit pas les clics : fond `rgba` non nul.
- Pas d'image en v0.1 : tout est dessiné en code.
- Interface, docs et commits en français.
- Ne pas créer de dépôt distant, pousser, poser de tag ni publier de release sans demande explicite.
- Vérifier avant de livrer : `cargo test` dans `src-tauri`, puis `npm run check`. Mesurer la RAM et le CPU réels de l'app et les noter dans le README.
