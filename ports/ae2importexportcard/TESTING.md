# Testing: AE2 Import Export Card (`ae2importexportcard`)

- **Mode:** `native` (`PERMISSIVE_EXTRACT`, MIT license)
- **Target:** Horizon `0342a42bd8279d6d5ba4b06ef6f3271b797f5667` (MC `26.4.1`, mixins `4b21053b491513f3991272cca1898e39889de06c`)
- **Output:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/ae2importexportcard.hmod` (391,551 bytes, SHA-256 `44a482aed7d8a10cefcb46deb35d185adcc419d412bb0b936ab7a9a4867ccc08`, portable nightly compatibility)
- **Parity:** ~58% (honest estimate — see gaps below)

## Verification Results

Run `bash /home/dawn/Documents/Claude/atm10a-horizon-ports/ports/ae2importexportcard/check.sh`:

1. **Pure logic tests (`tests/logic`):** **10/10 passed** (0 warnings)
   - `constants_match_upstream_bytecode`
   - `identifier_validation`
   - `card_kind_and_slot_mapping`
   - `upgrade_type_and_compatibility_limits`
   - `filter_matching_whitelist_blacklist_and_fuzzy`
   - `block_picker_clamping_stepping_and_decisions`
   - `capacity_gates_filter_count`
   - `import_export_planning_and_buffer_conservation`
   - `server_config_blocklists`
   - `filter_and_curio_string_roundtrips`
2. **FakeHost SDK tests (`mod`):** **5/5 passed** (0 warnings)
   - `registers_cleanly_on_fake_host`
   - `commands_register_expected_usages` (17 `/ae2iec` command usages)
   - `network_buffer_state_conserves_items_across_calls`
   - `card_config_roundtrips_through_item_components` (all 4 upstream data component IDs)
   - `console_command_is_politely_rejected`
3. **Content build (`tools/build_content.py`):**
   - Extracted 3 shaped recipes (`data/ae2importexportcard/recipe/{import_card,export_card,block_picker_card}.json`)
   - Extracted 40 assets across `ae2importexportcard` and `ae2` (textures, models, 9 langs, guide diagrams, screen JSONs)
   - Emitted 3 Horizon 26.4.1 item declarations (`max_stack_size: 1`), 3 `assets/ae2importexportcard/items/*.json` definitions, and `data/ae2importexportcard/horizon/creative_tab/ae2importexportcard_tab.json`
4. **Pack & check (`cargo-horizon-mod build` + `check`):**
   - Passed with zero warnings; native `.so` compiled cleanly against pinned SDK `0342a42`
   - `features = ["testing"]` is strictly in `[dev-dependencies]` of `mod/Cargo.toml`
5. **Headless live test:** `pending_wave_native_build` (orchestrator runs wave-level `native-build`; spec prepared in `tests/headless_spec.json` covering `/give` of all 3 cards, `/ae2iec status`, `/ae2iec import slot 0 true`, `/ae2iec export slot 1 32`, `/ae2iec picker amount 16`, and `/ae2iec config show`).

## Known Gaps

- Upstream JVM mixins (`MEStorageMenuMixin`, `MEStorageScreenMixin`, `WirelessTerminalItemMixin`, `AbstractContainerScreenAccessor`, `SlotAccessor`, `MinecraftMixin`) cannot target AE2/`ae2wtlib` on Horizon 0342a42; live transfers use a strictly item-conserving per-player `NetworkBuffer`.
- AE2 styled GUIs (`UpgradeScreen`, `BlockPickerAmountScreen`, `CuriosSlotPanel`) are replaced with `/ae2iec` commands and right-click `ItemPart::use_item` readouts.
- `crafting_card` auto-crafting dispatch (`ICraftingPlan`) requires an AE2 crafting CPU grid.
- Optional mod compat (`curios`, `appflux`, `mekanism`) and `IFluidHandlerItem` fluid draining are absent on Horizon 0342a42; `selected_curio_slots`, `ServerConfig` energy/fluid blocklists, and fluid export rate rules are implemented in `rules.rs`.
- Upstream recipes reference `ae2:*` items which require an AE2 Horizon port to craft in survival.
- Upstream jar bundles `META-INF/jarjar/GrandPower-3.0.2.jar` (MIT, 8 classes) solely for `appflux` energy compat; omitted.
