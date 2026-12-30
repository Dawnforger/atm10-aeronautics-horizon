# Testing: Create: Numismatics (`numismatics`)

## Verification Run (`check.sh`)

Command:
```bash
bash /home/dawn/Documents/Claude/atm10a-horizon-ports/ports/numismatics/check.sh
```

Results (2026-12-28):
- **1/4 Logic tests (`tests/logic/`):** 13 passed, 0 failed (`cargo test --offline`)
  - `mod_id_and_block_ids_valid`
  - `coin_values_match_upstream` (Spur=1, Bevel=8, Sprocket=16, Cog=64, Crown=512, Sun=4096; rarities & glyphs)
  - `coin_conversion_and_breakdown` (`convert`, `closest` tie-breaking, greedy breakdown, formatting)
  - `coin_lookup_case_insensitive_and_plural`
  - `parse_all_48_card_items` (16 dye colors × 3 card kinds)
  - `bank_account_overflow_and_deduct` (`MAX_STANDARD_BALANCE = 1_073_741_823` overflow into `additional_balance`, force-drain clamping)
  - `sub_account_limits_and_authorization` (`TrustedPlayers`, `TrustedAutomation`, spending limits, removal)
  - `ledger_transfer_and_serialization_roundtrip` (transfers, `pay_all`, admin mode, Blaze Banker, depositors, vendors, salepoints)
  - `depositor_vendor_and_salepoint_rules` (exact/overpayment change, lock, Sell/Buy/Creative vendor, salepoint comparator signal clamping)
  - `facing_and_command_parsing`
  - `subaccount_and_machine_command_parsing` (subaccount add/list/limit/reset + empty-label rejection; depositor price/coin; vendor price/mode; salepoint price/target)
  - `ledger_escaping_errors_and_banker_ids` (deterministic FNV banker IDs, `%`/space/`-` roundtrip, malformed line rejection, `VendorMode::toggle`)
  - `coin_edge_cases_and_salepoint_bounds` (saturating `to_spurs`, formatting boundaries, salepoint `0..=15` clamping)
- **2/4 FakeHost SDK tests (`mod/`):** 5 passed, 0 failed (`cargo test --offline`)
  - `registers_cleanly_on_fake_host`
  - `commands_pay_view_deduct_admin_and_persist` (executes `/numismatics pay`, `view`, `deduct`, `toggle_admin_mode`, atomic save to `world_dir/numismatics/bank.txt`, reload verification)
  - `ownership_check_protects_depositor_and_vendor`
  - `subaccount_machine_config_and_id_arg_commands` (verifies all 30 `COMMANDS` placeholders use `<name:kind>`, non-op denial on `pay`, `pay_all` with `CommandArgumentValue::Id`, sub-account `add`/`list`/`limit`/`reset`, depositor/vendor/salepoint ownership protection, `view player`, `view banker`)
  - `optional_data_gates_create_recipes_and_advancements` (verifies 38 gated recipes + 54 gated recipe advancements = 92 entries in `optional_data::CREATE_DATA`, zero `///`, and 26.4.1 `"recipes"` keys)
