# Testing — Connected Glass

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (13/13, 0 warnings) |
| 2 | Horizon SDK `FakeHost` + `install_parts_fixture` tests (`mod/`) | Integration | PASS (10/10, 0 warnings) |
| 3 | Content audit vs source jar (119 blocks, 301 recipes, 301 advancements, 119 loot tables, 13 tags, 120 lang keys, 136/136 atlas refs) | Parity | PASS (0 `#c:` tags in active recipes, 0 ARR leaks, 0 bad parents) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS (383,265 bytes, SHA-256 `56b96407...`, portable, `[[jar]]` SHA-512 verified) |
| 5 | `scaffold/texture_audit.py connectedglass` | Assets | PASS (`tex=100% ok=True blk=119/119 itm=119/119 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`) |
| 6 | Headless `horizon-client --headless --control` (`tests/headless_spec.json`) | Live | Pending `@verifier` `wave_verify.py` + visual check |

## What Was Audited & Fixed (Wave 5 Deep Audit)
- **Fixed 112 broken standalone dye recipes**: Horizon 26.4.1 does not ship `data/c/tags/item/dyes/*`, so all 112 dye recipes using `#c:dyes/<color>` would fail standalone with `recipes: invalid ingredient`. Switched them to vanilla `minecraft:<color>_dye` (matching vanilla `minecraft:red_stained_glass.json`). Added build-time assertion forbidding `#c:` tags in active recipes.
- **Added 301 clean-room recipe-unlock advancements** (`data/connectedglass/advancement/recipes/misc/*.json`) using Horizon 26.4.1 schema (`"conditions": {"recipes": ...}` plural, zero broken translation keys).
- **Verified native `fusion:model` + atlas**: All 425 `fusion:model` files use only `fusion:connecting` with predicates `fusion:is_direction`, `fusion:is_same_block`, `fusion:match_state`, `fusion:or`; 0 `cube_top` or `minecraft:block/chain` parents; all 136 model-referenced textures are listed as `"type": "minecraft:single"` in `assets/minecraft/atlases/blocks.json` (only 16 unused `palettes/*_palette.png` datagen textures are unlisted); all 68 full-block and 51 pane blockstates match declared template properties; all 120 `en_us.json` keys match `rules::GlassVariant::display_name()` with 0 diffs.
- **Verified upstream bytecode (`javap`)**: `CGGlassBlock`/`CGPaneBlock`/`CGTintedGlassBlock`/`CGColored*` match Horizon templates (`hardness=0.3`, `resistance=0.3`, `SoundType.GLASS`, `noOcclusion`, `propagatesSkylightDown=false`/`light_block=15` on tinted, `BeaconBeamBlock` on all 112 colored blocks & panes via `GlassBeaconPart::beacon_color_multiplier`).
- **Expanded tests**:
  - `mod/src/rules.rs`: added `DyeColor::dye_item()`.
  - `tests/logic/src/lib.rs`: added full 119-variant invariant & 2×2-cycle-to-vanilla test, `dye_item()` check, colorless `format_inspect_line` check (13/13 pass).
  - `mod/src/lib.rs`: added 16-dye `GlassBeaconPart` test and `CommandArgumentValue::String` / missing-arg / colorless `inspect` tests (10/10 pass).
  - `tests/headless_spec.json`: moved to open-air `y=100`, tests all 4 families, adjacent pane connectivity (`east=true`/`west=true`), beacons under both `borderless_glass_red` and `tinted_borderless_glass_blue`, immediate `loot give @p mine 10 100 0` on `tinted_borderless_glass`, all 3 `/connectedglass` commands (incl. tinted + unknown), and scoped `forbidden_log_patterns`.
