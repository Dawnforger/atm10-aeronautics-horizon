# Testing — Ars Énergistique (`arseng`)

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (10/10 passed) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (6/6 passed) |
| 3 | Content build & Horizon 26.4.1 schema conversion (`tools/build_content.py`) | Content | PASS (2 blocks, 14 standalone items, 1 creative tab, 16 client item defs, 2 standalone + 10 AE2-gated + 13 compat recipes, 2 standalone + 10 AE2-gated advancements, 2 loot tables, 3 tags, 47 extracted assets + standalone `arseng:*` fallbacks, `NOTICE` bundled) |
| 4 | Static texture & ARR audit (`scaffold/texture_audit.py arseng`) | Assets | PASS (`tex=100% ok=True blk=2/2 itm=16/16 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`) |
| 5 | `cargo-horizon-mod build` + `check` | Package | PASS (`libarseng.so` + `dist/arseng.hmod`, 72,557 bytes, 118 entries, `NOTICE` included, portable, SHA-256 `c17c8248a855082b2e72360e4172a8b5ed53d23923acd8525e54c41b35990cee`) |
| 6 | Headless `horizon-client --headless --control` smoke (`tests/headless_spec.json`) | Live | PENDING RE-VERIFY (awaits `@verifier` `wave_verify.py` + `visual_block_check.py` for 2 declared blocks) |

## Bytecode & Schema Audit Fixes (vs. `arseng-2.1.1-beta.jar`)
- **`PortableSourceCellItem` Energy Card cap:** Bytecode `ArsEngItems.initCellUpgrades` registers max **2** Energy Cards (not 3) and 1 Void Card; `PORTABLE_CELL_MAX_ENERGY_CARDS = 2`, capping `portable_charge_rate` at `240.0 AE/t`.
- **`SourceCellInventory.getStatus()`:** Added missing `CellStatus::TypesFull` (`amount > capacity / 2 && amount < capacity`, amber LED) matching bytecode.
- **`SourceCellInventory.insert()` clamping:** Removed erroneous `MAX_TRANSFER` clamp on `insert()` (bytecode only clamps `extract()` to `Integer.MAX_VALUE`).
- **`MESourceJarBlock` strength & comparator output:** Updated `data/arseng/horizon/block/me_source_jar.json` to `hardness: 2.2`, `explosion_resistance: 11.0` (was `1.5, 6.0`); added `jar_comparator_output(source) = floor(clampedFill / 10000.0 * 15.0)` and surfaced it in `JarPart::use_item_on`.
- **`ArsEngComponents.SOURCE_CELL_AMOUNT`:** Aligned `COMP_CELL_AMOUNT` to `"arseng:source_amount"` (was `"arseng:source_cell_amount"`).
- **`SpellP2PTunnelPart` idle drain:** Added `SPELL_P2P_POWER_DRAIN_PER_TICK = 0.5` and surfaced it in the item tooltip.
- **Safe cell disassembly:** Refuses to consume an empty cell when any disassembly output (`ae2:cell_component_*`, `ae2:chest`, `ae2:energy_cell`) is missing from the registry.
- **MC 26.4.1 data schemas:** Migrated loot tables to singular `condition: {"type": "minecraft:survives_explosion"}` + integer `rolls: 1` (dropped `bonus_rolls: 0.0`); flattened shapeless recipe `ingredients` to string IDs; migrated advancement `recipe_unlocked` `recipe` -> `recipes`.
- **Zero standalone `invalid data file` errors:** Moved the 10 AE2-dependent shapeless recipes + 10 AE2-dependent advancements out of `mod/data/` into generated `mod/src/optional_data.rs`, served via `Hooks::data_pack_files` only when `ae2` is detected during `Hooks::register` (`ctx.mods().get("ae2")`).
- **`PERMISSIVE_EXTRACT` provenance:** Automated copying `NOTICE` (and `LICENSE` if present) into `mod/NOTICE` so it is packaged inside `dist/arseng.hmod`.
- **Standalone textures & models (76% -> 100%):**
  - Generated original `arseng:block/me_source_jar_glass` (64×64 RGBA, gilded brass rim + translucent violet glass aligned to `me_source_jar.json` elements 0..=7 UVs) while keeping extracted `arseng:block/me_source_jar` for the ME housing/connectors.
  - Dropped missing `ae2:item/storage_cell_led` overlay from the 5 `source_storage_cell_*` models.
  - Generated 5 `arseng:item/portable_source_cell_{tier}` textures composited onto extracted `portable_source_cell_housing.png` (`0xB06FDD` screen + tier badge).
  - Replaced `ae2:item/cable_energy_acceptor` and `ae2:item/p2p_tunnel_base` parents with self-contained 3D `arseng:` item models using extracted `arseng:block/source_acceptor` and `arseng:part/p2p_tunnel_{source,spell}` textures.

## What Was Tested
- **Logic tests (`tests/logic/src/lib.rs`, 10/10)**: IDs & `COMP_CELL_AMOUNT`, cell capacities/bytes/drains/max energy cards/Spell P2P drain, charge rate cap at 2 cards (240.0 AE/t), insert/extract/simulate/`Empty`/`NotEmpty`/`TypesFull`/`Full`/Void Card, disassembly outputs, converter math & swap, jar connectable sides/clamped fill/comparator output boundaries (`0, 666, 667, 5000, 9999, 10000, 50000`), P2P buffer & spell velocity math, config validation & deterministic `WorldState`, command parser & formatting.
- **FakeHost SDK tests (`mod/src/lib.rs`, 6/6)**: Clean registration, command decoding, status/convert/p2p/config commands, cell component round-trip (including energy card cap at 2) & `facing_from_yaw`, `optional_data` JSON/schema validation (10 flat-string recipes + 10 plural-`recipes` advancements), and `Hooks::data_pack_files` + comparator output on `FakeHost` (zero panic in `Packages` phase, 0 files emitted without `ae2`).
- **Expanded `tests/headless_spec.json`**: All command round-trips (including config set/verify/reset), all 8 key item families, open-air `y=100` `fill` clearance + `setblock` + `clear` + `loot give @p mine` + `clear ... 0` (`Found 1`) for both `arseng:me_source_jar` and `arseng:source_acceptor`, `arseng status` confirming `1 jars`, and strict `forbidden_log_patterns` (`failed to load mod.*arseng`, `panicked at.*arseng`, `invalid data file.*arseng`, `Couldn't parse data file.*arseng`, `command was left out.*arseng`).
