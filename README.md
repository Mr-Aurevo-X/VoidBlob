# VoidBlob

A desktop pet for Windows: a small glowing blob that lives in a corner of the screen and reacts to the real state of your computer.

> **Beta.** VoidBlob is beta software: it works, but it is still young and may have rough edges. Please report problems in [Issues](https://github.com/MrAurevo/VoidBlob/issues).

[![Latest release](https://img.shields.io/github/v/release/MrAurevo/VoidBlob?style=flat-square&label=&color=e53935)](https://github.com/MrAurevo/VoidBlob/releases/latest)
[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-blue?style=flat-square)](LICENSE)
![Status: beta](https://img.shields.io/badge/status-beta-orange?style=flat-square)
![Platform: Windows 10/11](https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-informational?style=flat-square)

![The Spectre's seven moods and its speech bubble](docs/screenshots/ui.png)

It swells when RAM is full, turns red when the CPU is busy, gets bored when you are away, and sleeps while you play. 100 % local, read-only, and light: about 0.3 % CPU and 10 MB of RAM.

## Features

- **A living blob**, drawn in code with tiny-skia (no webview, no GPU): a small pixel-art ghost from the Void, the Spectre: wavy hem, soft halo, blinking eyes, mouth, eyebrows, cheeks, sweat drop and « z z z ». Its colour moves between cyan `#6a9bb8` and red `#e03545`.
- **7 moods** from real measurements taken every 5 s: happy, bloated (RAM), out of breath (CPU), hungry (disk), bored (idle), asleep (long idle or night), game standby. Alerts must last before they turn on, and transitions are smooth.
- **Click it**: it jumps and a speech bubble says a sentence with the real figure. It knows the time and the day, notices when you are still up at night, suggests a break after 2 hours without one, and never repeats itself twice in a row.
- **Phrases window** (menu → Phrases…): about 75 sentences in 18 categories, in each language, that you can add, replace, delete, reset and try on the blob, with variables such as `{heure}`, `{cpu}`, `{ram}`, `{session}`.
- **Game standby**: in full screen, or when a game from your list is in front (even borderless), the blob hides and stops animating; it comes back 10 s after you leave the game.
- **Stays out of the way**: always on top in the bottom-right corner, draggable, transparent areas let clicks through, position and size (small, medium, large) remembered. One instance at a time.
- **Notification-area icon**: left click shows or hides the blob; right click on the icon or on the blob opens the menu (show/hide, size, language, phrases, about, quit).
- **English and French**: menu → Language. By default VoidBlob follows the language shared by the Mr-Aurevo-X apps, then the Windows display language.

## Download

Get the installer, **`VoidBlob-Setup-<version>.exe`** (English and French), from [Releases](https://github.com/MrAurevo/VoidBlob/releases/latest). It installs for the current user in `%LOCALAPPDATA%\Programs\VoidBlob`, without administrator rights, adds a Start menu shortcut, an optional desktop shortcut, and offers to start VoidBlob when you sign in. Uninstall it from Windows Settings › Apps.

Check the download against the SHA-256 published with the release:

```powershell
Get-FileHash .\VoidBlob-Setup-0.3.0.exe -Algorithm SHA256
```

```bash
sha256sum VoidBlob-Setup-0.3.0.exe
```

The executable links the Visual C++ runtime statically, so it runs on a fresh Windows without any redistributable.

> [!NOTE]
> **SmartScreen or antivirus warning?** The app is not code-signed, so Windows SmartScreen may warn about an unknown publisher, and an antivirus may flag it by mistake (false positive). Check that the file comes from the [releases](https://github.com/MrAurevo/VoidBlob/releases) and that its SHA-256 matches the one published there, then choose "More info" › "Run anyway". If it does not match, do not run it. Never turn off your antivirus for it: when in doubt, build it from source.

Requirements: Windows 10 or 11, 64-bit.

## Privacy

- No network request, ever: no telemetry, no update check, no account. The only link, in About VoidBlob…, opens the source page in your browser if you answer yes.
- It reads, with normal user rights: CPU, RAM and system-drive usage, the time since your last input (never the key), whether an app is full screen, and the file name of the program in front (compared with your game list, then forgotten). Never keystrokes, window titles or window contents.
- Read-only: it never closes or changes anything.
- It stores its settings in `%APPDATA%\be.voidblob.desktop\` (`seuils.json`, `phrases.json`, `phrases.en.json`, `fenetre.json`). Delete that folder to remove them. The language you pick is also written to `%LOCALAPPDATA%\Mr-Aurevo-X\user-settings.json`, shared with the other Mr-Aurevo-X apps.

Details in [PRIVACY.md](PRIVACY.md).

## Settings

In `%APPDATA%\be.voidblob.desktop\`:

- `seuils.json`: mood thresholds, created on first launch (template: [`seuils.json`](seuils.json)). A missing field takes its default value; changes apply at the next launch. `jeux` lists the `.exe` names that trigger game standby (case and `.exe` optional); about a dozen common games are already listed, add yours or set `[]` to rely on full screen only.
- `phrases.json` (French) and `phrases.en.json` (English): the blob's sentences by category, also editable by hand. An unreadable file is set aside as `phrases.illisible.json` or `phrases.en.illisible.json`, never overwritten.
- `fenetre.json`: the blob's position, size and language.

## Measured footprint

Release build, Windows 11, 16 logical cores, 3440 × 1440 screen, medium size, one minute after a 15 s warm-up. CPU is a share of the whole machine, as in Task Manager; private RAM is Task Manager's Memory column.

| State | Frames/s | CPU | Private RAM | Working set |
| --- | --- | --- | --- | --- |
| Asleep | 12 | 0.20 % | 8.5 MB | 21.6 MB |
| Happy | 20 | 0.27 % | 8.5 MB | 21.6 MB |
| Out of breath (most animated) | 30 | 0.29 % | 8.5 MB | 21.6 MB |
| Game standby (window hidden) | 0 | 0.00 % | 8.5 MB | 21.6 MB |
| Happy or bored, large size, with 3D lighting (11 December 2026) | 20 | 0.25 % | 10.3 MB | 23.2 MB |
| Version 0.3.0, medium size, at rest (11 December 2026) | 20 | 0.27 % | 9.6 MB | 22.8 MB |

These figures were measured with version 0.3.0 and its smooth blob. The Spectre draws fewer frames (4 asleep, 6 happy or bored, 10 out of breath) and each frame is faster (about 2.2 ms instead of 5.4 ms at 330 px), so they are an upper bound until they are measured again.

The design budget is under 1 % CPU and at most 60 MB of RAM. Worst case for the Spectre (large size, 150 % display scale, 10 frames/s) is estimated well under 1 % (2.2 ms per frame × 10 / 1000 / 16 cores ≈ 0.14 %); this is an estimate, not a measurement.

## Build from source

Prerequisites: [Rust](https://rustup.rs) 1.92 or later with the MSVC toolchain (Visual Studio Build Tools, "Desktop development with C++"). For the installer: [Inno Setup](https://jrsoftware.org/isinfo.php) 6.3 or later.

```powershell
git clone https://github.com/MrAurevo/VoidBlob.git
cd VoidBlob
cargo build --release          # target\release\voidblob.exe
cargo run --release            # run it
```

| Command | Purpose |
| --- | --- |
| `cargo test` | tests (moods, geometry, colours, sentences, rendering, about box) |
| `cargo clippy --all-targets -- -D warnings` | lint |
| `cargo fmt --check` | formatting |
| `.\scripts\Build-Portable.ps1` | `dist\VoidBlob-<version>-portable.zip` |
| `.\scripts\Build-Setup.ps1` | `dist\VoidBlob-Setup-<version>.exe` (Inno Setup kit in `installer\`) |
| `cargo test -- --ignored --nocapture` | also reads the real sensors, writes `target\apercu.bmp` (the moods and the bubble) and `target\variantes.bmp`, and regenerates `assets\voidblob.ico` |

Both release scripts compile through `scripts\Build-Release.ps1`, which rewrites the source paths kept in the executable (`--remap-path-prefix`), so it does not contain your user folder or project path, and checks it.

The icon (`assets/voidblob.ico`) is drawn from the blob itself and embedded with the version details by `build.rs`. The design notes (in French) are in [`docs/SPEC.md`](docs/SPEC.md).

## Known limitations

- A game in borderless windowed mode that is not in the `jeux` list is not detected: add it to the list.
- Variable names in sentences (`{heure}`, `{jour}`…) are French in both languages.

## Support the project

If VoidBlob makes you smile, you can support the author: https://mraurevo.com/#support. Donations are voluntary, not a license fee, and buy no support or right; see [TERMS.md](TERMS.md).

## Security

Please report vulnerabilities privately: see [SECURITY.md](SECURITY.md).

## Contributing

Issues are welcome (bugs, ideas); pull requests are not accepted. See [CONTRIBUTING.md](CONTRIBUTING.md).

## Disclaimer

> [!IMPORTANT]
> **Provided as is, without warranty of any kind.** You use it at your own risk. To the extent permitted by law, the author is not liable for any damage or loss of data.
>
> **The only official downloads are the [releases of this repository](https://github.com/MrAurevo/VoidBlob/releases).** The author is not responsible for copies, modified versions or downloads offered anywhere else.

## License

VoidBlob is free software under the GNU General Public License, version 3 or later: GPL-3.0-or-later, see [LICENSE](LICENSE). Third-party components are listed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md); names and logo in [TRADEMARK.md](TRADEMARK.md).

Versions 0.2.0 and earlier were released under the PolyForm Noncommercial License 1.0.0 and stay under that licence.

---

https://mraurevo.com
