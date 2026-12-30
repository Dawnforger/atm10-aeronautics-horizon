# Testing — Colorful Hearts

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (19/19 passed) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (10/10 passed) |
| 3 | `tools/build_content.py` (MIT extract + Overlay/Screen bake + `NOTICE`) | Content | PASS (114 assets, 236 baked sprites, `NOTICE` bundled, `colorfulhearts` namespace only) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS (166923 bytes, SHA-256 `63055007043e474fbff422a1fb577637fe96a6a6a7e827e36223cae99f9c029f`, `NOTICE` in zip) |
| 5 | `scaffold/texture_audit.py colorfulhearts` | Audit | PASS (`tex=100% ok=True blk=0/0 itm=0/0 mtex=0 arr=0`) |
| 6 | Headless `horizon-client --headless --control` smoke | Live | pending verifier re-run (`tests/headless_spec.json` updated: 12 steps + forbidden patterns) |

## Verification Details
- Deep-audited against `colorfulhearts-neoforge-1.21.1-10.5.9.jar` (`javap -c -p` on `HeartUtils`, `HeartRenderer`, `Heart`, `HeartDrawing`, `SpriteHeartDrawing`, `ImageUtils`, `Configuration`, `Configuration$Health`, `Configuration$Absorption`, `Hearts`, `ColoredHearts`, `RenderEventHandler`, `TabHeartRenderer`, `OverlayHeart`, `CColorfulHearts`).
- **Fixed `HeartUtils.calculateHearts` container backing & half-container parity (`mod/src/rules.rs`)**: every full/half heart now renders over `HeartPaint::Container` (or `HeartPaint::ContainerHalf` for odd `max_health` / odd `absorption`), and `half_over` renders `[Container, bottom, half top]`, matching upstream `Heart.full`/`Heart.half` and ensuring all container outlines blink on `healthBlinkTime`.
- **Fixed air-row Y math (`mod/src/rules.rs`)**: replaced implicit `-10`/`+10` cancellation with explicit `y_base - 10` on foot (`vehicle_hearts <= 0`) and `y_base - v_rows.max(1) * 10` when mounted.
- **Fixed `CLIENT_COMMANDS` root collision & missing server `color` subcommand (`mod/src/lib.rs`)**: moved `CLIENT_COMMANDS` to the `ch` alias so Horizon no longer drops all 7 client commands as colliding with server `/colorfulhearts`; added `colorfulhearts color <section:word> <effect:word> <slot:integer> <hex:text>` to `SERVER_COMMANDS` and `run_mod_command` with validation for section, effect, 1-based slot, and `#RRGGBB`.
- **Bundled `NOTICE` inside `.hmod`**: `tools/build_content.py` copies `PORT_DIR/NOTICE` to `mod/NOTICE`, verified present as `NOTICE` in `dist/colorfulhearts.hmod` (358 entries, `assets/colorfulhearts/` only, zero `data/`).
- **Fixed truncating integer division (`tools/build_content.py`)**: added `trunc_div` in `apply_color_overlay` to match Java/Rust `/` truncation toward zero (0 pixel diffs on the 236 baked default sprites, verified across all 16 partial-alpha frozen base PNGs).
- **Verified assets & lang**: 110 extracted base heart PNGs (all 9×9, 42 `*_screen.png`, 0 `_normal`/`_multiply`/`_overlay`), 236 baked GUI sprites (0 missing), 4 `container_half` sprites, all 14 upstream `en_us.json` keys preserved (+ 28 setting keys) and valid `ru_ru`/`tr_tr`/`zh_tw` JSON.
- Confirmed `features = ["testing"]` is only in `[dev-dependencies]` and `horizon-mod.toml` declares no foreign namespaces.
