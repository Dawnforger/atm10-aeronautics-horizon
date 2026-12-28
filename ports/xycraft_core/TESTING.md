# Testing: XyCraft Core (`xycraft_core`)

- **Mode:** `native`
- **Asset policy:** `ARR_USE_JAR` (zero upstream textures/models/shaders/sounds/lang files copied; 100% clean-room Rust behavior + clean-room procedural placeholder PNG textures for `xycraft_core:errored` and `xycraft_core:errored_bucket`).
- **Horizon target:** `nightly-2026-12-25-0342a42` (`0342a42bd8279d6d5ba4b06ef6f3271b797f5667`, MC 26.4.1).
- **Artifact:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/xycraft_core.hmod` (24,222 bytes, SHA-256 `e17718db0595ebcee1a0766775b646013ae31ffac88b09e52ef2b1c9a2fd613b`, nightly compatibility: `portable`).

## Verification Run (`bash ports/xycraft_core/check.sh`)

| Step | Result | Details |
|------|--------|---------|
| 1/4 Pure-Rust logic tests (`tests/logic`) | PASS | **11/11** passed (0 warnings) |
| 2/4 `FakeHost` SDK tests (`mod`) | PASS | **5/5** passed (0 warnings) |
| 3/4 Clean-room content generation (`tools/build_content.py`) | PASS | 4 procedural PNG textures, 2 items, 1 fluid (`errored`), 5 tags (`c` + `xycraft`) |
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

## Live Headless Spec (`tests/headless_spec.json`)
Status: **`pending_wave_native_build`** (wave-level `horizon-launcher native-build` is run by the orchestrator, not by individual port workers).
Spec exercises:
1. `xycraft info` -> asserts `[xycraft_core] paradigm=Xynergy`
2. `xycraft systems xycraft_core:janitor enabled` -> asserts `System xycraft_core:janitor is enabled`
3. `xycraft systems xycraft_core:janitor frequency 5` -> asserts `frequency set to 5t`
4. `give @p xycraft_core:errored 1` -> asserts `Gave 1`
5. `xycraft config paradigm Neo` -> asserts `Energy paradigm set to Neo`

## Verified API & Scope Gaps
1. **Bytecode Mixins:** `FlowingFluidMixin`, `FarmHydrationMixin`, `ItemEntityTickMixin`, `LevelRainShieldMixin`, `DirtFeature`, `BlockBehaviourEventMixin`, `RainLevelRendererMixin`, and `CreativeInventoryFocusMixin` cannot run as Mixins in Horizon 0342a42. `VolumeRegistry` and `block_changed_by` queueing provide the underlying data structures.
2. **Client Shaders & UI Toolkit:** Custom GLSL core shaders (`icosphere`, `laser`, `laser_node`), `CloudFX`, and `BaseMenuUI` 9-slice widgets are not ported.
3. **CTM Runtime Hook:** `xycraft_core` declares no blocks of its own; exact `Adjacency` UV remapping math is implemented in `rules::Adjacency` for dependent XyCraft modules.
4. **Persistence & Sync Packets:** NeoForge `AttachmentType` NBT persistence, `ModConfigSpec` TOML files, and custom `NetworkHandler` sync packets are modeled in-process rather than synced over custom wire channels.
5. **JarJar Libraries:** `jgrapht-core-1.4.0` / `jgrapht-ext-1.4.0` are replaced with a clean-room Rust `PipeNetwork`.
6. **Optional Third-Party Compat:** Compat stubs for absent mods (`AE2`, `Chipped`, `Create`, `EnderIO`, `FramedBlocks`, `JEI`, `Mekanism`, `RS`, `RS2`) are omitted.
