# Testing — Crafting On A Stick

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (23/23) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (16/16) |
| 3 | `tools/build_content.py` (clean-room `ARR_USE_JAR`) | Content | PASS (9 items, 18 recipes, 1 creative tab, 9 procedural icons/`handheld_rod` models/selectors, `blocks.json` atlas, clean-room `en_us.json`, 0 upstream assets copied) |
| 4 | `scaffold/texture_audit.py crafting_on_a_stick` | Texture | PASS (`tex=100% ok=True blk=0/0 itm=9/9 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`) |
| 5 | `cargo-horizon-mod build` + `check` | Package | PASS (`portable`, 47,796 bytes, SHA-256 `c0669cc37612fa56fc19bb1eaead14a30a6e8352111f209d1684774015933d64`, `jar crafting_on_a_stick 1.21.0.6 (cc8c9ab6a3f8): verified`) |
| 6 | Headless `horizon-client --headless --control` smoke | Live | pending `@verifier` (`tests/headless_spec.json` expanded to all 9 items + `assert_inventory` + 7 station opens + forbidden log patterns) |

## Audit & Verification Details

- Command run: `bash /home/dawn/Documents/Claude/atm10a-horizon-ports/ports/crafting_on_a_stick/check.sh` (exit code `0`, zero warnings).
- Upstream jar audit (`crafting_on_a_stick-1.21.0.6.jar`, 42 classes, 0 declared blocks, 9 items, 18 recipes):
  - Verified 18/18 recipes match upstream semantically in MC 26.4.1 flat string ingredient format (0 mismatches).
  - Verified via `javap` on `COASConfig`, `ItemOnAStick`, `ModItems` (`$1`..`$8`), `SBOpen`, `COASKeyMappings`, `COASWheelScreen`, `ListWheelLayout`, `CraftingOnAStick`, `EntityContainerLevelAccess`, `COASJei`, `COASCurios`:
    - `PlayerRef::open_station` and `StationClosingEvent` use 0..9 grid order (no result-slot offset); `minecraft:container` NBT format matches Horizon's `ItemStack::contained_stacks` (`slot: Int`, `item: Compound`).
    - Anvil wear priority (`damaged_anvil` -> break/1029 `block.anvil.destroy`, `chipped_anvil` -> `damaged_anvil`, `anvil` -> `chipped_anvil`, 12% break chance, creative bypass, `block.anvil.use` otherwise) matches upstream bytecode.
    - Quick-open key (`V`), single-stick direct open, wheel deduplication (anvils collapse to `crafting_on_a_stick:anvil`), and inventory-order `SBOpen` matching match upstream.
- Fixes applied this pass:
  - `tools/build_content.py`: switched item model parent from `minecraft:item/handheld` to `minecraft:item/handheld_rod` (matches upstream jar; verified present in Horizon 26.4.1 resources) and generated `assets/minecraft/atlases/blocks.json` listing all 9 `crafting_on_a_stick:item/*` sprites as `minecraft:single`.
  - `mod/src/lib.rs`: gated `self.s.wheel.open(entries, wheel_type)` on `host.mod_screen_open(wheel_ui::SCREEN_ID)` returning `true` so wheel state never gets stuck open if another overlay rejects screen open.
  - `mod/src/rules.rs`: cleaned up doc comment on `find_matching_inventory_slot` to match upstream `SBOpen` inventory-order behavior accurately.
  - `STATUS.json`: updated stale gap note (since `[[jar]]` is already wired in `horizon-mod.toml`), added `declared_blocks: 0`, `declared_items: 9`, `hmod_sha256`, and `texture_score_pct`.
  - `tests/logic/src/lib.rs`: expanded from 15 to 23 tests (all 9 sticks in `resolve_station_arg`, all 9 sticks in `should_store_item_id`, `AnvilTier::item_id` round-trip, 9-entry round wheel + single/empty edge cases, list wheel gap hit-test, empty/anvils-only dedup, 10,000-trial ~12% anvil wear distribution check, strict payload rejection).
  - `mod/src/lib.rs`: expanded from 11 to 16 `FakeHost` SDK tests (`setting_changed` foreign/unknown guards, 9-entry round wheel + hub/outer miss + list row + `V` close, multi-player session isolation, malformed payload rejection, `State` RNG anvil wear + creative guard).
  - `tests/headless_spec.json`: expanded to give and `assert_inventory` all 9 items, verify `/coas status` transitions `0` -> `7 unique station(s) carried`, verify `/coas list` `[owned]` for all 9 items, verify unowned refusal (`loom`), unknown station refusal (`minecraft:furnace`), bare-arg open (`stonecutter`), and open all 7 distinct stations, plus forbidden log patterns (`recipes: invalid ingredient`, `invalid data file`, `using the missing texture for crafting_on_a_stick:`).
