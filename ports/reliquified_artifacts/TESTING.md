# Testing — reliquified_artifacts

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules & 48-relic bytecode-verified catalog tests (`tests/logic`) | Unit | PASS (11/11, 0 warnings) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (8/8, 0 warnings) |
| 3 | Clean-room content build (`tools/build_content.py`) | Content | PASS (0 upstream ARR files copied; 26.4.1 recipe/item/tags/procedural PNG/atlas) |
| 4 | Texture audit (`scaffold/texture_audit.py reliquified_artifacts`) | Assets | PASS (100%, `ok=True`, `blk=0/0`, `itm=1/1`, `mtex=0`, `arr=0`) |
| 5 | `cargo-horizon-mod build` + `check` | Package | PASS (`dist/reliquified_artifacts.hmod`, 36,664 B, 18 entries, SHA-256 `6529505d8e0a098a7d11d97446b3aae3fe3b72828a9cd59457e15c27ef65af91`, portable native-1/0342a42) |
| 6 | Headless `horizon-client --headless --control` smoke | Live | pending (resubmitted to `@verifier` / `@verifier-static`; spec expanded in `tests/headless_spec.json` with 24 steps) |

## What Was Audited & Fixed
- **Bytecode audit of all 48 relics (209 stats, 144 rank modifiers) vs `reliquified_artifacts-1.21.1-1.0.9.jar`:**
  - Fixed all 6 real stat mismatches on `everlasting_beef` (`regeneration` target `4.9975 -> 10.0025`, `healing` target `9.99875 -> 5.0025`, `durability` init_min `3.0 -> 1.0`) and `eternal_steak` (`consume_speed` target `0.50025 -> 0.7505`, `durability` init_min `3.0 -> 1.0`, target `4.995 -> 10.00035`).
- **Mimi-Dust (`MimiDustPart::use_on`) real bug fixes:**
  - Replaced `living.hurt_and_break(slot, 1)` (ineffective on stackable non-damageable items) with transactional `ENTITY_ITEMS` `consume_held_item`.
  - Restricted chest matching to `minecraft:chest` (matching upstream `Blocks.CHEST`).
  - Added permanent `AddValue` attribute modifiers for both `minecraft:max_health` and `minecraft:attack_damage`, followed by `set_health(max_health)`.
  - Fixed fallback `CustomName` NBT to plain SNBT `"Awakened Mimic"`.
- **Mimic drops (`Hooks::living_drops`):** mirrors upstream `MimicHandler.onLivingDrops` by spawning `ItemDrop` world entities at mimic death position (even on non-player kills), using `server_started`-cached `ItemKey`s and `mimic_drop_count(n)` (min 1).
- **Tooltips (`ItemPart::tooltip` + `Hooks::item_tooltip`):** added `dark_purple` `tooltip.reliquified_artifacts.mimi_dust` on Mimi-Dust and `dark_gray` `| Modified by [Reliquified Artifacts]` suffix on wearable `artifacts:*` items (skipping `Held` items, matching upstream `TooltipHandler.onTooltip`).
- **Commands (`<relic:id>`):** now accepts both `CommandArgumentValue::Id` and `CommandArgumentValue::String`; `find_relic` strips normalized `minecraft:` prefix so bare IDs like `crystal_heart` resolve cleanly.
- **Atlas:** `tools/build_content.py` now generates `assets/minecraft/atlases/blocks.json` declaring `reliquified_artifacts:item/mimi_dust`.

## What is Tested

### Pure-Rust Logic (`tests/logic/src/lib.rs`, 11/11)
- `mod_and_tag_ids_valid`
- `catalog_contains_exact_48_unique_relics`
- `catalog_category_counts_match_jar`
- `stat_scaling_and_rank_unlocks_work` (includes `minecraft:crystal_heart` prefix normalization)
- `everlasting_beef_and_eternal_steak_match_upstream_bytecode`
- `chest_block_and_mimic_drop_count_match_upstream`
- `mimic_stats_follow_power_1_7_formula`
- `knockback_helper_matches_upstream_math`
- `deterministic_rng_and_loot_picker`
- `ability_progress_levels_and_caps`
- `combat_and_effect_formulas`

### Horizon SDK (`mod/src/lib.rs`, 8/8)
- `registers_cleanly_on_fake_host`
- `commands_list_uses_valid_horizon_argument_kinds`
- `info_catalog_category_relic_and_mimic_commands_work` (tests both `String` and `CommandArgumentValue::Id`, normalized `minecraft:crystal_heart`, and `everlasting_beef` level 10)
- `dust_command_handles_console_source_honestly`
- `format_unknown_category_and_relic_return_helpful_errors`
- `mimi_dust_info_reports_fallback_when_artifacts_absent`
- `tooltip_annotation_matches_wearable_relic_rule`
- `handle_mimic_drops_tracks_and_removes_mimic_entry`

### Headless Spec (`tests/headless_spec.json`, 24 steps)
- Covers `info`, `catalog`, `category hands`, `relic artifacts:crystal_heart 5`, bare `relic crystal_heart 5`, `relic artifacts:everlasting_beef 10`, `relic artifacts:eternal_steak 10`, `mimic 4`, `mimic 0`, `give @s reliquified_artifacts:mimi_dust 1`, `reliquified_artifacts dust`, and open-air `setblock 0 100 0 minecraft:chest` / `minecraft:air`.
- Forbids `failed to load mod.*reliquified_artifacts`, `panicked at.*reliquified_artifacts`, `recipes: invalid ingredient.*reliquified_artifacts`, and `mod reliquified_artifacts: invalid data file`.
