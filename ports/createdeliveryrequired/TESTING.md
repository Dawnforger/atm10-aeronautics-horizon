# Testing — Create Aeronautics: Delivery Required

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (9/9 passed, 0 warnings) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (8/8 passed, 0 warnings) |
| 3 | Content build (`tools/build_content.py`, `ARR_USE_JAR`) | Content | PASS (5 blocks, 2 items, 5 loot tables, 6 recipes, `[[jar]]` client-only `assets/createdeliveryrequired` wired via `use-jar`) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS (`44073` bytes, SHA-256 `38c00e3516e93c7d0451b37d73519c9f20576960cdebc581a34adf0258422da6`, `native-1/0342a42bd8279d6d5ba4b06ef6f3271b797f5667`, portable, `jar createdeliveryrequired 1.0.2 (2a19b78b3f6f): verified`) |
| 5 | `texture_audit.py createdeliveryrequired` | Static | PASS (`tex=100% ok=True blk=5/5 itm=7/7 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`) |
| 6 | Headless `horizon-client --headless --control` | Live | Pending verifier run (`tests/headless_spec.json` updated to be idempotent on a persistent world: open-air `y=100` over `y=99` stone floor, all 5 declared blocks + immediate `loot give @p mine` & `assert_inventory`, both standalone items, `/cadr` commands, strict forbidden log patterns) |

## Deep Parity & Schema Audit Fixes
- **Critical pricing table fix**: Restored `minecraft:diamond` (`100`) and `minecraft:emerald` (`80`) in `mod/src/rules.rs` (`DEFAULT_CONTRACT_PRICES`, `DEFAULT_MARKET_PRICES`, `VANILLA_PRICED_ITEMS`), `mod/src/lib.rs`, and `tests/headless_spec.json` — verified all 38 entries against `ContractPricing.class` bytecode via `javap -c -p`. Previously they were corrupted to `minecraft:diamond_block` / `minecraft:emerald_block`, which broke `tests/logic::pricing_table_and_multipliers`.
- **MC 26.4.1 loot table schema fix**: Removed `"bonus_rolls": 0.0` from all 5 generated block loot tables in `tools/build_content.py` (`rolls` is integer `1`).
- **Item stack size parity**: Fixed `delivery_marker` `max_stack_size` from `16` to `1` in `tools/build_content.py` (matches upstream `ModItems.java` `stacksTo(1)`).
- **P2P Link & Terminal ownership + cascade cleanup**:
  - `P2PLinkBlockPart` right-click no longer overwrites another player's link owner; now denies non-owners with `[CDR] Only the owner of this P2P Link may modify it.` (matching upstream `P2PLinkBlock.useWithoutItem`). Unbound links (e.g. from `/setblock`) bind on first interact.
  - Added `DeliveryWorldState::remove_p2p_link_at` called from `player_destroyed_block` to cancel all `p2p_requests` and `p2p_listings` referencing the broken link's `link_id` (matching upstream `P2PLinkBlock.onRemove`).
  - `P2PTerminalBlockPart` now records `set_placed_by` owner in `terminal_owners`, enforces ownership on right-click, and cleans up on `player_destroyed_block` (matching upstream `P2PTerminalBlock`).
- **Admin Market permission parity**: `open_admin_market` now allows players who are Creative **or** have `player.permission_level(&*host) >= 2` (matching upstream `AdminBlock.openAdmin`).
- **Idempotent headless spec**: Replaced `y=64` placements and non-idempotent zone creation with open-air `y=100` over solid `y=99` stone floor, all 5 declared blocks + immediate `loot give @p mine` + `assert_inventory`, both standalone items, `cadr zones clear -> create -> list -> clear`, diamond/emerald/fluid/potion/config/debugxp/reset/offers/market checks, and forbidden log patterns for load errors, panics, invalid data files, missing textures/models, and schema warnings.
