# Testing — Utilitarian

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS — 19 passed, 0 failed, 0 warnings |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS — 11 passed, 0 failed, 0 warnings |
| 3 | Clean-room content build (`tools/build_content.py`) | Content | PASS — 51 blocks, 6 items, 56 recipes, MC 26.4.1 loot tables (incl. Silk Touch for `grrass`/`cursed_grrass`), 0 ARR assets copied |
| 4 | Texture & ARR audit (`scaffold/texture_audit.py utilitarian`) | Static | PASS — `tex=100% ok=True blk=51/51 itm=56/56 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0` |
| 5 | `cargo-horizon-mod horizon-mod build` | Package + Native `.so` | PASS — `dist/utilitarian.hmod` (116,751 B, SHA-256 `f94c529adfce6a7877ca63f09d660785dcc02a41f3e0938af70fe5858554276f`) + `libutilitarian.so` (1,422,816 B, portable) |
| 6 | `cargo-horizon-mod horizon-mod check dist/utilitarian.hmod` | Archive / Registry | BLOCKED — `jar utilitarian 1.21.1-0.19.2 (e12558d53456): not found by SHA-512` (CurseForge-only jar, not on Modrinth) |
| 7 | Headless `horizon-client --headless --control` + visual block check | Live | Pending `@verifier` (`tests/headless_spec.json` updated to open-air `y=100` with explicit air clearance, 20 block placements, all 6 items, and 6 command assertions) |

## Deep Audit Fixes Applied
1. **MC 26.4.1 Loot Table Schema:** Migrated all 51 block loot tables from MC 1.21.1 (`rolls: 1.0`, `conditions: [{condition:...}]`) to MC 26.4.1 (`rolls: 1`, `condition: {type:...}`, `random_sequence`). Fixed `grrass` and `cursed_grrass` to use upstream Silk Touch alternatives (`minecraft:tool/can_silk_touch` -> self, else `utilitarian:drit`).
2. **Texture Audit 99% -> 100% (`ok: true`):** Added 2 clean-room bare-parent redirect JSONs (`mod/assets/utilitarian/models/block/block.json` -> `minecraft:block/block`, `thin_block.json` -> `minecraft:block/thin_block`; neither file exists in the upstream jar) fixing bare parent refs in upstream `magnet.json` and `soliciting_carpet.json`.
3. **Damage Tag Unresolved Errors:** Marked `utilitarian:drit` and `utilitarian:grrass` `{"required": false}` in `data/minecraft/tags/damage_type/{bypasses_armor,bypasses_resistance,bypasses_shield}.json` to eliminate the 3 startup errors seen in the prior headless run.
4. **Removed Foreign Compat Namespaces:** Removed `actuallyadditions` and `curios` tag generation from `tools/build_content.py` and removed them from `tests/headless_spec.json`.
5. **Upstream Recipe Parity (56 core recipes):** Aligned all core Utilitarian recipes with `utilitarian-1.21.1-0.19.2.jar` (`angel_block` + `angel_block_rot`, `drit`, `lapis_lamp`, `inverted_lapis_lamp`, `inverted_redstone_lamp`, `sound_muffler`, `fluid_hopper`, `redstone_clock`, `well_behaved_dropper`, `magnet`, `tps_meter`, `trowel`, `unname_tag`, `restraining_order`, `no_soliciting_banner`, and all 32 soliciting/trapped carpets using `#minecraft:small_flowers` + `minecraft:tripwire_hook`).
6. **Live Hook Wiring (Horizon `0342a42` APIs):**
   - `SlimeBucketPart::inventory_tick`: reads `level.seed(host)` + `rules::is_slime_chunk`, toggles `utilitarian:slimed` component in-slot (incl. offhand `-106`).
   - `entity_interact`: Slime Bucket verifies NBT `Size == 0` (`getSize() == 1`), shrinks bucket, grants `utilitarian:slime_bucket` (or drops if full), kills slime; **Un-Name Tag** clears entity custom name + visibility and consumes 1 tag; **Nitwit Villager Cure** converts `minecraft:nitwit` -> `minecraft:none` on `minecraft:bookshelf` right-click.
   - `SnadPart::random_tick`: accelerates `minecraft:sugar_cane` / `minecraft:cactus` (up to `4 + snad_additional_height`) and `minecraft:nether_wart` (`age` 0..=3) via `LevelWriteHost`.
   - `TrowelItemPart`: sneak-right-click toggles `utilitarian:extended`; normal `use_on` picks a weighted-random block item from hotbar (`0..9`) or full inventory (`0..36`), places it, and consumes 1 from that slot.
   - `RestrainingOrder`: sneak-only toggle matching upstream tooltip.
   - Registered missing `utilitarian slime` / `utilitarian slime <seed:word>` command routes; expanded `/utilitarian config` output with `carpet_chunks` and `raider_range`.
7. **Upstream Rule & Tag Parity:** Added `minecraft:trader_llama` to `DEFAULT_TRADER_TYPES` / `traders.json`, all 18 upstream items to `DEFAULT_EQUIPMENT_DESPAWN_BLACKLIST` / `equipment_despawn_blacklist.json`, `farmland_cansurvive.json` (`pumpkin`, `melon`), `magnet_valid_blocks.json` (`#minecraft:anvil`, `iron_block`), and `nitwit_convert.json` (`bookshelf`). Confirmed `YankingRopeItem.class` is unregistered dead code in upstream `UtilityItemModule`.

## ARR Compliance Audit
- `mod/assets/` contains **only** 62 clean-room files: 60 Horizon 26.4.1 `assets/utilitarian/items/*.json` pointers + 2 1-line parent redirects (`models/block/{block,thin_block}.json`, absent from upstream jar).
- **Zero** textures, models, sounds, blockstates, or lang files were copied from `utilitarian-1.21.1-0.19.2.jar` (`arr_leaks.count == 0`).
- Player's local jar is wired as a **client-only** `[[jar]]` layer (`take = ["assets/utilitarian", "assets/minecraft/atlases"]`).
- `features = ["testing"]` is present **only** in `[dev-dependencies]` of `mod/Cargo.toml`.

## Pure-Rust Logic Tests (`tests/logic` — 19/19)
Includes all 17 baseline suites plus `trader_llama_nitwit_blacklist_slime_and_trowel_rules` and `soliciting_carpet_overrides_banner`.

## FakeHost SDK Tests (`mod/` — 11/11)
Includes all 7 baseline tests plus `run_mod_command_config_mufflers_tps_and_slime`, `trader_llama_and_soliciting_carpet_override_banner`, `register_commands_includes_slime_subcommand`, and `command_toggle_unknown_feature_reports_error`.
