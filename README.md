# ATM10 Aeronautics → Horizon 26.4.1 Ports

Clean-room **Horizon (`nightly-2026-12-25-0342a42`, MC `26.4.1`)** ports and repeatable headless AI porting pipeline for **All the Mods 10: Aeronautics** (MC 1.21.1 NeoForge).

> **Status:** Early alpha (`v0.1.0-alpha.1`). All **173/173** targeted ports have built `.hmod` packages, pass unit/SDK checks, and pass live headless verification in Horizon `26.4.1` via `horizon-client --headless --control`. Combined live boot verified **300 mods** simultaneously (`173` ours + `occultism-horizon` `0.14.0-alpha.1` + `126` compatible Horizon registry mods) on Vulkan.

## Pinned Horizon Target
- **Version:** `nightly-2026-12-25-0342a42` (`game = "26.4.1"`)
- **Horizon commit:** `0342a42bd8279d6d5ba4b06ef6f3271b797f5667`
- **horizon-mixins commit:** `4b21053b491513f3991272cca1898e39889de06c`

## Audit & Wave Breakdown (429 ATM10A Jars)

| Category | Count |
| --- | ---: |
| Already ported in Horizon registry | 138 |
| Disregarded performance / shader / infra | 42 |
| Library / compat inlined | 76 |
| **Ported in this repository (`to_port`)** | **173** |

| Wave | Scope | Ports | `STATUS.json` | Live Headless |
| --- | --- | ---: | --- | ---: |
| Wave 1 | Content, data-driven & micro | 20 | 20 verified | 20/20 |
| Wave 2 | Small/medium utility & gameplay | 8 | 8 verified | 8/8 |
| Wave 3 | Tech, AE2, RS, Mekanism & automation | 48 | 48 verified | 48/48 |
| Wave 4 | Magic, Ars, Apotheosis, ATM & world | 31 | 30 verified, 1 `partial`\* | 31/31 |
| Wave 5 | Major storage, decor, Macaw's & FTB | 46 | 46 verified | 46/46 |
| Wave 6 | Create Aeronautics ecosystem & mega-mods | 20 | 19 verified, 1 `built_jar_check_gap`\* | 20/20 |
| **Total** | | **173** | **171 verified, 2 CurseForge jar-check notes** | **173/173** |

\* Both `starbunclemania` (`partial`, depends on unported `ars_nouveau`) and `mffs` (`built_jar_check_gap`) pass live headless verification; `cargo-horizon-mod check <hmod>` cannot resolve their CurseForge-only `[[jar]]` SHA-512 on Modrinth remotely (jars are staged locally).

## Repository Layout

- `manifest/` — full ATM10A audit & live assembly reports:
  - [`PORTING_BOARD.md`](manifest/PORTING_BOARD.md) — per-mod status table across all 429 jars
  - [`atm10a_inventory.json`](manifest/atm10a_inventory.json) — machine-readable inventory
  - [`live_assembly_report.json`](manifest/live_assembly_report.json) — 300-mod combined boot summary & exclusions
- `scaffold/` — repeatable porting, sanitization, asset wiring, and headless verification tooling:
  - `jar_inspector.py` — Java jar analyzer → `DOSSIER.md` / `dossier.json`
  - `content_converter.py` — MC 1.21.1 → Horizon 26.4.1 data converter
  - `new_mod_port.py` — Occultism-style native/content port scaffold generator
  - `sanitize_wave.py` — namespace hygiene, block sound/tag fixes, jar auto-staging, repack
  - `fix_all_assets.py` — wires `[[jar]]`, extracts missing permissive assets, generates clean-room MC 26.4.1 `assets/<ns>/items/*.json` pointers & maps `neoforge:fluid_container` buckets to vanilla bucket models
  - `build_registry_compat_pack.py` — builds clean-room MC 26.4.1 `items/*.json` compat pack for 26.3 Horizon registry mods (e.g., `mekanism`, `mekanismtools`, `integrateddynamics`, `functionalstorage`)
  - `headless_test_runner.py` — `horizon-client --headless --control` + `horizon-ctl` harness
  - `wave_verify.py` — isolated `native-build` + batch headless test runner
  - `wave_workflow.py` — idempotent parallel swarm orchestrator
  - `assemble_live_instance.py` — downloads & SHA-256-verifies registry mods and assembles `atm10a-live`
