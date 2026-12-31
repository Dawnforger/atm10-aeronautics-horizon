# Create: Redline for Horizon

A standalone Horizon port of Dawnforger's **[Create: Redline](https://github.com/Dawnforger/create-redline)** (`MIT`). Adds three high-RPM kinetic material tiers — **Allthemodium**, **Vibranium**, and **Unobtainium** — plus the **3×3 Steam Redliner** multiblock turbine.

> **Clean-room art:** Uses 100% original procedural PNG textures for shafts, cogwheels, gearboxes, and housing (zero Create ARR assets included).

## Screenshots

| Allthemodium / Vibranium / Unobtainium Tiers | Running 3×3 Steam Redliner Boiler |
| :---: | :---: |
| ![Create Redline Tiers](docs/screenshots/1.jpg) | ![Steam Redliner Running](docs/screenshots/2.jpg) |

## Features
- **3 High-Speed Kinetic Tiers:** Shaft, Cogwheel, Large Cogwheel, and Gearbox for each tier:
  - **Allthemodium:** rated up to `1,024 RPM`
  - **Vibranium:** rated up to `4,096 RPM` (with state-driven glow lighting)
  - **Unobtainium:** rated up to `16,384 RPM` (with high-intensity glow lighting)
- **3×3 Steam Redliner Multiblock Turbine:**
  - Mount centered on any side or top face of an exact `3×3×3` `create:fluid_tank` boiler.
  - Heated by **9 seething `create:blaze_burner`** blocks underneath (`blaze=seething`).
  - Outputs `4×` baseline Create Steam Engine stress capacity (**`393,216 SU`**) at **`512 / 2,048 / 8,192 RPM`** depending on the installed rotor tier.
- **Horizon `KINETIC` capability** (`horizon:kinetic`) with client-side rotating rotor/shaft models clamped to `max_visual_rpm`.
- **Proper mining drops:** All 14 blocks drop themselves with a pickaxe (`data/minecraft/tags/block/mineable/pickaxe.json`).

## Commands
- `/redline status` — show registered block/item counts and active node stats.
- `/redline give_turbine <tier>` — report/grant a Steam Redliner rated for the chosen tier (`base`, `allthemodium`, `vibranium`, `unobtainium`).
- `/redline inspect <x> <y> <z>` — inspect a Steam Redliner's boiler status, RPM, and SU output.

## Known Horizon Notes
- `create_rs 0.1.10` runs an internal 256 RPM kinetic solver and does not expose `horizon:kinetic`. Create: Redline runs standalone on `horizon:kinetic` while validating `create:fluid_tank` and `create:blaze_burner[blaze=seething]` directly from the world.
- ATM10 conditional recipes referencing external `allthemodium` items are omitted so standalone installs boot cleanly without missing-recipe errors.

## Build & Pin
- **Game:** Minecraft `26.4.1`
- **Horizon SDK:** `0342a42bd8279d6d5ba4b06ef6f3271b797f5667` (Nightly 2026-12-25)
- **Mixins:** `4b21053b491513f3991272cca1898e39889de06c`
- **Package:** `create_redline` `0.1.4` (`native-mod`, `MIT`, portable)
- **Verification:** `13/13` logic tests, `2/2` FakeHost SDK tests, `38/38` headless steps, live `atm10a-live` boiler verified (`Running | 8192 RPM | 393216 SU`), `texture_review.py` exit `0` (`0` Minecraft texture matches).
