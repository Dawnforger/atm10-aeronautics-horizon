# ATM10 Aeronautics → Horizon 26.4.1 Ports

Clean-room **Horizon (`nightly-2026-12-25-0342a42`, MC `26.4.1`)** ports and repeatable headless AI porting pipeline for **All the Mods 10: Aeronautics** (MC 1.21.1 NeoForge).

> **Status:** Alpha (`v0.2.0-alpha.1` — **173/173 `APPROVED`**). Every single ported mod has passed feature/schema audit, texture verification (`100.0%` audit pass, `0` furnace/fallback templates, `0` ARR leaks), static pre-screen, live headless Horizon `26.4.1` verification, and visual block-screenshot inspection where blocks are declared.

## v0.2.0-alpha.1 Parity & Texture Audit Summary

| Metric | Baseline (`v0.1.0`) → Final (`v0.2.0`) |
| --- | ---: |
| Verifier `APPROVED` | `0 / 173` → **`173 / 173` (100.0%)** |
| Combined Parity (Unweighted) | `69.71%` → **`75.01%`** |
| Combined Parity (Class-Weighted) | `52.55%` → **`59.79%`** |
| Combined Parity (Complexity-Weighted) | `52.71%` → **`59.94%`** |
| Texture Audit (`texture_audit.py --all`) | `94.4%` → **`100.0%` (`ok=173/173`)** |
| Furnace / Fallback Templates | **`0` / `0`** |
| ARR Byte-Identical Leaks | **`0`** (`arr_leak_mods=0`) |

Full per-mod tables: [`manifest/PARITY_REPORT.md`](manifest/PARITY_REPORT.md) · [`manifest/PORTING_BOARD.md`](manifest/PORTING_BOARD.md) · [`manifest/registry_mods_v0.2.0.json`](manifest/registry_mods_v0.2.0.json).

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

### Installing the Prebuilt Release Bundle (`v0.2.0-alpha.1`)
> **Note:** Horizon Launcher's built-in **Import** (`.mrpack` / `.zip`) intentionally strips `horizon-native-mods/` for security, so use the all-in-one drop-in instance zip below instead.

1. Download **`atm10a-live-instance-v0.2.0.zip`** (`95.7 MiB`, all **301** mods: `173` audited ports + `127` companion registry mods incl. `mekanism_horizon` `0.6.1`, `create_rs` `0.1.10`, `botanypots_wasm` `0.2.8`, `powah_horizon` `0.1.0` + `occultism_horizon` `0.14.0-alpha.1` + configs/options/resource pack; zero saves, logs, account files, or copyrighted `.jar`s).
2. Extract it and run the bundled cross-platform setup script (or extract the folders straight into your Horizon instance directory):
   ```bash
   python3 setup_atm10a.py --stage-jars-from /path/to/ATM10A/minecraft/mods
   ```
   *(Stages your local `ARR_USE_JAR` assets including `create-1.21.1-6.0.10.jar` by SHA-512.)*
3. Open **Horizon Launcher**, select the instance (pinned to `nightly-2026-12-25-0342a42`), and click **Play** so it builds the native mod bundle.

*(Alternative minimal downloads also attached: `atm10a-horizon-ports-173-hmods-v0.2.0-0342a42.zip`/`.tar.gz` for just the 173 ports, plus `registry_mods_v0.2.0.json` and `install_registry_mods.py`.)*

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
