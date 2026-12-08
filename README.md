# FREE MINI GAMES

A free, open-source collection of mini-games for kids, made for phones and tablets.
No ads, no in-app purchases, no real money. Everything is in English.

Open `index.html` and tap a game card to play. The **Home** button returns to the menu.

## Games

| Game | What it is |
| --- | --- |
| **SNAKE** | A snake that can't lose: eat food, grow, count along with the voice, compete with friendly rivals. |
| **BATTLE GROUND** | Top-down tank battles in an endless maze with bosses, bonuses, upgrades and a free-play mode. |
| **STAR RANGER** | A vertical space shooter with weapons, bosses, levels and a free-flight mode. |

## Settings

The gear button in the menu opens the platform settings. **Color blindness mode** (8 types plus a check mode) applies to every game.

## Files

- `index.html` – the launcher (menu, Home bar, settings)
- `games/snake.html`, `games/tanks.html`, `games/cosmo.html` – the games, each a single self-contained HTML file

Progress (coins, profiles, records) is saved in the browser's local storage.

## Adding a game

Put the game's HTML file in `games/` and add one line to the `GAMES` list in `index.html`.

## Run locally

Any static web server works, for example:

```
python3 -m http.server
```

Then open http://localhost:8000.
