# Privacy

VoidBlob runs entirely on your computer.

## Network

- VoidBlob makes **no network request**: no telemetry, no update check, no account, no analytics.
- The only link is in **About VoidBlob** (menu → About VoidBlob…): if you answer yes, Windows opens `https://github.com/Mr-Aurevo-X/VoidBlob` in your default browser. That request is made by your browser, under GitHub's own privacy policy, and only when you click.

## What VoidBlob reads

Every 5 seconds, with normal user rights (no administrator rights, no driver, no service):

- overall CPU and RAM use, and how full the system drive is (once a minute);
- the time since your last keyboard or mouse action (only the time, never the key or the position);
- whether Windows reports a full-screen application;
- the file name of the program that owns the window in the foreground (for example `cs2.exe`), compared with your game list and then forgotten;
- the local time and day of the week.

VoidBlob never reads keystrokes, window titles, window contents, files or other programs' memory, and it never closes or changes anything. Nothing it reads is written to disk.

## What VoidBlob stores

In `%APPDATA%\be.voidblob.desktop\`:

| File | Content |
| --- | --- |
| `seuils.json` | mood thresholds and your game list |
| `phrases.json`, `phrases.en.json` | the blob's sentences, in French and in English |
| `fenetre.json` | the blob's position, size and language |
| `phrases.illisible.json`, `phrases.en.illisible.json` | only if a phrases file could not be read: the unreadable copy, set aside |

When you pick a language in the menu, VoidBlob also writes it (`"language": "fr"` or `"en"`) to `%LOCALAPPDATA%\Mr-Aurevo-X\user-settings.json`, the settings file shared by the Mr-Aurevo-X apps, so they use the same language. It changes only that key, and it never overwrites the file if it cannot read it.

If you chose « start at sign-in » in the installer, there is also a `VoidBlob` value in `HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run`.

## How to delete everything

1. Quit VoidBlob (menu → Quit).
2. Uninstall it from Windows Settings › Apps (this also removes the start-at-sign-in value). If you built VoidBlob yourself, delete the folder you run it from.
3. Delete the folder `%APPDATA%\be.voidblob.desktop\`. If no other Mr-Aurevo-X app is installed, you can also delete `%LOCALAPPDATA%\Mr-Aurevo-X\user-settings.json`.