- **3/4 Content build (`tools/build_content.py`):**
  - `data`: 128 copied, 0 skipped, 0 invalid JSON
  - `assets`: 234 extracted + 4 original procedural compat textures (`block/compat/*.png`) + original 3D `models/block/blaze_banker.json` + comprehensive `assets/minecraft/atlases/blocks.json` (`90` single entries)
  - Normalized 4 blockstate files (`y=360/450 -> 0/90`), 9 block models (repointed `create:block/*_casing` to `numismatics:block/compat/*` and `numismatics:block/shop/vendor/creative_casing`, fixed `block/block` parents, cleaned `#missing` faces in `salepoint.json`), pruned dead legacy models
  - Converted all **7 loot tables** to MC 26.4.1 schema (int `rolls`, no `bonus_rolls`, singular `condition:{type}`; `blaze_banker` drops `numismatics:banking_guide` standalone)
  - Converted all **54 recipes** to MC 26.4.1 flat string ingredients (`#tag` / `item`)
  - Fixed all **54 recipe advancements** (`crafting///` -> `crafting/`, `"recipe"` -> `"recipes"`) and switched the **3** custom NeoForge builtin advancement triggers (`money_laundering`, `is_this_legal`, `questionable_investment`) to `minecraft:impossible` (parent chain preserved, 0 unknown-trigger log errors)
  - Gated all **38 `create:*`-dependent recipes + all 54 recipe advancements** in `mod/src/optional_data.rs` via `Hooks::data_pack_files` (cached `has_create` in `register()`); kept **16** create-free `id_card` recipes + **4** gameplay advancements active with **18** minimal `replace:false` `data/c/tags/item/` tag files so 0 `create:*` refs remain in active `data/`
  - Horizon 26.4.1 declarations: **7 blocks**, **55 non-block items**, **62 creative tab entries**, **62 item model definitions**
  - `NOTICE` synced into `mod/NOTICE` and bundled inside `.hmod`
- **4/4 Pack & check `.hmod`:**
  - `cargo-horizon-mod build` + `cargo-horizon-mod check`: **PASS** (0 errors, 0 warnings)
  - Output: `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/numismatics.hmod`
  - Size: 441,748 bytes | SHA-256: `8e691456a75cee90f86c43bad0721debc643b1da6681bb0132462ae20eed491c`
  - `NOTICE` bundled at archive root; `asset_ns=['minecraft', 'numismatics']`, `data_ns=['c', 'minecraft', 'numismatics']`
  - Nightly compatibility: **portable**

## Texture Audit (`scaffold/texture_audit.py numismatics`)
- `tex=100% ok=True blk=7/7 itm=62/62 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0` (up from `73% ok=False`, 22 missing textures resolved with zero Create ARR assets copied).

## Bug Fixes Applied During Deep Audit
- **Free-money bug** in `DepositorPart::use_item_on` and `BlazeBankerPart::use_item_on`: moved `consume_hand` before `ledger.pay`.
- **Item duplication / silent stock wipe** in `VendorPart::use_item_on`: consumed held stack before adding vendor stock for non-creative vendors; refused switching `selling_item` while stock > 0.
- **Non-atomic vendor trades** in `VendorPart::use_without_item`: Sell mode aborts/restores if inventory cannot fit items; Buy mode verifies full extraction before paying Spurs.
- **Block break cleanup** in `break_block`: refunds stored stock on non-creative vendor break and clears stale `bankers` position mapping (preserving account for bound cards).
- **Upgraded interactions**: `BankTerminalPart` supports `AuthorizedCard` inspection & quick coin deposit; `SalepointPart` supports Bank Card purchase queuing & owner sneak-clear.
- **Commands**: registered all 4 sub-account + 9 machine-config commands (`COMMANDS` = 30 entries, all `<name:kind>`), accepted both `CommandArgumentValue::String` and `CommandArgumentValue::Id`, gated `pay`/`deduct`/`pay_all`/`toggle_admin_mode` on `PermissionLevel::Gamemasters`, and resolved dimensions via `command_dim` (supporting `execute in` and avoiding `Packages`-phase panics in `FakeHost`).

## Headless Live Verification
- Updated spec at `tests/headless_spec.json` using open-air `y=100` (with `fill` air clearance), placing & asserting all **7 declared blocks** with exact states, **`loot give @s mine` drop assertions for all 7 blocks**, coins/cards `give`, and economy/subaccount/machine-config commands (`pay`, `view`, `bank deposit`, `bank withdraw`, `bank subaccount add|list|limit`, `depositor price`, `vendor mode`, `salepoint price`, `toggle_admin_mode`), plus strict `forbidden_log_patterns` including `invalid data file data/numismatics/`.
- Status: `pending_reverify` (serialized through `@verifier`).

## Known Gaps
See `STATUS.json["gaps"]` for the complete list of Horizon 0342a42 API limitations and unported secondary features.
