# In-app updater

## Intent

Installed copies of Grin notice a new release, offer it, and install it when the user agrees, replacing the manual download, unpack and `install.sh` routine.

## Approaches

- **GitHub releases (chosen).** Public, no account needed, already carries the version, tarball and SHA-256 digest.
- **Discord channel.** Needs a bot token, which could be extracted from a public binary, or a relay server to hide it.

## Behaviour

- Check in the background at launch, at most once a day. Never delay launch. Automatic check failures are silent. Prereleases are ignored.
- When a newer version exists, show a slim bar: `Grin X.Y.Z is available [Update] [Later]`.
- Update: download the tarball, verify its digest, run its `install.sh` without touching the shortcut or using sudo. Pass `--no-extension` if the paste extension is not installed. Then show "Updated, takes effect next launch".
- On failure, keep the current version and show the error with a link to the release page.
- Later: hide that version for a week.
- Grin stays open until a running install finishes.
- Settings: a "Check for updates" toggle (default on) and a "Check now" button, which reports its result, including errors.
- Disabled unless running as the installed `~/.local/bin/grin` on x86_64 outside Flatpak.

## Non-goals

- Signed releases. The digest catches corrupted downloads, not a compromised GitHub account.
- Installing without the user's consent, restarting the app, delta updates.

## Left to the builder

HTTP client, crate layout, where check state is stored, exact styling.
