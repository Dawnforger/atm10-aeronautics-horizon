# Testing — Colorful Hearts

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (17/17 passed) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (8/8 passed) |
| 3 | `tools/build_content.py` (MIT extract + Overlay/Screen bake) | Content | PASS (114 assets, 236 baked sprites, `colorfulhearts` namespace only) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS (165164 bytes, SHA-256 `e8f5f327e71e4b27dc64a73b03c9d75743f06cd62c23b770709526301531dbf2`) |
| 5 | Headless `horizon-client --headless --control` smoke | Live | pending wave `native-build` (`tests/headless_spec.json` ready) |

## Verification Details
- Verified against `colorfulhearts-neoforge-1.21.1-10.5.9.jar` (`javap` on `Configuration`, `HeartUtils`, `HeartRenderer`, `Heart`, `ImageUtils`, `TabHeartRenderer`).
- Fixed SDK compatibility in `mod/src/game.rs` (`Identifier::from_parts`) and `mod/src/lib.rs` (`SettingSpec::toggle` / `SettingSpec::color` builders, `HostSide::Server`, `<hex:text>` trailing command argument).
- Fixed exact upstream `ImageUtils.getColorOverlayOperator` integer division order (`2 * ((c * k) / 255)` for `c < 128`) in both `mod/src/rules.rs` and `tools/build_content.py`.
- Added local `minecraft:ui.hud.bubble_pop` sound playback matching Horizon's `Hud.playAirBubblePoppedSound` formula and guarded `i.food.max(0)` in low-saturation food jitter.
- Confirmed `dist/colorfulhearts.hmod` contains only `assets/colorfulhearts/` (no `assets/minecraft/` or foreign data namespaces) and `features = ["testing"]` is only in `[dev-dependencies]`.
