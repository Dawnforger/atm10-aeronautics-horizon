# Testing: FTB Ultimine (`ftbultimine`)

- **Mode:** `native`
- **Asset Policy:** `ARR_USE_JAR` (zero upstream textures, models, sounds, lang, or tag files copied)
- **Target:** Horizon Nightly `nightly-2026-12-25-0342a42` (MC `26.4.1`)
- **Output:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/ftbultimine.hmod` (39,318 bytes, SHA-256 `087da1c6ecf6e7e5579185401528ee459143fc7a335e181c159b6f5ca692d4ac`, portable `native-1`)

## Automated Verification (`check.sh`)

Run:
```bash
bash /home/dawn/Documents/Claude/atm10a-horizon-ports/ports/ftbultimine/check.sh
```

Results:
1. **Pure-Rust logic tests (`tests/logic`):** **13/13 passed**
   - Identifier validation
   - Shape registry order, defaults, indeterminate/shaped flags, wraparound cycling, ID parsing
   - 26-offset 3D neighbor table & 26-offset plant/crop 5×5+vertical neighbor table
   - `shapeless` BFS connectivity, diagonal traversal, distance sorting, and `max_blocks` cap
   - `small_tunnel` stepping opposite hit face and stopping on gaps
   - `small_square` 3×3 perpendicular plane
   - `large_tunnel` multi-layer 3×3 advancement and early stop on empty layer
   - `mining_tunnel` and `escape_tunnel` diagonal stepping including vertical hit-face handling
   - Outer-silhouette wireframe edge merger (`12` edges for 1×1×1, `16` for 2×1×1, `24` for 2×2×2)
   - `ServerConfig` defaults matching `FTBUltimineServerConfig` bytecode + TOML roundtrip & clamping
   - Exhaustion (`* 0.005`), `is_too_exhausted`, `prevent_tool_break`, tick cooldown, fractional XP accumulator, hardness filter
   - Vanilla axe strip/copper scrape & unwax, shovel flatten, hoe till, crop ages/replant, merge tag matching, stack count merging
2. **Horizon SDK / FakeHost tests (`mod/`):** **4/4 passed** (0 warnings)
   - `registers_cleanly_on_fake_host`
   - `command_status_toggle_shape_cycle_config` (`/ftbultimine status|toggle|shape|next|prev|set_max_blocks|config` + op permission check + passthrough)
   - `outline_builder_emits_merged_edges`
   - `server_config_roundtrip_via_hooks`
3. **Content build (`tools/build_content.py`):** **PASS**
   - Emits 7 clean-room functional tag JSON files under `data/ftbultimine/tags/`.
   - Asserts `mod/assets/` contains zero asset files.
4. **Package & check (`cargo-horizon-mod build` & `check`):** **PASS**
   - Compiled `libftbultimine.so` against pinned Horizon `0342a42bd8279d6d5ba4b06ef6f3271b797f5667`.
   - Verified `.hmod` archive contents contain only `Cargo.toml`, `Cargo.lock`, `horizon-mod.toml`, `uses.json`, `src/{lib,game,rules}.rs`, and `data/ftbultimine/tags/**`.

## Live Headless Spec (`tests/headless_spec.json`)

Status: `pending_wave_native_build` (not run directly here per orchestrator rule against colliding `native-build` runs).

Assertions prepared:
- `ftbultimine status` returns `FTB Ultimine:`
- `ftbultimine config` returns `max_blocks=64`
- `ftbultimine set_max_blocks 32` returns `max_blocks set to 32`
- `ftbultimine config` reflects `max_blocks=32`
- Forbidden log patterns check for load failure or panic attributed to `ftbultimine`.

## Known Gaps

See `STATUS.json["gaps"]` for the full list of external integrations, GUI screens, entity attributes, and minor approximations.
