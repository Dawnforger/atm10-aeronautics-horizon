# Testing: Simple Weather (`simple_weather`)

- **Mode:** `native` (`side = "both"`, `capabilities = ["registries"]`)
- **Declared blocks / items:** `0` blocks, `0` items (weather particles + commands only).
- **Asset policy:** `ARR_USE_JAR` — clean-room procedural assets only (`rain.png` 183B, `rain.json`, `snow.json`); **zero** bytes copied from `simple_weather-1.0.13-hotfix.jar`. Upstream `assets/simple_weather` (including `en_us.json`) is layered via `[[jar]]` with exact SHA-512 `9c7d4480e442398dbf3642b819533491d987f9e1a1baf1427c9b04e224c4cc30eae82632881e5d4b3a56b13f98d2b3b9e5007c88c0c995a11c3f27f38099f5a2`.
- **Target:** Horizon `0342a42bd8279d6d5ba4b06ef6f3271b797f5667` (MC 26.4.1), portable native-1 `.hmod`.

## Deep Audit Fixes Applied (All 13 Upstream Java Classes)

1. **Direct local player velocity lead (`game.rs`):** Fixed false SDK gap claim — `ClientHost` exposes `host.local_player().and_then(|p| p.entity().velocity(host))` (`API 379`, `WorldOnly`). Velocity lead now reads player velocity directly matching `SimpleWeather$NeoBus.renderWeather`, falling back cleanly to per-tick camera delta when unavailable or non-finite.
2. **Ambient rain sound restoration (`rules.rs`, `game.rs`, `lib.rs`):** Upstream `WeatherLevelRendererMixin` only forces `ParticleStatus.MINIMAL` for splashes while preserving ambient rain audio; cancelling `tick_weather_effects` in Horizon silenced it. Added `RainSoundTimer` + `select_rain_sound` playing `minecraft:weather.rain` (vol `0.2`, pitch `1.0`) or muffled `minecraft:weather.rain.above` (vol `0.1`, pitch `0.5`) on `SoundSource::Weather` via `play_local_sound`.
3. **Real `isCollisionShapeFullBlock` check (`rules.rs`, `game.rs`):** Replaced the redundant `pos[1] < surface_height` check with `level.collision_boxes(host, aabb)` + `rules::is_full_unit_collision_box` (called only after heightmap, sky, and biome precipitation pass).
4. **Exact rain turbulence Z constant (`rules.rs`):** Split `RAIN_TURBULENCE_XZ` into `RAIN_TURBULENCE_X` (`1.05`) and `RAIN_TURBULENCE_Z` (`1.049_999_952_316_284_2`, i.e., `1.05f as f64`) matching `RainParticle.tick()` bytecode alongside `RAIN_TURBULENCE_Y` (`0.95f as f64`).
5. **Splash gating, column dedup & determinism (`game.rs`):** Deduplicated `(x, z)` columns via `BTreeSet` before `client_surface_columns`, switched caches to `BTreeMap`, simplified `client_biome` lookup pos to `[x, spawn_y, z]`, and gated `minecraft:rain` splashes on rain actually spawning above a rain-receiving surface.

## Verification Run

| Step | Result |
|------|--------|
| `1/4` Pure-Rust logic tests (`tests/logic/`) | **14/14 passed** (0 warnings) |
| `2/4` Horizon SDK / `FakeHost` / provider / command tests (`mod/`) | **12/12 passed** (0 warnings) |
| `3/4` Clean-room content build (`tools/build_content.py`) | **OK** (`rain.png` 183B, `rain.json`, `snow.json`) |
| `4/4` `cargo-horizon-mod build` + `check --uses` + `fits` | **OK** (`portable`, `30551` bytes, SHA-256 `95ee0151cc80cd90a8fecd163e94af7e9a17dfa0c9493f52a2f42a1d129bd951`, `0ee5716 fits`) |
| `texture_audit.py simple_weather` | **100% `ok=True`** (`blk=0/0 itm=0/0 mtex=0 arr=0`) |

Note on `cargo-horizon-mod check <hmod>`: CurseForge-only `simple_weather-1.0.13-hotfix.jar` is not indexed on Modrinth, so online `check <hmod>` reports `not found by SHA-512`; local jar SHA-512 matches `horizon-mod.toml` byte-for-byte.

Output artifact: `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/simple_weather.hmod`

## Test Coverage

