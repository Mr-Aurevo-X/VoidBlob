# Changelog

## 0.3.0

- License changed to GPL-3.0-or-later. Version 0.2.0 and earlier stay under the PolyForm Noncommercial License 1.0.0.
- New « À propos de VoidBlob… » menu entry: version, licence, no-warranty notice and a link to the source code (opened in your browser only if you click « Oui »).
- The body is lit pixel by pixel like a 3D jelly (specular highlight, light rim, bright core, soft shading), still without GPU and under 1 % CPU.
- The executable now carries its product name, publisher, copyright and version in its file properties.
- The installer shows the licence and ships `THIRD_PARTY_NOTICES.md` (licences of the bundled Rust crates); so does the portable zip.
- New `PRIVACY.md`, `TERMS.md`, `SECURITY.md` and `CONTRIBUTING.md`.

## 0.2.0

- Installer (Inno Setup, per user, optional start at sign-in) and portable zip.
- App icon drawn from the blob itself.
- Editable sentences and a Phrases window; the bubble knows the real time and notices long sessions.
- Right click on the blob opens the menu.

## 0.1.0

- First native version: Win32 layered window drawn with tiny-skia, 7 moods, game standby, notification-area icon.
