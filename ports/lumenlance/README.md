# Lumen Lance for Horizon

A Horizon port of Dawnforger's **Lumen Lance** (`MIT`). Adds FE-powered mining and tactical beam emitters with swappable capacitors, lenses, and filters, plus **Orbital Uplinks**, **Target Designators**, waypoint beacons, custom **WGSL 3D beam shaders**, and interactive control screens.

## Screenshots

| Core Blocks & Target Designator | Live WGSL Beam Carving Stone | Emitter Control Screen |
| :---: | :---: | :---: |
| ![Lumen Lance Blocks](docs/screenshots/1.jpg) | ![Lumen Lance Live Beam](docs/screenshots/2.jpg) | ![Emitter Control Screen](docs/screenshots/3.jpg) |

## Features
- **4 Core Blocks:**
  - **Emitter** (`lumenlance:emitter`) — fires continuous **Channel**, burst **Pulse**, or **Projectile** beams powered by `horizon:energy` (FE).
  - **Creative Power Cell** (`lumenlance:creative_power_cell`) — pushes unlimited FE to adjacent `horizon:energy` receivers.
  - **Orbital Uplink** (`lumenlance:orbital_uplink`) — coordinates vertical sky strikes linked to Targeting Cards or Target Designators.
  - **Target Designator** (`lumenlance:target_designator`) — projects a tracking or locked red targeting laser skyward and marks waypoints.
- **Modular Upgrades:** Swappable **Capacitors**, **Lenses** (radius/length/damage tiers), and **Filters** (`basic_filter`, `advanced_filter`, `arcane_filter`) unlocking firing modes and block filter rules.
- **Tools:** **Lumen Tuner** (copy/paste emitter settings) and **Targeting Card** (bind world coordinates or link Designators).
- **Custom 3D WGSL Rendering:** Translucent beam pipeline (`assets/lumenlance/shaders/pipeline/beam.wgsl`), strike ribbons, waypoint beacons, and world-space labels.
- **Interactive Control Screens:** Right-click emitters and uplinks to configure modes, tiers, radius, length, and filters via custom `mod_screen` UIs.

## Commands
- `/lumenlance status` — show registered block/item counts and active emitters/uplinks/bolts/strikes.
- `/lumenlance inspect <x> <y> <z>` — inspect emitter configuration, FE buffer (`FE=<cur>/<cap>`), and firing state.
- `/lumenlance equip <x> <y> <z> <cap> <lens>` — install capacitor and lens tiers on an emitter.
- `/lumenlance fire <x> <y> <z>` — toggle/trigger an emitter firing cycle.

## Known Horizon Notes
- Create Aeronautics / Sable sub-level airship mounting and recoil physics are absent on Horizon `0342a42`.
- Emitter and Uplink use custom `mod_screen` UIs rather than physical chest-slot container menus.
- Collected drops spawn safely above the emitter pending adjacent `horizon:item` capability insertion.
- Ponder scenes, JEI info pages, and ATM10 conditional recipes are omitted for standalone compatibility.

## Build & Pin
- **Game:** Minecraft `26.4.1`
- **Horizon SDK:** `0342a42bd8279d6d5ba4b06ef6f3271b797f5667` (Nightly 2026-12-25)
- **Mixins:** `4b21053b491513f3991272cca1898e39889de06c`
- **Package:** `lumenlance` `0.5.0` (`native-mod`, `MIT`, portable)
- **Verification:** `12/12` logic tests, `1/1` FakeHost SDK test, `27/27` headless steps, live `atm10a-live` FE transfer verified (`FE=4000000/4000000`), `texture_review.py` exit `0` (`0` Minecraft texture matches).