### Pure domain logic (`tests/logic/src/lib.rs` — 14 tests)
- `smoke_mod_id_valid`
- `config_defaults_match_upstream_jar` (all 17 `SimpleWeatherConfig` defaults)
- `config_validation_bounds_and_errors` (range bounds, booleans, unknown keys)
- `all_17_config_keys_bound_and_parse_aliases` (thunder count, snow bounds, `NaN`/`inf`, `0`/`1`, `format_list`)
- `config_toml_roundtrip` (`[Rain]` / `[Snow]` TOML layout matching `simple_weather-client.toml`)
- `hsb_and_april_fools_tint_math` (`ColorUtils.HSBtoFRGB`, `0.8` rain tint multiplier, `0xCCCCCC` snow color, April 1st hue cycling, lossless RGB24 packing in `f32`)
- `spawn_counts_quality_and_lead_center` (`4500`/`7875`, `ParticleStatus` divisors `1/2/4`, `* 32` velocity lead, pause/rain guards)
- `rain_exclusion_height_resolution_and_precip_rules` (`|dx| < 3 && |dz| < 3`, `+24` height offset/retry, `shouldNotPrecipitateAt`)
- `full_unit_collision_box_detection` (unit cube vs slab/fence/empty boxes)
- `rain_and_snow_physics_and_turbulence` (provider velocity, gravity `0.04 * 0.0125`, drag `1.0`/`0.96`, shrink `0.9` after `0.7` lifetime, collision splash %)
- `rain_turbulence_matches_exact_upstream_constants` (exact `1.05d` X, `1.05f` Z, `0.95f` Y)
- `ambient_rain_sound_timer_and_event_selection` (`RainSoundTimer` cadence, dry reset, exposed `weather.rain` vs muffled `weather.rain.above`)
- `command_parser_and_formatting` (`/simpleweather` parser, status/list formatting, alpha threshold, color lerp)
- `deterministic_spawn_rate_matches_chance` (statistical verification of `0.00625` spawn chance over 160,000 trials)

### SDK & host integration (`mod/src/lib.rs` — 12 tests)
- `registers_cleanly_on_fake_host`
- `particle_groups_and_providers_register`
- `particle_groups_switch_to_opaque_above_threshold` (`0.96` -> `Opaque`, `0.95` -> `Translucent`)
- `rain_provider_ticks_gravity_shrink_and_collision`
- `rain_provider_respects_zero_blend_frequency_and_expiration`
- `snow_provider_ticks_and_removes_on_ground`
- `command_execution_mutates_config_safely`
- `command_handles_list_help_unknown_key_and_aliases`
- `register_commands_exposes_all_simpleweather_and_sw_usages` (all 16 usages)
- `weather_override_toggles_cancel_and_continue_flow`
- `camera_velocity_handles_normal_and_teleport_steps`
- `resolve_velocity_prefers_local_player_and_falls_back_cleanly`

## Headless Test Spec (`tests/headless_spec.json` — 28 steps)
Exercises live commands and weather state with unique assertion strings:
- `simpleweather status` (all default values)
- `simpleweather list` (all 17 keys incl. `use_cached_aabb=true, full_biome_lookup=true`)
- `simpleweather set rain_range 37` + `sw get rain_range`
- `simpleweather set rain_particle_alpha 0.55` (float arg)
- `simpleweather set rain_random false` (bool arg)
- `simpleweather toggle` (`override_weather=false`)
- `simpleweather set rain_range 999` (out-of-range error)
- `simpleweather set bogus_key 1` (unknown key error)
- `simpleweather help`
- `simpleweather reset` + `sw status` + `weather rain` + `sw get rain_particle_alpha` + `weather clear`

Status: `pending` (awaiting `@verifier` rerun).

## Known Horizon 0342a42 API Gaps
1. `ModParticle` / `ParticleProvider` lacks velocity-aligned billboard quaternion rotation (`orientTowardsVelocity`).
2. `ParticleProvider::tick` has no `Host`/world access: rain splashes emit from `tick_weather_effects` at surface height (gated on rain spawn + rain-receiving surface) rather than exact droplet impact tick, mid-flight biome color re-sampling uses spawn-time tint (age offset still runs), and `isFluidAtPosition` / custom `AABB` render culling are not exposed on `ModParticle`.
3. NeoForge `IConfigScreenFactory` GUI screen is replaced by `/simpleweather` & `/sw` commands.
4. `ParticleGroup` blend mode (`Opaque` vs `Translucent` at `alpha > 0.95`) is fixed at startup during `register_particle_groups`.
5. Ambient rain audio is restored via `play_local_sound`; weather smoke on lava/magma/campfires is not re-emitted.
6. `ARR_USE_JAR`: clean-room procedural `rain.png` + particle JSONs generated; upstream `en_us.json` layered from local jar via `[[jar]]`.
