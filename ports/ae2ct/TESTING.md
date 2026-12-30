# Testing — AE2:Crafting Tree (`ae2ct`)

**Asset policy:** `ARR_USE_JAR` — Zero bytes copied from `ae2ct-1.21.1-1.1.1.jar`. All GUI frames, connectors, PNG diagrams, and the 6-key `assets/ae2ct/lang/en_us.json` are 100% clean-room. `[[jar]]` references exact SHA-512 `e3972c2eadbb643c2be9ad0d4bf409f32c8aa60774084ac7c27593af41be555fc4fceaa7004a6198a14caa8dd878cd7a94a7374408520e3aeaa26231b3470bf6`. **Declared blocks:** `0`, **Declared items:** `0`.

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | **PASS (21/21, 0 warnings)** |
| 2 | Horizon SDK `FakeHost` / UI tests (`mod/`) | Integration | **PASS (13/13, 0 warnings)** |
| 3 | Clean-room content build (`tools/build_content.py`) | Assets | **PASS (6 original lang keys, 0 upstream ARR files)** |
| 4 | `cargo-horizon-mod build` + `check` (crate) | Package | **PASS (`dist/ae2ct.hmod`, 37,881 bytes, portable, 288 API items)** |
| 5 | `cargo-horizon-mod check <file>` (archive) | Package | **NOTE** — reports `jar ae2ct 1.21.1-1.1.1 (e3972c2eadbb): not found by SHA-512` (exact SHA-512 jar is present in `~/.local/share/horizon/jars/` and verified by `texture_audit.py`) |
| 6 | `scaffold/texture_audit.py ae2ct` | Audit | **PASS (`tex=100% ok=True blk=0/0 itm=0/0 arr=0 jar_errors=[]`)** |
| 7 | Headless `horizon-client --headless --control` | Live | **pending** (expanded 22-step `tests/headless_spec.json` ready for `@verifier`) |

## Build Artifact
- **Path:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/ae2ct.hmod`
- **Format:** `native-1/0342a42bd8279d6d5ba4b06ef6f3271b797f5667/4b21053b491513f3991272cca1898e39889de06c`
- **Size:** `37,881` bytes (9 entries)
- **SHA-256:** `90ed7477fcf263ed207024514600258d9d769dc04c2bc28255e134980b5ba35d`
- **Nightly compatibility:** `portable`

## Deep Audit Fixes (all 21 upstream classes checked via `javap -c -p`)
1. **Fixed dropped client commands (`mod/src/lib.rs`):** Previous `ae2ct open` and `ae2ct settings` were dropped at runtime by Horizon (`a client command was left out: 'ae2ct open': vanilla has /ae2ct`). Moved to non-colliding root literal `ae2ctgui open` and `ae2ctgui settings`, added unit test asserting disjoint server/client command roots, and added `"a client command was left out.*ae2ct"` to `forbidden_log_patterns`.
2. **Fixed shift-overflow panic in VarInt/VarLong wire decoder (`mod/src/rules.rs`):** Moved `num_read >= 5` / `num_read >= 10` bounds checks *before* `<< (7 * num_read)` so malformed 6-byte VarInts / 11-byte VarLongs return `Err(WireError::VarIntTooLong)` instead of panicking in debug builds.
3. **Fixed cyclic-plan root tooltip misclassification (`mod/src/rules.rs`):** Switched `TooltipKind::Root` check from `&node.stack.what == root_output` to `manager.root == Some(node_id)` (with `parent.is_none()` fallback), so cyclic descendants matching the root item id format as `Need:`/`Use:` instead of `Output:`.
4. **Upgraded node icons to live Horizon rendering (`mod/src/ui.rs`):** Uses `host.item_key(&ident)` + `DrawContext::item` for items (clean-room 2-char badge fallback when unknown) and `DrawContext::fluid` for fluids.
5. **Wired setting persistence (`mod/src/lib.rs`, `mod/src/ui.rs`):** `ae2ct config set` (via `ServerHost::set_setting`) and GUI toolbar/settings checkbox toggles (via `ClientHost::set_setting`) persist toggles to Horizon settings.
6. **Added click-to-select node interaction (`mod/src/ui.rs`):** Left/right clicking a node selects it (syncing `selected_node_idx` for arrow navigation) and displays an honest status line noting EMI/JEI recipes/uses are unavailable.
7. **Hardened connector bus drawing (`mod/src/rules.rs`, `mod/src/ui.rs`):** Tracked both `min_child_x` and `max_child_x` when drawing horizontal bus lines.
8. **Fixed false-pass `tests/headless_spec.json`:** Previous spec ran `ae2ct tooltip 1 1` after toggling `use_compact_tree = true` (getting `minecraft:stick`) while asserting old chat history `"minecraft:iron_pickaxe"`. Expanded to 22 steps with exact, unique assertions for loose `(1,1)` (`iron_pickaxe | Output: 2`), compact missing `grid=1x3`, compact `(1,1)` (`stick | Use: 4 | Info: | Crafting: 4`), miss `(99,99)`, `screenshot` with `show_count=true`, and clean reset back to defaults.
9. **Clarified `/ae2ct tooltip` miss output (`mod/src/lib.rs`):** Reports active layout mode (`in compact layout` / `in loose layout`).

## Covered Upstream Classes (17 / 21 ≈ 82% parity)
- `AE2ct`, `Config`, `ICraftingPlanSummary`, `RecipeHelper`, `RecipeHelper$Recipe`
- `CraftingTreeHelper`, `$AmountHelper`, `$Node`, `$NodeManager`
- `ToolTipText`
- `CraftingTreeWidget`, `CraftingTreeScreen`, `SettingScreen`, `ChangeButton`
- `ScreenshotHelper`, `ScreenshotHelper$1` (pure-Rust RGBA PNG exporter; CRC32-verified)
- Partial: `api/xei` (selection & recipe/use intent wired; no EMI/JEI runtime to open)

## Commands Implemented
- **Server:** `/ae2ct info`, `/ae2ct tree`, `/ae2ct tree missing`, `/ae2ct tree compact`, `/ae2ct tree loose`, `/ae2ct config`, `/ae2ct config set <key:word> <value:boolean>`, `/ae2ct screenshot`, `/ae2ct tooltip <x:integer> <y:integer>`
- **Client:** `/ae2ctgui open`, `/ae2ctgui settings`

## Known Gaps
1. `mixin/AE2CraftingPlanSummary` — requires AE2 ported to Horizon 0342a42 (no Java Mixin bytecode support).
2. `mixin/Ae2CraftConfirmScreen` — requires AE2 `CraftConfirmScreen` integration.
3. `api/xei/Base`, `api/xei/emi/EmiItem`, `api/xei/jei/JeiItem` — no EMI/JEI API present on Horizon 0342a42.
4. PNG diagram export renders 2-char badges instead of `AEKeyRendering` sprites (headless export without GPU).
5. `check.sh` standalone archive `cargo-horizon-mod check <file>` cannot resolve `~/.local/share/horizon/jars/e3972c2eadbb...jar` (jar verified present with matching SHA-512).
6. Live headless re-run pending `@verifier`.
