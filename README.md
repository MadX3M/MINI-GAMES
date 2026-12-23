# NEON

NEON is a free, open-source collection of mini-games for kids, made for phones and tablets.
No ads, no in-app purchases, no real money. Everything is in English.

Download the app for your device, open it and tap a game card to play. The **Home** button returns to the menu.
Everything works offline: the games, the font and the voice are all inside the app.

## Download

Ready-made installers are built automatically on GitHub:

- Open the **Actions** tab, pick the latest green **Build apps** run and download the file for your device at the bottom of the page
  (`NEON-Windows`, `-macOS`, `-Linux` or `-Android`).
- Every published version is also on the **Releases** page with all installers attached.

| Device | File | Notes |
| --- | --- | --- |
| Windows | `.msi` or `-setup.exe` | Windows may warn about an unknown publisher: choose *More info → Run anyway*. |
| macOS | `.dmg` | The app is not signed by Apple: right-click the app and choose *Open* the first time. |
| Linux | `.deb`, `.rpm` or `.AppImage` | Voice uses `speech-dispatcher`. |
| Android | `.apk` | Allow installing from this source when Android asks. |

## Games

| Game | What it is |
| --- | --- |
| **SNAKE** | A snake that can't lose: eat food, grow, count along with the voice, compete with friendly rivals. |
| **BATTLE GROUND** | Top-down tank battles in an endless maze with bosses, bonuses, upgrades and a free-play mode. |
| **STAR RANGER** | A vertical space shooter with weapons, bosses, levels and a free-flight mode. |
| **GO** | The board game Go: play against the computer (easy, normal, hard) or with two players on one device. |
| **DRILL** | A drilling shooter seen from above: your squad fires upward and cuts through a sliding rock wall. Shoot +1 gates for more drillers and reward boxes for faster shots, stronger shots and mega blasts. Levels end with a core to destroy, plus free play. |
| **CHESS** | Animated battle chess with a retro pixel-art look: the pieces are little characters that walk across the board, and every capture plays a short comic fight scene (each piece has its own attack, each victim its own reaction). Full chess rules, against the computer (easy, normal, hard) or with two players on one device. Fight scenes can be turned off. |
| **CHECKERS** | Six games for a checkers board in one: draughts with 12 rule sets (Russian, International, English, Brazilian, Pool, Spanish, Italian, Czech, Turkish, Canadian, Frisian, Thai), Giveaway, Corners, Wolf & Sheep, Hasami and Dai Hasami. Each rule set has its own board, setup, king moves and capture rules (most-pieces, king-first, value rules), with the rules shown in the game. Against the computer (easy, normal, hard) or with two players on one device. |
| **PURGATORY** | A first-person 3D shooter in the spirit of the 1990s classics: an endless, procedurally generated labyrinth where heaven and hell are one place. Fight angels and demons with 9 weapons, find keycards, switches and secrets, and save at checkpoints in safe zones. Mouse and keyboard, or touch controls. |
| **SANDS** | A real-time desert strategy in the spirit of the 1992 classics: pick one of three houses, harvest spice, lay concrete, build a base on a hex grid, train tanks and aircraft and beware of sandworms. Twenty missions for each house, skirmish against up to three enemies, autosave and six save slots. Mouse and keyboard, or touch controls. |

## Settings

The gear button in the menu opens the platform settings. **Field size** (Classic 1× or Big 2×: twice as wide and twice as long) and **Color blindness mode** (8 types plus a check mode) apply to every game.

## Files

- `web/index.html` – the launcher (menu, Home bar, settings)
- `web/games/*.html` – the games (SNAKE, BATTLE GROUND, STAR RANGER, BRICKS, STACK, MAZE, HOP, MOLE, SIEGE, DRIFT, SWARM, CLIMB, SCAN, RALLY, FUSE, CARGO, SQUAD, TILES, GO, DRILL, CHESS, CHECKERS, PURGATORY and SANDS), each a single self-contained HTML file
- `web/fonts/` – the bundled Nunito font (SIL Open Font License)
- `src-tauri/` – the [Tauri](https://tauri.app) app shell that packages `web/` for Windows, macOS, Linux and Android
- `.github/workflows/build.yml` – automatic builds of all installers

Progress (coins, profiles, records) is saved in the browser's local storage.

## Adding a game

Put the game's HTML file in `web/games/` and add one line to the `GAMES` list in `web/index.html`.

## Build it yourself

You need [Node.js](https://nodejs.org) and [Rust](https://rustup.rs), plus the
[Tauri prerequisites](https://tauri.app/start/prerequisites/) for your system.

```
npm ci
npx tauri dev      # run the app
npx tauri build    # make installers for this computer
```

For Android, install Android Studio (SDK + NDK), then run `npx tauri android init` and `npx tauri android build --apk`.

## Auto-update

The app checks for a new version when it starts and every time a game is closed back to the menu.

- **Windows, macOS, Linux:** the new version downloads, installs and the app restarts by itself.
- **Android:** the app shows a *New version* window; tap the green button to download the new APK and install it.

Updates come from the latest GitHub release. Auto-update needs these repository secrets
(Settings → Secrets and variables → Actions):

| Secret | What it is |
| --- | --- |
| `TAURI_SIGNING_PRIVATE_KEY` | Private key that signs desktop updates |
| `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | Its password |
| `ANDROID_KEYSTORE_B64` | Android signing key (base64) |
| `ANDROID_KEYSTORE_PASSWORD` | Its password |
| `ANDROID_KEY_ALIAS` | Its alias |

Keep a safe copy of the keys: without them new versions cannot update the installed app.

### Android signing

The workflow signs the APK with the key stored in the repository secrets `ANDROID_KEYSTORE_B64`,
`ANDROID_KEYSTORE_PASSWORD` and `ANDROID_KEY_ALIAS`. Without them it uses a temporary key, so each new
APK has to be installed after removing the old one (progress on the device is lost).

## Making a release

1. Open the **Releases** page and click **Draft a new release**.
2. In **Choose a tag** type a new version, for example `v1.0.1`, and choose *Create new tag on publish*.
3. Add a title and a few words about what changed, then click **Publish release**.

GitHub then builds the Windows, macOS, Linux and Android installers (about 20 minutes) and attaches them to the release automatically.
