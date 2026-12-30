# Testing: FTB Ultimine (`ftbultimine`)

- **Mode:** `native`
- **Asset Policy:** `ARR_USE_JAR` (zero upstream textures, models, sounds, lang, or tag files copied; `[[jar]]` passively layers `assets/ftbultimine`)
- **Declared Blocks / Items:** `0` / `0`
- **Target:** Horizon Nightly `nightly-2026-12-25-0342a42` (MC `26.4.1`)
- **Output:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/ftbultimine.hmod` (45,073 bytes, 15 entries, SHA-256 `6d158eed3248d15dbd418f06014493d4dac2a4121d2433bc4ea64c74026c8558`, portable `native-1`)
- **Upstream Jar:** `/home/dawn/Desktop/atm10A server files/mods/ftb-ultimine-neoforge-2101.1.15.jar` (SHA-512 `5938cf3f58b210769539de86e97769f84fe72d60eec6a6d13ecf9d26da5d24c9863c98b70ae688eea9433aef52d0226fd2c9b6f5196012a3a2cba0792e6e3985` — matches `horizon-mod.toml`)

## Deep Audit Fixes vs Upstream Bytecode (`ftb-ultimine-neoforge-2101.1.15.jar`)

1. **Removed unused `mod/assets/ftbultimine/items/ultiminer.json`** (not registered anywhere in upstream bytecode; violated `ARR_USE_JAR` and broke `tools/build_content.py`). `mod/assets/` now has `0` files.
2. **Added 8th upstream tag `data/ftbultimine/tags/item/excluded_tools/strict.json`** (optional `required: false` compat entries) linked from `excluded_tools.json`, plus `#forge:dirt` (`required: false`) in `farmland_tillable.json` and `shovel_flattenable.json`. Enforced tag safety check in `build_content.py`.
3. **Fixed `block_hardness`** to use `host.block_states().destroy_speed(state)` (`BlockState.getDestroySpeed`: stone `1.5`, obsidian `50.0`, bedrock `-1.0`) instead of `LevelRef::block_break_speed` (tool mining speed!).
4. **Enforced `ftbultimine:block_whitelist`** when non-empty via `host.tags().blocks(...)` (matching `BlockMatcher.TagCache.isEmptyBlockWhitelist()`).
5. **Implemented live wildcard `merge_tags` / `merge_tags_shaped` matching** via `host.tags().block_tags(...)` + `rules::tag_pattern_matches`, falling back to `rules::blocks_match_for_shape` when authoritative tags are unavailable.
6. **Tool & hunger parity in `break_block` and `right_click_block`:**
   - Added `can_start_with_food` (`food.level > 0 && !is_too_exhausted`) matching `FTBUltimine.canUltimine` / `blockRightClick`.
   - Checked `ftbultimine:excluded_tools/strict` on **both** main hand and offhand via `host.living(player.entity()).equipment(host, EquipmentSlot::OffHand)`.
   - Tracked `had_tool` and stopped breaking immediately if the tool breaks mid-loop or crosses `prevent_tool_break` using `ItemResource::of(t).damageable(host)`.
   - Enforced neighbor hardness and `require_valid_tool_for_block` per neighbor state inside the break loop.
   - Multi right-click now checks cooldown/hunger/tool, swings active hand via `living.swing`, drops multi-crop harvest items at `origin.relative(face)`, bridges immature crops of the same ID in BFS, and charges XP/cooldown for `changed - 1` extra blocks.
   - Scoped `single_crop_harvesting_blacklist` strictly to single-crop harvesting (matching `CropLikeRegistry` vs `CropHarvesting`).
7. **Extended `axe_transform_target` & property preservation:** added copper block variants (`cut`, `chiseled`, `grate`, `bulb`, `slab`, `stairs`, `door`, `trapdoor`, waxed/exposed/weathered/oxidized) and preserved shared blockstate properties (`axis`, `facing`, `half`, `hinge`, `open`, `powered`, `lit`, `shape`, `type`, `waterlogged`).
8. **Command parity:** `ShapeKind::from_id` now accepts Brigadier-default `minecraft:<slug>` alongside `<slug>` and `ftbultimine:<slug>`; added read-only `serverconfig` and `clientconfig` aliases.

## Automated Verification

1. **Pure-Rust logic tests (`tests/logic`):** **16/16 passed**
   - Shape registry, order, wraparound, and `minecraft:`/`ftbultimine:` prefix parsing
   - 26-offset 3D and plant neighbor tables
   - `shapeless`, `small_tunnel`, `small_square`, `large_tunnel`, `mining_tunnel`, `escape_tunnel` + edge cases (`max_blocks == 0`, origin fails matcher, 2-block horizontal plant gap)
   - `merge_shape_edges` outer silhouette verification
   - `ServerConfig` defaults, clamping, and TOML roundtrip
   - Exhaustion, `can_start_with_food`, `should_stop_on_tool_change`, cooldown, fractional XP, hardness filter
   - `tag_pattern_matches`, extended copper transforms, preserved properties, crops, merge matching, stack count merging
2. **Horizon SDK / FakeHost tests (`mod/`):** **8/8 passed** (0 warnings)
   - `registers_cleanly_on_fake_host`
   - `command_status_toggle_shape_cycle_config`
   - `command_accepts_brigadier_minecraft_prefix_and_config_aliases`
   - `hooks_register_commands_and_config_loading_work`
   - `active_break_and_merge_stacks_and_tool_checks`
   - `outline_builder_emits_merged_edges`
   - `outline_builder_handles_empty_single_and_cap`
   - `server_config_roundtrip_via_hooks`
3. **Content build (`tools/build_content.py`):** **PASS** (8 clean-room tags, 0 assets copied, MC 26.4.1 tag safety enforced)
4. **Texture audit (`scaffold/texture_audit.py ftbultimine`):** `tex=100% ok=True blk=0/0 itm=0/0 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`, `mod_asset_file_count=0`, `jar_errors=[]`
5. **Build & pack (`cargo-horizon-mod build`):** **PASS** (`portable native-1`, 45,073 bytes, 15 entries, 0 `assets/` entries, `features = ["testing"]` in `[dev-dependencies]` only). Note: `cargo-horizon-mod check` returns `jar ftbultimine 2101.1.15 (5938cf3f58b2): not found by SHA-512` because FTB Ultimine is a CurseForge-only jar not indexed on Modrinth; the local jar SHA-512 matches `horizon-mod.toml` identically.

## Live Headless Spec (`tests/headless_spec.json`)

Ready for serialized `@verifier` live run. Tests:
- `status`, `config`, `serverconfig`, `clientconfig`, `shape small_tunnel`, `next`, `prev`, `shape ftbultimine:shapeless`, `set_max_blocks 32`, `config` (`max_blocks=32`), `set_max_blocks 64`
- Forbids: `failed to load mod.*ftbultimine`, `panicked at.*ftbultimine`, `recipes: invalid ingredient`, `invalid data file`

## Known Gaps

See `STATUS.json["gaps"]` for external integrations, GUI screens, entity attributes, and the CurseForge-only jar lookup note.
