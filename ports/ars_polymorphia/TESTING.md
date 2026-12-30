# Testing — Ars Polymorphia

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (16/16, 0 warnings) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (11/11, 0 warnings) |
| 3 | Content extraction (`tools/build_content.py`) | Content | PASS (6 GUI sprites + logo + bundled `NOTICE`, 0 data files, 0 foreign namespaces) |
| 4 | Texture audit (`scaffold/texture_audit.py ars_polymorphia`) | Textures | PASS (`tex=100% ok=True blk=0/0 itm=0/0 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`) |
| 5 | `cargo-horizon-mod build` + `check` | Package | PASS (`dist/ars_polymorphia.hmod`, 32,259 bytes, 15 entries, `NOTICE` bundled, `portable`, `native-1`) |
| 6 | Headless `horizon-client --headless --control` smoke | Live | pending_reverify (expanded `tests/headless_spec.json` to 16 steps + strict `forbidden_log_patterns`) |

## Verified Mechanics & Fixes (Wave 4 Deep Audit)
- Decompiled all 11 upstream classes (`ArsPolymorphia`, `APNetworking`, `APNetworking$ClientMessageHandler`, `PacketResetCraftingResult`, `Widgets`, `CraftingTerminalWidget`, 5 mixins/accessors) via `javap -c -p` and verified all 7 PNG headers directly from `ars_polymorphia-1.0.3.jar` (`16x16` selector, `25x25` output/current_output, `512x512` logo).
- **PERMISSIVE_EXTRACT compliance:** Synced `NOTICE` into `mod/NOTICE` via `tools/build_content.py` so `cargo-horizon-mod` bundles `NOTICE` directly inside `dist/ars_polymorphia.hmod` (previously missing). Updated `NOTICE` to note `GNU LGPL 3.0` is declared in `META-INF/neoforge.mods.toml` (no separate `LICENSE` file in jar).
- **Result `ItemStack` icons & tooltips:** Cached client-side `ItemStack` results from `crafting_recipe_choice` (`event.results`, bounded to `MAX_CLIENT_RESULT_CACHE = 512`, cleared when conflict drops to `<= 1`). `screen_render_post` now draws centered 16x16 item icons via `DrawContext::item_stack` (plus stack count badge when `count > 1`) with numbered-label fallback, and renders `DrawContext::gui_tooltip` on hover for output buttons (recipe id) and the collapsed selector button (`N matching recipes`).
- **Upstream reset parity:** `ResetCraftingResultHandler` now checks `reg.has_open_target_menu(player.uuid())`, mirroring upstream `PacketResetCraftingResult.onServerReceived`.
- **Layout & completion polish:** Centered each wrapped popup row independently in `WidgetLayout::compute`, added `item_icon_rect`, `format_selector_tooltip`, `ClientUiState::recipe_at`, and leading-whitespace trimming in `select_tab_completions`.
- **Tests & spec:** Expanded `tests/logic` (12→16), `FakeHost` SDK tests (9→11), and `tests/headless_spec.json` (10→16 steps covering `status`/`list`/`cycle`/`select`/`reset`/`clear` + strict `forbidden_log_patterns` incl. `recipes: invalid ingredient`, `invalid data file.*ars_polymorphia`, `recipes: ars_polymorphia:.*skipped:`, `command was left out: \`ars_polymorphia`, `using the missing texture for ars_polymorphia:`).
- Verified zero compiler warnings, `features = ["testing"]` strictly in `[dev-dependencies]`, and zero foreign namespaces in `horizon-mod.toml` / `mod/data/`.

## Check SHA-256
- `ars_polymorphia.hmod`: `afebc614f0eb0aa17480561a967fc642e098c74450870b8d6ff69ea965e5eaf5`
