# Testing Notes: Jonn's Trophies (`trophymanager`)

- **Mode:** `native` | **Asset policy:** `ARR_USE_JAR`
- **Status:** `check_passed` (awaiting wave-level `horizon-launcher native-build` for live headless run)
- **Parity:** ~68% (full clean-room server/domain logic, block/BE/item parts, drop/looting math, redstone sounds, crafting serializer, commands; custom 3D renderers & TrophyScreen GUI & ARR external jar URL remain gaps)
- **Artifact:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/trophymanager.hmod` (42,306 bytes, SHA-256 `11ec2dc31c920d2cf46ade1d812e9001d5bf9d5cc85e1fd81d7ee2a0666ebb7b`, portable native)

## Verification Results (`check.sh`)

1. **Pure-Rust logic tests (`tests/logic/`):** 14/14 passed (0 warnings)
   - `config_defaults_match_upstream`, `config_set_field_validates_bounds`
   - `pose_cycle_and_parsing`, `entity_properties_overrides_match_datamap`
   - `player_and_item_trophy_creation`, `edit_clamping_and_permissions`
   - `equip_armor_and_hands`, `drop_chance_and_looting_math_match_upstream`
   - `player_kill_drop_rules`, `redstone_sounds_match_upstream`
   - `item_trophy_recipe_matching`, `creative_list_and_nbt_map_complete`
   - `rng_is_deterministic_and_bounded`, `classifiers_and_ids`
2. **Horizon SDK `FakeHost` tests (`mod/`):** 4/4 passed (0 warnings)
   - `registers_cleanly_on_fake_host`
   - `trophy_nbt_roundtrip_entity_and_item`
   - `command_registration_and_execution_on_fake_host`
   - `state_cache_and_rng_behave_correctly`
3. **Content build (`tools/build_content.py`):**
   - Wrote 6 clean-room Horizon 26.4.1 data files (`trophy.json` block def, `pickaxe.json`, `trophy_base.json` block/item tags, `blocks/trophy.json` loot table, `recipe/item_trophy.json`).
   - Wrote 2 clean-room vanilla fallback model definitions (`items/trophy.json`, multipart `blockstates/trophy.json` referencing only `minecraft:block/smooth_stone_slab`).
   - Zero upstream ARR textures, models, sounds, or lang files copied.
   - Zero foreign compat namespaces emitted (no `data/curios/`).
   - Verified `use-jar --take assets/trophymanager` works against a port-local `HORIZON_HOME` (`.work/horizon-home/jars/`), kept opt-in via `--use-jar` because CurseForge-only SHA-512 is absent from Modrinth.
4. **Pack & check (`.hmod`):**
   - `cargo-horizon-mod horizon-mod build` + `check` passed cleanly.
   - Built `libtrophymanager.so` cleanly (`Nightly compatibility: portable`).

## Headless Spec (`tests/headless_spec.json`)

Ready for wave-level native build + headless runner:
- `trophymanager info` -> expects `"78 vanilla trophies"`
- `trophymanager droprate minecraft:ender_dragon` -> expects `"100.00%"`
- `trophymanager give entity minecraft:creeper` -> expects `"Gave Creeper Trophy"`
- `give @p trophymanager:trophy` + `setblock 0 64 0 trophymanager:trophy`
- `trophymanager setblock 0 64 0 scale 2.5` -> expects `"Scale = 2.50"`
- Forbidden log patterns: `failed to load mod.*trophymanager`, `panicked at.*trophymanager`

## Command to Reproduce

```bash
bash /home/dawn/Documents/Claude/atm10a-horizon-ports/ports/trophymanager/check.sh
```

(Optional local ARR asset layering: `python3 ports/trophymanager/tools/build_content.py --use-jar`.)
