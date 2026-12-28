# Testing — Ars Énergistique (`arseng`)

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (10/10 passed) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (4/4 passed) |
| 3 | Content extraction & Horizon 26.4.1 declarations (`tools/build_content.py`) | Content | PASS (2 blocks, 14 items, 1 creative tab, 16 client item defs, 12 vanilla + 13 compat recipes, 2 loot tables, 3 tags, 12 advancements, 47 assets) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS (`libarseng.so` + `dist/arseng.hmod`, 71,731 bytes, Nightly compatibility: portable, SHA-256 `3fcad9ebd823da28373af11504877db18854299afd433c1e3b0560eafd90c865`) |
| 5 | Headless `horizon-client --headless --control` smoke (`tests/headless_spec.json`) | Live | PENDING (awaits orchestrator wave-level `horizon-launcher native-build`) |

## What Was Tested
- **Logic tests (`tests/logic/src/lib.rs`)**:
  - Registry ID validity and exact counts (2 blocks, 16 items, 5 storage cells, 5 portable cells).
  - Exact bytecode-verified `SourceCellItem` (`100 * 4^(tier-1)` bytes × 1,000 source/byte) and `PortableSourceCellItem` (`50 * 4^(tier-1)` bytes × 1,000 source/byte, tint `0xB06FDD` = `11562973`, idle drains 0.5–2.5 AE/t, upgrade slot counts 1/3).
  - Portable cell charge rate scaling (`80.0 * (energy_cards + 1)`, clamped to 3 slots).
  - `SourceCell` simulate/modulate insert & extract, `MAX_TRANSFER` clamp (`i32::MAX`), ceil-byte usage, `Empty`/`NotEmpty`/`Full` status, Void Card overflow acceptance.
  - Disassembly output tables matching all 10 `ae2:storage_cell_disassembly` JSON recipes.
  - `SourceEnergyAdaptor` math (`16.0` AE/source default, capacity/demand/receive calculations) and `source_acceptor` <-> `cable_source_acceptor` swap.
  - `MESourceJarBlockEntity` connectable sides (`UP`, `DOWN`, `BACK`) and `clampedFill()` (`0..=10,000`).
  - `SourceP2PTunnel` buffer (`1,000` default) and `SpellP2PTunnel` redirection speed/velocity formula (`max(0.1, 0.5 + 0.1 * min(2.0, accel - 0.5 * decel))`) + attunement item matching.
  - `Config` validation, deterministic `WorldState` jar/network pool sync, command parser, and thousands-separator formatting.
- **FakeHost SDK tests (`mod/src/lib.rs`)**:
  - Clean mod registration via `testing::with_mods` and `FakeHost::new()`.
  - `/arseng status`, `/arseng convert`, `/arseng p2p spell`, `/arseng p2p source`, `/arseng config ae_per_source` (including invalid input rejection), and `/arseng config output_p2p_buffer`.
  - `CommandInvocation` argument decoding (`Long` / `Integer`).
  - Item data component round-trip for `arseng:source_cell_amount`, `arseng:source_cell_void`, and `arseng:source_cell_energy_cards` + `facing_from_yaw`.

## Known Gaps
See `STATUS.json["gaps"]` for the full list of AE2 / Ars Nouveau cross-mod dependencies, Horizon single-owner namespace fence (`data/ars_nouveau/tags/`), Java mixins, and visual/asset cross-namespace references.
