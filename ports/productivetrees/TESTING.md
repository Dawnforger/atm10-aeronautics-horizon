# Testing: Productive Trees (`productivetrees`)

- **Mode:** `native` (Horizon Nightly `0342a42bd8279d6d5ba4b06ef6f3271b797f5667`, MC `26.4.1`)
- **Asset policy:** `ARR_USE_JAR` — zero upstream textures/models/blockstates/sounds/lang files in repo or `.hmod`. Client-only `[[jar]]` layer takes `assets/productivetrees` from the player's local `productivetrees-1.21.1-1.1.1.jar` (SHA-512 `6cbc5ca7bcc5...`).
- **Output:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/productivetrees.hmod` (2.0 MB, 5,881 entries, 0 `assets/` entries, 0 foreign namespace entries)

## Automated Checks Run (2026-12-27)

1. **Pure-Rust logic tests (`tests/logic`):** `8 passed, 0 failed` (0 warnings)
   - `catalog_counts_and_sort_order` (163 trees sorted for binary search, 148 pollination recipes, 173 sawmill recipes)
   - `tree_lookup_and_block_mapping`
   - `pollination_order_independent_and_list_variants` (incl. `red_delicious_apple` multi-leaf list + fallback)
   - `sawmill_recipes_including_tertiary_dyes` (`logwood` → `haematoxylin`, `old_fustic` → `fustic`)
   - `sawmill_state_machine_timing_and_upgrades` (exact `tickRate=10`, `recipeTime=200`, `1 + speed + 2 * speed2`)
   - `pollen_sifter_chance_and_timing` (`tickRate=10`, `recipeTime=600`, 10% yield)
   - `stripper_batch_and_bark_drops` (10-tick batch, `max(1, 4*u1 + 8*u2)`, cinnamon/cork/slime_ball bark drops)
   - `fruit_growth_mutation_and_wood_worker` (`(25.0 / growth_speed) as i32 + 1`, light 9..=15, `chance >= rng`, 10-tick WW loop)
2. **FakeHost SDK tests (`mod`):** `4 passed, 0 failed` (0 warnings)
   - `registers_cleanly_on_fake_host`
   - `commands_report_real_catalog_data`
   - `pollinated_state_store_and_take_works`
   - `command_syntax_uses_typed_placeholders`
3. **Content build (`tools/build_content.py`):** PASSED (<1s)
   - Generated clean-room `mod/src/catalog.rs` (163 trees, 148 pollination recipes, 173 sawmill recipes)
   - Generated Horizon 26.4.1 data: `2537` blocks, `106` items, `662` recipes, `2535` loot tables (`minecraft:match_block`), `33` vanilla tags
4. **Pack & API check (`cargo-horizon-mod build` + `cargo-horizon-mod check`):** PASSED
   - Built `productivetrees.hmod` and `libproductivetrees.so`
   - `Nightly compatibility: portable` (388 API items)
   - Note: `cargo-horizon-mod check <file.hmod>` passes archive inspection, manifest, content/data validation, and bundle reading, then fails on the final online Modrinth SHA-512 lookup because `productivetrees-1.21.1-1.1.1.jar` is CurseForge-only (no pinned `url`). The verified jar is staged locally in `~/.local/share/horizon/jars/`.

## Headless Live Spec (`tests/headless_spec.json`)

- Not yet run locally (`native-build` is run at wave level by the orchestrator).
- Spec checks: `ptree list` (`163 species`), `ptree info beech` (`copper_beech`), `ptree pollinate productivetrees:beech_leaves minecraft:birch_leaves` (`alder_sapling`), `ptree sawmill productivetrees:logwood_log` (`haematoxylin`), `give @p productivetrees:sawmill 1`, `setblock 0 80 0 productivetrees:sawmill`, `assert_block`.

## Known Gaps

See `STATUS.json["gaps"]` for the complete list of unported upstream features and Horizon 0342a42 caveats.
