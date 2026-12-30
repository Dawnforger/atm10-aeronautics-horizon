# Testing — Refined Storage - Curios Integration

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (14/14, 0 warnings) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (16/16, 0 warnings) |
| 3 | `scaffold/texture_audit.py` | Audit | PASS (`tex=100% ok=True blk=0/0 itm=0/0 arr=0`, `namespaces=["refinedstorage_curios_integration"]`) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS (`27927` bytes, SHA-256 `521e75874bf80173b4ee48817b7d902d90e0585be6f9b00c47bce17074df6aab`, portable) |
| 5 | Headless `horizon-client --headless --control` | Live | pending verifier `wave_verify.py` re-run (expanded spec in `tests/headless_spec.json`) |

## Deep Audit Fixes Applied

1. **Removed foreign namespace claim (`mod/horizon-mod.toml` + `mod/data/curios/`):**
   - Removed `namespaces = ["curios"]` from `mod/horizon-mod.toml` (only owns `refinedstorage_curios_integration`).
   - Removed `mod/data/curios/tags/item/refinedstorage_curios_integration.json` and updated `tools/build_content.py` (`NAMESPACES = ["refinedstorage_curios_integration"]`), because `cargo-horizon-mod` rejects foreign-namespace files under `mod/data/` unless claimed in `horizon-mod.toml`.
   - Implemented `Hooks::data_pack_files` emitting `("tags/curios:item/refinedstorage_curios_integration", rules::item_tag_json())` with all 6 canonical items marked `"required": false` at server load / `/reload`.
2. **Honored live datapack tag overrides (`mod/src/game.rs`):**
   - Fixed `is_item_key_eligible` to check `tags.item_tag_names()` for `curios:refinedstorage_curios_integration`: when the tag is actually present in the tag registry, `tags.is_in_tag` is authoritative (respecting `"replace": true` removals or additions), falling back to the 6 canonical upstream IDs only when the tag is absent or unavailable.
   - Added `find_eligible_player_references` for `/rscurios find` so items added via datapack tag overrides are reported, while keeping `find_player_references` exact for explicit `Set<Item>` filtering.
3. **Prevented silent item loss & enforced single-item grid slots (`mod/src/game.rs`, `mod/src/lib.rs`):**
   - `write_slot_stack` now returns `Err(SlotMutationError::PersistenceFailed(...))` if `ItemStack::to_nbt` returns `None` or `SLOTS.set` fails (previously silently dropped errors / wrote `None`).
   - `equip_slot` enforces `stack.count() == 1` (`SlotMutationError::InvalidStackCount`), matching `RsCuriosPlaceProvider::insert`.
   - `/rscurios equip` now uses `ItemStack::split(1)` so equipping from a stack of >1 moves 1 item into the slot and preserves the remainder (and components) in the player's main hand.
   - `RsCuriosPlaceProvider::extract` now aborts safely (returns `0`) if `remaining > 0` and `resource.to_stack(remaining)` returns `None`.

## Test Coverage Summary

- **Pure-Rust logic (`tests/logic/src/lib.rs`, 14 tests):**
  - Exact upstream constants matching jar JSON (`order=5`, `size=2`, `icon`, `factory_id`, `item_tag`, `ITEM_TAG_PACK_KEY`, `lang_key`, 4 required + 2 optional items).
  - Item eligibility (`refinedstorage:*`, `refinedstorage_quartz_arsenal:*`) and entity binding (`player` / `minecraft:player`).
  - `SlotDefinition` validation (valid defaults, zero size, unnamespaced icon, invalid id).
  - `CuriosSlotReference` flags (`is_disabled_slot` always `false`), bounds (`0..2`), and `Hash`/`Eq` record contract.
  - `CuriosSlotReferenceFactory` binary stream codec exact round-trip (ASCII, multi-byte VarInt > 127 bytes, UTF-8 multibyte, `i32::MIN`/`i32::MAX`, negative index, empty identifier).
  - Stream codec rejection of malformed input (EOF, >5-byte VarInt, truncated string/int, invalid UTF-8, trailing bytes, negative length, `> MAX_UTF8_STRING_BYTES` on encode & decode).
  - `SlotContainer` equip/unequip/set/take/occupied/first_empty/bounds lifecycle + new error variants (`InvalidStackCount`, `PersistenceFailed`).
  - `CuriosSlotReferenceProvider::find` and `resolve_reference` filtering/matching/mixed ineligible slots/order/bounds.
  - `PlaceKeyTable` deterministic allocation, deduplication, resolution, and bounds.
  - Command formatting helpers for `/rscurios status` and `/rscurios find`.
  - Packaged manifest, data, assets, 16×16 PNG validation, `NOTICE` MIT attribution, and absence of `mod/data/curios/`.

