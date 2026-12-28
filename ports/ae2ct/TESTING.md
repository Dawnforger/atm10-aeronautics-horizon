# Testing — AE2:Crafting Tree (`ae2ct`)

**Asset policy:** `ARR_USE_JAR` — Zero bytes copied from `ae2ct-1.21.1-1.1.1.jar`. All GUI frames, connectors, PNG diagrams, and the 6-key `assets/ae2ct/lang/en_us.json` are 100% clean-room.

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | **PASS (16/16, 0 warnings)** |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | **PASS (7/7, 0 warnings)** |
| 3 | Clean-room content build (`tools/build_content.py`) | Assets | **PASS (6 original lang keys, 0 upstream ARR files)** |
| 4 | `cargo-horizon-mod build` + `check` | Package | **PASS (`dist/ae2ct.hmod`, 34,932 bytes, portable)** |
| 5 | Headless `horizon-client --headless --control` smoke | Live | pending (awaiting wave-level `horizon-launcher native-build`) |

## Build Artifact
- **Path:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/ae2ct.hmod`
- **Format:** `native-1/0342a42bd8279d6d5ba4b06ef6f3271b797f5667/4b21053b491513f3991272cca1898e39889de06c`
- **Size:** `34,932` bytes
- **SHA-256:** `c4a3d273b64142314fd23dff0b1c5e380bb6ccecf9f3ad4704dacde44ec65296`
- **Nightly compatibility:** `portable`

## Covered Upstream Classes (16 / 21 ≈ 76% parity)
- `AE2ct` — mod lifecycle, config & Horizon settings registration (`mod/src/lib.rs`)
- `Config` — 3 boolean keys (`use_compact_tree`, `screenshot_show_count`, `show_missing_only_by_default`, all default `false`), TOML parse/format, `config_loading`/`config_reloading`/`setting_changed` (`mod/src/rules.rs`, `mod/src/lib.rs`)
- `ICraftingPlanSummary`, `RecipeHelper`, `RecipeHelper$Recipe` — domain model + VarInt/VarLong binary wire codec (`mod/src/rules.rs`)
- `CraftingTreeHelper`, `$AmountHelper`, `$Node`, `$NodeManager` — exact tree construction, ceiling division, missing-only pruning, compact layout with gap reservations, loose layout, dynamic relayout, cycle depth cap (`MAX_TREE_DEPTH = 64`) (`mod/src/rules.rs`)
- `ToolTipText` — clean-room root/leaf/intermediate tooltip branching (`mod/src/rules.rs`)
- `CraftingTreeWidget`, `CraftingTreeScreen`, `SettingScreen`, `ChangeButton` — clean-room procedural Horizon `DrawContext` UI with 350×230 panel, 330×190 clipped canvas, wheel zoom (`0.1`–`10.0`), drag pan (`2.5×` below `0.3`), middle-click reset, arrow-key navigation, hover tooltips, and 200×216 settings subscreen (`mod/src/ui.rs`)
- `ScreenshotHelper` (`+$1`) — pure-Rust zero-dependency valid RGBA PNG diagram exporter with 110px cells, 88px frames, 4px connectors, and optional count overlay (`mod/src/rules.rs`, `mod/src/game.rs`)

## Commands Implemented
- **Server:** `/ae2ct info`, `/ae2ct tree`, `/ae2ct tree missing`, `/ae2ct tree compact`, `/ae2ct tree loose`, `/ae2ct config`, `/ae2ct config set <key> <value>`, `/ae2ct screenshot`, `/ae2ct tooltip <x> <y>`
- **Client:** `/ae2ct open`, `/ae2ct settings` (queued for `client_tick_pre` so chat closes before `mod_screen_open("ae2ct")`)

## Known Gaps (5 / 21 classes)
1. `mixin/AE2CraftingPlanSummary` — requires AE2 ported to Horizon 0342a42 (no Java Mixin bytecode support).
2. `mixin/Ae2CraftConfirmScreen` — requires AE2 `CraftConfirmScreen` integration.
3. `api/xei/Base`, `api/xei/emi/EmiItem`, `api/xei/jei/JeiItem` — no EMI/JEI API present on Horizon 0342a42.
4. Node icons render as procedural 2-char badges instead of `AEKeyRendering` sprites (ARR policy + no AE2 runtime).
5. Live headless test (`tests/headless_spec.json`) is ready and pending wave-level `horizon-launcher native-build`.
