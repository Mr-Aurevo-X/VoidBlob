# VoidBlob

[![License: PolyForm Noncommercial 1.0.0](https://img.shields.io/badge/license-PolyForm%20Noncommercial%201.0.0-blue)](LICENSE)

A desktop Tamagotchi for Windows: a small glowing "Void Glow" blob that lives in a corner of the screen and reacts to the real state of the computer. It swells when RAM is full, turns red when the CPU is busy, gets bored when you are away, and sleeps while you play. 100 % local.

Design spec (internal, in French): `docs/SPEC.md`. The name is provisional.

## Status: v0.1, native rendering

- A single Rust executable of about 1.1 MB, with no webview and no runtime to install. The window is a Windows "layered" window: every pixel has its own transparency, and empty areas let clicks through to whatever is underneath.
- The window stays on top, in the bottom-right corner. Drag it to move it; its position and size are remembered. A second instance exits on its own.
- The blob is drawn in code with tiny-skia ("Void Glow" look):
  - a body lit pixel by pixel like a 3D jelly (specular highlight, light rim, bright translucent core, soft shading), with a halo; no GPU involved;
  - an organic breathing body, blinking eyes, a mouth, eyebrows, cheeks and "z z z".
  - Its colour is interpolated between cyan `#6a9bb8` and red `#e03545`.
- 7 moods: happy, bloated (RAM), out of breath (CPU), hungry (disk), bored (idle), asleep (idle for a long time, or at night), game standby (full screen). Transitions are smooth (~550 ms).
- Measurements are taken every 5 s on a separate thread. The mood is computed by a pure function with smoothing: an alert must last before it turns on, and must drop below the threshold minus a margin before it turns off. The window is only notified when the mood changes.
- **Click**: the blob jumps and a speech bubble shows a sentence with the real figure. It knows the exact local time and the day (« Il est 3 h 12… tu ne dors pas ? »), notices when you are still active at night, suggests a break after 2 hours in front of the screen without one (5 min idle or sleep counts as a break), and never says the same sentence twice in a row. It closes after 6 s or on the next click. The text uses Windows' Segoe UI font, loaded only while the bubble is open.
- **Phrases window** (menu → « Phrases… »): about 75 sentences in 18 categories (time of day, weekend, Friday afternoon, night, still awake at night, long session, RAM, CPU, disk, boredom, game…). Pick a category to see its sentences, then add, replace, delete or reset them to the defaults. « Essayer sur le blob » shows the sentence in the bubble with the real values. Sentences can use variables such as `{heure}`, `{cpu}`, `{ram}`, `{session}`. Everything is saved at once in `%APPDATA%\be.voidblob.desktop\phrases.json`, which can also be edited by hand; an unreadable file is set aside as `phrases.illisible.json`, never overwritten. A category left empty falls back to its default sentences.
- **Game standby**: when an application is full screen, or when a game from the `jeux` list is in the foreground (even in borderless windowed mode), the window hides and the animation stops. Only full screen and the time of day are still measured. The blob comes back 10 s after you leave the game.
- **Notification-area icon**, also drawn in code: a left click shows or hides the blob. A right click on the icon, or on the blob itself, opens a menu (show or hide, size small / medium / large, phrases, quit). Windows 11 often hides new icons behind the ^ arrow next to the clock: right-clicking the blob is the quickest way in.

## Privacy

- No network request, ever.
- No keystroke, no window title and no window content is read.
- Read-only: VoidBlob observes the system; it never closes or changes anything.

## User files

In `%APPDATA%\be.voidblob.desktop\`:

- `seuils.json`: the mood thresholds, created on first launch (template: `seuils.json` at the repository root). A missing field takes its default value; an unreadable file is ignored. Changes apply at the next launch.
  - `jeux`: the `.exe` file names that trigger game standby when their window is in the foreground. Case and the `.exe` suffix are optional. About a dozen common games are already listed (Valorant, Fortnite, League of Legends, CS2…); add your own, or set `[]` to rely on full screen only. The name of the foreground process is read every 5 s, compared with the list, then forgotten: never the window title.
- `phrases.json`: the blob's sentences, by category (see the Phrases window above).
- `fenetre.json`: the blob's position and size.

## Download and run

Two downloads, from the GitHub releases:

- **Installer** `VoidBlob-Setup-<version>.exe` (Inno Setup, English and French): installs for the current user in `%LOCALAPPDATA%\Programs\VoidBlob`, without administrator rights. It adds a Start menu shortcut, an optional desktop shortcut, and offers to start VoidBlob when you sign in to Windows (checked by default). Upgrading closes the installed VoidBlob first. Uninstall it from Windows Settings > Apps; your files in `%APPDATA%\be.voidblob.desktop\` are kept, delete that folder to remove them too.
- **Portable zip** `VoidBlob-<version>-portable.zip`: `VoidBlob.exe`, `LICENSE`, `NOTICE` and `TRADEMARK.md`. Unzip it anywhere and run `VoidBlob.exe`. To remove it, quit it from its menu, delete the folder, and optionally delete `%APPDATA%\be.voidblob.desktop\`.

Only one VoidBlob runs at a time: a second copy started while one is open quits at once.

The executable carries its icon, drawn from the blob itself (`assets/voidblob.ico`, embedded by `build.rs`).

The executable links the Visual C++ runtime statically (see `.cargo/config.toml`), so it runs on a fresh Windows without any redistributable.

## Commands

| Command | Purpose |
| --- | --- |
| `cargo run --release` | run VoidBlob |
| `cargo build --release` | build `target/release/voidblob.exe` |
| `.\scripts\Build-Portable.ps1` | build `dist/VoidBlob-<version>-portable.zip` (exe + licence files) |
| `.\scripts\Build-Setup.ps1` | build `dist/VoidBlob-Setup-<version>.exe` with the shared Inno Setup kit (`installer/`, needs Inno Setup 6.3+) |
| `cargo test` | tests (moods, geometry, colours, sentences, rendering) |
| `cargo clippy --all-targets` | lint |
| `cargo test -- --ignored --nocapture` | also reads the real sensors, and writes `target/apercu.bmp` (the 7 moods and the bubble) and `target/variantes.bmp` (compared looks), and regenerates `assets/voidblob.ico` |

## Measured footprint

Measured on 10 December 2026 with the release executable:
- machine: Windows 11, 16 logical cores, 3440 × 1440 screen;
- blob at medium size;
- one minute of measurement after a 15 s warm-up (40 s in game standby).

What the columns mean:
- **CPU**: processor time as a percentage of the whole machine, as in Task Manager.
- **Private RAM**: Task Manager's Memory column.
- **Working set**: private RAM plus shared Windows libraries.

| State | Frames/s | CPU | Private RAM | Working set |
| --- | --- | --- | --- | --- |
| Asleep | 12 | 0.20 % | 8.5 MB | 21.6 MB |
| Happy | 20 | 0.27 % | 8.5 MB | 21.6 MB |
| Out of breath (most animated) | 30 | 0.29 % | 8.5 MB | 21.6 MB |
| Game standby (window hidden) | 0 | 0.00 % | 8.5 MB | 21.6 MB |
| Happy or bored, large size, 100 % scale, with 3D lighting (11 December 2026) | 20 | 0.25 % | 10.3 MB | 23.2 MB |

**Within budget**: the spec requires less than 1 % CPU and at most 60 MB of RAM.

Measured again on 11 December 2026 with the 3D jelly lighting (see the last table row). Worst case (large size, 150 % display scale, 30 frames/s): just under 1 % of the machine (about 0.95 %), estimated as 5.1 ms per frame × 30 / 1000 / 16 cores (release `chrono_blob`, 330 px, body drawing only); this is an estimate, not a measurement.

After adding the game list (reading the foreground process every 5 s), the happy state measures 0.24 % CPU and 9.2 MB of private RAM: the same order of magnitude. The statically linked portable build measured 9.8 MB of private RAM at start-up.

For comparison, the first version (Tauri + React + WebView2) used 96 MB of private RAM across 7 processes, for 0.3 to 0.5 % CPU.

## Known limitations

- A game in borderless windowed mode that is not in the `jeux` list is not detected: add it to the list.
- The executable has no file icon yet.
- The interface text (bubble, menu) is in French.
- The menu (right click on the blob or on the icon) and the Phrases window have been opened by hand. The left click on the icon has been checked for real.

## License

VoidBlob is source-available under the [PolyForm Noncommercial License 1.0.0](LICENSE): free for personal, educational and other noncommercial use; commercial use requires a separate written agreement. See [LICENSE](LICENSE), [NOTICE](NOTICE) (required notice and third-party components) and [TRADEMARK.md](TRADEMARK.md). An informative French translation is in [LICENSE.fr.md](LICENSE.fr.md); only the English text is binding.
