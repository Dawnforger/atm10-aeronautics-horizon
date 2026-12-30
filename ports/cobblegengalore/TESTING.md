# Testing Report: Cobblegen Galore (`cobblegengalore`)

## Summary
- **Mode:** `native` (clean-room Rust port)
- **Asset policy:** `ARR_USE_JAR` — **0 bytes** copied from upstream `assets/`. All 21 textures (`16x16` RGBA PNGs), 7 blockstates, 7 block models, 7 item models, 7 Horizon 26.4.1 item definitions, and `en_us.json` are procedurally generated from scratch by [`tools/build_content.py`](tools/build_content.py).
- **Status:** `ready_for_verify` (portable native `.hmod` rebuilt after deep upstream audit & fixes)
- **Artifact:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/cobblegengalore.hmod` (61,525 bytes, SHA-256 `d5eb6b6b79eb8461bf23daa831c2a92708e1c8d2f56133b7b24dd6bc32dac2ab`)
- **Parity:** ~92%

## Deep Audit Fixes Applied (vs Upstream `cobblegengalore-1.21.1-0.2.9.jar`)
1. **Single `BlockGenPart` attachment (`mod/src/lib.rs`):** Because `BlockEntityPart: BlockPart`, `r.block_entity_part(&be_key, BlockGenPart(...))` already registers both block and block-entity hooks on all 7 tiers; attaching `r.block_part` separately caused Horizon `0342a42` to reject duplicate `BlockGenPart` attachments on startup. Kept the single `r.block_entity_part` attachment.
2. **Crafting recipes fixed (`tools/build_content.py`, `mod/src/rules.rs`):** `block_gen_emerald` and `block_gen_diamond` previously required `emerald_block`/`diamond_block` (9x too expensive). Fixed to `minecraft:emerald` / `minecraft:diamond` matching upstream `#c:gems/emerald` and `#c:gems/diamond`.
3. **Interaction pass-through (`mod/src/lib.rs`):** `use_item_on` now returns `None` when sneaking with an item or when no extraction occurs, so placing hoppers/chests or using buckets against a generator works normally.
4. **Tooltip & sound parity (`mod/src/rules.rs`, `tools/build_content.py`):** Changed tooltip and lang key to upstream `block_gen.tooltip`: `"Speed modifier: %s"` (gold `0xFFFF_AA00`); changed `block_gen_stone` `sounds` to `minecraft:copper_block` matching upstream `ofFullCopy(Blocks.COPPER_BLOCK)`.
5. **Empty fluid tank parity & `RegistryCache` isolation (`mod/src/game.rs`, `mod/src/lib.rs`):** Empty fluid tanks now return `minecraft:air` (matching upstream `Fluids.EMPTY.defaultFluidState().createLegacyBlock()`) instead of the tank block ID; replaced global `OnceLock<Names>` with per-`State` `RegistryCache`.
6. **Tick & command hardening (`mod/src/lib.rs`, `mod/src/rules.rs`):** Eliminated redundant double `refresh_recipe` on dirty+cycle ticks; negative `/cobblegen tickrate <n>` now returns `Invalid tickRate (expected 0..=12000)` cleanly; hardened JSON parser `find_key_value_start` to match depth-1 keys outside string literals.

## Automated Checks Run (`bash ports/cobblegengalore/check.sh`)
1. **Pure-Rust logic tests (`tests/logic`):** `13 passed; 0 failed` (0 warnings)
   - All 10 original tests plus:
   - `tier_ingredients_and_tooltip_match_upstream` (verifies `minecraft:emerald`/`minecraft:diamond` and `"Speed modifier: N"`)
   - `json_parser_ignores_nested_keys_and_rejects_invalid_inputs`
   - `tick_rate_arg_validation_and_buffer_edges` (negative/overflow tickrate, zero-push, 16-stack clamp)
