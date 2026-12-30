# Testing — MmmMmmMmmMmm (`dummmmmmy`)

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (14/14, 0 warnings) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (10/10, 0 warnings) |
| 3 | Clean-room content build (`tools/build_content.py`) | Content | PASS (`ARR_USE_JAR`, zero upstream assets copied) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS (`dummmmmmy.hmod`, 54,795 bytes, SHA-256 `8e3f068a35d820570a8736ce5caf1d79d5b133e5aadacf817b2b0f84890eff89`, `libdummmmmmy.so` built, Nightly compatibility: portable) |
| 5 | Headless `horizon-client --headless --control` smoke | Live | pending orchestrator wave-level `native-build` (`tests/headless_spec.json` updated with real `/dummmmmmy` command & item probes) |

## Verification Details

### 1. Pure-Rust Logic Tests (`tests/logic/src/lib.rs`)
- `identifiers_and_prefix_stripping`
- `mob_type_classification_and_traits` (Undead, Aquatic, Arthropod, NetherMob, Scarecrow, Decoy, Undefined)
- `item_classification_and_slot_bands` (armor, elytra, banner, shield, shears, axe, Wither, Poison/Regen, `clicked_slot` height bands)
- `yaw_snapping_and_custom_hp_parsing` (22.5° snap, `wrap_degrees`, `1..=9999` HP)
- `damage_type_colors_match_client_configs` (all 16 upstream `ClientConfigs` RGB entries including `attributeslib:bleeding`)
- `crit_packing_and_number_formatting` (`CritMode` bit packing, decimals, hearts, heals, DPS/HPS strings)
- `target_power_xp_and_recipients` (1..=15 target block power, XP rounding, damage/healing recipient modes)
- `config_updates_and_validation` (all `/dummmmmmy config` keys, bounds checks, summary output)
- `dummy_combat_dps_boss_recharge_and_shield_lifecycle` (infinite HP, dynamic DPS, 160-tick boss recharge, 100-tick shield disable)
- `scarecrow_filter_and_geometry_helpers` (whitelist/blacklist/toggle, radius check, face offset)
- `healing_and_combat_idle_timeout` (healing numbers, static readout on combat idle end)

### 2. Horizon SDK `FakeHost` Tests (`mod/src/lib.rs`)
- `registers_commands_on_fake_host` (all 8 `/dummmmmmy` usages)
- `damage_and_tick_world_flow_updates_dummy_state` (crit capture -> `living_damage_post` -> `tick_world` flush; uses synthetic dimension `"test:arena"` because `FakeHost` leaves `BackendMut::level_send_particles` unimplemented)
- `invulnerability_and_knockback_hooks_match_upstream` (`drown`/`in_wall` invulnerability, knockback cancel, non-dummy unaffected)
- `shield_block_disables_on_axe_attacker_and_blocks_during_cooldown` (100-tick cooldown & block suppression)
- `scarecrow_spawn_check_blocks_nearby_animals`
- `living_death_cancels_and_recharges_boss_dummy`
- `void_and_wither_damage_queue_dismantle_and_clear_invuln_ticks` (void no-drop, Wither with-drop, `post_attack_invulnerability_ticks == 0`)

### 3. Fixes Applied During Port
- Removed duplicate `namespaces = ["dummmmmmy"]` from `mod/horizon-mod.toml` (`id = "dummmmmmy"` already owns its namespace in Horizon 0342a42).
- Fixed Horizon 0342a42 SDK API mismatches in `game.rs` and `lib.rs` (`Tag::Float(u32)` bits, `JavaString::from(&str)`, `Identifier::parse`, `ItemStack::new` -> `Option`, `set_components(Compound)`, `Registrar::particle_key`/`effect_key`, `Command::new` without `.description()`, `CommandSource::Player`, `PlayerRef::uuid()`, `EntityRef::id()`, `UsePhase::ItemAfterBlock`, `BlockHit::face` `[i32; 3]`, `eprintln!` instead of unlinked `log`).
- Fixed `living_shield_block` bug (was checking `is_axe_item(event.source.damage_type)` instead of attacker main-hand item).
- Fixed `living_heal` so non-dummy healing numbers fire when `healing_mode != none`.
- Added `COLOR_BLEED` (`0x810A0A`) from `ClientConfigs` bytecode, Wither boss dismantle-with-drops tracking, and `mob_effect_applicable` denying Poison & Regeneration on Undead dummies.
- Verified `.hmod` contains only `dummmmmmy` + `minecraft/tags/entity_type/*` and zero upstream ARR assets.

### 4. Wave 4 Audit Additions
- `DummyItemPart::dispense_item`: dispenser spawns a dummy facing `Direction::toYRot`, consuming one item (upstream `SpawnDummyBehavior`).
- `item_durability_cancel`: attacking a dummy never wears the held tool when `disable_equipment_damage` (replaces Sword/ToolItemMixin).
- `living_incoming_damage`: freeze x5 on NetherMob dummies, zero post-attack invulnerability, mob-held axe tracking (resolved axe `ItemKey` cache).
- `living_shield_block`: shield held in main hand force-blocks, axe disables for 100 ticks, shield.block/break sounds queued to server tick.
- `client_pick`: middle-click on a dummy picks `dummmmmmy:target_dummy`.
- Target block power is debounced like upstream (`hasScheduledTick`), replaceable-block list extended (dead bush, seagrass, vine, glow lichen).
- `/dummmmmmy config mobs_whitelist|mobs_blacklist <csv>`; config command now `<key:word> <value:text>`.
- Added `assets/minecraft/atlases/blocks.json` for the item texture; mod lang no longer overrides upstream `message.*` strings (jar provides them).
- `tests/headless_spec.json`: open-air y=100, target block, config, spawn/info/reset/clear, HP bound rejection; forbids `recipes: invalid ingredient`, `invalid data file`.
- Declared blocks: 0 (1 item, 1 entity).
