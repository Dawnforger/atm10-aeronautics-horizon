# Testing: LogisticsNetworks (`logisticsnetworks`)

- **Mode:** `native`
- **Asset policy:** `ARR_USE_JAR` (`[[jar]]` exact SHA-512 `4ec99547...` staged in `~/.local/share/horizon/jars/`; clean-room procedural PNGs/blockstates/models/26.4.1 item defs/blocks atlas/lang in `mod/assets/`; zero byte-identical upstream files in `.hmod`)
- **Declared blocks:** `2` (`computer`, `server_rack`), `21` standalone items = `23` item definitions
- **Horizon target:** `nightly-2026-12-25-0342a42` (`0342a42bd8279d6d5ba4b06ef6f3271b797f5667`, MC `26.4.1`)
- **Artifact:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/logisticsnetworks.hmod` (`66,105` bytes, `113` entries, portable, SHA-256 `b6415c99c8474d433f2b25601fa8e3fbaa7b59b18a5cfd6a32aaabed3b01a954`)

## Fixes Applied in Deep Audit

1. **MC 26.4.1 data schemas:**
   - Converted both block loot tables (`computer`, `server_rack`) from 1.21.1 `conditions: [...]` to 26.4.1 `condition: {"type": "minecraft:survives_explosion"}`, int `rolls: 1`, and `random_sequence`.
   - Converted all 9 standalone shaped recipes to MC 26.4.1 flat string ingredients (0 foreign refs, 0 unresolved `#c:` tags); fixed `diamond_upgrade` from `minecraft:diamond_block` → `minecraft:diamond` to match upstream jar.
   - Added clean-room MC 26.4.1 `advancement/root.json` (`background: "minecraft:gui/advancements/backgrounds/stone"`, no `.png`) and matching clean-room lang keys.
   - Fixed `tags/item/filters.json` to match upstream's exact 5 members (`small_filter`, `medium_filter`, `big_filter`, `mod_filter`, `name_filter`).
2. **Block/item properties & atlas:**
   - Matched upstream `ComputerBlock` / `ServerRackBlock` properties (`hardness: 0.5`, `explosion_resistance: 0.5`, `sounds: "minecraft:iron_block"`, `push_reaction: "IMMOVEABLE"`, no `requires_tool`).
   - Added `max_stack_size: 1` to `wrench` (upstream `WrenchItem` calls `.stacksTo(1)`).
   - Added `assets/minecraft/atlases/blocks.json` listing all 3 clean-room block textures (`casing`, `computer_front`, `server_rack_front`).
   - Omitted the 13 trivial `models/item/*.json` files that duplicated upstream bytes verbatim so `[[jar]]` supplies them cleanly (`arr=0`).
   - Bundled `mod/NOTICE` inside the `.hmod`.
3. **Optional cross-mod recipes (`mod/src/optional_data.rs`):**
   - Inlined all 4 cross-mod recipes (`network_upgrade_ae2`, `network_upgrade_refinedstorage`, `ars_source_upgrade`, `mekanism_chemical_upgrade`) as MC 26.4.1 raw string literals gated on `ctx.mods().get(...)` via `Hooks::data_pack_files` (zero `include_bytes!`).
4. **Runtime & API fixes (`mod/src/lib.rs`, `mod/src/game.rs`, `mod/src/rules.rs`):**
   - Added distinct `ComputerPart` (horizontal counter-clockwise extension) and `ServerRackPart` (vertical upward extension) implementing `state_for_placement` and `on_place` for two-cell placement, plus extension-cell click redirection to the main `server_rack` block.
   - Fixed `run_mod_command` to resolve the caller's actual dimension via `player.dimension(host)` instead of `host.dimension()`.
   - Changed enum command placeholders (`<mode:word>`, `<kind:word>`, `<tier:word>`) so bare enum words work cleanly in Horizon commands, and added missing `ln` aliases (`channel`, `upgrade`, `bridge`, `wrenchMode`).
   - Fixed fluid filter ID resolution in `game.rs` to use `FluidKey::id(host)` / `UnresolvedFluid::id(host)` instead of `format!("{:?}", ...)`.
   - Fixed `FilterRule::Tag` matching to strip optional leading `#` on both sides.

## Verification

1. **Pure-Rust Logic Tests (`tests/logic/`):** `12 passed; 0 failed` (0 warnings), including `two_cell_partner_positions_match_upstream_blocks` and `match_all_special_upgrades_and_priority_clamping`.
2. **FakeHost SDK Tests (`mod/`):** `6 passed; 0 failed` (0 warnings), including `optional_data_gates_all_four_cross_mod_recipes`, `ln_aliases_and_error_paths_work`, `tick_transfers_moves_real_items_between_chests`, and `tick_transfers_moves_real_energy_between_blocks`.
3. **Texture Audit (`scaffold/texture_audit.py logisticsnetworks`):** `tex=100% ok=True blk=2/2 itm=23/23 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`.
4. **Pack & Check (`.hmod`):** `cargo-horizon-mod build` OK (`portable`, 0 warnings). `cargo-horizon-mod check` reports only `jar logisticsnetworks 1.17.2 (4ec995478936): not found by SHA-512` (CurseForge-only jar, staged locally in `~/.local/share/horizon/jars/`).
5. **Headless Spec (`tests/headless_spec.json`):** Updated to open-air `y=100` with air clearance, `computer` + `server_rack` placements + partner extension cell assertions (`[1,100,2]`, `[4,101,2]`), `loot give @s mine` drop checks for both blocks, `/logisticsnetworks` + `/ln` command coverage (`channel`, `upgrade`, `wrenchMode`, `bridge`, `info`, `list`, `cullNetwork`, `removeNodes`), and strict forbidden log patterns (`invalid data file`, `recipes: invalid ingredient`, `recipes: logisticsnetworks:.*skipped:`, `command was left out`, `using the missing texture for logisticsnetworks:`). Pending `@verifier` live run.
