# Testing — Mekanistic Routers (`mekanisticrouters`)

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (13/13 passed, 0 failed, 0 warnings) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (4/4 passed, 0 failed, 0 warnings) |
| 3 | Content build (`tools/build_content.py`) | Content | PASS (10 data files, 9 upstream assets extracted, 4 items declared, 4 composited icons, 4 item models, 4 26.4.1 item defs) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS (`mekanisticrouters.hmod`, 36,381 bytes, SHA-256 `0392db1fb6cac9811e0b6db30ae8d828409a1627fbaa3c4a3e52d65b0ff911cb`, portable) |
| 5 | Headless `horizon-client --headless --control` smoke | Live | pending wave-level `native-build` (spec updated in `tests/headless_spec.json`) |

## Verified Details

- **Pure rules (`tests/logic`):** `MRConfig` defaults & sanitization, exact upstream tint RGBs, `get_router_max_transfer` (`1000 + min(upgrades, 35) * 200`), `ChemicalSettings::effective_max_transfer` & regulator translation keys, `TransferDirection` & `RefillSection` parsing/toggling/cycling/slot ranges, `check_chemical_in_tank` (absolute mB and integer %), `try_chemical_transfer` (2-phase simulate-then-execute, partial capacity, incompatible chemical rejection), `ChemicalFilter` (exact match, tag intersection, whitelist/blacklist), `execute_chemical_module` (regulation thresholds & radiation gate), `execute_refill_module` (shared budget, section ranges, dimension blacklist), `effective_mk2_range` (base 12, max 24) & cross-dimension distance check.
- **FakeHost SDK (`mod/`):** Item & command registration via `with_mods`, `/mekrouters info|rate|range|simulate` output verification, `minecraft:custom_data` round-trip for `ChemicalSettings`, `RefillSettings`, `ModuleTarget`, and owner binding on resolved `mekanisticrouters:chemical_module_mk2` `ItemStack`, tooltip formatting, and sneak-state tracker.
- **Package hygiene:** Zero foreign namespaces declared; `features = ["testing"]` only in `[dev-dependencies]`; item models reference only self-contained `mekanisticrouters:item/<id>` composited textures (no broken `modularrouters:` texture refs).

## Known Horizon 0342a42 / Ecosystem Gaps

1. **`modularrouters` absent:** No `ModularRouterBlockEntity`, `ModuleMenu` GUI screens, dimension blacklist config, or `FilterAccess` mixin.
2. **`mekanism` absent:** No `mekanism:chemical_handler` block/item capabilities or chemical registry/tags.
3. **Recipe ingredients:** Upstream recipes reference `modularrouters:blank_module`, `modularrouters:blank_upgrade`, `c:glass_blocks/cheap`, and `c:ingots/osmium`; kept verbatim under `data/mekanisticrouters/recipe/`.
4. **JEI / ModConfigSpec:** `MRJeiPlugin` and NeoForge server config UI are omitted.
