# Testing — Refined Storage - Curios Integration

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (11/11, 0 warnings) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (10/10, 0 warnings) |
| 3 | `cargo-horizon-mod build` + `check` | Package | PASS (`25185` bytes, SHA-256 `3ae89758f7dfd78ce3bb58443165d0f5474e388385715ed3fea16d8d23732d55`, portable) |
| 4 | Headless `horizon-client --headless --control` smoke | Live | pending wave-level `native-build` (spec ready in `tests/headless_spec.json`) |

## Test Coverage Summary

- **Pure-Rust logic (`tests/logic/src/lib.rs`, 11 tests):**
  - Exact upstream constants matching jar JSON (`order=5`, `size=2`, `icon`, `factory_id`, `item_tag`, `lang_key`, 4 required + 2 optional items).
  - Item eligibility (`refinedstorage:*`, `refinedstorage_quartz_arsenal:*`) and entity binding (`player` / `minecraft:player`).
  - `SlotDefinition` validation (valid defaults, zero size, unnamespaced icon, invalid id).
  - `CuriosSlotReference` flags (`is_disabled_slot` always `false`) and bounds (`0..2`).
  - `CuriosSlotReferenceFactory` binary stream codec exact round-trip (ASCII, multi-byte VarInt > 127 bytes, negative index, empty identifier).
  - Stream codec rejection of malformed input (EOF, >5-byte VarInt, truncated string/int, invalid UTF-8, trailing bytes, negative length).
  - `SlotContainer` equip/unequip/set/take/occupied/first_empty/bounds lifecycle.
  - `CuriosSlotReferenceProvider::find` and `resolve_reference` filtering/matching/bounds.
  - `PlaceKeyTable` deterministic allocation, deduplication, resolution, and bounds.
  - Command formatting helpers for `/rscurios status` and `/rscurios find`.

- **Horizon SDK `FakeHost` (`mod/src/lib.rs`, 10 tests):**
  - `register()` installs `PlaceProvider` `refinedstorage_curios_integration:curios` via `install_parts_fixture`.
  - `register_commands()` registers all 5 `/rscurios` command usages.
  - `player_logged_in()` allocates distinct keys for both slot indices `0` and `1`.
  - `place_key_allocation_and_isolation_per_player()` verifies per-player key isolation.
  - `attachment_codec_round_trips_slot_compounds()` verifies NBT encode/decode and `copy_on_death: true`.
  - `attachment_persists_per_player_on_fake_host()` verifies per-player storage in `FakeHost`.
  - `attachment_transaction_rollback_restores_previous_slots()` verifies transaction abort rollback.
  - `console_status_command_reports_upstream_slot_metadata()` verifies `/rscurios status` output.
  - `run_mod_command_dispatches_and_ignores_foreign_roots()` verifies dispatch and player-only guards.
  - `place_provider_handles_unknown_keys_cleanly()` verifies safe handling of invalid `u64` keys.

## Live Headless Spec (`tests/headless_spec.json`)

- Runs `rscurios status` and asserts `order=5 size=2` and display label `"Refined Storage"`.
- Runs `rscurios find` and asserts `0 matching slot references`.
- Fails on `failed to load mod`, `panicked at`, or `Failed to load tag curios:refinedstorage_curios_integration`.

## Known Gaps (Horizon 0342a42)

1. No upstream `curios` inventory GUI, `CuriosApi.getCuriosInventory`, or `curios:slots`/`curios:entities` datapack loader.
2. No upstream `refinedstorage` mod or `RefinedStorageApi` registry to attach the provider/factory into yet.
3. Upstream required RS item tag entries normalized to `"required": false` until `refinedstorage` and `refinedstorage_quartz_arsenal` are ported.
