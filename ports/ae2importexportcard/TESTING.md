# Testing: AE2 Import Export Card (`ae2importexportcard`)

- **Mode:** `native` (`PERMISSIVE_EXTRACT`, MIT license)
- **Target:** Horizon `0342a42bd8279d6d5ba4b06ef6f3271b797f5667` (MC `26.4.1`, mixins `4b21053b491513f3991272cca1898e39889de06c`)
- **Output:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/ae2importexportcard.hmod` (48,570 bytes, 43 entries, SHA-256 `877e1de3f4d84634045279392a6b72f8994030d20b2dadf9393d4f9676f6e025`, portable nightly compatibility)
- **Declared content:** **0 blocks**, **3 items** (`import_card`, `export_card`, `block_picker_card`, all `max_stack_size: 1`)
- **Texture audit:** `tex=100% ok=True blk=0/0 itm=3/3 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`
- **Parity:** ~64% (honest estimate — see gaps below)

## Deep Audit Fixes (vs. baseline 58% / tex 96%)

1. **Texture audit `96% ok=False` → `100% ok=True`:** Fixed all 3 item models (`models/item/{import_card,export_card,block_picker_card}.json`) from `"parent": "item/generated"` to `"parent": "minecraft:item/generated"` (LF-normalized), added `assets/minecraft/atlases/blocks.json` (`minecraft:single` for all 3 card textures), and updated `tools/build_content.py` so `check.sh` preserves these fixes and drops foreign `assets/ae2/*` files (`NAMESPACES = ['ae2importexportcard']`).
2. **MIT attribution inside `.hmod`:** Added `license = "MIT"` to `mod/horizon-mod.toml` (zero foreign namespaces) and copied `NOTICE` into `mod/NOTICE` so it ships inside `dist/ae2importexportcard.hmod`.
3. **MC 26.4.1 gated cross-mod recipes & advancements:** Moved the 3 AE2-dependent shaped recipes out of active `mod/data/ae2importexportcard/recipe/` into `optional_data/ae2/data/ae2importexportcard/recipe/` (converted from 1.21.1 `{"item": ...}` to 26.4.1 flat-string keys + `"category": "misc"`). Implemented `Hooks::data_pack_files` emitting all 3 recipes + 3 matching recipe-unlock advancements only when `ctx.mods().get("ae2").is_some()`.
4. **Bytecode-verified gameplay bug fixes (`javap -c -p` across 45 classes):**
   - **Self-import protection (`rules.rs`):** Added `is_protected_from_import` so an Import Card in Blacklist (Inverter) mode can never import itself or other cards into `NetworkBuffer`.
   - **Fuzzy export resolution (`rules.rs`, `lib.rs`):** Added `plan_export_slot_with_keys` mirroring `WirelessTerminalItemMixin.resolveExportKey` so Export Cards with a Fuzzy Card match buffered items by `FuzzyMode` while enforcing `ServerConfig` blocklists.
   - **Capacity downgrade pruning (`rules.rs`, `lib.rs`):** Added `CardConfig::prune_curio_slots_for_capacity` mirroring `UpgradeHost.onUpgradesChanged`, wired into `/ae2iec upgrade capacity <n>` for Export Cards.
   - **Curio clear persistence (`game.rs`):** `write_card_config` now always writes `ae2importexportcard:selected_curio_slots` even when empty so removing the last curio slot overwrites stale NBT.
   - **Block Picker parity (`game.rs`, `lib.rs`):** `inventory_contains_item` now scans all inventory slots (including armor/offhand) matching `BlockPickerHandler.contains`; `player_pick_item` only calls `set_selected_slot` when the free slot is in the hotbar (`0..9`).
   - **Error propagation (`lib.rs`):** `update_card`, `upgrade`, and `fuzzy` now check `player.set_inventory_slot` results before reporting success.
5. **ServerConfig TOML & commands:** Implemented `ServerConfig::{to_toml, default_toml, parse_toml}` matching upstream keys (`allowEnergyExport`, `blockedItems`, `blockedFluids`), wired `Hooks::{register_configs, config_loading, config_reloading}` (`ConfigKind::Server`), and expanded `COMMANDS` from 17 to 21 with `config {block_item,unblock_item,block_fluid,unblock_fluid}` (all `<name:kind>` placeholders).

## Verification Results

Run `bash /home/dawn/Documents/Claude/atm10a-horizon-ports/ports/ae2importexportcard/check.sh`:

1. **Pure logic tests (`tests/logic`):** **16/16 passed** (0 warnings)
2. **FakeHost SDK tests (`mod`):** **11/11 passed** (0 warnings)
   - `registers_cleanly_on_fake_host`
   - `commands_register_expected_usages_with_typed_placeholders` (21 `/ae2iec` usages)
   - `network_buffer_state_conserves_items_across_calls`
   - `card_config_roundtrips_through_item_components` (all 4 upstream data component IDs)
   - `console_command_is_politely_rejected`
   - `data_pack_files_gate_on_ae2_loaded` (0 files standalone, 6 files when `ae2` present)
   - `server_config_registers_loads_and_reloads`
   - `write_card_config_clears_removed_curio_slots`
   - `inventory_contains_item_scans_offhand_and_armor_slots`
   - `config_commands_update_server_config`
   - `run_player_cards_conserves_items_and_protects_cards_in_blacklist_mode` (reads `FakePlayer::slots` directly because `FakeHost` in Horizon `0342a42` does not implement `player_inventory_slots`/`player_set_inventory_slot`; full live mutation is covered in `tests/headless_spec.json`)
3. **Texture audit (`scaffold/texture_audit.py ae2importexportcard`):** `tex=100% ok=True blk=0/0 itm=3/3 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`
4. **Pack & check (`cargo-horizon-mod build` + `check`):** Passed with 0 warnings; portable native `.so`; `NOTICE` bundled inside `.hmod`; `features = ["testing"]` strictly in `[dev-dependencies]`.
5. **Headless live test:** Pending `@verifier` `wave_verify.py`. Spec updated in `tests/headless_spec.json` (`namespaces: ["ae2importexportcard"]`, full command walkthrough, strict `forbidden_log_patterns` including `invalid data file.*ae2importexportcard` and `skipped: recipe.*ae2importexportcard`).

## Known Gaps

- Upstream JVM mixins (`MEStorageMenuMixin`, `MEStorageScreenMixin`, `WirelessTerminalItemMixin`, `AbstractContainerScreenAccessor`, `SlotAccessor`, `MinecraftMixin`) cannot target AE2/`ae2wtlib` on Horizon `0342a42`; live transfers use a strictly item-conserving per-player `NetworkBuffer`.
- AE2 styled GUIs (`UpgradeScreen`, `BlockPickerAmountScreen`, `CuriosSlotPanel`) are replaced with `/ae2iec` commands and right-click `ItemPart::use_item` readouts.
- `crafting_card` auto-crafting dispatch (`ICraftingPlan`) requires an AE2 crafting CPU grid.
- Optional mod compat (`curios`, `appflux`, `mekanism`) and `IFluidHandlerItem` fluid draining are absent on Horizon `0342a42`.
- Upstream recipes reference `ae2:*` items; gated via `Hooks::data_pack_files` on `ctx.mods().get("ae2")` (and staged in `optional_data/ae2/`).
- Upstream jar bundles `META-INF/jarjar/GrandPower-3.0.2.jar` (MIT, 8 classes) solely for `appflux` energy compat; omitted.
