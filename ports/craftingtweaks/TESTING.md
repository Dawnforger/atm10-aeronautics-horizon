# Testing — Crafting Tweaks

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (20/20, 0 warnings) |
| 2 | Horizon SDK `FakeHost` / unit tests (`mod/`) | Integration | PASS (13/13, 0 warnings) |
| 3 | `tools/build_content.py` (ARR policy: no assets copied) | Content | PASS (`[ARR] Skipping asset extraction`) |
| 4 | `scaffold/texture_audit.py craftingtweaks` | Audit | PASS (`tex=100% ok=True blk=0/0 itm=0/0 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`) |
| 5 | `cargo-horizon-mod build` + `check` | Package | PASS (`craftingtweaks.hmod`, 40,521 bytes, 7 entries, SHA-256 `e1a2b80f5e5d7e1f977c5f755ce281373dc259d2f3ee9f39c73e78ff35f14c81`, portable `native-1`, `[[jar]]` SHA-512 verified) |
| 6 | Headless `horizon-client --headless --control` smoke | Live | Pending `@verifier` re-run (`tests/headless_spec.json`, 28 steps) |

## Deep Audit Fixes (vs `craftingtweaks-neoforge-1.21.1-21.1.11.jar`)
- **Cross-grid refill remapping & matrix dims (`rules.rs`, `lib.rs`):** Added `infer_matrix_dims` (2x2, 3x3, 5x5, 7x7, 9x9) and `remap_last_crafted_for_grid` so 2x2 recipes refill with proper row stride in 3x3 tables and 2x2-sized recipes crafted on 3x3 tables crop cleanly into 2x2 inventory grids; oversized recipes are rejected cleanly.
- **Button offset parity (`rules.rs`, `lib.rs`):** Added `button_offset_x` / `button_offset_y` to `GridSpec` and `compute_button_rects_with_offset`, applying `extendedcrafting:advanced_auto_table` `buttonOffsetY: 36` from upstream `craftingtweaks/grids/extendedcrafting_advanced_auto.json`.
- **Compression rule parity (`game.rs`, `rules.rs`, `lib.rs`):** Added `select_compress_rule` so `execute_compress` queries `max_stack_size` on the exact rule selected by `plan_compress` (not the first matching rule); added `cached_rules_initialized` so 0-rule recipe sets do not re-scan every tick; added shapeless 4x/9x identical-item compression classification in `game.rs`.
- **Balance/Clear/Hotkey safety (`rules.rs`, `lib.rs`):** Guarded `balance_grid` against over-stacked synthetic inputs (`total > max_room`); wired `grid_spec.phantom_items` into `plan_clear_clicks_with_phantom`; gated tweak hotkeys on `grid.{rotate,balance,clear}_enabled` and removed dead redundant `find_grid` check; cleared stale modifiers/pending/hover in `clear_stale_screen_state` when `screen_menu()` is `None`; checked `MenuSlotKind::Result` and live `menu.kind()` for right-click-crafts-stack.
- **Command & translation parity (`lib.rs`, `game.rs`):** Accepted both `CommandArgumentValue::Id` and `CommandArgumentValue::String` for `<item:id>`; moved `denylist add`/`remove` ahead of bare `denylist` in `COMMAND_USAGES`; returned clear feedback messages for invalid `mode` / `denylist` arguments instead of silent fallthrough; added 6 clean-room `tooltip.craftingtweaks.*` keys (37 total runtime `en_us` keys).

## Verification Notes
- `declared_blocks = 0`, `mod/assets/` and `mod/data/` are empty; `.hmod` contains only `Cargo.lock`, `Cargo.toml`, `horizon-mod.toml`, `src/game.rs`, `src/lib.rs`, `src/rules.rs`, and `uses.json`.
- `features = ["testing"]` is declared only in `[dev-dependencies]` of `mod/Cargo.toml`.
- `tests/headless_spec.json` (28 steps) covers `status`, `debug` toggle, `mode` (`hotkeys`, `buttons`, `disabled`, invalid `bogus`, `default`), `denylist add/show/remove`, `grids`, and `refill`, and forbids `failed to load mod.*craftingtweaks`, `panicked at.*craftingtweaks`, `recipes: invalid ingredient`, and `invalid data file`.
- Note: `FakeHost` does not implement `ClientHost::screen_menu` in Horizon SDK `0342a42`, so `clear_stale_screen_state` is unit-tested directly rather than invoking `ClientHost::screen_menu` on `FakeHost`.
