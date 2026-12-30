# Testing — Oritech Things (`oritechthings`)

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | **PASS** (11/11) |
| 2 | Horizon SDK `FakeHost` & command tests (`mod/`) | Integration | **PASS** (7/7) |
| 3 | Clean-room content build (`tools/build_content.py`, `ARR_USE_JAR`) | Content | **PASS** (52 blocks, 3 items, 1 entity, 55 `items/*.json`, 56 clean-room overrides: 51 default `""` blockstates + 2 procedural 32×32 PNGs + 2 block models + `assets/minecraft/atlases/blocks.json` w/ 9 sprites, 53 MC 26.4.1 loot tables (`bad=0`, `condition:{type}`, `modifier:[{type}]`, int `rolls`, no `bonus_rolls`), 17 tags, 1 standalone recipe, 8 `oritech`-gated MC 26.4.1 recipes inlined in `src/optional_data.rs` via `Hooks::data_pack_files`, 0 copied upstream assets, client-only `[[jar]]` verified) |
| 4 | Texture/model/ARR audit (`scaffold/texture_audit.py oritechthings`) | Audit | **PASS** (`tex=100% ok=True blk=52/52 itm=55/55 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`) |
| 5 | `cargo-horizon-mod build` + `check` | Package | **PASS** (`dist/oritechthings.hmod`, 106,787 bytes, 247 entries, SHA-256 `b708e11b34e26f36d296540c3bc327d1eca08e43c0150ffad91f997c25bde787`, portable; `src/optional_data.rs`, `blocks.json`, and 51 `""` blockstates bundled, 0 external includes) |
| 6 | Headless `horizon-client --headless --control` smoke + visual check | Live | pending (`@verifier` runs `wave_verify.py` + `visual_block_check.py`) |

## Key Parity Fixes Applied (vs. `oritechthings-0.0.48.jar` bytecode)
- **`tools/build_content.py` asset persistence + clean-room overrides:** Fixed script wiping `mod/assets/`; now generates all 55 MC 26.4.1 `assets/oritechthings/items/*.json` definitions, 51 clean-room default `""` blockstate overrides (`{"variants": {"": {"model": "oritechthings:block/<id>"}}}` so property-less blocks never fall back to `minecraft:iron_block`), 2 procedural 32×32 RGBA textures (`accelerator_magnetic_field_clean.png`, `particle_accelerator_speed_sensor_clean.png`), 2 clean-room block models (`parent: "minecraft:block/block"`, zero foreign `oritech:` textures, zero undefined `#1` vars), and `assets/minecraft/atlases/blocks.json` (9 sprites). Score improved **97% (`ok=False`) → 100% (`ok=True`)**.
- **Block & item property parity (`javap`):**
  - `accelerator_magnetic_field`: `hardness: 3.0`, `explosion_resistance: 6.0`, `occludes: false`.
  - `particle_accelerator_speed_sensor`: `hardness: 2.0`, `explosion_resistance: 2.0`, `occludes: false`, `redstone_conductor: false`, half-height `shapes`/`collision_shapes` (`[0, 0, 0, 1, 0.5, 1]`).
  - `infested_amethyst_block`: removed `requires_tool: true` (matches `ModBlocks.lambda$static$1()`).
  - `advanced_target_designator` & `frame_placer`: added `max_stack_size: 1` (matches `.stacksTo(1)`).
- **Loot tables (53/53 MC 26.4.1 schema):** Converted all 52 block loot tables + `amethyst_fish.json` entity table to `"condition": {"type": ...}`, `"modifier": [{"type": ...}]`, integer `"rolls": 1`, no `"bonus_rolls"` / `"conditions"` / `"functions"` (`bad=0`).
- **Horizon runtime hooks (`mod/src/lib.rs`, `mod/src/game.rs`, `mod/src/rules.rs`):**
  - `InfestedAmethystPart::on_destroyed_by_player`: suppresses `amethyst_fish` spawn in creative mode or with `minecraft:silk_touch`.
  - `MagneticFieldPart`: wired `r.block_energy` (`500_000` RF cap, `20_000` RF/t insert, `0` extract), `has_analog_output`, `analog_output`, `is_signal_source`, and break cleanup.
  - `SpeedSensorPart`: wired `is_signal_source`, `block_signal` (using `last_speed`), break cleanup, and `speed=`/`power=` interaction readout.
  - `Hooks::data_pack_files`: gates the 8 flattened MC 26.4.1 vanilla crafting recipes referencing `oritech:*` on `host.mods().get("oritech").is_some()` using overlay keys `recipe/oritechthings:<name>`.
  - Added `/oritechthings magcharge <x:integer> <y:integer> <z:integer> <amount:integer>` and `/oritechthings sensor_speed <x:integer> <y:integer> <z:integer> <speed:integer>`.

## Headless Spec (`tests/headless_spec.json`, open-air `y=100`)
- Gives `addon_block_speed_tier_5`, `advanced_target_designator`, `frame_placer`, `amethyst_fish_spawn_egg`
- Clears `-1 99 -1 .. 6 104 2` to air; places & `loot give @p mine` tests `accelerator_magnetic_field`, `infested_amethyst_block`, and `particle_accelerator_speed_sensor` using `assert_inventory min=1`
- Exercises `info`, `addon speed 5`, `magcost 100 5`, `magcharge 0 100 0 20000`, `sensor 4 100 0 1500`, `sensor_mode 4 100 0 less`, `sensor_speed 4 100 0 1200`, `frame 5 4`, `designator_clear`
- Forbidden log patterns include both `invalid data file.*oritechthings` and `oritechthings:.*invalid data file`
