# Testing: Sussy Sniffers (`sussysniffers`)

## Deep Audit Fixes Applied

Disassembled all 9 upstream classes (`cy.jdkdigital.sussysniffers.*`) with `javap -c -p -constants` and audited against Horizon `0342a42` SDK surface:

1. **Fixed hitbox double-scaling bug (`mod/src/lib.rs`, `mod/src/game.rs`, `mod/src/rules.rs`):** `apply_variant_scale_modifier` installs a permanent `minecraft:scale` (`AddMultipliedBase` = `size - 1.0`) modifier, and Horizon's `Entity.refreshDimensions` already scales `event.size` by `minecraft:scale`. Added `has_variant_scale_modifier` guard in `entity_size` so dimensions are never multiplied by `size²`.
2. **Added `entity_leave_level` cleanup (`mod/src/lib.rs`):** Removes leaving sniffers from `ModState.sniffers` and `ModState.last_dug_tick` on chunk unload, `/kill`, or despawn (ignores non-sniffer entities).
3. **Fixed recycled-ID dig cooldown & pitch (`mod/src/lib.rs`, `mod/src/rules.rs`):** Added `should_check_dig_tick` resetting cooldown if `tick_count < prev`, and passed real entity `pitch` into `rules::dig_target_block`.
4. **Hardened suspicious block excavation (`mod/src/game.rs`):** Added `extract_brushable_item` (`item` + legacy `Item`, non-empty/non-air guard) and `LevelRef::brush_block` fallback when `BlockEntityRef::unpack_loot_table` (designed for `RandomizableContainer`) does not populate a `BrushableBlockEntity` item. Returns early if stroke 10 already popped and replaced the block.
5. **Exact Java `f2d; ldc2_w 0.05d` purple check & case-insensitive variant parse (`mod/src/rules.rs`):** Widened `purple_roll` to `f64` before comparing `< 0.05_f64` and lowercased `SnifferVariant::parse`.
6. **Mixed all 3 coordinates + entity id in `entity_join_level` seed (`mod/src/lib.rs`):** Matches `finalize_spawn` seed mixing.
7. **Reused `rules::SHEARS_MAX_DAMAGE` (`238`) in `game.rs`.**
8. **Synced `tools/build_content.py` docstring with actual `mod/horizon-mod.toml` `[[jar]]` entry.**

## Build & Check Summary

Ran `bash /home/dawn/Documents/Claude/atm10a-horizon-ports/ports/sussysniffers/check.sh` and `python3 scaffold/texture_audit.py sussysniffers`:

- **Logic unit tests (`tests/logic/`):** 13 passed, 0 failed, 0 warnings
  - `valid_mod_id_and_fake_player_uuid_match_upstream` (verified Java v3 MD5 UUID `34e66ce1-9047-3af1-ae70-b2a448eae53c`)
  - `all_nine_variants_have_exact_upstream_sizes_and_textures`
  - `variant_selection_follows_exact_upstream_priority`
  - `sniffer_data_tag_roundtrip_and_saddleable_rules`
  - `interaction_decision_engine_matches_mixin_sniffer`
  - `suspicious_blocks_and_riding_math_match_upstream`
  - `deterministic_rolls_stay_in_range`
  - `variant_parse_is_case_insensitive_and_purple_uses_f64_boundary`
  - `dig_cooldown_handles_recycled_entity_ids`
  - `scale_modifier_guard_prevents_double_scaling`
  - `head_and_dig_target_cover_all_cardinal_facings`
  - `malformed_tags_and_interaction_edge_cases`
  - `clean_room_data_tags_match_rules_constants`
- **FakeHost SDK tests (`mod/`):** 9 passed, 0 failed, 0 warnings
  - `registers_cleanly_on_fake_host_and_opts_into_entity_tick`
  - `registers_sussysniffers_commands_on_fake_host`
  - `command_info_and_variant_work_cleanly`
  - `run_mod_command_answers_info_variant_and_errors_with_feedback` (asserts exact feedback text for `info`, all 9 `variant` values, unknown variant error, unrelated command, and unknown subcommand)
  - `entity_leave_level_cleans_only_sniffers`
  - `entity_leave_level_is_subscribed_via_dispatch`
  - `non_sniffer_events_are_ignored_safely` (dispatches `entity_size`, server & client `entity_interact`, `entity_tick_pre`, `living_drops`)
  - `variant_selection_fallback_without_level_is_valid`
  - `rules_constants_align_with_game_helpers`
