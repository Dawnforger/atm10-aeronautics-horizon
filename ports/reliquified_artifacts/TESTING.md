# Testing — reliquified_artifacts

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules & 48-relic catalog tests (`tests/logic`) | Unit | PASS (9/9, 0 warnings) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (6/6, 0 warnings) |
| 3 | Clean-room content build (`tools/build_content.py`) | Content | PASS (0 upstream ARR files copied; 26.4.1 recipe/item/tags/procedural PNG) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS (`reliquified_artifacts.hmod`, 32,125 B, portable native-1/0342a42) |
| 5 | Headless `horizon-client --headless --control` smoke | Live | pending (awaiting wave `native-build`; spec updated in `tests/headless_spec.json`) |

## What is Tested

### Pure-Rust Logic (`tests/logic/src/lib.rs`)
- `mod_and_tag_ids_valid`: validates mod, item, and tag identifiers.
- `catalog_contains_exact_48_unique_relics`: asserts all 48 unique relics, `artifacts:*` item IDs, non-empty abilities, `is_mimificable`, and lookup by bare/full ID.
- `catalog_category_counts_match_jar`: verifies exact counts (`held:3, bracelet:2, charm:8, feet:9, hands:8, hat:9, necklace:9`).
- `stat_scaling_and_rank_unlocks_work`: verifies midpoint scaling, level interpolation, clamping, inverted initial ranges, and R1/R3/R5 rank milestones.
- `mimic_stats_follow_power_1_7_formula`: verifies `count == 0 -> None`, `count^1.7` HP/ATK bonuses, spark RGB `(200..250, 50..100, 200..250)`, and pitch `0.75 + rand`.
- `knockback_helper_matches_upstream_math`: verifies strength `<= 0`, zero/tiny direction vectors, and normalized velocity subtraction.
- `deterministic_rng_and_loot_picker`: verifies deterministic xorshift64 mimic loot rolls.
- `ability_progress_levels_and_caps`: verifies XP progression and max-level capping.
- `combat_and_effect_formulas`: verifies Vampiric Glove, Thorn Pendant, Crystal Heart, Kitty Slippers, Antidote Vessel, Golem Guard, Everlasting Food cooldown, and Running Shoes acceleration.

### Horizon SDK (`mod/src/lib.rs`)
- `registers_cleanly_on_fake_host`: registers `MimiDustPart` and `minecraft:dust` particle key inside `testing::with_mods`.
- `commands_list_uses_valid_horizon_argument_kinds`: checks public/op command definitions and permission levels (`<relic:id>`, `[level:integer]`, `<count:integer>`, op-2 `dust`).
- `info_catalog_category_relic_and_mimic_commands_work`: exercises `info`, `catalog`, `category`, `relic`, `mimic`, `mimic 0`, and non-matching command passthrough.
- `dust_command_handles_console_source_honestly`: verifies clear message for non-player sender.
- `format_unknown_category_and_relic_return_helpful_errors`: verifies invalid-input handling.
- `mimi_dust_info_reports_fallback_when_artifacts_absent`: verifies honest fallback reporting (`fallback:minecraft:evoker`) vs loaded (`artifacts:mimic=loaded`).
