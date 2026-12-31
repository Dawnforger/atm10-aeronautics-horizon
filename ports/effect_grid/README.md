# Effect Grid for Horizon

A client-side Horizon port of Dawnforger's **[Effect Grid](https://github.com/Dawnforger/effect-grid)** (`MIT`). Replaces vanilla's side status-effect list with a compact, configurable icon grid featuring radial cooldown sweeps, live drag-to-position placement, and an in-game settings UI.

## Screenshots

| HUD Icon Grid (8 Active Effects) | Settings Screen (`/effectgrid config`) | Position Editor (`/effectgrid position`) |
| :---: | :---: | :---: |
| ![Effect Grid HUD](docs/screenshots/1.jpg) | ![Effect Grid Settings](docs/screenshots/2.jpg) | ![Effect Grid Position Editor](docs/screenshots/3.jpg) |

## Features
- **Compact Effect Grid HUD** with radial cooldown sweep overlay and amplifier badges (`II`, `III`, etc.).
- **Live drag-to-position editor** (`/effectgrid position`) with anchor selection and X/Y offsets.
- **In-game settings screen** (`/effectgrid config`) to toggle the mod, hide vanilla's effect list, adjust scale, spacing, columns, radial sweep, and color/category sorting.
- **Persistent JSON config** stored via Horizon's config files API.

## Commands
- `/effectgrid status` — print current settings and active effect count.
- `/effectgrid toggle` — enable or disable the HUD grid.
- `/effectgrid config` — open the settings screen.
- `/effectgrid position` — open the live drag-to-position screen.
- `/effectgrid reset` — reset all settings to defaults.
- `/effectgrid set <key> <value>` — update a config field directly.

## Multiplayer
Effect Grid is a **client-side HUD utility** (Horizon Mod Policy Tier 3). It only displays active status effects already sent to the client and makes no gameplay or input changes. Some servers restrict HUD mods — check server rules before using it there.

## Build & Pin
- **Game:** Minecraft `26.4.1`
- **Horizon SDK:** `0342a42bd8279d6d5ba4b06ef6f3271b797f5667` (Nightly 2026-12-25)
- **Mixins:** `4b21053b491513f3991272cca1898e39889de06c`
- **Package:** `effectgrid` `1.0.0` (`native-mod`, `MIT`, portable)
- **Verification:** `15/15` logic tests, `2/2` FakeHost SDK tests, `12/12` headless steps, `texture_review.py` exit `0` (`0` Minecraft texture matches).
