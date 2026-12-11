# Privacy

VoidBlob runs entirely on your computer.

## Network

- VoidBlob makes **no network request**: no telemetry, no update check, no account, no analytics.
- The only link is in **About VoidBlob** (menu → « À propos de VoidBlob… »): if you click « Oui », Windows opens `https://github.com/Mr-Aurevo-X/VoidBlob` in your default browser. That request is made by your browser, under GitHub's own privacy policy, and only when you click.

## What VoidBlob reads

Every 5 seconds, with normal user rights (no administrator rights, no driver, no service):

- overall CPU and RAM use, and how full the system drive is (once a minute);
- the time since your last keyboard or mouse action (only the time, never the key or the position);
- whether Windows reports a full-screen application;
- the file name of the program that owns the window in the foreground (for example `cs2.exe`), compared with your game list and then forgotten;
- the local time and day of the week.

VoidBlob never reads keystrokes, window titles, window contents, files or other programs' memory, and it never closes or changes anything. Nothing it reads is written to disk.

## What VoidBlob stores

Only in `%APPDATA%\be.voidblob.desktop\`:

| File | Content |
| --- | --- |
| `seuils.json` | mood thresholds and your game list |
| `phrases.json` | the blob's sentences |
| `fenetre.json` | the blob's position and size |
| `phrases.illisible.json` | only if `phrases.json` could not be read: the unreadable copy, set aside |

If you chose « start at sign-in » in the installer, there is also a `VoidBlob` value in `HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run`.

## How to delete everything

1. Quit VoidBlob (menu → « Quitter »).
2. Uninstall it from Windows Settings › Apps (this also removes the start-at-sign-in value), or delete the portable folder.
3. Delete the folder `%APPDATA%\be.voidblob.desktop\`.
