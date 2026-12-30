# Testing — Forbidden Arcanus

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (14/14) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (6/6) |
| 3 | `cargo-horizon-mod build` + `check` | Package | PASS (`forbidden_arcanus.hmod`, 343,216 bytes, SHA-256 `2417ba1eb7f8486996fa979e4897331afd8d0cd4e5e5a73e87608d18458e41db`, `jar forbidden_arcanus 2.6.2 (b4a1bab0d429): verified`) |
| 4 | Clean-room + jar asset/blockstate/data audit | Static | PASS (146 blocks, 113 items, 241 item defs, 0 KV mismatches, 0 missing model parents, 0 missing lang keys, 0 unresolved `#c:`/`#forge:` recipe tags, 0 unknown recipe/loot item refs, 0 unknown FA tag refs, 0 byte-identical ARR leaks) |
| 5 | `scaffold/texture_audit.py forbidden_arcanus` | Static | `ok=True`, `arr=0` (`blk=0/0 itm=0/0` because script does not parse Rust `catalog.rs`) |
| 6 | Headless `horizon-client --headless --control` smoke | Live | pending `@verifier` re-run (`tests/headless_spec.json` expanded with open-air `y=100` block placement, immediate `loot give @p mine` checks, `/fa aureal` mutations, and strict forbidden log patterns) |

## Verification Details

- **Command:** `bash /home/dawn/Documents/Claude/atm10a-horizon-ports/ports/forbidden_arcanus/check.sh`
- **Declared Registry Counts:** 146 blocks (128 with block-item), 113 non-block items (241 total item definitions), 8 custom data components (`aureal`, `aureal_capacity`, `blood`, `item_modifier`, `stored_entity`, `stella_uses`, `toggle_state`, `forge_data`).
- **ARR Audit:** Zero upstream textures, models, sounds, or lang files are copied into `mod/assets/`. Client assets layer via `[[jar]]` referencing the player's local `forbidden_arcanus-1.21.1-2.6.2.jar` (SHA-512 verified). `mod/assets/forbidden_arcanus/lang/en_us.json` contains ONLY the 31 missing keys absent from the jar. `mod/data/` contains Horizon 26.4.1 schema-converted gameplay data (139 block loot tables, 168 recipes with `ender_pearl_from_fragments` in `forbidden_arcanus:`, 77 tags excluding `#c:`/`#forge:` and undeclared `reinforced_deorum_pickaxe`, 168 recipe unlock advancements).

## Bugs Found & Fixed in Audit

1. **Broken baseline `check.sh` test:** `registers_all_blocks_and_items_without_sound_group_bugs` panicked on `minecraft:oak_planks` (valid vanilla block ID per Horizon SDK `BlockProperties.sounds` doc). Fixed test to validate `minecraft:` block IDs and block template invariants.
2. **28 blockstate property mismatches:** 13 darkstone blocks + 5 Clibano parts used axis-bearing `minecraft:deepslate` instead of `minecraft:polished_deepslate`; 6 horizontal-facing blocks used `oak_planks`/`oak_fence`/`deepslate` instead of `minecraft:carved_pumpkin`; `fungyss_block` used `brown_mushroom_block` instead of `minecraft:brown_terracotta`. Added 10 template-matched clean-room blockstate overrides (`arcane_crystal_obelisk`, `corrupted_arcane_crystal_obelisk`, `arcane_polished_darkstone_pillar`, `edelwood_log`, `carved_edelwood_log`, `clibano_center`, `clibano_corner`, `clibano_main_part`, `clibano_side_horizontal`, `clibano_side_vertical`) plus 12 obsidian skull blockstates with 6 clean-room 8x8x8 skull cube models.
3. **3 missing model parents:** Replaced absent `minecraft:block/template_farmland` in `magical_farmland` / `magical_farmland_moist` with `minecraft:block/template_cube_bottom_top_indented`, and replaced `builtin/entity` in `template_utrem_jar` / `essence_utrem_jar` with `forbidden_arcanus:block/utrem_jar`.
4. **Missing item def & 31 missing lang keys:** Added clean-room `items/aureal_tank_max.json` and 31 missing keys in `lang/en_us.json` (zero overlap with jar lang).
5. **Empty `mod/data/`:** Built Horizon 26.4.1-compliant converter emitting 139 block loot tables (stripping `part=lower` on obelisks, singular `condition`, int `rolls`, `modifier`, `match_block`, `minecraft:tool/can_silk_touch`, `minecraft:tool/can_shear`), 168 recipes (inlining all `#c:` tags, simplifying `neoforge:components` potion to `minecraft:potion`, moving `minecraft:ender_pearl` to `forbidden_arcanus:ender_pearl_from_fragments`), 77 tags (filtering undeclared `reinforced_deorum_pickaxe`), and 168 recipe unlock advancements.
6. **`game.rs` `OnceLock` `host.item_keys()` panic in hooks:** Caught by real `dispatch_prepare_smithing_result` SDK test — replaced `host.item_keys()` table cache with direct `item.id(host)` / `host.item_key(&ident)` calls.
7. **Missing gameplay hooks implemented:** Added `prepare_smithing_result` (all 6 `apply_modifier` smithing recipes), `prepare_item_craft_result` (`combine_aureal_tank` up to 3000 capacity), Obsidian Skull passive Fire Resistance in `player_tick_post` (20-tick scan), and Eternal repair across offhand + all 4 armor slots.
