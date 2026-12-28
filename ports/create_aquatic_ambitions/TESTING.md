# Testing — Create Aquatic Ambitions (`create_aquatic_ambitions`)

## Automated Verification (`bash check.sh`)

- **Stage 1/4 — Pure-Rust logic tests (`tests/logic`):** `12 passed; 0 failed` (0 warnings)
  - `mod_id_and_config_defaults_match_java`: exact `CAAConduitCageConfig` defaults & clamp bounds (range 32 [4..96], water 20s, potion 300s, fluid 60s, awakened limit 7200s / 144000 ticks, capacity 1000 mB)
  - `light_levels_and_power_state_match_java`: `idle` = 8, `awakened` = 15
  - `all_24_conduit_effects_present_and_well_formed`: verifies all 24 `conduit_effect/*.json` definitions & fluid bindings
  - `conversion_rates_and_fluid_feeding`: water (0.4 ticks/mB), lava/milk (1.2 ticks/mB), potion (6.0 ticks/mB), amplifier non-downgrade
  - `tick_decay_cap_and_amplifier_reset`: cap clamp, `insertion_forbidden` toggle, tick decay, transition to idle, amplifier reset
  - `tick_emits_clear_and_fire_actions`: milk (`ClearEffects`) & lava (`SetOnFire`)
  - `entity_selection_modes_match_java_instanceof`: all 5 modes against player, friendly mob, monster, non-monster enemy, other living; cycle wrap & parse
  - `entity_type_classification`: vanilla entity type id classification
  - `range_refresh_and_duration_formatting`: Euclidean `< range`, refresh threshold `< 210` ticks, `∞` / `HH:MM:SS` / `MM:SS` formatting
  - `bucket_mapping`: water/lava/milk buckets -> fluid + empty bucket
  - `all_47_channeling_recipes_and_rolls`: all 47 vanilla/CAA channeling recipes & probabilistic roll evaluation
  - `all_20_silkless_coral_drops`: all 20 vanilla coral/coral fan/dead coral/dead coral fan self-drop rules
- **Stage 2/4 — Horizon `FakeHost` SDK tests (`mod`):** `5 passed; 0 failed` (0 warnings)
  - `registers_cleanly_on_fake_host`: `Hooks::register` runs cleanly with `testing::with_mods`
  - `commands_status_effects_recipes_and_channel`: typed `CommandInvocation` handling for `/caa status`, `/caa effects`, `/caa channel`
  - `command_feed_and_mode_update_conduit_state`: `/caa feed`, `/caa mode`, `/caa status <pos>`
  - `nbt_roundtrip_preserves_effects_amplifier_and_mode`: NBT serialization/deserialization parity (`awakenedTimeRemaining`, `ConduitEffects`, `ConduitEffectAmplifiers`, `EntitySelectionMode`)
  - `bad_feed_or_mode_commands_return_clean_errors`: error handling for unknown fluids, modes, and channeling inputs
- **Stage 3/4 — Content generation (`tools/build_content.py`):**
  - `assets`: 39 copied, 7 skipped (3 unreferenced orphan models + 4 Create ponder `.nbt` files), 7 Horizon 26.4.1 item model definitions generated
  - `data`: 56 recipes (47 channeling + 9 vanilla/CAA crafting), 39 skipped (30 `upgrade_aquatic` compat + 9 Create-dependent), 3 block loot tables converted to 26.4.1 format, 24 conduit effect definitions, 32 tags, 12 recipe advancements skipped
  - Verified zero remaining `neoforge:conditions` or `block_state_property` references in `mod/data/`
- **Stage 4/4 — Pack & check `.hmod`:**
  - `create_aquatic_ambitions 0.1.0-alpha.1` (`native-mod`, format `native-1/0342a42bd8279d6d5ba4b06ef6f3271b797f5667/4b21053b491513f3991272cca1898e39889de06c`, for `26.4.1`)
  - Output: `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/create_aquatic_ambitions.hmod` (98,940 bytes, SHA-256 `dea79c6e221a3d868b80a4967a9773c093d3722d24b7da634c2ac861ee5352c6`, Nightly compatibility: portable)

## Headless Live Spec (`tests/headless_spec.json`)

Prepared (not run via `native-build` per orchestrator wave rule). Verifies:
- `/caa status` reports `24 conduit effects`
- `/caa channel minecraft:ender_eye` reports `heart_of_the_sea`
- `/give @p create_aquatic_ambitions:prismarine_alloy 4`
- `/setblock 0 80 0 create_aquatic_ambitions:mechanical_conduit`
- `/caa feed 0 80 0 minecraft:water 1000` reports `Fed 1000mB 'minecraft:water'`
- `/caa mode 0 80 0 monsters` reports `Monsters`
- `/setblock 1 80 0 create_aquatic_ambitions:prismarine_alloy_block`
- Zero load/panic/unknown-block/unknown-item log errors.

## Known Gaps

See `STATUS.json["gaps"]` for exact list (Create fan processing, fluid pipes, Flywheel/Ponder visuals, Create-dependent recipes, and optional `upgrade_aquatic`/JEI/KubeJS compat).
