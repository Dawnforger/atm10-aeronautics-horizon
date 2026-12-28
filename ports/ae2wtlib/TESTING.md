# Testing Report: AE2WTLib (`ae2wtlib`)

- **Source jar:** `ae2wtlib-19.5.1.jar` (MIT, bundled `ae2wtlib_api-19.5.1.jar`)
- **Target:** Horizon Nightly `nightly-2026-12-25-0342a42` (MC `26.4.1`)
- **Asset policy:** `PERMISSIVE_EXTRACT`
- **Build status:** `check_passed` (0 warnings, portable native `.hmod`)
- **Output artifact:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/ae2wtlib.hmod` (72,314 bytes, SHA-256 `7cb4e3b7889b97d59253d8cea140ddc8d74f69a329431700c3eb8fe1664a914c`)
- **Parity estimate:** `62%`

## Verification Runs

### `bash ports/ae2wtlib/check.sh` — PASS (exit 0)

1. **Pure-Rust logic tests (`tests/logic`):** **12 passed, 0 failed** (0 warnings)
   - `mod_id_and_item_ids_valid`
   - `config_defaults_and_clamping` (`magnet_card_range = 16.0`, clamp `[0.0, 128.0]`, `always_show_terminal_selector = false`)
   - `magnet_mode_bitmask_and_byte_roundtrip` (`INVALID=-2`, `NO_CARD=-1`, `OFF=0`, `PICKUP_INVENTORY=1`, `PICKUP_ME_NO_MAGNET=2`, `PICKUP_ME=3`)
   - `magnet_hotkey_exact_cycle_order` (`OFF -> INV -> ME -> ME_NO_MAGNET -> OFF`)
   - `magnet_filter_and_scan_skip_rules`
   - `magnet_bounds_and_range_check`
   - `terminal_set_cycling_forward_and_backwards`
   - `quantum_link_decision_tree_and_power_drain` (`22.5 AE/t` quantum drain & recharge)
   - `angle_helper_matches_upstream_math` (`AngleHelper` radial wheel bearing/coords/sector)
   - `restock_and_stow_math`
   - `terminal_state_upgrades_filters_merge_and_codec_roundtrip`
   - `combine_and_upgrade_recipe_rules`
2. **Horizon SDK / `FakeHost` tests (`mod`):** **6 passed, 0 failed** (0 warnings)
   - `registers_cleanly_on_fake_host`
   - `declares_all_five_items_and_component_type`
   - `registers_all_commands` (15 usages under `/ae2wtlib`)
   - `config_range_command_updates_shared_state` (including clamping to `128.0`)
   - `state_component_roundtrips_nbt_string` (`Tag::String` <-> `JavaString`)
   - `decodes_all_extracted_wut_recipes` (all 3 `ae2wtlib:combine` + 3 `ae2wtlib:upgrade` JSONs)
3. **Content generation (`tools/build_content.py`):**
   - `data={'copied': 23, 'skipped_cond': 0, 'skipped_recipe_type': 0, 'invalid_json': 0}`
   - `assets=41` (plus 5 MC 26.4.1 `assets/ae2wtlib/items/*.json` definitions)
   - `recipes={'shaped': 4, 'shapeless': 1, 'combine': 3, 'upgrade': 3, 'other': 0}` (converted to MC 26.4.1 bare-string ingredients)
   - `api_lang_merged=25` (merged `ae2wtlib_api` `chat.ae2wtlib.*` keys)
4. **Pack & check (`cargo-horizon-mod build` / `check`):**
   - `ae2wtlib 0.1.0-alpha.1` built as **portable** native `.hmod` against SDK `0342a42`.

## Live Headless Spec (`tests/headless_spec.json`)

Pending wave-level `horizon-launcher native-build` (not invoked by worker per instructions). Spec exercises:
- `/give @p ae2wtlib:wireless_universal_terminal`, `ae2wtlib:quantum_bridge_card`, `ae2wtlib:magnet_card`
- `/ae2wtlib status`
- `/ae2wtlib upgrade quantum`
- `/ae2wtlib link 123456`
- `/ae2wtlib restock`
- `/ae2wtlib config range 24`

## Known Gaps (Horizon `0342a42` / Ecosystem)

- **Upstream `ae2` not yet ported:** Live `MEStorage`/`IGrid` insertion (`PICKUP_ME`), `Locatables.quantumNetworkBridges()`, `ae2:wireless_crafting_terminal`, crafting recipes referencing `ae2:*` items, and AE2-backed terminal GUIs (`WCTScreen`, `WETScreen`, `WATScreen`, `MagnetScreen`, `TrashScreen`, `WirelessTerminalSettingsScreen`).
- **Curios API:** Not available in Horizon `0342a42`; terminals are discovered from hotbar (priority), offhand, and main inventory.
- **Mixins / Client HUD:** `AEItemsMixin`, `ServerPlayerGameModeMixin`, `ServerPlayerMixin`, `GuiMixin`, `MinecraftMixin` cannot be injected directly; pick-block, restock, cycling, filter editing, and magnet toggling are exposed via `/ae2wtlib` commands and sneak+right-click item actions.
