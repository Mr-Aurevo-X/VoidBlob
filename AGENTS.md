# VoidBlob — consignes pour les agents

Propriétaire : Aurélien (GitHub `Mr-Aurevo-X`), francophone, Belgique, fuseau `Europe/Brussels`. Seul développeur, pas de pull request externe.

- Le cahier des charges est `docs/SPEC.md`. Il fait foi, en particulier le **budget de ressources** : 30 à 60 Mo de RAM, moins de 1 % de CPU, aucun FPS perdu en jeu.
- 100 % local, aucune requête réseau. Aucune frappe, aucun titre de fenêtre, aucun contenu lu.
- Lecture seule sur le système : le blob observe, il ne ferme ni ne modifie rien.
- Couleurs Void Glow : cyan `#6a9bb8`, rouge `#e03545`, fond transparent. Rendu natif Rust (Win32 + tiny-skia), pas de webview : c'est ce qui tient le budget mémoire. Un pixel entièrement transparent laisse passer les clics.
- Tout est dessiné en code. Seule image : `assets/voidblob.ico`, générée depuis le dessin du blob (`cargo test -- --ignored ecrire_icone`).
- Interface de l'app en français. Le `README.md` est unique et en anglais seulement ; `docs/SPEC.md` reste en français (doc interne). Messages de commit en anglais.
- Licence : PolyForm Noncommercial 1.0.0. `LICENSE` contient le texte seul ; `NOTICE` (Required Notice, copyright, composants tiers) ; `LICENSE.fr.md` est une traduction informative. Chaque fichier `src/*.rs` commence par l'en-tête de copyright et `SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0`.
- Distribution : installateur `scripts/Build-Setup.ps1` (kit Inno Setup partagé de DevTreeTemplates, vendu dans `installer/` : ne pas modifier `app.iss`, `prereq-webview2.iss` ni `installer/Build-Installer.ps1` ici ; réglages propres dans `installer.json` et `voidblob.iss`) et zip portable `scripts/Build-Portable.ps1` (exe + LICENSE, NOTICE, TRADEMARK.md). Jamais de build ni de donnée utilisateur dans git.
- Ne pas créer de dépôt distant, pousser, poser de tag ni publier de release sans demande explicite.
- Vérifier avant de livrer : `cargo test` puis `cargo clippy --all-targets` à la racine. Mesurer la RAM et le CPU réels de l'app et les noter dans le README.
