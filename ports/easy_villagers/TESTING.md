# Testing — Easy Villagers (`easy_villagers`)

- **Mode:** `native` | **Asset policy:** `ARR_USE_JAR`
- **Status:** `check_passed` (awaiting wave-level `horizon-launcher native-build` + headless run)
- **Artifact:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/easy_villagers.hmod` (46,872 bytes, SHA-256 `1f5131ce763e8a9c184fec82a2b832ed9822c4a6a5e76fc1e8553080cec4f7f4`)
- **External Jar Layer:** `[[jar]]` client-only passive layer (`take = ["assets/easy_villagers"]`, SHA-512 `8d74ed2130cc...` verified). Zero upstream ARR textures, models, sounds, or lang files copied into `mod/` or `.hmod`.

## Automated Checks Run (`bash check.sh`)

1. **Pure-Rust Logic Tests (`tests/logic`):** **14/14 passed** (0 warnings)
   - `mod_id_and_block_kinds`: validates all 8 block IDs, item ID, craftability flags
   - `config_defaults_and_clamping`: exact `ServerConfig` defaults (`1200t` breed, `6000t` convert, `1/10` farm speed, `4800t` golem spawn, `2x` incubator, phase thresholds, min/max clamps)
   - `villager_compact_encoding_roundtrip`: full encode/decode roundtrip with profession, biome type, level, XP, age, cured count, trade seed, custom name
   - `food_points_and_consumption`: vanilla `Villager.FOOD_POINTS` (`bread=4`, `carrot/potato/beetroot=1`) and atomic consumption
   - `breeder_produces_baby_after_1200_ticks` & `breeder_rejects_baby_parents`
   - `converter_waits_for_cure_then_converts_and_increments_cured_count`
   - `farmer_grows_and_harvests_crop`
   - `iron_farm_phases_and_loot_bounds` (`3..=5` iron ingots, `0..=2` poppies)
   - `incubator_matures_baby_at_configured_speed`
   - `trader_workstation_cycling_and_auto_trader` (workstation->profession, cycling before XP, locking after XP)
   - `cured_discount_reduces_trade_cost_with_floor_of_one`
   - `inventory_viewer_counts_slots`
   - `crop_ids_and_catalysts`

2. **FakeHost SDK Tests (`mod`):** **4/4 passed** (0 warnings)
   - `registers_all_block_entities_and_item_part_cleanly`: registers all 8 block entity types with `r.block_entity_part` only + `VillagerItemPart` on `easy_villagers:villager`
   - `chamber_nbt_roundtrip_all_kinds`: NBT save/load roundtrip across all 8 chamber types
   - `catalyst_and_villager_interaction_flow`: full breeder interaction + 1200-tick production cycle
   - `command_info_and_config_run_on_fake_host`: `/easyvillagers info` and `/easyvillagers config`

3. **Content Build (`tools/build_content.py`):**
   - Clean-room Horizon 26.4.1 JSONs: 8 blocks (`sounds: "minecraft:iron_block"`), 1 item (`villager`, `max_stack_size: 1`), 1 creative tab, 7 recipes (MC 26.4.1 string format), 7 block loot tables, 2 tags (`easy_villagers:invalid_farmer_crop`, `minecraft:mineable/pickaxe`), 9 minimal `items/*.json` model pointers.

4. **Pack & Check (`cargo-horizon-mod build` / `check`):**
   - Native library compiled cleanly: `libeasy_villagers.so`
   - Manifest, SHA-512 `[[jar]]`, and compatibility checks passed (`Nightly compatibility: portable`)

## Headless Spec (`tests/headless_spec.json`)

Prepared for wave-level native build verification:
- Runs `/easyvillagers info` (asserts `blocks=8/8`)
- Runs `/easyvillagers config` (asserts `breed=1200t`)
- Gives `easy_villagers:villager` (asserts inventory count >= 1)
- Places `easy_villagers:breeder` (asserts block at `~ ~ ~`)
- Forbidden log patterns include `failed to load mod.*easy_villagers`, `panicked at.*easy_villagers`, and `Part is attached twice`
