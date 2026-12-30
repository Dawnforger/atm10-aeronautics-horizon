# Testing — Jumpy Boats (`jumpboat`)

Clean-room Horizon `0342a42` (MC `26.4.1`) native port of `jumpboat-1.21.0-1.0.5` (`ARR_USE_JAR`).
The upstream jar contains only 4 Java classes (`Config`, `Config$General`, `JumpBoat`, `mixin.MixinBoat`),
`jumpboat.mixin.json`, `neoforge.mods.toml`, and `pack.mcmeta` (zero textures, models, sounds, or lang files).

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | **PASS (17/17)** — defaults, validation bounds/NaN/inf, TOML roundtrip/partial/errors, all vanilla boat/chest-boat/raft variants & water ID matching, status inference incl. `UNDER_FLOWING_WATER`, surface-floating boat fluid-height regression (`min=62.4, max=62.9625` -> `IN_WATER` not `UNDER_WATER`), `onPlayerJump` water/land/air/underwater/flowing velocity math & zero-boost splash lifecycle, boost clamping `[0, 100]`, anti-spam cooldown, vanilla `jumpRidingTicks -> jumpRidingScale` charge curve & key-repeat idempotency, HUD jump-bar rect centering & clamping, deterministic AABB/boundary sampling |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | **PASS (11/11)** — clean registration, `/jumpboat` command registration/status/config validation/reset, `run_mod_command` foreign-ignore / own-cancel, honest failure when `/jumpboat jump` runs outside a boat, `entity_mount` mount/non-boat-ignore + boat-dismount cleanup, `key.jump` charge/repeat/tick/release/cancel lifecycle, `server_tick` running-end phase gating, lowercase `SettingSpec` key + `en_us` translation validation, `ConfigKind::Server` registration contract, `config_loading`/`config_reloading` (malformed reload preserves last valid)/`config_unloading` lifecycle |
| 3 | Content build (`tools/build_content.py`) | Content | **PASS** — `ARR_USE_JAR` respected; zero upstream assets/data extracted (`mod/assets/` and `mod/data/` empty) |
| 4 | `cargo-horizon-mod build` + `check` | Package | **PASS** — `dist/jumpboat.hmod` (28,578 bytes, SHA-256 `3faecf353bd8a50ea3a7c98279ababff44d83d2665a3356dfdb2733248a85937`), portable nightly compat, native library `libjumpboat.so` built cleanly with zero warnings |
| 5 | Texture audit (`scaffold/texture_audit.py`) | Audit | **PASS** — `tex=100% ok=True blk=0/0 itm=0/0 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0` (0 declared blocks, 0 ARR leaks) |
| 6 | Headless `horizon-client --headless --control` | Live | **pending** (submitted to `@verifier` for live `wave_verify.py` on updated `dist/jumpboat.hmod`) |

## Headless Spec Coverage (`tests/headless_spec.json`)
- Verifies `jumpboat status` reports default `jumpHeightInWater=0.4` and `jumpHeightOnLand=0.3`.
- Verifies `jumpboat config get` returns both default values.
- Verifies `jumpboat config water 0.6` and `jumpboat config land 0.5` persist (`saved=true`).
- Verifies `jumpboat config reload` re-reads `jumpHeightInWater=0.6 jumpHeightOnLand=0.5` from `config/jumpboat-server.toml`.
- Verifies `jumpboat config water 9999999999` is rejected with `within`.
- Verifies `jumpboat config reset` restores `0.4` / `0.3` (`saved=true`).
- Verifies `jumpboat jump` returns an honest refusal (`steering a boat`) when invoked outside a boat.
- Verifies `jumpboat jump 150` is rejected with `out of range`.
- Checks logs contain no `failed to load mod.*jumpboat` or `panicked at.*jumpboat`.

## Audit Fixes Applied (Wave 2 Deep Audit)
1. **Surface-floating boat `UNDER_WATER` bug:** `sample_above_points_for_boat` previously returned `IN_WATER` boats as `UNDER_WATER` whenever `max_y < floor(max_y) + 1.0` (e.g., `62.9625` floating on water surface `62.8889`). Now compares actual vanilla fluid surface height (`falling ? 1.0 : amount / 9.0`) via `fluid_overlaps_body` / `fluid_covers_top` across `floor(max_y)..=floor(max_y + 0.001)` and distinguishes `UNDER_FLOWING_WATER`.
2. **OS key-repeat charge reset bug:** Horizon's `key_mapping_pre` fires `pressed=true` on key repeats. Switched to `JumpChargeState::begin_if_idle()` so holding `key.jump` smoothly charges to 100% boost instead of resetting to tick 0.
3. **Silent `SettingError::InvalidKey` bug:** `register_setting` previously passed uppercase keys (`"jumpHeightInWater"`, `"jumpHeightOnLand"`), which Horizon rejects. Fixed to lowercase `"jump_height_in_water"` / `"jump_height_on_land"` with usable `0.0..=2.0` slider range (step `0.05`; TOML/commands keep `0.0..=2_147_483_647.0`), registered clean-room `en_us` labels/tooltips via `ClientHost::set_translations`, and wired `setting_changed` (gated to `is_singleplayer_owner`).
4. **Server config lifecycle:** Wired `register_configs` (`ConfigKind::Server`, `jumpboat-server.toml`), `config_loading`, `config_reloading` (preserves last valid config on malformed TOML), and `config_unloading`.
5. **Clean-room jump bar HUD:** Added `register_hud_elements` (`jumpboat:jump_bar` above `minecraft:contextual_info_bar`, parent `minecraft:hotbar`) + `gui_layer_draw` rendering a vanilla-proportioned 182×5 charge bar while holding `key.jump` in a boat.

## Known Horizon `0342a42` API Gaps
1. **No `Boat::status` / `EntityRef::is_in_water` for boats** (`Body::Other` in `native_entity_state.rs`). Workaround: inferred from `LevelRef::fluid_state` surface height sampled across the boat AABB + `EntityRef::on_ground`.
2. **No client-side vehicle velocity setter / server-to-driver boat motion sync**: `ClientHost` has no `set_local_vehicle_velocity`. Authoritative server/singleplayer boat velocity works; remote multiplayer client-predicted steering may lag or miss server velocity pushes.
3. **No `PlayerRideableJumping` interface mixin hook on vanilla boats**: vanilla's exact horse/camel jump-meter sprite does not activate automatically. Workaround: `key_mapping_pre` (`key.jump`) + `client_tick_pre` track hold duration using vanilla's `jumpRidingTicks -> jumpRidingScale` curve, render a clean-room `jumpboat:jump_bar` HUD element, and send optional typed serverbound payload `jumpboat:jump`. Controller jump presses bypass `key_mapping_pre` per SDK contract.
