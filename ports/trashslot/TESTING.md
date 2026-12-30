# Testing Report: TrashSlot (`trashslot`)

- **Source jar:** `trashslot-neoforge-1.21.1-21.1.11.jar` (All Rights Reserved -> `ARR_USE_JAR`, SHA-512 `8e56e3bd91536a3393500c32badcfb43912bc2a262e2d98348e38fe25604973c23e3923c041903b0f64252e5ff3a6ef43e333f71b4c31b127de8c51014dbf9cc`)
- **Target:** Horizon Nightly `0342a42bd8279d6d5ba4b06ef6f3271b797f5667` (MC 26.4.1)
- **Mode:** `native` (`portable` nightly compatibility)
- **Declared content:** `0` blocks, `0` items, `0` data files, `0` bundled assets (`ARR_USE_JAR`)
- **Artifact:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/trashslot.hmod` (38,717 bytes, SHA-256 `23f91dd39d14a71e1489cb93bd3bda7c6e2ff44e2c9dd0e03b9864b80c346af1`)

## Deep-Audit Fixes (This Pass)

Decompiled the upstream ATM10A jar (`trashslot-neoforge-1.21.1-21.1.11.jar`) and fixed 7 concrete parity gaps:

1. **Exact `SlotRenderStyle` geometry (`mod/src/rules.rs`)**: fixed `render_height()` (`31` vs `32` for left/right styles), `slot_offset()` (`(13, 7)` / `(-1, 7)` for left/right center & top), and `render_offset()` (`(7, -3)` / `(-4, -3)` for left/right bottom).
2. **Exact `ChestContainerLayout$1` Y nudge (`mod/src/rules.rs`)**: `-1` applied only to `AttachBottomCenter`, `AttachBottomLeft`, `AttachBottomRight`, `AttachLeftBottom`, `AttachRightBottom` (was erroneously applied to all 6 left/right styles).
3. **Full `ItemStack` NBT + provenance persistence (`mod/src/game.rs`, `mod/src/lib.rs`)**: switched trash slot storage to `ItemStack::to_saved_nbt` / `ItemStack::from_saved_nbt` (with legacy `{id, count}` fallback), preserving enchantments, damage, custom names, lore, nested contents, and Horizon provenance IDs across trash, right-click split, untrash, `delete_from_slot`, `/trashslot trash`, and `/trashslot restore`.
4. **Strict stale-click cursor matching (`mod/src/rules.rs`, `mod/src/lib.rs`)**: `expected_item_matches` now rejects `None` vs `Some` and `Some` vs `None` mismatches in survival (preventing stale clicks from deleting a newly picked-up item or untrashing onto an empty cursor), re-syncs the stored stack on mismatch, and preserves creative cursor-clear fallback when `expected_item == None`.
5. **Component-aware `delete_all` & guaranteed sync (`mod/src/lib.rs`)**: `Shift+Delete` now compares `other.is_stackable_with(&target_stack)` (matching upstream `ItemStack.isSameItemSameComponents`), skips `None` slot backings, and always replies with `ContentMessage` after handling `DeleteFromSlot`.
6. **Upstream hint texts, durations & keybind guards (`mod/src/rules.rs`, `mod/src/lib.rs`)**: matched upstream `en_us.json` strings and `TrashSlotGuiHandler` durations (`800ms` for `DeletedWhileHidden`, `1000ms` for `DeletionDenied`, `5000ms` for others); suppressed `ToggleOn` when `toggle` is unbound; guarded `toggle`/`delete`/`delete_all` against `key.keyboard.unknown`; checked `MenuSlotBacking::CraftResult` client-side before cancelling/sending `DeleteFromSlot`.
7. **Command `<item:id>` handling (`mod/src/lib.rs`)**: `read_item_arg` accepts `CommandArgumentValue::Id(Identifier)` in addition to `String` and `Item`.

## Checks Run

1. **Pure-Rust Logic Tests (`tests/logic/`)**: **17 passed, 0 failed** (up from 13)
   - Added: `slot_render_style_matches_upstream_exact_geometry`, `expected_item_matches_is_strict_outside_creative_fallback`, `hint_texts_and_durations_match_upstream`, `save_state_persists_per_container_toggle_lock_and_position`.
2. **Horizon SDK / FakeHost Tests (`mod/`)**: **8 passed, 0 failed** (up from 5)
   - Added: `command_accepts_id_variant_and_rejects_duplicates_and_invalid_ids`, `command_status_and_console_player_guards`, `command_prefix_does_not_shadow_subcommands`.
   - Upgraded `content_payload_handler_updates_and_clears_client_state` to invoke `ContentPayloadHandler::handle` directly (including clear and malformed payload rejection).
3. **Content Build (`tools/build_content.py`)**: **OK** (`ARR_USE_JAR` respected — 0 upstream textures/models/sounds/lang files extracted or bundled).
4. **Texture Audit (`scaffold/texture_audit.py trashslot`)**: `tex=100% ok=True blk=0/0 itm=0/0 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`.
5. **Native Build (`cargo-horizon-mod horizon-mod build`)**: **OK** — 0 warnings, native `.so` built for `0342a42bd827`, `.hmod` portable (`38,717` bytes).
6. **`cargo-horizon-mod horizon-mod check`**: reported `error: jar trashslot 21.1.11 (8e56e3bd9153): not found by SHA-512` because `check` queries Modrinth by SHA-512; Modrinth hosts a separately built `21.1.11+neoforge-1.21.1` (`4d3b7e5a1038...`), whereas the ATM10A jar (`8e56e3bd9153...`) is staged locally in `~/.local/share/horizon/jars/` and matches `horizon-mod.toml` verbatim.

## ARR Audit

Verified `dist/trashslot.hmod` contains only 7 entries:
- `Cargo.lock`, `Cargo.toml`, `horizon-mod.toml`, `src/game.rs`, `src/lib.rs`, `src/rules.rs`, `uses.json`

`mod/assets/` and `mod/data/` contain 0 files. `features = ["testing"]` is in `[dev-dependencies]` only. Zero foreign compat namespaces declared in `horizon-mod.toml`.

## Headless Live Verification Spec

Expanded `tests/headless_spec.json` (27 steps) exercising:
- `/trashslot` status output (`[TrashSlot] slot=empty`)
- `/trashslot deny list` (empty and populated)
- `/trashslot trash 99` out-of-range refusal
- `/trashslot trash 0` (destroying 16x cobblestone in creative)
- `/trashslot clear` (already empty)
- `/trashslot restore` (disabled in creative/instant mode)
- `/trashslot deny add minecraft:cobblestone` + duplicate refusal + `/give` + trash refusal + `/trashslot deny remove`
- `/trashslot instant true` / `false`
- `forbidden_log_patterns`: `failed to load mod.*trashslot`, `panicked at.*trashslot`, `recipes: invalid ingredient`, `invalid data file`.

Note: `declared_blocks = 0` (no visual block check required).

## Documented Gaps

- `ClientHost::screen_menu()` returns `None` on the creative screen in Horizon `0342a42`, so `Delete`/`Shift+Delete` keybinds do not target individual creative slots.
- `PlayerRef::player_container_menu()` excludes crafting tables, merchants, workstations, lecterns, and mounts in Horizon `0342a42`.
- Per-container saved slot layout/visibility/lock state is session-scoped in memory; boolean config toggles persist via `register_setting` and the player's trash slot stack persists with full NBT+provenance via `player_persistent_data`.
- Server `deletion_deny_list` is enforced authoritatively server-side; client hover preview checks `#trashslot:cannot_delete` only.
- `cargo-horizon-mod check` returns Modrinth 404 on the CurseForge ATM10A jar SHA-512 (`8e56e3bd9153...`); the jar is staged locally in `~/.local/share/horizon/jars/`.
- Upstream Java API events (`ItemTrashedEvent`, `ItemUntrashedEvent`, `TrashSlotEmptiedEvent`) and `TrashSlotSaveState.default.json` presets are not exposed.
