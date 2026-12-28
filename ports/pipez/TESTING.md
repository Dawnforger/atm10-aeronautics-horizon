# Testing Summary: Pipez (`pipez`)

- **Horizon target:** `nightly-2026-12-25-0342a42` (MC 26.4.1)
- **Source jar:** `pipez-neoforge-1.21.1-1.2.31.jar`
- **Asset policy:** `ARR_USE_JAR` — zero upstream textures, models, sounds, or lang files copied into `mod/assets/` or `.hmod`. Client-only `[[jar]]` layer wired with `take = ["assets/pipez"]`.
- **Mode:** `native`
- **Status:** `check_passed`
- **Estimated parity:** `72%`

## Commands Run

### `bash ports/pipez/check.sh`
Exit code: `0` (0 errors, 0 warnings)

1. **Pure-Rust logic tests (`tests/logic`):** `15 passed; 0 failed`
   - Mod/block/item identifier validation
   - Exact ATM10A `ServerConfig` default rates & speeds (item, fluid, energy, gas × 6 tiers)
   - Default distributions (`NEAREST` for item, `ROUND_ROBIN` for fluid/energy/gas)
   - Upgrade capability gating (`Basic` redstone, `Improved` distribution, `Advanced+` filters)
   - Upgrade item/name parsing round-trips
   - Redstone mode evaluation (`IGNORED`, `OFF_WHEN_POWERED`, `ON_WHEN_POWERED`, `ALWAYS_OFF`)
   - Enum cycle wrapping (`FilterMode`, `RedstoneMode`, `Distribution`)
   - Direction math, offsets, opposites, and parsing
   - Wrench sneak-click extract/disconnect state transitions matching `PipeBlock.onWrenchClicked`
   - Pipe connectivity including `universal_pipe` bridging
   - Filter matching (whitelist, blacklist, `#tag`, exact-components, invert, destination scoping)
   - BFS network traversal (universal pipe bridging, disconnections, excluding extracting source)
   - Destination ordering (`Nearest`, `Furthest`, `RoundRobin`, deterministic `Random`) and even split
   - `PipeData` compact encode/decode round-trip (including destination-scoped filters)
   - Connection mask, formatters (`format_rates`, `format_inspect`), and effective mode gating

2. **FakeHost SDK tests (`mod/`):** `4 passed; 0 failed`
   - `registers_cleanly_on_fake_host`
   - `commands_report_status_and_rates`
   - `mode_setting_respects_upgrade_gating`
   - `pipe_nbt_round_trips_completely`

3. **Content build (`tools/build_content.py`):**
   - Verified `[[jar]]` client-only asset layer (`take = ["assets/pipez"]`)
   - Generated clean-room data: 5 blocks (8 boolean state properties, `sounds: "minecraft:iron_block"`), 7 items, 1 creative tab, 10 shaped recipes (vanilla `minecraft:` ingredients), 5 loot tables, 5 tags, and 12 clean-room 26.4.1 item model definition pointers.

4. **Pack & check (`cargo-horizon-mod build` + `check`):**
   - Output: `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/pipez.hmod` (46,340 bytes)
   - SHA-256: `78bc8294d3abc87b9f74ded1aa6b4122416d61c90c9adb5a149bf203b9efde41`
   - External jar check: `jar pipez 1.21.1-1.2.31 (7291230b6210): verified`
   - Nightly compatibility: `portable`

## Headless Live Test Spec
`tests/headless_spec.json` is ready for the wave-level native build runner (`pending_wave_native_build`):
- Gives `pipez:item_pipe`, `pipez:wrench`, `pipez:advanced_upgrade` and asserts inventory
- Runs `/pipez status`, `/pipez rates item`, `/pipez rates energy` and asserts exact rate readouts
- Forceloads `0,0`, places `pipez:item_pipe` at `(0,100,0)`, asserts block presence
- Runs `/pipez extract`, `/pipez upgrade`, `/pipez mode`, and `/pipez inspect` asserting state updates
- Guards against `failed to load mod.*pipez`, `panicked at.*pipez`, and `ERROR.*pipez`

## Known Gaps
- Custom `ExtractScreen` / `FilterScreen` container GUIs (replaced by wrench/upgrade/tool interactions + `/pipez` commands).
- `pipez:gas_pipe` chemical transfer & recipe (no Mekanism chemical capability / `mekanism:alloy_infused` in Horizon 0342a42).
- `pipez:copy_components` (5) and `pipez:clear_components` (1) custom recipe serializers.
- Dynamic `PipeRenderer` extract-cap overlay and per-arm collision boxes.
- Item hover tooltips & upstream 1.21.1 item data component migration.
- `ServerConfig` TOML runtime override file.
- JEI / Jade / The One Probe integrations.
