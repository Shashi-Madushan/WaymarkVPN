# Releasing

How a new version of the app gets built, signed and offered to people who already have it.

## The pieces

| Piece | Where | Notes |
|---|---|---|
| Private signing key | `~/.tauri/apzur-vpn-updater.key` | Never committed (`*.key` is git-ignored). Password-protected. |
| Key password | macOS Keychain, item `apzur-vpn-updater-key` | Or set `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` for the run. |
| Public key | `APP_UPDATE_PUBKEY` in `src-tauri/src/app_config.rs` | Compiled into every build. Installed apps only accept updates signed by the matching private key. |
| Update feed URL | `APP_UPDATE_FEED` in `app_config.rs` | `None` until you pick a host. While it is `None` the app never checks for updates. |
| Release script | `scripts/release.mjs` (`npm run release`) | Builds, signs and stages; publishes only with `--publish`. |

## Back up the key

If the private key or its password is lost, no installed copy can ever accept an update again,
and the only way out is asking everyone to reinstall by hand. Keep copies of both somewhere safe
and separate (a password manager is ideal):

- the file `~/.tauri/apzur-vpn-updater.key`
- the password: `security find-generic-password -s apzur-vpn-updater-key -w`

Anyone who gets both can publish updates that every installed copy will trust. Do not share
them, and do not paste them into chats, issues or CI logs.

## One-time setup

1. **Choose a host** and set `APP_UPDATE_FEED` in `app_config.rs` to the URL of `latest.json`.
   For GitHub Releases that is
   `https://github.com/Shashi-Madushan/WaymarkVPN/releases/latest/download/latest.json`
   (the script prints it when you pass `--github Shashi-Madushan/WaymarkVPN`). This is already set in `app_config.rs`.
2. Make sure `gh auth status` works if you want the script to publish to GitHub.

## Cutting a release

```bash
# 1. Build, sign and stage (nothing leaves your machine)
npm run release -- --version 0.2.0 --github Shashi-Madushan/WaymarkVPN --notes "What changed"

# 2. Look at release/0.2.0/, then publish
npm run release -- --version 0.2.0 --github Shashi-Madushan/WaymarkVPN --notes "What changed" --skip-build --publish
```

What it does:

1. Checks the working tree is clean, the signing key exists, and that **the public key in
   `app_config.rs` matches the signing key**. A mismatch stops the release, because shipping it
   would strand every installed copy.
2. Sets the version in `tauri.conf.json`, `package.json` and `Cargo.toml`. Commit that change.
3. Runs `tauri build --target universal-apple-darwin --bundles app`, which produces one app for
   Apple Silicon and Intel and a signed update archive (`.app.tar.gz` plus its `.sig`). It needs
   both Rust targets; if one is missing the script stops and prints the command, which is once per
   machine: `rustup target add aarch64-apple-darwin x86_64-apple-darwin`. Add `--dmg` to also
   build the disk image for first installs; it needs a normal desktop session, and if it fails the
   release carries on without it.
4. Copies them to `release/<version>/` as `waymark-vpn_<version>_universal.app.tar.gz` (and
   `.dmg`), and writes `latest.json` with the same signature and download URL under both
   `darwin-aarch64` and `darwin-x86_64`, so every Mac finds its update.
5. With `--publish`: creates the GitHub release `v<version>` (or adds to it) with all of those files.

**Windows:** run the same command on a Windows PC; it builds the NSIS installer instead and adds a
`windows-x86_64` entry to the same `latest.json`, keeping the macOS entries (see
[WINDOWS.md](WINDOWS.md#5-releasing-for-windows)). Whichever OS goes second downloads the published
`latest.json` first, so the two releases add up.

Other options: `--dmg`, `--base-url <url>` for a host other than GitHub, `--notes-file`, `--draft`,
`--allow-dirty`, and `--dry-run` to print the plan without building.

## Download and user numbers

```bash
npm run stats            # per-release table of downloads
npm run stats -- --save  # also keep a snapshot in release/, so the next run shows what changed
```

It reads the public GitHub release data (needs `gh auth status`); the app itself reports nothing, so
the "No telemetry" promise holds.

- **Installs** are first-time downloads of the `.dmg` and Windows installer.
- **Update checks** is how often installed apps fetched `latest.json`. It is the closest thing to a user
  count without tracking: one install checks many times, and a manual check counts too, so read it as a
  trend, not a head count.
- GitHub keeps only running totals, so run with `--save` now and then to see change over time.
- Downloads through other mirrors or from CI artifacts are not counted.

## Where the update controls are in the app

- **Settings → App updates:** current version, **Check now**, and "When an update is available"
  (Ask me, Install automatically, Do nothing). The section is always shown; checking is disabled
  until `APP_UPDATE_FEED` is set.
- **Engine page → Updates:** the same three choices for the sing-box engine.
- **Home:** a banner when an app update is available, downloading, or waiting for a restart.
- **Title bar, download icon:** live progress, cancel and retry for app and engine downloads.

## Checking a release

- Open `latest.json`: `version` is the new version and `platforms` has `darwin-aarch64` and
  `darwin-x86_64`.
- `lipo -archs "src-tauri/target/universal-apple-darwin/release/bundle/macos/Waymark.app/Contents/MacOS/waymark-vpn"`
  prints `x86_64 arm64`.
- From an older installed build, Settings → App updates → **Check now** should offer it.
- `npm run test:scripts` covers the script's helpers, and `cargo test` covers the updater
  against a local fake feed, including rejection of a tampered download.

## Not covered yet

- **Apple signing and notarization.** The update itself is verified by the key above, but macOS
  also checks the app. Without an Apple Developer ID, first installs show a Gatekeeper warning
  (right-click, Open). Add the certificate and notarization settings to the Tauri bundle config
  when you have an account.
- **Downgrade protection is on.** `requireSignedVersion` in `tauri.conf.json` makes the app reject
  an older artifact served under a newer version number. Releases built by this script carry their
  version in the signature, so they pass. Do not build releases any other way.
- **Key rotation.** There is no automatic way to change keys. A new key means shipping one
  last release signed with the old key that contains the new public key.
