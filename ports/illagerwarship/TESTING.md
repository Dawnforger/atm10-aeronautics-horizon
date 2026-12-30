# Testing: Illager-Warship (`illagerwarship`)

- **Mode:** `native` | **Asset Policy:** `PERMISSIVE_EXTRACT` (Academic Free License v3.0, Wario)
- **Horizon Pin:** `nightly-2026-12-25-0342a42` (`0342a42`, MC `26.4.1`)
- **Output Artifact:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/illagerwarship.hmod` (76,214 bytes, SHA-256 `09024e5bd10e0a7b5a4afb8d7b96455e7f3191e2f1aecfc1bb1318bad461236b`)
- **Nightly Compatibility:** `portable`

## Automated Checks (`bash ports/illagerwarship/check.sh`)
- `tests/logic`: **8 passed, 0 failed** (0 warnings)
  - `mod_and_resource_ids_are_valid`
  - `biome_matching_accepts_qualified_and_bare_ocean_biomes` (all 9 ocean biomes + non-ocean rejections)
  - `placement_math_matches_upstream_structure_set` (`spacing=45`, `separation=35`, `salt=1421089960`, negative Euclidean floor division)
  - `template_and_crew_constants_match_warshipfix_nbt` (`25x48x48`, 2,823 non-air blocks, 16 pillagers / 3 vindicators / 2 illusioners)
  - `work_queue_fires_tasks_in_fifo_order_and_rejects_zero_delay`
  - `extracted_worldgen_json_matches_rules` (parses `mod/data/illagerwarship/worldgen/{structure,structure_set,template_pool}/warship.json` and verifies all 9 qualified biomes, placement params, template ID, and `block_ignore` `Name` -> `id` normalization)
  - `structure_templates_and_lang_file_are_present_and_well_formed` (verifies both `warshipfix.nbt` and `illager-warship.nbt` are gzip-compressed NBT >100 KB and `lang/en_us.json` is `{}`)
  - `notice_preserves_upstream_license_attribution` (checks `NOTICE` preserves Academic Free License v3.0, Wario, and `PERMISSIVE_EXTRACT`)
- `mod` FakeHost SDK tests: **4 passed, 0 failed** (0 warnings)
  - `registers_cleanly_on_fake_host`
  - `registers_info_command_and_handles_dispatch` (asserts exact `host.commands.feedback[0] == Text::literal(rules::structure_summary())` and no feedback for unmatched commands)
  - `queue_server_work_rejects_zero_delay`
  - `server_tick_drains_work_queue_only_at_tick_end`
- `tools/build_content.py`: extracted 5 data files + 1 asset file (`lang/en_us.json`), normalized `worldgen/structure/warship.json` (qualified 9 biome IDs with `minecraft:`) and `worldgen/template_pool/warship.json` (`block_ignore` `{"Name": ...}` -> `{"id": ...}`). Verified both `warshipfix.nbt` (164,088 bytes) and `illager-warship.nbt` (156,570 bytes) copied verbatim from the upstream jar.
- `cargo-horizon-mod build` + `check`: **OK** (no errors, portable).
- `scaffold/texture_audit.py illagerwarship`: **100% `ok=True`** (`blk=0/0 itm=0/0 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`).

## Upstream Bytecode & Data Audit
- Decompiled both upstream classes (`IllagerwarshipMod`, `IllagerwarshipMod$NetworkMessage`) with `javap -p -c`: pure MCreator boilerplate (`workQueue` server-tick scheduler + unused `MESSAGES` registry). No custom blocks, items, entities, recipes, loot tables, commands, or config files exist upstream.
- Audited `warshipfix.nbt` (`DataVersion: 3465`, 110 block entities, 21 entities) and `illager-warship.nbt` (`DataVersion: 3465`, 110 block entities, 20 entities).
- Investigated the `decorated_pot` `sherds` gap:
  - Isolated stock `0342a42` probes showed `setblock` preserves compound `sherds: {back:{id:...},left:{id:...},right:{id:...},front:{id:...}}` (and normalizes string-valued compound entries), while dropping list-format `sherds`.
  - However, `place template` drops ALL `minecraft:decorated_pot` block entity fields (`sherds`, `item`, `components.pot_decorations`) regardless of format (list vs compound) or `DataVersion` (`3465`, `3955`, `4435`, `4671`, `4786`, `4900`, `5000`), whereas a control `chest_dv5000` template retains `Items`.
  - Therefore `structure/*.nbt` is kept verbatim from the upstream jar (no non-vanilla NBT rewrite) so future Horizon template-loader fixes apply cleanly.

## Live Headless Probes (Stock Horizon `0342a42`)
1. **Template placement (`--test-terrain`, `place template illagerwarship:warshipfix 0 80 0`):**
   - `[9, 90, 21]` -> `minecraft:iron_chain[axis=y,waterlogged=false]` (auto-upgraded from `minecraft:chain`)
   - `[11, 83, 25]` -> `minecraft:spawner` (`SpawnData: {entity: {id: "minecraft:pillager"}}`)
   - `[11, 83, 29]` -> `minecraft:decorated_pot[cracked=false,facing=west,waterlogged=false]` (sherds dropped by `place template`)
   - `[14, 84, 37]`, `[11, 87, 36]`, `[11, 91, 43]` -> all 3 `minecraft:chest`s with full loot converted (`minecraft:enchanted_golden_apple`, `minecraft:diamond`, `minecraft:tide_armor_trim_smithing_template`)
   - `[14, 83, 35]` -> `minecraft:barrel` slot 10 auto-upgraded `minecraft:scute` -> `minecraft:turtle_scute`
   - `[14, 83, 21]` -> `minecraft:chiseled_bookshelf` slot 0 auto-upgraded `minecraft:enchanted_book` with `minecraft:stored_enchantments: {"minecraft:aqua_affinity": 1}`
   - `[11, 88, 43]` -> `minecraft:lectern[facing=north,has_book=true,powered=false]` (`Book: {count: 1, id: "minecraft:writable_book"}`)
   - `[11, 111, 41]` -> `minecraft:white_banner` with `block.minecraft.ominous_banner` and `minecraft:rhombus` pattern
   - Crew counts exact: `16` pillagers (incl. `PatrolLeader: 1b` wearing `minecraft:white_banner` ominous banner), `3` vindicators, `2` illusioners.
2. **Real worldgen structure locate (default overworld, seed `42`):**
   - `locate structure illagerwarship:warship` -> `The nearest illagerwarship:warship is at [-1360, ~, 48] (1328 blocks away)`
3. **Native headless spec (`tests/headless_spec.json`):**
   - Expanded from 11 to 44 steps covering template placement, 10 block checks, 9 block-entity/loot/banner NBT checks, 3 exact crew count checks, `PatrolLeader` ominous banner helmet check, and `/illagerwarship info` output assertions (`illagerwarship:warship`, `25x48x48`, `spacing=45`). Pending `@verifier` native `wave_verify.py` re-run.

## Known Gaps
- Horizon `0342a42`'s `place template` drops all `minecraft:decorated_pot` block entity fields (`sherds`, `item`, `components`) for the 8 decorated pots in `warshipfix.nbt` and `illager-warship.nbt`, in both list and compound formats even at DataVersion `5000` (while `setblock` preserves compound `sherds`). All 8 pots place cleanly with blank sides.
