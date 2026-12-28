# Testing — Camol (`camol`)

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS — 12/12 passed, 0 failed, 0 warnings |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS — 8/8 passed, 0 failed, 0 warnings |
| 3 | Content build (`tools/build_content.py`, `ARR_USE_JAR` clean-room) | Content | PASS — 28 clean-room asset/data files under `camol` |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS — `camol.hmod` (46,811 bytes, portable, `native-1/0342a42bd8279d6d5ba4b06ef6f3271b797f5667`) |
| 5 | Headless `horizon-client --headless --control` smoke | Live | pending wave-level `native-build` (`tests/headless_spec.json` ready) |

## Verification Details

- **Asset policy:** `ARR_USE_JAR` — zero upstream textures, models, sounds, or lang files copied. All PNGs, JSON models, blockstates, and `en_us.json` are generated clean-room by `tools/build_content.py`.
- **Manifest fix:** Removed redundant `namespaces = ["camol"]` from `mod/horizon-mod.toml` (`id = "camol"` already claims its namespace; Horizon rejects duplicate listing).
- **SDK 0342a42 compatibility fixes:**
  - `JavaString`: `value.as_str().into()` in `CamoBlockComponent::encode`.
  - `ItemStack`: `cell.count() == 0` in `recipes.rs` (and removed dead loop in `resolve_item_id`).
  - `SectionGeometryContext`: snapshot `LightLayer` values before mutably borrowing `context` to emit quads in `render.rs`.
  - `CommandInvocation`: `command.dimension.id(&*host).unwrap_or_else(|| host.dimension().to_string())`.
  - `PayloadRegistrar`: `r.payload_handlers().registrar(PROTOCOL_VERSION).optional()...`.
  - `ChunkRef`: `event.chunk.pos()`.
  - Added `server_started` (warms `game::names` so crafting recipes resolve item IDs immediately, and loads world persistence) and `server_stopping` (flushes dirty state).
- **Live headless spec (`tests/headless_spec.json`):** verifies `/camol info`, `/camol give normal minecraft:oak_planks`, `/camol give solid minecraft:iron_block`, placing `camol:camo_configurator`, and `/camol set` / `get` / `clear` round-trip.