- **Content build (`tools/build_content.py`):** 2 clean-room tag files (`data/minecraft/tags/block/sniffer_diggable_block.json`, `data/sussysniffers/tags/item/sniffer_tame.json`); **0 upstream ARR assets copied**.
- **Texture audit (`scaffold/texture_audit.py sussysniffers`):** `tex=100% ok=True blk=0/0 itm=0/0 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0` (`jar_errors=[]`, `mod_asset_file_count=0`, `visual: n/a` — 0 declared blocks).
- **Pack (`cargo-horizon-mod horizon-mod build`):**
  - Output: `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/sussysniffers.hmod` (32,163 bytes, 9 files, 0 ARR assets)
  - SHA-256: `68930d34432940228cb233a7f826cb1e7347f2cc16839e1c9dac3decb9cf7c32`
  - Nightly compatibility: **portable**
  - `features = ["testing"]` in `[dev-dependencies]` only (`mod/Cargo.toml`).
- **`cargo-horizon-mod horizon-mod check`:** Exits 1 with `error: jar sussysniffers 1.21.1-0.1.3 (a57445288a19): not found by SHA-512` because the CurseForge jar is absent from Modrinth's SHA-512 index. `[[jar]]` is kept in `mod/horizon-mod.toml` with the exact verified SHA-512 per `ARR_USE_JAR`.

## Headless Live Verification Spec (`tests/headless_spec.json`)

Upgraded from prior failing `setblock 0 64 0` / weak `tracked=` check to open-air `y=100` (with stone support at `y=99` for falling suspicious blocks):
1. Runs `sussysniffers info` and asserts full tag & variant header.
2. Runs `sussysniffers variant` for `sculk` (`1.10`), `nether` (`0.60`), `default` (`minecraft:textures/entity/sniffer/sniffer.png`), and `bogus` (`unknown variant 'bogus'`).
3. Places `minecraft:suspicious_sand` (`0 100 0` over stone) and `minecraft:suspicious_gravel` (`2 100 0` over stone) with `assert_block`.
4. Places `minecraft:bedrock` at `0 100 2` with `assert_block`, summons `minecraft:sniffer` at `0 101 2`, queries `data get entity ... Tags` asserting `sussysniffers:variant:bedrock`, and runs `sussysniffers info` asserting `tracked=1` (fresh world starts at `tracked=0`).
5. Checks forbidden log patterns (`failed to load mod.*sussysniffers`, `panicked at.*sussysniffers`).

Status: `headless: "pending"` awaiting `@verifier` `wave_verify.py` run.

## Known Horizon 0342a42 API Gaps

1. **Sniffer base texture swap & saddle overlay layer:** Horizon 0342a42 cannot swap the vanilla `SnifferRenderer` texture (`getTextureLocation`) or draw a UV-mapped overlay onto the non-humanoid `SnifferModel` (`PosedParts` is humanoid-only).
2. **ARR jar Modrinth lookup:** `sussysniffers-1.21.1-0.1.3.jar` (`sha512: a57445288a19f585...`) is CurseForge-only and absent from Modrinth's SHA-512 index, causing `cargo-horizon-mod check` to fail when `[[jar]]` is declared. Zero upstream assets are copied into `mod/assets/` or `.hmod`.
3. **Sniffer dig-finish hook & brain memory:** Horizon does not expose `Sniffer.DATA_DROP_SEED_AT_TICK` or `MemoryModuleType.SNIFFER_SNIFFING_TARGET` on `MobRef`, and sniffer gift loot is not cancellable. Excavation checks `pose == "digging"` over `head_block.below()` with `brush_block` fallback.
4. **Mounted WASD steering input:** `PlayerRef` does not expose server-side `xxa`/`zza` movement input in 0342a42. Mounting, AI pause, and yaw/pitch sync work; directional riding steering awaits a host input hook.
5. **Minor interaction parity gaps:** Mods cannot fire `EventHooks.onAnimalTame` when taming succeeds; shears durability uses vanilla `238` without Unbreaking/break-sound handling or `ItemAbilities.SHEARS_REMOVE_ARMOR`; `entity_interact` runs before vanilla `mobInteract`, so right-clicking an owned saddled sniffer with `torchflower_seeds` mounts instead of feeding.
