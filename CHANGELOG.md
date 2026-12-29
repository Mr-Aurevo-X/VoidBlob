# Changelog

## 0.4.2

- About shows the project's new address: github.com/MrAurevo/VoidBlob.

Windows builds are not code-signed; SmartScreen may warn. Each asset is listed with its SHA-256 in `SHA256SUMS.txt`.

## 0.4.1

- The author's name is now shown as Mr-Aurevo.

Windows builds are not code-signed; SmartScreen may warn. Each asset is listed with its SHA-256 in `SHA256SUMS.txt`.

## 0.4.0

- The blob is now the Spectre, a pixel-art ghost from the Void, in its window, in the notification area and as the app icon. All seven moods stay: smile, rosy cheeks, red with a sweat drop, sad eyebrows, half-closed eyes, « z z z ».
- Fewer frames per second (6 instead of 20, 10 when it is out of breath) and a faster drawing: lighter on the CPU.

Windows builds are not code-signed; SmartScreen may warn. Each asset is listed with its SHA-256 in `SHA256SUMS.txt`.

## 0.3.0

- License changed to GPL-3.0-or-later. Version 0.2.0 and earlier stay under the PolyForm Noncommercial License 1.0.0.
- VoidBlob is now in English and French: menu, About box, Phrases window and the blob's sentences. Menu → Language; by default it follows the language shared by the Mr-Aurevo-X apps, then the Windows language. English sentences live in `phrases.en.json`; your existing `phrases.json` stays the French one.
- New « About VoidBlob… » menu entry: version, licence, no-warranty notice and a link to the source code (opened in your browser only if you answer yes).
- The body is lit pixel by pixel like a 3D jelly (specular highlight, light rim, bright core, soft shading), still without GPU and under 1 % CPU.
- The executable now carries its product name, publisher, copyright and version in its file properties, and no longer contains the build machine's folder paths.
- The installer shows the licence and ships `THIRD_PARTY_NOTICES.md` (licences of the bundled Rust crates).
- New `PRIVACY.md`, `TERMS.md`, `SECURITY.md` and `CONTRIBUTING.md`.

## 0.2.0

- Installer (Inno Setup, per user, optional start at sign-in) and portable zip.
- App icon drawn from the blob itself.
- Editable sentences and a Phrases window; the bubble knows the real time and notices long sessions.
- Right click on the blob opens the menu.

## 0.1.0

- First native version: Win32 layered window drawn with tiny-skia, 7 moods, game standby, notification-area icon.
