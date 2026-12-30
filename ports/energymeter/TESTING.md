# Testing Report: Energy Meter (`energymeter`)

- **Mode:** `native`
- **Asset policy:** `ARR_USE_JAR`
- **Horizon target:** `nightly-2026-12-25-0342a42` (`0342a42bd8279d6d5ba4b06ef6f3271b797f5667`, MC 26.4.1)
- **Source jar:** `energymeter-neoforge-1.21.1-0.5.3.jar`
  - SHA-512: `1fc6c79a0ec35c3847aab7511b97f52c8bb4c1ba7171ae70162f1ef57ab0b412fc80f5bbeab90dd07b31ee27175bd084173952acb7153303bf11799cf0b955ca`
- **Status:** `ready_for_verify` (**76%** parity estimate; awaiting `@verifier-static` + `@verifier` live `wave_verify.py` / `visual_block_check.py`)

## Audit Fixes Applied (vs. upstream `energymeter-neoforge-1.21.1-0.5.3.jar`)

1. **Double-counting bug fixed (`mod/src/lib.rs`, `MeterCommand::Inject`):** Previously both `MeterCommand::Inject` and `MeterState::tick` added injected energy to `total_energy` (causing `2000 FE` injected once to report `Total: 4.0 kFE` in the prior `headless_result.json`). `Inject` now feeds `energy_handler` only, reporting `est. <rate>` while `MeterState::tick` commits `total_energy` and `energy_rate` once per interval; `format_status_line` displays `Pending: <amt>` until the interval commits.
2. **MC 26.4.1 loot tables fixed (`tools/build_content.py`):** Replaced 1.21.1 `"conditions": [{"condition": ...}]`, `"rolls": 1.0`, `"bonus_rolls": 0.0` with 26.4.1 `"condition": {"type": "minecraft:survives_explosion"}` and integer `"rolls": 1` on both `meter.json` and `monitor.json`.
3. **MC 26.4.1 recipe advancements fixed (`tools/build_content.py`):** Replaced `"conditions": {"recipe": ...}` with `"conditions": {"recipes": ...}` on both `meter.json` and `monitor.json`.
4. **Block texture atlas manifest added (`tools/build_content.py`):** Added clean-room `assets/minecraft/atlases/blocks.json` registering all 32 `energymeter:block/*` textures referenced across all 21 jar models (verified 0 missing, 0 `>64px`/`ct=3` PNGs).
5. **IO guard enforcement (`mod/src/lib.rs`, `MeterCommand::Io`):** Reads the live meter `facing` state and enforces `IoConfig::set_respecting_front` (rejects configuring the display front face and rejects `OUT` in `CONSUME` mode).
6. **Command parity (`mod/src/lib.rs`):** Registered and dispatched `energymeter format <value:text>` (previously implemented in `rules.rs` only); `str_arg` handles both `CommandArgumentValue::String` and `CommandArgumentValue::Id`.
7. **Monitor multiblock parity (`mod/src/lib.rs`, `mod/src/game.rs`, `mod/src/rules.rs`):** `MeterCommand::Monitor` now enforces `isBindableMonitorBlock` (matching `facing` AND `bottom`), persists `width`/`height` on controller BE NBT (cleared on non-controllers via `replace_data`), `MonitorPart::on_destroyed_by_player` dismantles formed rectangles cleanly back to unbound `normal`/`controller=false`, and `MonitorPart::use_without_item` shows formed size.
8. **Cache eviction (`mod/src/lib.rs`, `MeterPart::affect_neighbors_after_removal`):** Removes cached `MeterState` entries when a meter block is removed (`!event.moved`), preventing stale state on replace.

## Automated Checks (`bash ports/energymeter/check.sh`)

