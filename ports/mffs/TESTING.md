# Testing Report: Modular Force Field System (`mffs`)

- **Mode:** `native`
- **Asset policy:** `ARR_USE_JAR` (zero upstream textures/models/sounds/lang copied; verified `0` ARR asset entries in `mffs.hmod`)
- **Source jar:** `mffs-5.4.44.jar` (SHA-512 `a63689819b43...`, staged via `cargo-horizon-mod horizon-mod use-jar`)

## Verification Summary

| Stage | Result | Details |
| --- | --- | --- |
| Logic unit tests (`tests/logic/`) | **12 / 12 passed** | `Config` defaults, Fortron capacity formulas, all 25 module costs, Coercion Deriver Derive/Integrate/catalyst fallback, Fortron Capacitor range/rate/`EQUALIZE`/`DISTRIBUTE`/`DRAIN`, Projector modes (`Cube`/`Sphere`/`Tube`/`Pyramid`/`Cylinder`/`Custom`) + `Dome` + translation + speed/amplifier/cost, Biometric & Interdiction rules, custom bounds & SplitMix64 frequency generation, `FrequencyGrid` cleanup |
| `FakeHost` SDK tests (`mod/`) | **2 / 2 passed** | `registers_cleanly_on_fake_host` (`/mffs status`, `/mffs calc cube 2`, `/mffs config`, `/mffs freq random`), `explosion_and_spawn_hooks_protect_mffs_state` |
| Content generation (`tools/build_content.py`) | **OK** | 6 blocks, 40 items, 45 clean-room `assets/mffs/items/*.json` pointers, 44 converted 26.4.1 recipes, loot tables, damage type `mffs:field_shock`, tags (`c`, `mffs`, `minecraft` only) |
| `cargo-horizon-mod horizon-mod build` | **OK** | `mod/target/horizon-mod/mffs.hmod` (copied to `dist/mffs.hmod`, 79 KB, 157 entries) + `libmffs.so`, `Nightly compatibility: portable` |
| `cargo-horizon-mod horizon-mod check --uses` | **OK** | 469 API items used, 0 compiler warnings in `mffs`, `Nightly compatibility: portable` |
| `cargo-horizon-mod horizon-mod check mffs.hmod` | **External hash gap** | `jar mffs 5.4.44 (a63689819b43): not found by SHA-512` — ATM10A's CurseForge jar hash differs from Modrinth's `mffs-5.4.44.jar` hash (`a62f9d295829a59c...`). Staged locally via `use-jar`. |
| Headless live test | **Pending** | Spec ready in `tests/headless_spec.json` (commands, `give`, `setblock`, inventory/block assertions). Native build deferred to wave orchestrator. |

## Audits

- `mod/Cargo.toml`: `features = ["testing"]` is ONLY in `[dev-dependencies]`.
- `mod/horizon-mod.toml`: `id = "mffs"`, no duplicate `namespaces = ["mffs"]`, no foreign compat namespaces.
- `mod/data/mffs/horizon/block/*.json`: all `"sounds"` use real block IDs (`minecraft:iron_block`, `minecraft:glass`).
- `mod/src/lib.rs`: each `BlockEntityPart` is attached ONLY via `r.block_entity_part(...)` (never also `r.block_part(...)`); `ForceFieldPart` is attached via `r.block_part(...)`.
- `mod/src/lib.rs`: commands use `<mode:id>` and `<scale:integer>`.
- `mffs.hmod`: `0` upstream `textures/`, `models/`, `sounds/`, or `lang/` files copied.
