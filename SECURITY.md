# Security policy

## Scope

VoidBlob is a local Windows desktop pet. It has no server, no account and no telemetry, and it makes no network request (see [PRIVACY.md](PRIVACY.md)). It runs with normal user rights and only reads system state.

In scope: a bug in this repository or in an official release (https://github.com/Mr-Aurevo-X/VoidBlob/releases) that causes unexpected network use, reads data VoidBlob says it does not read, writes outside `%APPDATA%\be.voidblob.desktop\`, changes the system, or runs code it should not.

Out of scope: modified builds and forks, an already compromised computer, and SmartScreen warnings on unsigned binaries.

## Supported versions

Only the latest release receives fixes.

## Reporting a vulnerability

Please report it **privately** with GitHub's private vulnerability reporting: open the repository's **Security** tab and choose **Report a vulnerability**.

Do not post exploit details in a public issue. You will get an answer as soon as possible; there is no bounty.