- **Horizon SDK `FakeHost` (`mod/src/lib.rs`, 16 tests):**
  - `register()` installs `PlaceProvider` `refinedstorage_curios_integration:curios` via `install_parts_fixture`.
  - `data_pack_files()` emits `tags/curios:item/refinedstorage_curios_integration` with all 6 items marked `"required": false`.
  - `register_commands()` registers all 5 `/rscurios` command usages.
  - `player_login_allocates_both_slot_keys()` and `place_key_allocation_and_isolation_per_player()`.
  - `attachment_codec_round_trips_slot_compounds()`, `attachment_persists_per_player_on_fake_host()`, and `attachment_transaction_rollback_restores_previous_slots()`.
  - `console_status_command_reports_upstream_slot_metadata()`, `run_mod_command_dispatches_and_ignores_foreign_roots()`, and `invalid_slot_argument_in_equip_and_unequip_reports_error()`.
  - `place_provider_handles_unknown_keys_cleanly()`.
  - `eligibility_checks_canonical_items_and_rejects_foreign()`.
  - `place_provider_insert_extract_enforces_single_grid_and_eligibility()` (max 1 insert, ineligible rejected, occupied blocked, independent slots, wrong-item/zero/unknown extract rejected, valid extract clears slot).
  - `equip_unequip_and_find_lifecycle_on_fake_host()` (bounds, stack count > 1 rejected, ineligible rejected, occupied rejected, `find_eligible_player_references` & filtered `find_player_references`, unequip & empty errors).
  - `stack_split_preserves_remainder_for_equip_command()`.

## Live Headless Spec (`tests/headless_spec.json`)

- `rscurios status` -> asserts full header metadata (`order=5`, `size=2`, `display="Refined Storage"`, `icon`, `factory`, `tag`) and both empty slot lines.
- `rscurios find` -> asserts `0 matching slot references`.
- `rscurios equip 0` (empty hand) -> asserts prompt for eligible grid item.
- `rscurios unequip 0` (empty slot) -> asserts `slot[0] is empty`.
- `rscurios clear` -> asserts `cleared 0 slot(s), kept 0 slot(s)`.
- `give @s minecraft:dirt 1` + `assert_inventory` + `rscurios equip 0` -> asserts `minecraft:dirt is not eligible for refinedstorage_curios_integration (expected tag curios:refinedstorage_curios_integration)`.
- Forbidden log patterns cover mod load failure, panics, and both `Failed to load tag` / `Couldn't load tag` for `curios:refinedstorage_curios_integration`.

## Known Gaps (Horizon 0342a42)

1. No upstream `curios` inventory GUI, `CuriosApi.getCuriosInventory`, or `curios:slots`/`curios:entities` datapack loader.
2. No upstream `refinedstorage` mod or `RefinedStorageApi` registry to attach the provider/factory into yet.
3. Upstream required RS item tag entries normalized to `"required": false` and emitted via `Hooks::data_pack_files` until `refinedstorage` and `refinedstorage_quartz_arsenal` are ported.
