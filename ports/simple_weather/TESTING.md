# Testing: Simple Weather (`simple_weather`)

- **Mode:** `native` (`side = "both"`, `capabilities = ["registries"]`)
- **Asset policy:** `ARR_USE_JAR` — clean-room procedural assets only (`rain.png` 183B, `rain.json`, `snow.json`); **zero** bytes copied from `simple_weather-1.0.13-hotfix.jar`.
- **Target:** Horizon `0342a42bd8279d6d5ba4b06ef6f3271b797f5667` (MC 26.4.1), portable native-1 `.hmod`.

## Verification Run (`bash ports/simple_weather/check.sh`)

| Step | Result |
|------|--------|
| `1/4` Pure-Rust logic tests (`tests/logic/`) | **10/10 passed** (0 warnings) |
| `2/4` Horizon SDK / `FakeHost` / provider / command tests (`mod/`) | **6/6 passed** (0 warnings) |
| `3/4` Clean-room content build (`tools/build_content.py`) | **OK** (`rain.png` 183B, `rain.json`, `snow.json`) |
| `4/4` `cargo-horizon-mod build` + `check` | **OK** (`portable`, `26834` bytes, SHA-256 `1f99b4bd5237b0fb5775edfa6cf86956c35b3db5ada80c2982215534c597e0ab`) |

Output artifact: `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/simple_weather.hmod`

## Test Coverage

### Pure domain logic (`tests/logic/src/lib.rs`)
- `smoke_mod_id_valid`
- `config_defaults_match_upstream_jar` (all 17 `SimpleWeatherConfig` defaults)
- `config_validation_bounds_and_errors` (all min/max range bounds, booleans, unknown keys)
- `config_toml_roundtrip` (`[Rain]` / `[Snow]` TOML layout matching `simple_weather-client.toml`)
- `hsb_and_april_fools_tint_math` (`ColorUtils.HSBtoFRGB`, `0.8` rain tint multiplier, `0xCCCCCC` snow color, April 1st hue cycling, lossless RGB24 packing in `f32`)
- `spawn_counts_quality_and_lead_center` (`4500`/`7875`, `ParticleStatus` divisors `1/2/4`, `* 32` velocity lead, pause/rain guards)
- `rain_exclusion_height_resolution_and_precip_rules` (`|dx| < 3 && |dz| < 3`, `+24` height offset/retry, `shouldNotPrecipitateAt`)
- `rain_and_snow_physics_and_turbulence` (provider velocity, gravity `0.04 * 0.0125`, drag `1.0`/`0.96`, shrink `0.9` after `0.7` lifetime, collision splash %)
- `command_parser_and_formatting` (`/simpleweather` parser, status/list formatting, alpha threshold, color lerp)
- `deterministic_spawn_rate_matches_chance` (statistical verification of `0.00625` spawn chance over 160,000 trials)

### SDK & host integration (`mod/src/lib.rs`)
- `registers_cleanly_on_fake_host` (`testing::with_mods` + `FakeHost`)
- `particle_groups_and_providers_register` (`Translucent` rain group, `Opaque` snow group, both providers)
- `rain_provider_ticks_gravity_shrink_and_collision`
- `snow_provider_ticks_and_removes_on_ground`
- `command_execution_mutates_config_safely`
- `camera_velocity_handles_normal_and_teleport_steps`

## Headless Test Spec (`tests/headless_spec.json`)

Exercises live server commands registered via `register_commands` / `run_mod_command` after the wave-level `horizon-launcher native-build`:
- `simpleweather status` -> asserts `[simple_weather] enabled=true count=4500/7875`
- `simpleweather set rain_range 32` -> asserts `[simple_weather] rain_range=32`
- `simpleweather get rain_range` -> asserts `[simple_weather] rain_range=32`
- `simpleweather toggle` -> asserts `[simple_weather] override_weather=false`
- `simpleweather reset` -> asserts `[simple_weather] reset to defaults`
- `sw get rain_range` -> asserts `[simple_weather] rain_range=22`

Status: `pending_native_build` (not run here because orchestrator performs wave-level `horizon-launcher native-build`).

## Known Horizon 0342a42 API Gaps
1. `ModParticle` / `ParticleProvider` lacks velocity-aligned billboard quaternion rotation (`orientTowardsVelocity`).
2. `ParticleProvider::tick` has no `Host`/world access: rain splashes emit from `tick_weather_effects` at surface height using `rain_collision_percent`, mid-flight biome color re-sampling uses spawn-time tint (age offset still runs), and `isFluidAtPosition` / custom `AABB` render culling are not exposed on `ModParticle`.
3. `ClientHost` lacks direct local player velocity read (derived from camera delta) and NeoForge `IConfigScreenFactory` GUI screen (replaced by `/simpleweather` & `/sw` commands).
4. `ParticleGroup` blend mode (`Opaque` vs `Translucent` at `alpha > 0.95`) is fixed at startup during `register_particle_groups`.
5. `ARR_USE_JAR`: clean-room procedural `rain.png` + particle JSONs generated; upstream jar `en_us.json` omitted.
