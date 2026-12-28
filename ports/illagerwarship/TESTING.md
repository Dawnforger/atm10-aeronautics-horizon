# Testing: Illager-Warship (`illagerwarship`)

- **Mode:** `native` | **Asset Policy:** `PERMISSIVE_EXTRACT` (Academic Free License v3.0, Wario)
- **Horizon Pin:** `nightly-2026-12-25-0342a42` (`0342a42`, MC `26.4.1`)
- **Output Artifact:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/illagerwarship.hmod` (76,123 bytes, SHA-256 `38d108dc5077844e5935bcd221ada7e628623499f1d808d0c88ab8692973a0f9`)
- **Nightly Compatibility:** `portable`

## Automated Checks (`bash ports/illagerwarship/check.sh`)
- `tests/logic`: **5 passed, 0 failed** (0 warnings)
  - `mod_and_resource_ids_are_valid`
  - `biome_matching_accepts_qualified_and_bare_ocean_biomes` (all 9 ocean biomes + non-ocean rejections)
  - `placement_math_matches_upstream_structure_set` (`spacing=45`, `separation=35`, `salt=1421089960`, negative Euclidean floor division)
  - `template_and_crew_constants_match_warshipfix_nbt` (`25x48x48`, 2,823 non-air blocks, 16 pillagers / 3 vindicators / 2 illusioners)
  - `work_queue_fires_tasks_in_fifo_order_and_rejects_zero_delay`
- `mod` FakeHost SDK tests: **3 passed, 0 failed** (0 warnings)
  - `registers_cleanly_on_fake_host`
  - `registers_info_command_and_handles_dispatch`
  - `server_tick_drains_work_queue_only_at_tick_end`
- `tools/build_content.py`: extracted 5 data files + 1 asset file (`lang/en_us.json`), normalized `worldgen/structure/warship.json` (qualified 9 biome IDs with `minecraft:`) and `worldgen/template_pool/warship.json` (converted `block_ignore` entry `{"Name": ...}` -> `{"id": ...}` required by Horizon 26.4.1's `registry/json.rs:46`). Verified both `warshipfix.nbt` and `illager-warship.nbt` present.
- `cargo-horizon-mod build` + `check`: **OK** (no errors).

## Live Headless Probes (Stock Horizon `0342a42`)
Because stock `horizon-client --dev-mod` loads content mods only (not `native-mod` `.hmod` Rust code), we ran temporary content-only probes against the exact generated `mod/assets` and `mod/data`:
1. **Template placement (`--test-terrain`, `place template illagerwarship:warshipfix 0 80 0`):**
   - `Loaded template "illagerwarship:warshipfix" at 0, 80, 0`
   - `[9, 90, 21]` -> `minecraft:iron_chain[axis=y,waterlogged=false]` (auto-upgraded from `minecraft:chain`, `DataVersion: 3465`)
   - `[11, 83, 25]` -> `minecraft:spawner` (`SpawnData: {entity: {id: "minecraft:pillager"}}`)
   - `[11, 83, 29]` -> `minecraft:decorated_pot[cracked=false,facing=west,waterlogged=false]`
   - `[14, 84, 37]` -> `minecraft:chest[facing=west,type=single,waterlogged=false]` (all 22 item stacks converted `Count` -> `count` cleanly)
   - `[11, 88, 43]` -> `minecraft:lectern[facing=north,has_book=true,powered=false]` (`Book: {count: 1, id: "minecraft:writable_book"}`)
   - Crew entities spawned (`minecraft:pillager`, `minecraft:illusioner` verified live).
2. **Real worldgen structure locate (default overworld, seed `42`):**
   - `locate structure illagerwarship:warship` -> `The nearest illagerwarship:warship is at [-1360, ~, 48] (1328 blocks away)`
   - Zero error/warning lines in client log.

## Known Gaps
- `decorated_pot` legacy 1.20.1 list-format `sherds` in `warshipfix.nbt` are dropped by Horizon 0342a42's datafixer (`data get block 11 83 29 sherds` returned no elements; Horizon expects 26.x compound format per `crates/horizon-client-core/src/block_entity_nbt.rs:844`). All 8 pots still place cleanly with blank sides.
- Full native headless verification (including `/illagerwarship info` in `tests/headless_spec.json`) awaits the orchestrator's wave-level `horizon-launcher native-build`.
