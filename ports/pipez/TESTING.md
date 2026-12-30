# Testing Summary: Pipez (`pipez`)

- **Horizon target:** `nightly-2026-12-25-0342a42` (MC 26.4.1)
- **Source jar:** `pipez-neoforge-1.21.1-1.2.31.jar`
- **Asset policy:** `ARR_USE_JAR` — zero byte-identical upstream assets copied into `mod/assets/` or `.hmod`. Client-only `[[jar]]` layer wired with `take = ["assets/pipez"]`.
- **Mode:** `native`
- **Status:** `ready_for_verify` (rebuilt after deep audit; awaiting `@verifier` live headless + visual block check)
- **Declared content:** **5 blocks** (`item_pipe`, `fluid_pipe`, `energy_pipe`, `gas_pipe`, `universal_pipe`), **7 standalone items** (`basic_upgrade`, `improved_upgrade`, `advanced_upgrade`, `ultimate_upgrade`, `infinity_upgrade`, `wrench`, `filter_destination_tool`) = **12 item forms**
- **Estimated parity:** `78%` (up from `72%`)

## Deep Audit Fixes Applied
1. **Model parent namespaces (`93% ok=False` → `100% ok=True`, `arr=0`):**
   - Upstream jar uses bare `"parent": "block/block"` in `pipe_{core,part,extract}.json` and `"parent": "item/generated"` in the 5 upgrades + `filter_destination_tool`.
   - Added 9 clean-room formatted overrides in `tools/build_content.py` using explicit `"minecraft:block/block"` and `"minecraft:item/generated"` parents. Zero byte-identical ARR leaks (`arr_leaks.count = 0`).
2. **MC 26.4.1 loot table schema fix (5/5 blocks):**
   - Converted `"conditions": [{"condition": "minecraft:survives_explosion"}]` (1.21.1) → `"condition": {"type": "minecraft:survives_explosion"}` (26.4.1) with `"random_sequence": "pipez:blocks/<block>"`.
3. **Upstream recipe parity fix (`advanced_upgrade.json`):**
   - Fixed ingredient `"D"` from `minecraft:diamond_block` → `minecraft:diamond` (matching upstream `#c:gems/diamond`).
4. **Filter matching parity (`rules.rs::can_insert`):**
   - Matched upstream `PipeType.canInsert` exactly: scopes inverted and normal filters per destination before checking emptiness.
5. **Round-robin transfer parity (`game.rs`):**
   - Implemented upstream `ItemPipeType.insertEqually` (1-item round-robin rotation advancing `rr_index`) and `FluidPipeType.insertEqually` even split (`rules::split_evenly`).
6. **Interaction & wrench parity (`lib.rs`, `game.rs`):**
   - Wrench check now honors `#c:tools/wrench` and `#c:wrenches` tags (matching `WrenchItem.isWrench`).
   - Bidirectional disconnect/reconnect sync on connected pipe neighbors including `universal_pipe` bridging (matching `PipeBlock.onWrenchClicked`).
   - Installing an upgrade in survival now consumes 1 item from the player's inventory (preferring the active hotbar slot), skipping consumption in creative mode (`has_infinite_materials`), and drops replaced upgrades on full inventory.
   - `filter_destination_tool` now gives feedback when used before binding a destination.
7. **Command parity & network inspection (`lib.rs`):**
   - Fixed `/pipez inspect` BFS scan to filter by `PipeKind::block_accepts(id, kind)` so adjacent incompatible pipes do not inflate `net=`.
   - Added `/pipez filter_tag <x:integer> <y:integer> <z:integer> <side:word> <tag:id>` (auto-prepends `#`).

## Commands Run

### `bash ports/pipez/check.sh`
Exit code: `0` (0 errors, 0 warnings)
1. **Pure-Rust logic tests (`tests/logic`):** `15 passed; 0 failed` (expanded destination-scoped whitelist/blacklist/inverted filter coverage).
2. **FakeHost SDK tests (`mod/`):** `7 passed; 0 failed` (added typed command placeholder & `CommandArgumentValue::Id` check, all-kind `/pipez rates` coverage, and `server_stopped` cache clearing).
3. **Content build (`tools/build_content.py`):** 5 blocks, 7 standalone items, 10 shaped recipes, 5 MC 26.4.1 loot tables, 5 tags, 12 item defs, 9 clean-room model parent overrides.
4. **Pack & check (`cargo-horizon-mod build` + `check`):**
   - Output: `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/pipez.hmod` (`51,901` bytes, `61` entries)
   - SHA-256: `04490085970d16b95fa4e6bd5248d70c48c51ae771bf8669f6acc91abf5c7bba`
   - External jar check: `jar pipez 1.21.1-1.2.31 (7291230b6210): verified`
   - Nightly compatibility: `portable`

### `python3 scaffold/texture_audit.py pipez`
```
pipez  tex=100% ok=True  blk=5/5 itm=12/12 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0
```

## Headless Live Test Spec (`tests/headless_spec.json`)
Ready for `@verifier` (`wave_verify.py` + `visual_block_check.py`):
- Gives `pipez:item_pipe`, `pipez:wrench`, `pipez:advanced_upgrade` and asserts inventory
- Runs `/pipez status`, `/pipez rates item|energy|fluid|gas`
- Forceloads `0,0`, places `pipez:item_pipe` at `(0,100,0)`, `pipez:universal_pipe` at `(1,100,0)`, `pipez:fluid_pipe` at `(2,100,0)`
- Runs `/pipez extract`, `/pipez upgrade`, `/pipez mode`, `/pipez filter_add`, `/pipez filter_tag`, `/pipez filter_clear`, and `/pipez inspect` (asserts `net=2`, verifying `fluid_pipe` is excluded from the item network)
- Asserts `loot give @s mine 0 100 0` (`pipez:item_pipe` >= 5) and `loot give @s mine 2 100 0` (`pipez:fluid_pipe` >= 1)
- Forbidden log patterns include `failed to load mod.*pipez`, `panicked at.*pipez`, `ERROR.*pipez`, and `invalid data file.*pipez`

## Known Gaps
- Custom `ExtractScreen` / `FilterScreen` container GUIs (replaced by wrench/upgrade/tool interactions + `/pipez` commands).
- Single pipe-wide upgrade slot rather than upstream 6-slot per-side upgrade inventory (and drop-on-unextract).
- `pipez:gas_pipe` chemical transfer & recipe (no Mekanism chemical capability / `mekanism:alloy_infused` in Horizon 0342a42).
- `pipez:copy_components` (5) and `pipez:clear_components` (1) custom recipe serializers.
- Dynamic `PipeRenderer` extract-cap overlay and per-arm collision boxes.
- Item hover tooltips & upstream 1.21.1 item data component migration.
- `ServerConfig` TOML runtime override file.
- JEI / Jade / The One Probe integrations.
