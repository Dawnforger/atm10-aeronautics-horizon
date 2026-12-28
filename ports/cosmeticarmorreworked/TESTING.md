# Testing — CosmeticArmorReworked

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | **PASS (16/16)** — slot mapping, `MIN_SLOTS=11`, `ModConfigs` defaults & encode/decode, `hex_encode`/`hex_decode`, display precedence, skin-armor mask, hidden flags, `/clearcosarmor` & `/coshat` messages, death-drop split/offset/velocity & `drain_all_for_death`, persistence roundtrip & resilience, `SyncMessage` (`SlotMask`/`HiddenFlag`/`SetClientDisabled`/`CosSlot`/`ToggleClientDisabled`) + `ClientRequest` codecs & `ClientCache`, `classify_menu_click`, `screen_button_rects` |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | **PASS (8/8)** — command registration (including `cosarmor gui`, `clearcosarmor` lvl 2, `coshat` lvl 0), `clearcosarmor`/`cosarmor status`, `hide`/`show`/`flag`/`toggle` with wire payload capture assertions, `coshat` config disable, `ClientCache` `CosSlot`/`ToggleClientDisabled`/logout reset, menu action visibility & PVP toggle, screen button rect filtering, binary codec roundtrips |
| 3 | `cargo-horizon-mod build` + `check` | Package | **PASS** — `cosmeticarmorreworked.hmod` (37,110 bytes, SHA-256 `eb8c3654a5c44dccb255c5aa5b66900fa7d38983ed6bd34313cbdf849ee3249e`, portable Nightly compatibility, 0 warnings, 0 upstream ARR assets bundled) |
| 4 | Headless `horizon-client --headless --control` smoke | Live | **pending** — spec ready at `tests/headless_spec.json` (`status`, `hide head`, `status`, `show head`, `flag curios ring true`, `toggle` off/on, `clearcosarmor`); awaits wave-level `horizon-launcher native-build` |

## Changes Verified in This Pass
- Fixed `mod/horizon-mod.toml`: removed duplicate `namespaces = ["cosmeticarmorreworked"]` (Horizon implicitly owns `id`).
- Implemented lossless NBT/data-component persistence in `mod/src/game.rs` via `ItemStack::to_saved_nbt` / `from_saved_nbt` + `Tag::to_network_bytes` / `from_network_bytes` + `rules::hex_encode`/`hex_decode` and removed the `OnceLock` `Box::leak` registry cache.
- Added `cosmeticarmorreworked:c2s` (`play_to_server`) channel, `open_cosarmor` key mapping (`Registrar::register_key_mapping`), survival/creative inventory overlay buttons (`screen_widgets` + `screen_widget_click` at exact `ModConfigs` offsets), and a 9-slot chest cosmetic armor GUI menu (`open_menu`, `menu_set_items`, `menu_clicked`, `menu_closed`, `/cosarmor gui`).
- Upgraded `SyncMessage` with `CosSlot` and `ToggleClientDisabled`, fixed `living_drops` to pass real `old` stacks to `mod_slot_changed` and broadcast clears, and added `Config::encode`/`Config::decode` loading from `<world_dir>/cosmeticarmorreworked/config.txt`.
- Verified ARR compliance: `.hmod` contains only `Cargo.toml`, `Cargo.lock`, `horizon-mod.toml`, `src/{game,lib,rules}.rs`, and `uses.json`.
- Verified `features = ["testing"]` remains only in `[dev-dependencies]`.

## Known Horizon 0342a42 API Gaps
- `render_worn_equipment` only hides/tints vanilla armor (`EquipmentRender`); it cannot replace the `ItemStack` passed to `HumanoidArmorLayer` to visually draw a different armor set.
- `ARR_USE_JAR`: custom GUI texture (`cosarmorinventory.png`) and upstream lang files are omitted; clean-room menu + Horizon button art are used instead.
- `FakeHost` does not implement `send_payload_to_players` / `player_send_payload`; `game.rs` routes sends through a `#[cfg(test)]` thread-local capture buffer.
