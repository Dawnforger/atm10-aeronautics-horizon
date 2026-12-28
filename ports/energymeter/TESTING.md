# Testing Report: Energy Meter (`energymeter`)

- **Mode:** `native`
- **Asset policy:** `ARR_USE_JAR`
- **Horizon target:** `nightly-2026-12-25-0342a42` (`0342a42bd8279d6d5ba4b06ef6f3271b797f5667`, MC 26.4.1)
- **Source jar:** `energymeter-neoforge-1.21.1-0.5.3.jar`
  - SHA-512: `1fc6c79a0ec35c3847aab7511b97f52c8bb4c1ba7171ae70162f1ef57ab0b412fc80f5bbeab90dd07b31ee27175bd084173952acb7153303bf11799cf0b955ca`
- **Status:** `check_passed` (**70%** parity estimate; awaiting orchestrator wave-level `native-build` for live headless run)

## Automated Checks (`bash ports/energymeter/check.sh`)

| Stage | Result | Details |
|---|---|---|
| 1/4 Logic tests (`tests/logic`) | PASS | **16 passed, 0 failed** (constants, config clamping, direction/side mapping, IoConfig priority & compact codec, front/consume guards, water-filling deterministic split, priority-order transfer, instant & smoothed rate formulas, inclusive zero-tolerance watchdog, transfer limit & simulate/consume, NumberFormatter truncation & SI prefixes, GraphHandler 11-sample/1.1x/pause, MathExpressionParser precedence/errors, 1x1/3x3/bar monitor multiblock detection, MeterState tick/status/analog, command parser) |
| 2/4 FakeHost SDK tests (`mod/`) | PASS | **5 passed, 0 failed** (command registration on FakeHost, full command pipeline io/set/inject/status/reset, math calc/division-by-zero, NBT round-trip for all 8 fields, analog comparator output calculation) |
| 3/4 Content build (`tools/build_content.py`) | PASS | Clean-room Horizon 26.4.1 declarations, recipes, loot tables, advancements, tags, and 2 item-definition wrappers (`energymeter:meter`, `energymeter:monitor`). **0 upstream ARR files copied.** |
| 4/4 Pack & check `.hmod` | PASS | `dist/energymeter.hmod` (37,452 bytes, SHA-256 `2557548d6a13fa06a7d767df318e3ed41894d2410471ac0e3ae89b0dcb4f50f4`, `jar energymeter 1.21.1-0.5.3 (1fc6c79a0ec3): verified`, `Nightly compatibility: portable`) |

## ARR Compliance Audit

- `assets/` inside `dist/energymeter.hmod` contains ONLY:
  - `assets/energymeter/items/meter.json` (clean-room 26.4.1 wrapper -> `energymeter:block/meter`)
  - `assets/energymeter/items/monitor.json` (clean-room 26.4.1 wrapper -> `energymeter:block/normal`)
- Client-side textures, models, blockstates, and lang files are layered directly from the player's local jar via `[[jar]]` with `take = ["assets/energymeter"]` (client-only jar layer; headless servers do not require the jar).
- `features = ["testing"]` is present ONLY in `[dev-dependencies]` of `mod/Cargo.toml`.

## Live Headless Spec (`tests/headless_spec.json`)

Ready for wave-level `native-build` + `headless_test_runner.py`:
- Gives `energymeter:meter` (2) and `energymeter:monitor` (4) and asserts inventory.
- Places `energymeter:meter[facing=north]` at `(0,64,0)` and asserts block.
- Runs `/energymeter io 0 64 0 south in`, `io ... east out 4`, `set ... limit 1000*2`, `inject ... 5000`, `status ...`, and `calc (10+5)*100` asserting formatted outputs (`IN`, `prio 4`, `transfer_limit=2000`, `Injected 2000 FE`, `400.0 FE/t`, `1500`).
- Places a 2x1 monitor wall at `(1,64,0)`–`(2,64,0)` and runs `/energymeter monitor 1 64 0`, asserting `2x1 monitor`.

## Known Gaps (Horizon 0342a42)

1. **Cross-mod FE/RF energy capability ecosystem:** Horizon has generic block capabilities (`provide_block_capability`), but no standardized cross-mod `IEnergyStorage` trait yet. The full accounting/split/transfer/consume logic lives in `rules.rs` and can be driven via `/energymeter inject`.
2. **Custom GUI screens & front digital readout renderer:** Upstream's 3-tab animated UI (`MeterScreen`, `MonitorScreen`) and front text `BlockEntityRenderer` are deferred. Right-clicking either block prints live stats, and `/energymeter` exposes full configuration.
3. **Optional compat (`computercraft`, `guideme`):** No Horizon ports yet. All 11 `MeterPeripheral.getData()` fields are represented in `rules::MeterSnapshot` and `/energymeter status`.
4. **Upstream Mixin (`WidgetTooltipMixin`):** Not applicable without upstream vanilla widget screens.
5. **Redstone panel:** Upstream's Redstone GUI tab is WIP in 0.5.3. This port adds a basic comparator `analog_output` signal (0..=15 proportional to rate/limit, or log10 when unlimited).
