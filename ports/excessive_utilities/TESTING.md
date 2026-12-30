# Testing: `excessive_utilities` (Excessive Utilities)

- **Mode:** `native`
- **Asset policy:** `ARR_USE_JAR` (upstream `META-INF/neoforge.mods.toml` declares `license = 'LGPL-3.0-only'`; policy strictly enforced — **0** upstream PNG/OGG/OBJ/MTL/asset bytes inside `.hmod`; `mod/NOTICE` and `NOTICE` updated)
- **Upstream jar:** `excessive-utilities-1.21.1-1.11.0-build.69.jar` (SHA-512 `4f3811588428...`)
- **Pinned Horizon:** `nightly-2026-12-25-0342a42` (`0342a42bd8279d6d5ba4b06ef6f3271b797f5667`, MC `26.4.1`)

## Verification Run (`bash ports/excessive_utilities/check.sh`)

- **Logic unit tests (`tests/logic`):** **13 passed, 0 failed** (0.00s)
  - Covers `speed_upgrade_gp_cost`, `wind_mill_gp` (including rain+thunder precedence fix: thunder `+2.0` wins when `is_raining && is_thundering`), all 9 mills, `GridNetwork` groups/overload, `RainbowNetwork` (16 types -> `25_000_000 FE/t`), `SpikeSpec` tiers, `UnstableCountdown`, `RedstoneClock`, `SuppressorRegistry`, `DrumTier`, `EnderQuarryUpgrades`, `RingCharge`, `SoulRegistry`, `MachineJob`, `red_coal_burn_ticks`, and `parse_command`.
- **FakeHost SDK tests (`mod`):** **4 passed, 0 failed** (0.00s)
  - `registers_cleanly_on_fake_host`
  - `state_grid_rainbow_and_suppressor_integration`
  - `redstone_clock_state_toggles_cleanly`
  - `commands_registered_are_valid_syntax`
- **Content build (`tools/build_content.py` — idempotent clean-room generator):**
  - **125** blocks, **81** items (**206** total items), **125** MC 26.4.1 block loot tables (singular `"condition"`, int `"rolls"`, no `"bonus_rolls"`, no `"functions"`), **1** creative tab (`excessive_utilities`, icon `angel_ring`, all 206 items).
  - **Zero** `minecraft:furnace` or `minecraft:chest` templates (all 16 generators -> `minecraft:iron_block` with `facing`/`lit` + `state_light`; `trash_can_chest` -> `minecraft:oak_planks` with `facing`).
  - **100% blockstate property match** across all 125 declared blocks (`state_properties` + `default_state` + `state_light` strictly validated).
  - **`occludes: false`** fixed on non-full-cube blocks `creative_chest`, `ender_porcupine`, and `resonator` (prevents X-ray floor holes).
  - **9** clean-room blockstate aliases (`compressed_cobblestone`..`octuple_compressed_cobblestone` -> `compressed_cobblestone_{1..8}`, `dark_glass` -> `dark_ineffable_glass`).
  - **14** clean-room block model overrides (`reinforced_glass` missing in upstream jar + 6 drum cylindrical models + 7 tapered spike models eliminating all 13 `neoforge:obj` custom loaders).
  - **1** clean-room item model cycle fix (`models/item/transfer_pipe.json` self-parent bug in upstream 1.11.0 jar).
  - **10** clean-room missing `models/item/*.json` overrides + **572** MC 26.4.1 `assets/excessive_utilities/items/*.json` pointer defs.
  - **207** clean-room `assets/excessive_utilities/lang/en_us.json` keys (125 blocks + 81 items + `itemGroup.excessive_utilities`) to prevent mod lang shadowing jar entries.
  - Client-only `[[jar]]` asset layer wired via `cargo-horizon-mod horizon-mod use-jar --take assets/excessive_utilities`.
- **Texture audit (`scaffold/texture_audit.py excessive_utilities`):**
  - `excessive_utilities                  tex=100% ok=True  blk=125/125 itm=206/206 furn=0 fb=0 ldr=0(up:14) mtex=0 arr=0`
- **Deep schema/cycle/model validation script:**
  - `VALIDATION: blocks=125 items=206 loots=125 errors=0` (zero bad templates, zero property/default/state_light mismatches, zero multipart non-strings, zero model cycles, zero missing textures, zero custom loaders, zero invalid loot schemas).
- **Pack & check (`cargo-horizon-mod build` + `check`):**
  - Output: `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/excessive_utilities.hmod`
  - Size: `327389` bytes, SHA-256 `76e9349a4f86ea4f9237d8219ae2c00facd0ee706f606d4357ad61998d6bcd51`
  - Entries: `947` | Media files (`.png`/`.ogg`/`.wav`/`.obj`/`.mtl`): **0** | `NOTICE` bundled: `True`
  - `[[jar]] excessive_utilities 1.11.0 (4f3811588428): verified`
  - Compatibility: `portable`

## Rust Fixes Applied

1. `mod/src/rules.rs`: Fixed `wind_mill_gp` weather precedence (`is_thundering` checked before `is_raining` because Minecraft sets both during thunderstorms).
2. `mod/src/lib.rs`: Deduplicated `pending_steps` by `(dim, pos)` in `server_tick` so accumulated step events over the 10-tick window never double-damage spikes or double-push conveyors.
3. `tests/logic/src/lib.rs`: Added rain+thunder precedence assertion for `wind_mill_gp`.

## Headless Spec (`tests/headless_spec.json`)

- Updated to be idempotent on a persistent world: builds a clean stone floor at `y=99` and clears `y=100..103`, places 20 diverse blocks (former furnace generators, former `neoforge:obj` drums & spikes, former missing/fallback compressed cobbles & dark/reinforced glass, former occluding non-full-cubes `creative_chest`/`ender_porcupine`/`resonator`, `trash_can_chest`, `redstone_clock`, `solar_panel`, `magnum_torch`, `transfer_pipe`, `item_transfer_node`), exercises `loot give @p mine` + `assert_inventory` on `compressed_cobblestone` and `culinary_generator`, exercises `/excessive-utilities info`, `grid`, `set-cursed true`, and resets `set-cursed false`.
- Forbids load errors, panics, duplicate parts/namespaces, invalid data files, missing models/textures, and unknown blocks/items.
- Pending verifier run (`status: pending_verification`).

## Known Gaps (Honest Inventory)

1. Horizon 0342a42 lacks a `PlayerAbilities.mayfly` setter — Angel Ring tracks 64.0 GP draw, while Chicken Wing Ring (1.0 GP) and Ring of the Flying Squid (16.0 GP) clamp/apply velocity via `EntityRef::set_velocity`.
2. No Curios/Trinkets slot API and `InventoryTickEvent` lacks a player reference.
3. Container GUIs, FE/fluid capability networks, Transfer Node routing, Quarry block mining, and Filing Cabinets / Bag of Holding are not yet wired.
4. Custom entities (`MagicalBoomerangEntity`, `FlatTransferNodeEntity`) and dimensions (`depths`, `last_millennium`) are not yet ported.
5. ~340 colored/carved/decorative block variants, 719 recipes, 738 advancements, and conditional loot predicates (night-only `moon_stone_ore`, silk-touch `cursed_earth`, age-7 crop drops) are not yet emitted.
6. `redstone_clock` does not yet sync its visual `powered` blockstate property; `red_coal` furnace burn GP consumer registers under UUID `0`.