- `ports/<port_id>/` — one self-contained port per mod:
  - `DOSSIER.md` / `dossier.json` — upstream analysis & license classification
  - `STATUS.json` / `TESTING.md` — parity %, test summary, headless result, honest Horizon API gaps
  - `tests/logic/` — pure-Rust unit tests (zero Horizon dependency)
  - `tests/headless_spec.json` / `tests/headless_result.json` — declarative live test spec & latest run
  - `tools/build_content.py` — reproducible data/content builder
  - `mod/` — Horizon mod package (`horizon-mod.toml`, `Cargo.toml`, `src/`, `data/`, clean-room/permissive `assets/`)
  - `check.sh` — local verification script (`logic` + `FakeHost` SDK tests + content build + pack/check)
- `launch_atm10a_live.sh` — helper launcher for a local `atm10a-live` instance

## Licensing & Asset Policy (`MOD-POLICY.md`)

- **`55` `PERMISSIVE_EXTRACT` ports** (MIT / Apache / LGPL / GPL / MPL / BSD / CC0 / CC-BY): upstream permissive assets/data preserved with original license notices.
- **`118` `ARR_USE_JAR` ports** (All Rights Reserved / restricted assets): **100% clean-room Rust behavior with zero copied upstream textures, models, sounds, or lang files.** Client assets are layered from the player's own local mod `.jar` via `[[jar]]` in `horizon-mod.toml` (staged in `~/.local/share/horizon/jars/<sha512>.jar`), paired with clean-room MC 26.4.1 `assets/<ns>/items/*.json` model pointers.
- No upstream `.jar` files, proprietary assets, or prebuilt `.hmod` binaries are committed to git. Built `.hmod` packages and the clean-room 26.4.1 registry compat resource pack are attached as GitHub Release assets for team review.

## Team Review & Testing Guide

### Inspecting a Port
Open `ports/<port_id>/` and review:
1. `DOSSIER.md` — upstream classes, commands, registries, license.
2. `STATUS.json` — honest `parity_pct`, test summary, and documented `gaps`.
3. `tests/headless_result.json` — live Horizon `26.4.1` command/block/inventory results.
4. `mod/src/` — clean-room Rust implementation.

### Installing the Prebuilt Release Bundle
1. Download the assets from the **`v0.1.0-alpha.1`** GitHub Pre-Release:
   - `atm10a-horizon-ports-173-hmods-0342a42.tar.gz` (all 173 `.hmod` packages)
   - `atm10a_26_4_1_registry_item_models.zip` (clean-room 26.4.1 item model pointers for 26 registry mods including Mekanism)
   - `SHA256SUMS.txt`
2. Verify checksums: `sha256sum -c SHA256SUMS.txt`
3. Unpack native `.hmod`s into your Horizon `26.4.1` instance's `horizon-native-mods/` (and the 5 content mods — `moogs_end_structures`, `moogs_soaring_structures`, `moogs_voyager_structures`, `nullscape`, `structory_towers` — into `horizon-mods/`).
4. Place `atm10a_26_4_1_registry_item_models.zip` in `resourcepacks/` and enable it in `options.txt` (`resourcePacks:["file/atm10a_26_4_1_registry_item_models.zip"]`).
5. Ensure your local ATM10 Aeronautics `.jar` files are staged in `~/.local/share/horizon/jars/<sha512>.jar` for `ARR_USE_JAR` visual assets.
6. Run `horizon-launcher native-build --instance <name> --version nightly-2026-12-25-0342a42 --trust-native-code`.

### Re-running Verification Headlessly
```bash
# Single mod or batch on isolated atm10a-test instance:
python3 scaffold/wave_verify.py <port_id...>

# Refresh PORTING_BOARD.md:
python3 manifest/build_inventory.py
```

## Known Horizon `0342a42` API Gaps
- No Java Mixin bytecode or **Sable sub-level rigid-body physics engine** (Create Aeronautics, Propulsion, Sable, Coasters, and Oritech-Sable compat use pure-Rust simulation fallbacks).
- No **Curios/Trinkets API**, **custom client GUIs/menus** (complex machines, maps, quest books, and crafting tweaks expose command/right-click interfaces), or **GeckoLib animated entity renderers**.
- No **`neoforge:fluid_container` / `bucket_drip` item loader** (118 modded fluid buckets map cleanly to vanilla `lava_bucket` / `water_bucket` item models).
- Several older `26.3` registry mods are missing 26.4.1 `assets/<ns>/items/*.json` pointers (covered by `atm10a_26_4_1_registry_item_models.zip`).
