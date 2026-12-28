# Testing — Jumpy Boats (`jumpboat`)

Clean-room Horizon `0342a42` (MC `26.4.1`) native port of `jumpboat-1.21.0-1.0.5` (`ARR_USE_JAR`).
The upstream jar contains only 4 Java classes (`Config`, `Config$General`, `JumpBoat`, `mixin.MixinBoat`),
`jumpboat.mixin.json`, `neoforge.mods.toml`, and `pack.mcmeta` (zero textures, models, sounds, or lang files).

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | **PASS (12/12)** — defaults, validation bounds/NaN/inf, TOML roundtrip/partial/errors, boat & water ID matching, status inference priority, `onPlayerJump` water/land/air/underwater velocity math & splash flag lifecycle, boost clamping `[0, 100]`, anti-spam cooldown, vanilla `jumpRidingTicks -> jumpRidingScale` charge curve & state, deterministic AABB sampling |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | **PASS (6/6)** — clean registration, `/jumpboat` command registration/status/config validation/reset, honest failure when `/jumpboat jump` runs outside a boat, `entity_mount` dismount cleanup, `key.jump` charge/tick/release/cancel lifecycle, `server_tick` running-end phase gating |
| 3 | Content build (`tools/build_content.py`) | Content | **PASS** — `ARR_USE_JAR` respected; zero upstream assets/data extracted (`mod/assets/` and `mod/data/` empty) |
| 4 | `cargo-horizon-mod build` + `check` | Package | **PASS** — `dist/jumpboat.hmod` (22,767 bytes, SHA-256 `2c4844dfef8f403df697407e64d2956f052c8e3cb0a7e89a16555dfb529461fe`), portable nightly compat, native library `libjumpboat.so` built cleanly with zero warnings |
| 5 | Headless `horizon-client --headless --control` | Live | **pending** (native mod; orchestrator executes wave-level `horizon-launcher native-build` before running `tests/headless_spec.json`) |

## Headless Spec Coverage (`tests/headless_spec.json`)
- Verifies `jumpboat status` reports default `jumpHeightInWater=0.4` and `jumpHeightOnLand=0.3`.
- Verifies `jumpboat config water 0.6`, `jumpboat config land 0.5`, and `jumpboat config reset`.
- Verifies `jumpboat jump` returns an honest refusal (`steering a boat`) when invoked outside a boat.
- Checks logs contain no `failed to load mod.*jumpboat` or `panicked at.*jumpboat`.

## Known Horizon `0342a42` API Gaps
1. **No `Boat::status` / `EntityRef::is_in_water` for boats** (`Body::Other` in `native_entity_state.rs`). Workaround: inferred from `LevelRef::fluid_state` sampled across the boat AABB + `EntityRef::on_ground`.
2. **No client-side vehicle velocity setter / server-to-driver boat motion sync**: `ClientHost` has no `set_local_vehicle_velocity`, `EntityRef::set_velocity`/`push` return `false` on remote clients (`self.remote.is_some()`), and server-side `entity_set_velocity` mutates `self.boats[i].velocity` without sending vehicle motion back to the steering client. Authoritative server/singleplayer boat velocity works; remote multiplayer client-predicted steering won't reflect server velocity pushes.
3. **No `PlayerRideableJumping` interface mixin hook on vanilla boats**: vanilla's horse/camel jump-charge HUD bar does not render when riding a boat. Workaround: `key_mapping_pre` (`key.jump`) + `client_tick_pre` track hold duration using vanilla's `jumpRidingTicks -> jumpRidingScale` curve and send an optional typed serverbound play payload (`jumpboat:jump`).