2. **Horizon SDK `FakeHost` tests (`mod/src/lib.rs`):** `8 passed; 0 failed` (0 warnings)
   - `registers_cleanly_on_fake_host`
   - `command_tickrate_and_fallback_work_on_fake_host` (includes negative `-1` and unknown subcommand fallback)
   - `fluid_tanks_resolve_recipe_and_push_up_end_to_end` (water/lava tanks, drain, recipe match, iron 4x * 2.0 = 8 push-up)
   - `empty_fluid_tank_reports_air_not_tank_block`
   - `push_up_moves_generated_stack_into_container_above`
   - `fluid_tank_availability_and_drain_work`
   - `registry_cache_is_isolated_per_state`
   - `state_dirty_flag_and_tick_rate_bounds`
3. **Content generation (`tools/build_content.py`):**
   - 7 tiers (`data/cobblegengalore/horizon/block/*.json`, `occludes: false`, `requires_tool: true`, `ofFullCopy` hardness/resistance/sounds)
   - 21 clean-room procedural 16x16 PNGs (0 bytes copied from upstream)
   - 7 Horizon 26.4.1 shaped crafting recipes (flat string keys, fixed emerald/diamond)
   - 14 vanilla `cobblegengalore:blockgen` recipe JSONs (all 23 recipes semantically diffed against upstream jar; 9 cross-mod recipes active in Rust when target mods load)
   - 7 Horizon 26.4.1 loot tables (`condition`/`modifier` format)
   - Item tag (`cobblegengalore:block_generators`), block tag (`minecraft:mineable/pickaxe`), creative tab
4. **Texture audit (`scaffold/texture_audit.py cobblegengalore`):**
   - `tex=100% ok=True blk=7/7 itm=7/7 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`
5. **Build & check (`cargo-horizon-mod build` + `check`):**
   - `Nightly compatibility: portable.` (500 API items)
   - Native library built: `libcobblegengalore.so`
   - Upstream jar SHA-512 verified in `~/.local/share/horizon/jars/`

## Headless Live Verification (`tests/headless_spec.json`)
Pending `@verifier` `wave_verify.py` + `visual_block_check.py`. Expanded spec tests:
- `/give @p cobblegengalore:block_gen_stone 1` + `block_gen_netherite 1` inventory assertions
- `/cobblegen info` (`7 tiers`), `/cobblegen recipes` (`stone(1x,consume)`), `/cobblegen tickrate -1` (`Invalid tickRate`), `/cobblegen tickrate 5` (`5 ticks`)
- `(2, 105, 0)` `block_gen_stone` with `andesite` below, `water` north, `lava` south -> asserts `andesite`
- Swap `(2, 104, 0)` to `minecraft:granite` -> asserts live `neighbor_changed` switches recipe to `granite`
- `(18, 105, 0)` `block_gen_diamond` with `water` east, `lava` west -> asserts E/W axis and `32x`
- `(34, 105, 0)` `block_gen_stone` with `stone` below -> asserts `water` at `(34, 105, -1)` consumed into `air`
- Showcase row of all 7 tiers at `(0..6, 105, 12)` (`block_gen_stone`..`block_gen_netherite`)
- Forbidden log pattern checks (`failed to load mod`, `panicked at`, `unknown block`, `unknown item`)

## Known Gaps
- `BlockGenBlockEntityRenderer` (live miniature generated block/item inside glass) not ported; clean-room procedural `cube_bottom_top` textures shadow `[[jar]]` upstream assets/models.
- JEI recipe category compat (`compat/jei/*`) has no Horizon API equivalent.
- `Config.tickRate` TOML config file persistence not wired (live configurable via `/cobblegen tickrate <ticks>`).
- Crafting recipes use vanilla `minecraft:*` ingredients rather than `#c:ingots/*` / `#c:gems/*` tags so they work without an external tag mod.
- Upstream ARR `ja_jp.json` / `pt_br.json` lang files are not copied into `mod/assets/` (available only via `[[jar]]` layer).
