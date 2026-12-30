# Testing: Hellish Trials (`hellish_trials`)

- **Mode:** `native`
- **Asset policy:** `ARR_USE_JAR`
- **Upstream jar:** `HellishTrials-neoforge-1.0.5.jar` (MC 1.21.1, DataVersion 3955, SHA-512 `1a8034fab1a8e8240fcf69eed2d65428ea2a20bb4da51cba9104a8bc267cb70de3472014b1c74a351755fd9f8ce8c70c51629387f5c587ad38344855aee1529e`)
- **Jar layer:** `[[jar]]` with `take = ["data/hellish_trials"]` (47 structures, 9 loot tables, 9 worldgen files, 1 biome tag; 0 assets; 0 bytes copied into `.hmod`)
- **Upstream code:** Audited all 3 classes via `javap -c -p`: `HellishTrialsMain.init()` is empty, `HellishTrialsNeoForge` calls `init()`, `PlatformMethods.getCurrentTarget()` returns `"neoforge"`. `hellish_trials.mixins.json` has zero mixins. 100% of upstream behavior lives in its 66 data files.

## Deep Audit Fixes Applied

1. **Runtime in-memory block entity NBT bridge (`mod/src/nbt_compat.rs`):** Bridges all 3 previously unbridged `.nbt` schema gaps in memory (leaving vanilla spawners/vaults untouched, idempotent):
   - Renames 1.21.1 `minecraft:generic.*` attributes to 26.4.1 unprefixed IDs (`max_health`, `attack_damage`, `knockback_resistance`, `movement_speed`, `follow_range`, `scale`, etc.).
   - Migrates `HandItems`/`ArmorItems` -> `equipment`, `HandDropChances`/`ArmorDropChances` -> `drop_chances`, and flattens `minecraft:enchantments.levels` -> `minecraft:enchantments`.
   - Converts `minecraft:fire_resistant: {}` -> `minecraft:damage_resistant: {"types": "#minecraft:is_fire"}` and JSON-string `minecraft:custom_name` -> 26.4.1 text component compound.
   - Repairs vault `config.key_item` from canonical `rules::VAULT_PROFILES` if 1.21.1 components were stripped during template load.
2. **Runtime hooks (`mod/src/lib.rs`, `mod/src/game.rs`):**
   - `chunk_load` (Nether chunks) + bounded `server_tick` drain (`CHUNKS_PER_TICK=8`, `POSITIONS_PER_TICK=16`) via `level.block_entities(...)` + `be.replace_data(...)`.
   - `right_click_block` (server side) upgrades `hellish_trials` vaults before vanilla key check.
   - `vault_change_state` & `vault_loot` track telemetry and ensure vault NBT is upgraded.
   - `finalize_spawn` (`SpawnReason::TrialSpawner` + `SpawnSource::Block(pos)`) applies legacy `minecraft:generic.*` attributes immediately via `edits.set_attribute_base` and queues spawner NBT rewrite.
   - `/hellish_trials scan` (9 commands total) scans a 3×3 chunk box around the execution position and upgrades any `hellish_trials` trial spawners/vaults in place.
3. **Loot table normalizer bugfixes (`mod/src/loot_compat.rs`):**
   - Adds `"type": "minecraft:uniform"` to untyped `{"min": X, "max": Y}` providers (fixing 4 entries in `pots/nether_trial/nether_trial_pots.json`).
   - Unwraps single-element JSON arrays in `set_name.name` to objects and sets explicit `"target": "custom_name"`.
4. **Expanded domain metadata (`mod/src/rules.rs`):**
   - `UNREFERENCED_TEMPLATES` (`corridor_2_trap`, `corridor_center_0`, `corridor_center_1`; 44 pooled + 3 unreferenced = 47 total).
   - `total_mobs_added_per_player`, `simultaneous_mobs_added_per_player`, `has_visual_fire`, `death_loot_empty`, and `entity_size` across all 8 spawner profiles.
   - `legacy_attribute_to_modern()` and `vault_profile_for_loot_table()`.
   - `SCHEMA_GAPS` (`bridged=5/5`).

## Verification Results

1. **Pure-Rust logic tests (`tests/logic`):** **9/9 passed**
2. **Mod unit tests (`mod`):** **7/7 passed**
3. **FakeHost SDK tests (`tests/sdk`):** **3/3 passed** (19/19 total)
4. **Texture & ARR audit (`python3 scaffold/texture_audit.py hellish_trials`):** `tex=100% ok=True blk=0/0 itm=0/0 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0` (`applicable: false`, 0 declared blocks)
5. **`.hmod` pack & check:** `dist/hellish_trials.hmod` (`34,629` bytes, SHA-256 `7fd72ac182679f6b3aaab61baf31f54b24a2b7a9cf57860d46ae62bb20b475f8`, `portable`, `jar hellish_trials 1.0.5 (1a8034fab1a8): verified`, 0 `assets/` or `data/` files). No Rust changes since this build.
6. **Live `wave_verify.py` findings (prior run on `native-0342a42-aec8a3e07679`, 0 `log_errors`):**
   - Worldgen data loaded in `342.43ms` with 0 warnings/errors/skipped data files (`processor_list/nether_trial_main.json` + all 9 worldgen JSONs + 1 biome tag + 9 loot tables + 47 NBTs).
   - `loot_seen=9 loot_upgraded=9`.
   - All 3 `place template` commands succeeded with exact block states (`vault[ominous=false]` at `[0,120,0]`, `vault[ominous=true]` at `[2,120,0]`, `trial_spawner[ominous=false]` at `[9,121,1]`).
   - **Live NBT upgrade proved:** `hellish_trials scan` returned `scanned=6 spawners_upgraded=1 vaults_upgraded=0 total_spawner_upg=1 total_vault_upg=0`. Horizon `0342a42` already auto-upgrades `vault` `config.key_item` (`{"minecraft:custom_name": {color: "red", text: "Nether Trial Key", bold: 1b, italic: 0b}, "minecraft:damage_resistant": {types: "#minecraft:is_fire"}}`), so `nbt_compat.rs` correctly left both vaults untouched while upgrading `trial_spawner` in place!
   - All 3 `loot give` commands succeeded: `nether_trial_pots` (`Dropped 3 items`), `spawners/nether_trial/nether_trial_normal` (`Dropped 4 items`), `chests/nether_trial/nether_trial_vault_ominous` (`Dropped 5 items`, triggering `[Diamonds!]` and `[Cover Me with Diamonds]`).
7. **Updated `tests/headless_spec.json` (41 steps, ready for re-run):**
   - Asserts `spawners_upgraded=1 vaults_upgraded=0`, second-pass idempotency (`spawners_upgraded=0 vaults_upgraded=0 total_spawner_upg=1 total_vault_upg=0`), normal vault `minecraft:damage_resistant`, ominous vault `color: "aqua"`, spawner `minecraft:max_health`, `Dropped` after all 3 `loot give` commands, and final `spawner_upg=1 vault_upg=0`.

## Remaining Gaps

- 3 templates in the upstream jar (`nether_trial_corridor_2_trap`, `nether_trial_corridor_center_0`, `nether_trial_corridor_center_1`) are unreferenced by any template pool upstream.
- Live Nether jigsaw generation (`/locate` / `/place structure`) was not tested under `--test-terrain`, though worldgen data loaded with 0 warnings/errors.