| Stage | Result | Details |
|---|---|---|
| 1/4 Logic tests (`tests/logic`) | PASS | **22 passed, 0 failed** (adds `monitor_cells_in_rect`, inject+tick single-count regression, `format_energy` negative/NaN/Inf/P-Y prefixes, `from_look_toward_player` 6-face parity, math trailing-garbage/nested-unary, all-facing `set_respecting_front`, `format` command parser) |
| 2/4 FakeHost SDK tests (`mod/`) | PASS | **8 passed, 0 failed** (adds `format` command, consume-mode IO guard, `remove_meter` cache eviction, `COMMANDS` `<name:kind>` check, `MonitorNbt` round-trip/clear, single-count `inject`+`tick` pending->committed pipeline) |
| 3/4 Content build (`tools/build_content.py`) | PASS | Clean-room Horizon 26.4.1 declarations (**2 blocks, 2 items**), flat-string recipes, 26.4.1 loot tables & advancements, tags, 2 item wrappers, and `assets/minecraft/atlases/blocks.json` (32 entries). **0 upstream ARR files copied.** |
| 4/4 Pack & check `.hmod` | PASS | `dist/energymeter.hmod` (40,358 bytes, 22 entries, SHA-256 `9848a6097d76478253ae163f21e60ec14f962d9adf9bb0de23b39631c8b4d77e`, `jar energymeter 1.21.1-0.5.3 (1fc6c79a0ec3): verified`, `Nightly compatibility: portable`) |
| Texture audit (`texture_audit.py`) | PASS | `tex=100% ok=True blk=2/2 itm=2/2 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0` |

## ARR Compliance Audit

- `assets/` inside `dist/energymeter.hmod` contains ONLY:
  - `assets/energymeter/items/meter.json` (clean-room 26.4.1 wrapper -> `energymeter:block/meter`)
  - `assets/energymeter/items/monitor.json` (clean-room 26.4.1 wrapper -> `energymeter:block/normal`)
  - `assets/minecraft/atlases/blocks.json` (clean-room resource ID manifest for all 32 jar block textures)
- Zero PNGs, lang files, blockstates, or models copied into `mod/assets/` or `.hmod`.
- Client-side textures, models, blockstates, and lang files are layered directly from the player's local jar via `[[jar]]` with `take = ["assets/energymeter"]` (client-only jar layer; headless servers do not require the jar).
- `features = ["testing"]` is present ONLY in `[dev-dependencies]` of `mod/Cargo.toml`.

## Live Headless Spec (`tests/headless_spec.json`)

Updated for open-air `y=100` (with `fill ... air` clearance), strict forbidden log patterns (`failed to load mod.*energymeter`, `panicked at.*energymeter`, `invalid data file.*energymeter`, `using the missing texture for energymeter:`), and expanded assertions:
- Gives `energymeter:meter` (2) and `energymeter:monitor` (4) and asserts inventory.
- Places `energymeter:meter[facing=north]` at `(0,100,0)` and asserts block.
- Tests front-face guard rejection: `/energymeter io 0 100 0 north in` -> asserts `"front face is reserved"`.
- Configures `south in`, `east out 4`, `set limit 1000*2`, `inject 5000` -> asserts `Injected 2000 FE` and `est. 400.0 FE/t`.
- Waits `0.4s`, runs `/energymeter status 0 100 0` -> asserts **`Total: 2.0 kFE`** (verifies no double-counting on live server!).
- Runs `/energymeter calc (10+5)*100` (`1500`) and `/energymeter format 2500000` (`2.5 MFE/t`).
- Runs **`loot give @p mine 0 100 0`** and asserts `energymeter:meter` count >= 3.
- Places a 2x1 monitor wall facing `north` at `(1,100,0)`–`(2,100,0)` plus a mismatched `facing=east` monitor at `(3,100,0)`, runs `/energymeter monitor 1 100 0`, and asserts **`2x1 monitor`** (not `3x1`).
- Runs **`loot give @p mine 1 100 0`** and asserts `energymeter:monitor` count >= 5.
- Runs `/energymeter reset 0 100 0` -> asserts `Reset total energy`.

## Known Gaps (Horizon 0342a42)

1. **Cross-mod FE/RF energy capability ecosystem:** Horizon has generic block capabilities (`provide_block_capability`), but no standardized cross-mod `IEnergyStorage` trait yet. The full accounting/split/transfer/consume logic lives in `rules.rs` and can be driven via `/energymeter inject`.
2. **Custom GUI screens & front digital readout renderer:** Upstream's 3-tab animated UI (`MeterScreen`, `MonitorScreen`) and front text `BlockEntityRenderer` are deferred. Right-clicking either block prints live stats, and `/energymeter` exposes full configuration.
3. **Optional compat (`computercraft`, `guideme`):** No Horizon ports yet. All 11 `MeterPeripheral.getData()` fields are represented in `rules::MeterSnapshot` and `/energymeter status`.
4. **Upstream Mixin (`WidgetTooltipMixin`):** Not applicable without upstream vanilla widget screens.
5. **Redstone panel:** Upstream's Redstone GUI tab is WIP in 0.5.3. This port adds a basic comparator `analog_output` signal (0..=15 proportional to rate/limit, or log10 when unlimited).
