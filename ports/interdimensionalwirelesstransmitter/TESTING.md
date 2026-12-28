# Testing Report: Interdimensional Wireless Transmitter (`interdimensionalwirelesstransmitter`)

- **Mode:** `native`
- **Asset policy:** `PERMISSIVE_EXTRACT` (MIT, Ultramega)
- **Target:** Horizon Nightly `nightly-2026-12-25-0342a42` (MC 26.4.1)
- **Package:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/interdimensionalwirelesstransmitter.hmod` (106,897 bytes, SHA-256 `ae63f215f7b776df5663e9846d2d27f0e4fcfdba59d09fd18f2948b2a08144d9`)

## Results (`bash ports/interdimensionalwirelesstransmitter/check.sh`)

1. **Pure-Rust logic tests (`tests/logic`):** **9/9 passed** (0 warnings)
   - Upstream constants (`DEFAULT_ENERGY_USAGE=100`, `MAX_ENERGY_USAGE=i64::MAX`, `INFINITE_RANGE=i32::MAX`, `TRANSMITTING_FRAMES=20`, icon widths `11`/`20`, rate limit `4.0/s`)
   - All 16 unique colored block IDs (`light_blue` = unprefixed default) and round-trip parsing
   - `ColoredConnectionStrategy.colorsAllowConnecting` rules
   - `DefaultDirectionType.FACE_CLICKED` placement and exact 6-direction `VoxelShape` pixel coordinates
   - `RedstoneMode` evaluation and cycle order (`IGNORE -> HIGH -> LOW -> IGNORE`)
   - Node connection targeting and cross-dimensional infinite-range player validation
   - `TransmittingIcon` 20-frame animation cycling and reset
   - `TransmitterRegistry` lifecycle, energy clamping/accounting, deterministic iteration, and serialization round-trip
   - Corrupt serialization rejection
2. **FakeHost SDK tests (`mod`):** **3/3 passed** (0 warnings)
   - `registers_all_16_blocks_cleanly_on_fake_host` (verifies all 6 `/iwt` command usages register)
   - `command_handlers_track_status_energy_and_mode` (verifies `status`, `range`, `list`, `energy`, `mode`, blockstate update request, and non-matching command passthrough)
   - `state_persists_and_reloads_from_world_dir` (atomic write/reload round-trip)
3. **Content build (`tools/build_content.py`):** **OK**
   - Assets extracted: 71 (`blockstates/`, `models/`, `textures/`, `lang/`), plus 16 Horizon 26.4.1 `items/*.json` definitions and explicit `en_us.json` names for all 16 variants + creative tab title
   - Data extracted/converted: 16 block loot tables (26.4.1 `"type"` format), 17 recipes (26.4.1 flat string ingredient format), 18 tags (1 item tag + `minecraft:mineable/pickaxe` + 16 `c:dyes/*` tags), 17 advancements (dangling `refinedstorage:wireless` parent removed), 16 Horizon block declarations (`sounds: "minecraft:stone"`, `strength(2.0, 6.0)`, `occludes: false`, exact `VoxelShape` boxes, `active`/`direction` state properties), 1 creative tab
4. **Pack & check (`cargo-horizon-mod build` + `check`):** **OK** (`Nightly compatibility: portable`, native `.so` compiled cleanly)

## Headless Live Verification

- Spec updated in [`tests/headless_spec.json`](tests/headless_spec.json) (gives default + red variants, places block, runs `/iwt status`, `/iwt range`, `/iwt energy 250`, `/iwt mode ... high/ignore`, asserts `active=false`/`active=true` blockstate updates, checks forbidden log patterns).
- Status: `pending_native_build` (native mods are built by the orchestrator's wave-level `horizon-launcher native-build`).
