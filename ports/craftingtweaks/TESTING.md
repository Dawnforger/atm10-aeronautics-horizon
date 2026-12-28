# Testing — Crafting Tweaks

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (14/14, 0 warnings) |
| 2 | Horizon SDK `FakeHost` / unit tests (`mod/`) | Integration | PASS (9/9, 0 warnings) |
| 3 | `tools/build_content.py` (ARR policy: no assets copied) | Content | PASS (`[ARR] Skipping asset extraction`) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS (`craftingtweaks.hmod`, 38,114 bytes, SHA-256 `ef4cfd868030e021ce2d28032503dde9c34f14d9105a5d35437161de084971fa`, portable `native-1`) |
| 5 | Headless `horizon-client --headless --control` smoke | Live | Pending (orchestrator runs wave-level `native-build`) |

## Test Coverage Summary
- **Pure rules (`tests/logic/src/lib.rs`, 14 tests):**
  - Identifier validation & mod id rules
  - Config defaults, mode overrides, per-namespace disabled addons, default compression denylist (`minecraft:sandstone`, `minecraft:iron_trapdoor`)
  - Built-in grid registry (14 grids: 2 vanilla + 12 compat definitions matching jar `craftingtweaks/grids/*.json`, AE2 disabled by default)
  - Button rectangle layout on all four sides (left/right/top/bottom)
  - Rotation (3x3 CW/CCW with center untouched, 2x2, 5x5 concentric rings, rectangular 2x3 inverse)
  - Balance & spread (component fingerprints, unstackables, round-robin remainder, singleton stop)
  - Clear grid (normal merge + fill, force drop leftovers, phantom clear)
  - Click planner simulation & item conservation (rotate cycle + merge-safe duplicate fallback, balance, spread)
  - Compression/decompression classifier & planner (denylist, 2x2/3x3 fit check, stack cap)
  - Refill last crafted (single & full stack) & transfer stack & right-click-crafts-stack
  - Command parser & status/debug formatters
- **Mod crate (`mod/src/lib.rs`, 9 tests):**
  - `testing::with_mods` clean registration, 15 key mappings, 7 settings, clean-room `en_us` translations
  - Command registration (`COMMAND_USAGES`, `<item:id>` / `<mode:word>`) and execution (`debug` toggle, `mode`, `denylist add/remove`)
  - Screen widget generation (crafting table 3x3 shows 3 buttons, player 2x2 hides buttons, `debug_mode` appends `!`, `hotkeys`-only hides buttons) & click action queueing (CW rotate, Shift+balance spread, Shift+clear force)
  - Default hotkeys (`K`, `Ctrl+K`, `Shift+K`, `Tab`, `Ctrl+Tab`), repeat suppression, and `buttons`-only mode ignoring hotkeys
  - Modifier tracking across `screen_key_pressed_pre` / `screen_key_released_pre`
  - `screen_init_post_v2` screen tracking and recipe book child filtering when `hide_vanilla_crafting_guide` is enabled
  - Denylist cache invalidation on same-length content change
  - `ClickOp` -> `MenuClick` round-trip mapping
  - `player_logged_out` and `server_stopped` state cleanup

## Verification Notes
- `mod/assets/` and `mod/data/` are empty; `.hmod` contains only `Cargo.lock`, `Cargo.toml`, `horizon-mod.toml`, `src/game.rs`, `src/lib.rs`, `src/rules.rs`, and `uses.json`.
- `features = ["testing"]` is declared only in `[dev-dependencies]` of `mod/Cargo.toml`.
- `tests/headless_spec.json` verifies `/craftingtweaks status`, `debug` toggle, `mode`, `denylist add/remove`, and `grids`.
