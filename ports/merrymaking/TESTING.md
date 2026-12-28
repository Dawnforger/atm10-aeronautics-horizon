# Testing: Mama's MerryMaking (`merrymaking`)

- **Mode:** `native`
- **Asset policy:** `ARR_USE_JAR`
- **Horizon target:** `nightly-2026-12-25-0342a42` (`26.4.1`)
- **Output:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/merrymaking.hmod` (599,661 bytes, SHA-256 `6745ac06276638008a12158fa7c9f667da811ee38849118f22`)

## Verification Run (`check.sh`)

Command:
```bash
bash /home/dawn/Documents/Claude/atm10a-horizon-ports/ports/merrymaking/check.sh
```

Results (exit code `0`):

1. **Pure-Rust logic tests (`tests/logic`):** **11 passed, 0 failed, 0 warnings**
   - `mod_id_and_identifier_validation`
   - `config_defaults_and_toggles`
   - `all_30_loot_modifiers_present_and_rollable`
   - `present_drop_table_covers_all_20_slots`
   - `christmas_tree_decoration_and_swapping`
   - `christmas_tree_present_spawning_schedule_and_ring`
   - `candelabra_menorah_and_kinara`
   - `dreidel_hits_all_four_faces`
   - `fireplace_and_mantel_rules`
   - `edible_blocks_and_trays`
   - `roof_stairs_and_mob_armor_and_creeper_rules`
2. **Horizon SDK `FakeHost` tests (`mod`):** **4 passed, 0 failed**
   - `registers_cleanly_on_fake_host`
   - `command_status_and_config_toggle`
   - `christmas_override_toggles_dec_25`
   - `loot_modifier_rules_are_namespaced_and_valid`
3. **Content generation (`tools/build_content.py`):**
   - `369` blocks (`data/merrymaking/horizon/block/*.json`, real vanilla block IDs for `sounds`, verified zero property collisions with templates)
   - `87` standalone items (`data/merrymaking/horizon/item/*.json`)
   - `456` clean-room Horizon 26.4.1 item model pointer definitions (`assets/merrymaking/items/*.json`)
   - `1` entity type (`data/merrymaking/horizon/entity_type/christmas_creeper.json`)
   - `1` creative tab (`data/merrymaking/horizon/creative_tab/merrymaking.json`)
   - `395` recipes converted to 26.4.1 flat-string format (including 24 smithing recipes moved into `merrymaking` namespace; `11` skipped due to absent optional mods)
   - `370` loot tables converted to 26.4.1 `condition`/`modifier`/`match_block` format (`1` Patchouli grant table skipped)
   - `2` jukebox songs, `19` tags (`tags/items` normalized to `tags/item`), `4` worldgen feature/placed_feature files
4. **Pack & check (`cargo-horizon-mod build` + `check`):**
   - Native library `libmerrymaking.so` built cleanly; **Nightly compatibility: portable**
   - `[[jar]]` verified by SHA-512 against `https://mediafilez.forgecdn.net/files/8978/980/merrymaking-1.21.1-17.jar` (`take = ["assets/merrymaking"]`, client-only passive layer)

## ARR & Namespace Audit

- Total `.hmod` entries: `1711`
- Non-pointer upstream assets in `.hmod`: **`0`** (no upstream textures, models, blockstates, sounds, lang, geo, animations, or patchouli files copied)
- Data namespaces in `.hmod`: `['merrymaking', 'minecraft']` (`minecraft` contains tags only)
- `features = ["testing"]`: strictly in `[dev-dependencies]` only

## Headless Live Test Spec

`tests/headless_spec.json` is ready for the wave-level native build runner (`pending_native_build`). It verifies:
- `/merrymaking status` output
- `/merrymaking spin` output
- `/give @s merrymaking:present 1` inventory check
- `/setblock 0 70 0 merrymaking:christmas_tree_spruce` block check
- Forbidden log patterns for mod load failures or panics
