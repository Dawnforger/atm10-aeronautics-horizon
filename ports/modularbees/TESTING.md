# Testing: ModularBees (`modularbees`)

- **Source Jar:** `/home/dawn/Desktop/atm10A server files/mods/ModularBees-1.21.1-3.4-neoforge.jar` (LGPL-3.0, GlodBlock)
- **Target:** Horizon Nightly `nightly-2026-12-25-0342a42` (MC 26.4.1)
- **Asset Policy:** `PERMISSIVE_EXTRACT` (`NOTICE` bundled at `.hmod` root and `src/notice.rs`)
- **Declared Blocks:** **22** (21 solid blocks with items + `dragon_breath` fluid source placeholder with `item: false`)
- **Declared Standalone Items:** **9** (30 total `items/*.json` definitions including 21 block items)
- **Status:** `awaiting_verify` (deep-audited, bytecode-fixed, `tex=100% ok=True`, awaiting `@verifier-static` / `@verifier`)

## Parity & Schema Fixes Applied (Wave 3 Deep Audit)

1. **Texture & model audit (`98% ok=False` -> `100% ok=True`):**
   - Fixed unnamespaced `"parent": "block/block"` in `assets/modularbees/models/block/base_machine.json` -> `"minecraft:block/block"`.
   - Removed orphaned `assets/modularbees/textures/item/guide_book.png` (Patchouli-only).
   - Generated `assets/minecraft/atlases/blocks.json` declaring all **36** referenced `modularbees:block/*` and `modularbees:item/*` sprites (including `dragon_breath_{still,flow,under}`).
2. **MC 1.21.1 -> 26.4.1 data schema fixes (`SCHEMA ISSUES: 0`):**
   - Converted all **21** block self-drop loot tables from `conditions: [...]` + float `rolls: 1.0` to `"condition": {"type": "minecraft:survives_explosion"}` + integer `"rolls": 1`.
   - Converted all **27** recipe advancements (`conditions.recipe` -> `conditions.recipes`).
   - Flattened all **crafting_shaped**, **crafting_shapeless**, and **smithing_transform** ingredients across all recipes (dict/list objects -> MC 26.4.1 flat strings and `#tag`).
   - Gated all **16** recipes (14 referencing `productivebees:`/`productivelib:` items/tags + 2 custom-serializer `productivebees:bottler`/`productivebees:centrifuge` recipes) and **12** dependent advancements in `mod/src/optional_data.rs`, contributed dynamically via `Hooks::data_pack_files` only when `ctx.mods().get("productivebees")` / `ctx.mods().get("productivelib")` are loaded (**25** active standalone recipes, **15** active standalone advancements, **`0` `productive*` leaks in active `data/`**).
3. **Compliance & attribution:**
   - Removed foreign compat namespace `industrialforegoingsouls` from `horizon-mod.toml`, `tools/build_content.py`, and `tests/headless_spec.json` (`0` foreign namespaces in `.hmod`).
   - Bundled `NOTICE` inside `dist/modularbees.hmod` (at root `NOTICE` and embedded `src/notice.rs`).
4. **Upstream bytecode parity fixes (`javap` verified):**
   - `TileModularCentrifuge.logicTick`: centrifuge now **stalls** when a heater is attached without FE; overclocker speed bonus is **added after** heater's `3.0×` multiplier (`3.0 + oc_bonus`, not `(1 + oc_bonus) * 3.0`).
   - `TileModularCentrifuge.logicTick` + `TileCentrifugeGearbox`: gearbox wax (`40` wax) is now consumed **once per completed cycle** (instead of every tick!), and gearbox boost is **additive on top of `1.0`** (`1.0 + 1.5 = 2.5×` for one active gearbox).
   - `TileBeehiveTreater.getBoostAndConsume(int bees)`: added `TreaterState::consume_boost_for_bees(bees)` with multi-bee extraction, proportional boost `(boost - 1.0) * (consumed / bees)`, and `consumed` byproduct outputs; `WorldMachines::tick_all` now aggregates across all treaters in the hive cube.
   - `TileCentrifugeGearbox.tickServer`: `GearboxPart::interact` now adds exact upstream wax units (`1` per honeycomb/wax, `9` per honeycomb/wax block).

## Verification Results

1. **Pure-Rust logic tests (`tests/logic`):** **17/17 passed** (0 warnings)
   - Added tests for heater stall + `3.0 + oc_bonus` order, `WorldMachines` gearbox wax consumed strictly once per cycle with `2.5×` additive output, and treater proportional multi-bee consumption + 6-slot cap.
2. **Horizon SDK / FakeHost tests (`mod`):** **8/8 passed** (0 warnings)
   - Added tests for `optional_data::OPTIONAL_PRODUCTIVEBEES_RECIPES`, typed `<name:kind>` command placeholders, and formed centrifuge validation.
3. **Static texture audit (`scaffold/texture_audit.py modularbees`):**
   - `modularbees  tex=100% ok=True  blk=22/22 itm=30/30 furn=0 fb=0 ldr=0(up:20) mtex=0 arr=0`
4. **Package & check (`cargo-horizon-mod`):**
   - `dist/modularbees.hmod`: **157,318 bytes**, **272** entries, SHA-256 `08839f3d780f7e933c93de17906df6a34435593d367780e248d0164535eec10b`
   - Native library built: `libmodularbees.so` (portable against `0342a42bd8279d6d5ba4b06ef6f3271b797f5667`)
   - Packed schema audit: `SCHEMA ISSUES: 0 []`, `productive* leaks in active data: []`

## Headless Test Spec

`tests/headless_spec.json` updated for open-air `y=100` (`fill -2 99 -2 2 103 2 minecraft:air`), tests all 5 commands (`status`, `config`, `electrodes`, `treats`, `check`), gives 6 items (asserting `electrode_netherite` inventory), verifies `assert_block` + `loot give @s mine 0 100 0` with `assert_inventory` for `modular_beehive_core`, `scented_plank`, and `bee_extractor`, checks `modular_centrifuge_core`, `modular_beehive_overclocker`, `modular_treater`, `modular_centrifuge_gearbox`, and `modular_centrifuge_heater`, and forbids `failed to load mod`, `panicked at`, `invalid data file`, and `recipes: modularbees:.*skipped:`.
