# Testing: Sussy Sniffers (`sussysniffers`)

## Build & Check Summary

Ran `bash /home/dawn/Documents/Claude/atm10a-horizon-ports/ports/sussysniffers/check.sh`:

- **Logic unit tests (`tests/logic/`):** 7 passed, 0 failed, 0 warnings
  - `valid_mod_id_and_fake_player_uuid_match_upstream` (exact Java `nameUUIDFromBytes("sussy_sniffer")` = `34e66ce1-9047-3af1-ae70-b2a448eae53c`)
  - `all_nine_variants_have_exact_upstream_sizes_and_textures`
  - `variant_selection_follows_exact_upstream_priority` (bedrock -> `#c:is_lush` 50% azalea -> cherry_grove -> deep_dark -> `#minecraft:is_nether` -> `#minecraft:is_end` -> 5% purple -> 50% dark -> default)
  - `sniffer_data_tag_roundtrip_and_saddleable_rules`
  - `interaction_decision_engine_matches_mixin_sniffer` (taming survival/creative, non-owner rejection, baby saddle rejection, equip saddle, shear unsaddle, mount)
  - `suspicious_blocks_and_riding_math_match_upstream` (turns-into mapping, 1/3 tame roll, `canDigWhenVehicle`, `getRiddenInput`, `getRiddenSpeed`, `tickRidden`, `getScale`, `getHeadBlock`, command formatting)
  - `deterministic_rolls_stay_in_range`
- **FakeHost SDK tests (`mod/`):** 6 passed, 0 failed, 0 warnings
  - `registers_cleanly_on_fake_host_and_opts_into_entity_tick`
  - `registers_sussysniffers_commands_on_fake_host`
  - `run_mod_command_answers_info_and_variant` (dispatches `/sussysniffers info`, `/sussysniffers variant sculk`, and passes through unrelated commands)
  - `command_info_and_variant_work_cleanly`
  - `variant_selection_fallback_without_level_is_valid`
  - `rules_constants_align_with_game_helpers`
- **Content build (`tools/build_content.py`):** Wrote 2 clean-room tag files (`data/minecraft/tags/block/sniffer_diggable_block.json`, `data/sussysniffers/tags/item/sniffer_tame.json`); **0 upstream ARR assets copied**.
- **Pack & check (`cargo-horizon-mod build` + `check`):**
  - Output: `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/sussysniffers.hmod` (28,374 bytes)
  - SHA-256: `711d0586903a3cedc2278a2adcc4f0db835b418bbaf27c661d3c7851b15bf72e`
  - Nightly compatibility: **portable**

## Headless Live Verification Spec

`tests/headless_spec.json` is ready for the orchestrator's wave-level `native-build` and headless runner:
1. Runs `sussysniffers info` and asserts `"sussysniffers: 9 variants"`.
2. Runs `sussysniffers variant sculk` and asserts `"variant=sussysniffers:sculk scale=1.10"`.
3. Places `minecraft:suspicious_sand` at `0 64 0` and summons `minecraft:sniffer` at `0 65 0`.
4. Runs `sussysniffers info` and asserts `"tracked="`.
5. Checks forbidden log patterns (`failed to load mod.*sussysniffers`, `panicked at.*sussysniffers`).

## Known Horizon 0342a42 API Gaps

1. **Sniffer base texture swap & saddle overlay layer:** Horizon 0342a42's `register_entity_layers` and `render_living_pre` cannot swap the vanilla `SnifferRenderer` texture (`getTextureLocation`) or render a UV-mapped overlay onto the vanilla `SnifferModel`.
2. **ARR jar Modrinth lookup:** `sussysniffers-1.21.1-0.1.3.jar` (`sha512: a57445288a19f585...`) is not indexed on Modrinth by SHA-512, so declaring `[[jar]]` fails `cargo-horizon-mod check`. Zero upstream assets are copied into `mod/assets/` or `.hmod`.
3. **Sniffer dig-finish hook & brain memory:** Horizon does not expose `Sniffer.DATA_DROP_SEED_AT_TICK` or `MemoryModuleType.SNIFFER_SNIFFING_TARGET` on `MobRef`, and `MobEvent::GiftLoot` for `minecraft:gameplay/sniffer_digging` is not cancellable. Excavation checks `pose == "digging"` over `head_block.below()` and unpacks the `BrushableBlockEntity` loot table before replacing the block.
4. **Mounted WASD steering input:** `PlayerRef` does not expose server-side `xxa`/`zza` movement input in 0342a42. Mounting, AI pause, and yaw/pitch sync work; directional riding steering awaits a host input hook.
