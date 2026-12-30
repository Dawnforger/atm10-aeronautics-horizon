# Testing: XyCraft Core (`xycraft_core`)

- **Mode:** `native`
- **Asset policy:** `ARR_USE_JAR` (zero upstream textures/models/shaders/sounds/lang files copied; 100% clean-room Rust behavior + clean-room procedural placeholder PNG textures for `xycraft_core:errored` and `xycraft_core:errored_bucket`).
- **Horizon target:** `nightly-2026-12-25-0342a42` (`0342a42bd8279d6d5ba4b06ef6f3271b797f5667`, MC 26.4.1).
- **Artifact:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/xycraft_core.hmod` (27,206 bytes, SHA-256 `2ffc97a0b978ad90cb597565e72a8b563c946d5f381d1fbcb951ff85fcc3257d`, nightly compatibility: `portable`).

## Verification Run (`bash ports/xycraft_core/check.sh`)

| Step | Result | Details |
|------|--------|---------|
| 1/4 Pure-Rust logic tests (`tests/logic`) | PASS | **11/11** passed (0 warnings) |
| 2/4 `FakeHost` SDK tests (`mod`) | PASS | **11/11** passed (0 warnings) |
| 3/4 Clean-room content generation (`tools/build_content.py`) | PASS | 4 procedural PNG textures, 2 items, 1 fluid (`errored`), 5 tags (`c` + `xycraft`), 109-key lang superset, clean-room `blocks.json` atlas |
| 4/4 `cargo-horizon-mod build` + `check` | PASS | Native library built cleanly; `portable` compatibility; `.hmod` copied to `dist/xycraft_core.hmod` |

### Logic Test Coverage (`tests/logic/src/lib.rs`)
- `ids_and_canonicalization`
- `xycraft_and_notable_colors_exact_argb` (`XyCraftColor`, `NotableColor`, hex parsing/formatting, `lerp_color`)
- `config_defaults_and_measuring_units` (`CoreServerConfig`, `CoreClientConfig`, clamping, `Buckets`/`Liters`/`Units`)
- `energy_storage_insert_extract_simulate_transfer`
- `player_stages_unlock_lock_all`
- `system_registry_frequencies_and_block_tick_queue` (`cleanup_capability`, `janitor`, `1s`/`5t`/`Nt` parsing, chunk-indexed queue)
- `volume_registry_spans_negative_and_multiple_chunks`
- `ctm_adjacency_matches_upstream_uv_windows`
- `cuboid_multiblock_usage_classification`
- `pipe_network_merges_and_splits_on_removal`
- `parse_bool_variants`

### SDK / Integration Test Coverage (`mod/src/lib.rs`)
- `registers_cleanly_on_fake_host`
- `all_command_usages_use_valid_typed_tokens`
- `info_and_systems_commands_dispatch_properly`
- `server_tick_drains_cleanup_queue_on_interval`
- `config_paradigm_command_updates_state`
- `id_argument_accepts_id_and_string_variants` (`<id:id>` accepts `CommandArgumentValue::Id` and `String`; bare names re-homed to `xycraft_core`)
- `systems_commands_accept_id_variant_and_report_unknown`
- `config_rejects_unknown_paradigm_and_missing_args_are_reported`
- `favored_color_defaults_blue_and_persists`
- `disabled_cleanup_system_does_not_queue_block_changes`
- `command_usages_are_unique_and_placeholders_typed`

## 2026-12 Wave 3 audit changes
- **Declared blocks: 0** (upstream core registers none; 2 items `errored`/`errored_bucket` + fluid `errored`).
- `<stage:id>` / `<system:id>` handlers previously matched only `CommandArgumentValue::String`; now accept `Id` and `String` (`id_argument`).
- `xycraft stage lock` validates ids like `unlock`; `<color:word>` → `<color:string>` (hex `#`/`0x` forms are not valid Brigadier words).
- `mod/assets/xycraft_core/lang/en_us.json` is now a 109-key superset (all upstream tag/config/command/unit keys) so the mod-layer lang file cannot shadow `[[jar]]` keys.
- Dropped `assets/minecraft/atlases` from `[[jar]] take` (upstream atlas = `xycraft_core:fxsprite` procedural CloudFX, unsupported); shipped clean-room `assets/minecraft/atlases/blocks.json` for the errored fluid sprites.
- Added verified CurseForge CDN `url` (SHA-512 matches the local jar).
- `.hmod` audit: 24 entries, 0 byte-identical upstream files.

## Live Headless Spec (`tests/headless_spec.json`)
Status: **`pending_wave_native_build`** (wave-level `horizon-launcher native-build` is run by the orchestrator, not by individual port workers).
Spec exercises (34 steps, plus forbidden patterns `recipes: invalid ingredient`, `invalid data file`): `xycraft info`, `systems` get/set enabled+frequency (+unknown system), `give` of `errored` and `errored_bucket`, `config paradigm` set/get, `color set/get`, `stage unlock/list/lock` + `unlock all`/`lock all` — all via `assert_message`.

## Verified API & Scope Gaps
1. **Bytecode Mixins:** `FlowingFluidMixin`, `FarmHydrationMixin`, `ItemEntityTickMixin`, `LevelRainShieldMixin`, `DirtFeature`, `BlockBehaviourEventMixin`, `RainLevelRendererMixin`, and `CreativeInventoryFocusMixin` cannot run as Mixins in Horizon 0342a42. `VolumeRegistry` and `block_changed_by` queueing provide the underlying data structures.
2. **Client Shaders & UI Toolkit:** Custom GLSL core shaders (`icosphere`, `laser`, `laser_node`), `CloudFX`, and `BaseMenuUI` 9-slice widgets are not ported.
3. **CTM Runtime Hook:** `xycraft_core` declares no blocks of its own; exact `Adjacency` UV remapping math is implemented in `rules::Adjacency` for dependent XyCraft modules.
4. **Persistence & Sync Packets:** NeoForge `AttachmentType` NBT persistence, `ModConfigSpec` TOML files, and custom `NetworkHandler` sync packets are modeled in-process rather than synced over custom wire channels.
5. **JarJar Libraries:** `jgrapht-core-1.4.0` / `jgrapht-ext-1.4.0` are replaced with a clean-room Rust `PipeNetwork`.
6. **Optional Third-Party Compat:** Compat stubs for absent mods (`AE2`, `Chipped`, `Create`, `EnderIO`, `FramedBlocks`, `JEI`, `Mekanism`, `RS`, `RS2`) are omitted.
