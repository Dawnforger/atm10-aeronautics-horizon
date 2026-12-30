# Testing — Railcraft Reborn

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (13/13 passed, 0 failed, 0 warnings) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (5/5 passed, 0 failed, 0 warnings) |
| 3 | Clean-room content build (`tools/build_content.py`) | Content | PASS (97 blocks, 71 items, 1 tab, 97 loot tables, 26 recipes, 168 item defs, 7 crusher model overrides, 47 blockstate overrides; 97/97 blockstate props verified, `arr=0`) |
| 4 | Static texture/schema audit (`scaffold/texture_audit.py`) | Audit | PASS (`tex=100% ok=True blk=97/97 itm=168/168 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`) |
| 5 | `cargo-horizon-mod build` + `check` | Package | PASS (`dist/railcraft.hmod`, 181,191 bytes, SHA-256 `2f6afd24a9a164ef421c31f4d8e6a62cb9d39619aacac3807ffb2669e956ac10`, `[[jar]]` SHA-512 verified, portable nightly, `NOTICE` bundled) |
| 6 | Headless `horizon-client --headless --control` smoke | Live | pending verification (`tests/headless_spec.json` rebuilt for idempotent `y=100` over `y=99` stone floor, 23 placed blocks, `loot give @p mine` ×2, 9 commands incl. `<x:id>` prefix tests & `railcraft crush`) |

## Key Fixes Applied (Deep Parity & Texture Audit)
- **Split-license & NOTICE**: verified upstream `LICENSE.md` (custom ARR-style license for mod/assets; MIT License for `mods.railcraft.api`). Updated `NOTICE` and bundled `mod/NOTICE` inside `.hmod`. Zero PNG/OGG/upstream-identical files in `.hmod` (`arr=0`).
- **MC 26.4.1 missing `cube_top` parent fixed**: added 7 clean-room overrides in `mod/assets/railcraft/models/block/crusher*.json` switching missing `minecraft:block/cube_top` → `minecraft:block/cube_bottom_top` (fixing `crusher` top texture `crusher_top` too).
- **Fixed `force_track` missing item model**: jar lacks `assets/railcraft/models/item/force_track.json`; `build_content.py` now points `items/force_track.json` at `railcraft:block/force_track`.
- **Prevented latent `mod/assets/` wipe**: `tools/build_content.py` previously deleted `mod/assets/` unconditionally; it now deterministically generates all 168 clean-room `items/*.json` definitions, 7 crusher model overrides, and 47 blockstate overrides.
- **Fixed `occludes: false` on 8 non-full-cube blocks**: `chimney`, `low_pressure_steam_boiler_tank`, `high_pressure_steam_boiler_tank`, `signal_capacitor_box`, `signal_controller_box`, `signal_interlock_box`, `signal_receiver_box`, `signal_sequencer_box`.
- **Fixed 47 blockstate-to-template property mismatches**: upgraded `iron_one_way_track` to `minecraft:powered_rail`, emitted clean-room single-state overrides (31 blocks using real inventory/primary models such as `signal_inventory` and `signal_*_box`), 5 custom rail-shape variant overrides (`abandoned_track`, `elevator_track`, `force_track`, `iron_turnout_track`, `iron_wye_track`), and 11 multipart outfitted track overrides filtered strictly to `shape`/`powered` with JSON-string `"when"` values. Verified `97/97` blocks strictly match their template properties.
- **Added clean-room MC 26.4.1 loot tables & recipes**: 97 block loot tables (singular `"condition": {"type": ...}`, integer `"rolls": 1`, no `"bonus_rolls"`, no `"functions"`; silk-touch + `modifier` `apply_bonus`/`explosion_decay` dust drops on `sulfur_ore`, `deepslate_sulfur_ore`, and `saltpeter_ore`) and 26 packing/unpacking recipes (flat item IDs, zero unresolved `#c:` tags).
- **Fixed Rust parity bugs**:
  - `rules.rs`: fixed `crushing_obsidian` (was `railcraft:obsidian_dust` ×4; upstream outputs `railcraft:crushed_obsidian` ×1 @ 100% + bonus `railcraft:obsidian_dust` ×1 @ 25%), added `bonus_output` field, expanded `CRUSHER_RECIPES` 7 → 36 verified vanilla/declared entries, and stripped `minecraft:` in `furnace_burn_time`.
  - `lib.rs`: fixed `<x:id>` `minecraft:` prefix handling in `railcraft track` and `railcraft fuel` commands; added `railcraft crush <item:id>`.
  - `game.rs`: `level_has_adjacent_power` now recognizes all `*_button` blocks (not only stone/oak).

## ARR Compliance Audit
- `dist/railcraft.hmod` `assets/` entries: **222 clean-room JSON files** (`47` blockstates, `168` items, `7` models); **0 `.png`/`.ogg` files**, **0 byte-identical upstream leaks (`arr=0`)**
- `dist/railcraft.hmod` `data/` namespaces: **`["railcraft"]`** only (`97` blocks, `71` items, `1` creative tab, `97` loot tables, `26` recipes)
- `mod/NOTICE` bundled in `.hmod` (`NOTICE`: present)
- `horizon-mod.toml` `[[jar]]` layer: `railcraft 1.2.16` (`take = ["assets/railcraft", "assets/minecraft/atlases"]`), SHA-512 verified
- `features = ["testing"]`: `[dev-dependencies]` only
- Sound block IDs in `data/railcraft/horizon/block/*.json`: all valid vanilla block IDs (0 sound-group names)
