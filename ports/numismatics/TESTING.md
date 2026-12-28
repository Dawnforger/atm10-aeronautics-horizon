# Testing: Create: Numismatics (`numismatics`)

## Verification Run (`check.sh`)

Command:
```bash
bash /home/dawn/Documents/Claude/atm10a-horizon-ports/ports/numismatics/check.sh
```

Results (2026-12-27):
- **1/4 Logic tests (`tests/logic/`):** 10 passed, 0 failed (`cargo test --offline`)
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
- **2/4 FakeHost SDK tests (`mod/`):** 3 passed, 0 failed (`cargo test --offline`)
  - `registers_cleanly_on_fake_host`
  - `commands_pay_view_deduct_admin_and_persist` (executes `/numismatics pay`, `view`, `deduct`, `toggle_admin_mode`, atomic save to `world_dir/numismatics/bank.txt`, reload verification)
  - `ownership_check_protects_depositor_and_vendor`
- **3/4 Content build (`tools/build_content.py`):**
  - `data`: 128 copied, 0 skipped, 0 invalid JSON
  - `assets`: 234 extracted + 1 vanilla atlas override (`assets/minecraft/atlases/`)
  - Normalized 4 blockstate files (`y=360/450 -> 0/90`) and 3 block models (`block/block -> minecraft:block/block`); pruned 2 unreferenced dead legacy models (`creative_register.json`, `shop_vault.json`)
  - Horizon 26.4.1 declarations: 7 blocks (with exact `state_properties`/`default_state`), 55 items, 62 creative tab entries, 62 item model definitions
  - Valid `icon.png` (256×256, 60,847 bytes)
- **4/4 Pack & check `.hmod`:**
  - `cargo-horizon-mod build` + `cargo-horizon-mod check`: **PASS** (0 errors, 0 warnings)
  - Output: `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/numismatics.hmod`
  - Size: 463,769 bytes | SHA-256: `302775dc056858fcd7dc5f506e5b62fc99f545e97eeafb95de9379fa7a5cf38e`
  - Native library built: `libnumismatics.so`
  - Nightly compatibility: **portable**

## Headless Live Verification

- Spec ready at `tests/headless_spec.json` covering:
  - `give @s numismatics:cog 2` + `assert_inventory`
  - `give @s numismatics:white_card 1` + `assert_inventory`
  - `setblock 0 64 2 numismatics:bank_terminal[facing=north]` + `assert_block`
  - `setblock 1 64 2 numismatics:andesite_depositor[facing=north,locked=false]` + `assert_block`
  - `numismatics pay @s 2 crown` + `assert_message` (`1,024`)
  - `numismatics view` + `assert_message` (`2 Crowns`)
  - `numismatics bank deposit 2 cog` + `assert_message` (`128`)
  - `numismatics toggle_admin_mode` + `assert_message` (`enabled`)
- Status: `pending_wave_native_build` (not run directly per orchestrator rule avoiding concurrent `native-build` collisions on `atm10a-test`).

## Known Gaps

See `STATUS.json["gaps"]` for the complete list of Horizon 0342a42 API limitations and unported secondary features.
