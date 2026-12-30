# Testing Report: Interdimensional Wireless Transmitter (`interdimensionalwirelesstransmitter`)

- **Mode:** `native`
- **Asset policy:** `PERMISSIVE_EXTRACT` (MIT, Ultramega; `NOTICE` bundled inside `.hmod`)
- **Target:** Horizon Nightly `nightly-2026-12-25-0342a42` (MC 26.4.1)
- **Declared blocks / items:** **16 declared blocks**, **16 block items** (`light_blue` = unprefixed default + 15 dye variants)
- **Package:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/interdimensionalwirelesstransmitter.hmod` (`111,955` bytes, SHA-256 `bd7d507f85232f0dc86eb5e97f455d5edf35ad787b7ff40372b9cb306d82466d`, 180 zip entries, `portable`)

## Deep-Audit Fixes (Wave 3 #15)

1. **Cross-mod main recipe gated (`Hooks::data_pack_files`):** Removed `recipe/interdimensional_wireless_transmitter.json` (which references `refinedstorage:wireless_transmitter`) from active `mod/data/`, staged it under `optional_data/refinedstorage/recipe/`, and emitted it dynamically only when `ctx.mods().get("refinedstorage").is_some()` (eliminates standalone `invalid data file` startup error).
2. **Advancement root background fixed:** Added `"background": "minecraft:textures/block/light_blue_concrete.png"`, `"show_toast": true`, `"announce_to_chat": true`, `"hidden": false` to standalone root advancement `interdimensional_wireless_transmitter.json` (fixes Horizon 26.4.1 `Visible advancement roots must have background` parse error). Staged upstream `parent: refinedstorage:wireless` copy in `optional_data/refinedstorage/advancement/`.
3. **MC 26.4.1 recipe-unlock advancements fixed:** Converted all 16 coloring recipe advancements from `"recipe"` (1.21.1) to `"recipes"` (26.4.1); `old_recipe_key=0`.
4. **MC 26.4.1 loot tables fixed:** Converted all 16 block loot tables to integer `"rolls": 1`, dropped `"bonus_rolls": 0.0`, pool-level `"condition": {"type": "minecraft:survives_explosion"}`, and entry-level `"modifier": {"type": "minecraft:copy_components", "include": ["minecraft:custom_name"], "source": "block_entity"}`.
5. **Block sprite atlas (`assets/minecraft/atlases/blocks.json`):** Added explicit `minecraft:single` entries for all 18 textures (`base` + `cutouts/inactive` + 16 dye cutouts).
6. **`PERMISSIVE_EXTRACT` MIT attribution in `.hmod`:** `tools/build_content.py` now copies `NOTICE` into `mod/NOTICE` so it ships inside `dist/interdimensionalwirelesstransmitter.hmod`.
7. **Common config parity (`ConfigImpl.java`):** Implemented `Hooks::register_configs`, `config_loading`, and `config_reloading` for `interdimensionalwirelesstransmitter-common.toml` (`[interdimensionalWirelessTransmitter] energyUsage = 100`, range `[0, Long.MAX_VALUE]`, clamping + parse warnings).
8. **Help tooltip parity (`InterdimensionalWirelessTransmitterBlock.createBlockItem`):** Attached `TransmitterItemPart` (`ItemPart::tooltip`) to all 16 block items displaying `item.interdimensionalwirelesstransmitter.interdimensional_wireless_transmitter.help` in gray (`#aaaaaa`).
9. **Persistence startup fix:** Added `Hooks::server_started` calling `ensure_loaded(world_dir)` so persisted transmitters load before the first `on_place` / `block_changed` / command.
10. **Additive dye tags:** Added `"replace": false` to generated `data/c/tags/item/dyes/*.json`.

## Verification Results

1. **Pure-Rust logic tests (`tests/logic`):** **13/13 passed** (0 warnings)
   - Upstream constants, tooltip constants, `RS_MOD_ID`
   - All 16 unique colored block IDs (`light_blue` default) and round-trip parsing
   - `ColoredConnectionStrategy.colorsAllowConnecting` rules
   - `DefaultDirectionType.FACE_CLICKED` placement and exact 6-direction `VoxelShape` pixel coordinates (verified against `InterdimensionalWirelessTransmitterBlock.class`)
   - All 6 directions' outgoing/incoming connection axes
   - `RedstoneMode` evaluation and cycle order (`IGNORE -> HIGH -> LOW -> IGNORE`)
   - Node cross-dimensional infinite-range player validation
   - `TransmittingIcon` 20-frame animation cycling, exact frame boundaries (`19`/`20`/`39`/`40`/`60`), and reset
   - `TransmitterRegistry` lifecycle, energy clamping/accounting, deterministic iteration, and serialization round-trip + corrupt input rejection
   - `TransmitterConfig::parse_toml` defaults, section filtering, snake_case fallback, clamping, and invalid-value warnings
   - `conditional_data_pack_files` gating on `refinedstorage`
2. **FakeHost SDK tests (`mod`):** **6/6 passed** (0 warnings)
   - `registers_all_16_blocks_cleanly_on_fake_host`
   - `command_handlers_track_status_energy_and_mode`
   - `state_persists_and_reloads_from_world_dir`
   - `data_pack_files_gates_main_recipe_on_refinedstorage`
   - `config_hooks_register_and_reload_energy_usage`
   - `command_edge_cases_and_help_tooltip`
3. **Content build (`tools/build_content.py`):** **OK**
   - `assets=71`, `items=16`, `atlas=18`, `loot_table=16`, `recipe=16` (`optional_recipe=1`), `tags=18`, `advancement=17`, `horizon_block=16`, `licenses=['mod/NOTICE']`
4. **Texture audit (`scaffold/texture_audit.py`):** **`tex=100% ok=True blk=16/16 itm=16/16 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`**
5. **Pack & check (`cargo-horizon-mod build` + `check`):** **OK** (`Nightly compatibility: portable`, native `.so` compiled cleanly)

## Headless Live Verification

- Updated [`tests/headless_spec.json`](tests/headless_spec.json): open-air `y=100` (with `fill` air clearance), places default (`down`) + `red` (`north`) transmitters, runs all `/iwt` commands (`status`, `list`, `range`, `energy`, `energy 250`, `mode ... high/low/ignore`), asserts `active=false`/`active=true` blockstate updates, asserts `loot give @s mine` drops both placed blocks, and enforces strict forbidden log patterns (`failed to load mod`, `panicked at`, `invalid data file`, `Couldn't parse data file`, `error.*`).
- Status: `pending` (queued for `@verifier` `wave_verify.py` + `visual_block_check.py`).
