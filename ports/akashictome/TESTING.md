# Testing — Akashic Tome

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (18/18 passed, 0 failed) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (7/7 passed, 0 failed, 0 warnings) |
| 3 | Content build (`tools/build_content.py`) | Content | PASS (3 clean-room data JSON + 1 item def JSON; `[[jar]]` verified, 0 ARR assets copied) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS (`dist/akashictome.hmod`, 39613 bytes, SHA-256 `fe70edf0703c29be1ba692db82256e48d1469cd9ad99537b76af12003e59a4e1`, portable native-1, `libakashictome.so` built cleanly, `jar akashictome 1.8-30` verified) |
| 5 | `scaffold/texture_audit.py akashictome` | Assets | PASS (`tex=100% ok=True blk=0/0 itm=1/1 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`, `lang.sources: ["jar:assets/akashictome/lang/en_us.json"]`) |
| 6 | Headless `horizon-client --headless --control` | Live | pending `@verifier` (`tests/headless_spec.json` expanded to 16 steps covering `give`, `info`, `list`, `attach <item:id>` x2, `morph`, `unmorph`, `extract`, and stricter forbidden log patterns) |

## Deep Audit Fixes (all 17 upstream classes via `javap -c -p`)
1. `AttachmentKind::resolve_item_id` previously mis-indexed `context.registry("minecraft:item")` with `item_key_slot(item)` (wrong order when mod items are requested first). Now caches `ItemKey` slot -> id via `Host::item_keys()` + `ItemKey::id()` in `server_started`, `recipes_received`, and one-time `client_tick_post` (regression-tested with scrambled registry indices).
2. `AttachmentKind::assemble` previously dropped scalar `minecraft:damage` when encoding stored stacks into `tool_content` NBT (breaking `immersiveengineering:tool:3` / `opencomputers:tool:4`) and didn't ignore empty `defined_mod` strings. Fixed + regression-tested.
3. `akashictome attach <item:word>` could not parse `:` in Brigadier; changed to `<item:id>` (accepting both `CommandArgumentValue::String` and `Id`). `akashictome extract` now also falls back to `Hand::Off`.
4. `game::make_morphed_stack` no longer writes `COMP_CUSTOM_TOME_NAME` onto the unmorphed base tome when unmorphing, matching upstream `MorphingHandler` so subsequent anvil renames take effect.
5. `game::find_book_index_for_mod` and `TomeState::find_index_for_mod` now do two-pass matching (exact `defined_mod` first, then alias-resolved namespace), preventing `botania0` from shadowing `botania`.
6. `picker::Picker` now displays alias-resolved base `display_mod` in the hover tooltip while still sending `defined_mod` on click (matching `TomeScreen.java`).
7. `data/akashictome/recipe/tome.json` now uses `minecraft:bookshelf` directly instead of undefined `#c:bookshelves` so crafting works in standalone Horizon 26.4.1.
8. Registered client setting `hide_book_render` via `SettingSpec::toggle` (reusing upstream lang key `akashictome.configuration.Hide Book Render`) and localized `item_tooltip` shift hint via `host.translate("akashictome.misc.shift_for_info")`.

## Verification Notes
- Inspected `dist/akashictome.hmod` archive contents via Python `zipfile`: 13 entries, zero upstream textures, models, sounds, or lang files bundled (`arr=0`).
- `FakeHost` in SDK `0342a42` does not implement `BackendMut::living_set_hand_item` or `Host::item_keys`; player-hand command mutations are verified on the real server backend via `tests/headless_spec.json`, and `AttachmentKind` is tested directly against a `LoopContext` mock with scrambled `minecraft:item` indices.
