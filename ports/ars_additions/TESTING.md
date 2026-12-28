# Testing: Ars Additions (`ars_additions`)

- **Mode:** `native` (`PERMISSIVE_EXTRACT`, LGPLv3)
- **Status:** `check_passed` (awaiting wave-level `horizon-launcher native-build` for live headless verification)
- **Parity:** ~52%
- **Output:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/ars_additions.hmod` (1,025,573 bytes, SHA-256 `8dc2fecc76decb03eafb381d400ef2cf2681e488552fffc5970eb8b7de2ce14f`)

## Verification Results

Run `bash ports/ars_additions/check.sh`:

| Stage | Result | Details |
| --- | --- | --- |
| `1/4 logic tests` | PASS | **14/14** pure-Rust unit tests (`charms.rs`, `rules.rs`, `commands.rs`) in 0.00s |
| `2/4 FakeHost SDK tests` | PASS | **5/5** Horizon SDK / `FakeHost` tests (`lib.rs`) in 0.00s |
| `3/4 content build` | PASS | Extracted `280` data files, `362` assets; generated `35` blocks, `32` items, `67` 26.4.1 item definitions, `35` blockstates, creative tab |
| `4/4 pack & check .hmod` | PASS | Built `libars_additions.so` & `ars_additions.hmod` (`Nightly compatibility: portable`, zero compiler warnings) |

## Content Audit

- `data/` namespaces: `['ars_additions']` only (no `curios`, `carryon`, `neoforge`, or `ars_nouveau` collision namespaces)
- `assets/` namespaces: `['ars_additions']`
- Block `sounds` values: `['minecraft:glass', 'minecraft:iron_block', 'minecraft:oak_planks', 'minecraft:stone', 'minecraft:white_wool']` (all valid block IDs)
- Leftover `block_state_property` / `neoforge:conditions` in loot tables: `0`
- Missing item model targets: `0`
- `features = ["testing"]` strictly in `[dev-dependencies]` of `mod/Cargo.toml`

## Headless Spec

`tests/headless_spec.json` checks live native commands, inventory, and block placement after the wave-level native build:
- `ars_additions status` → `"Ars Additions OK"`
- `give @p ars_additions:fire_resistance_charm` → inventory assertion + `ars_additions charms` → `"Emberward"`
- `ars_additions source add 2500` → `"2500/10000"`
- `setblock 0 64 0 ars_additions:ender_source_jar` → block assertion
- `ars-chunks` command execution

## Key Known Gaps (Horizon 0342a42)

1. No Curios slots (charms work from player inventory).
2. No `ars_nouveau` cross-mod runtime yet (Source network, glyphs, apparatus/imbuement automation, mob jars, storage lectern).
3. No Mixins (Piglin/Enderman charms use `living_change_target`; Wixie/Spellweave mixins unavailable).
4. `living_incoming_damage` uses `LevelRandomHost` (no immediate teleport for Void Protection).
5. No forced-chunk ticket API or `EntityRef::set_ticks_frozen` or block-entity `LootTable` NBT writer in Horizon 0342a42.
6. Static fallback blockstate for `warp_nexus` (GeckoLib renderer not ported) and sneak+use cycling instead of radial/Warp Nexus GUIs.
