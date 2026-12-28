# Testing — AttributeFix

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (13/13) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (5/5) |
| 3 | `tools/build_content.py` | Content | PASS (0 data, 0 upstream assets, upstream LGPL-2.1 license + logo extracted, 12 `en_us.json` keys) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS (`dist/attributefix.hmod`, 25,548 bytes, portable, `libattributefix.so` compiled) |
| 5 | Headless `horizon-client --headless --control` smoke | Live | pending orchestrator wave-level `native-build` (`tests/headless_spec.json` checks `attributefix list`, legacy alias `attributefix info minecraft:generic.max_health`, and live `attribute @s minecraft:max_health base set 2000` + `get` + reset) |

## Port Scope vs Upstream (`attributefix-neoforge-1.21.1-21.1.3.jar`)

Upstream jar contains 5 classes (`Constants`, `AttributeFixMod`, `RangeConfig`, `AccessorRangedAttribute`, `NeoForgeMod`), 0 data files, 0 blockstates/models, 0 lang keys, `logo_attributefix.png`, and `license_attributefix.txt` (LGPL 2.1).

- **Default widenings (exact match, updated for MC 26.4.1 unprefixed IDs):**
  - `minecraft:max_health` (`minecraft:generic.max_health`): `[1..1024]` -> `[1..1000000]`
  - `minecraft:armor` (`minecraft:generic.armor`): `[0..30]` -> `[0..1000000]`
  - `minecraft:armor_toughness` (`minecraft:generic.armor_toughness`): `[0..20]` -> `[0..1000000]`
  - `minecraft:attack_damage` (`minecraft:generic.attack_damage`): `[0..2048]` -> `[0..1000000]`
  - `minecraft:attack_knockback` (`minecraft:generic.attack_knockback`): `[0..5]` -> `[0..1000000]`
- **Per-attribute configs:** Registers all 40 vanilla MC 26.4.1 attributes as `config/attributefix/minecraft/<name>.json` matching Prickle's `{modify_range, min, max}` schema, with strict zero-dependency JSON parsing and upstream-identical validation error messages.
- **Horizon-native QoL:** Options > Mods settings (`enabled` + 5 core cap sliders) and `/attributefix [list | info <attribute>]` command with tab completion.

## Known Horizon 0342a42 API Differences / Gaps

1. `Registrar::widen_attribute_bounds` only widens (union of bounds) and cannot narrow inside vanilla `[min, max]`.
2. Bounds freeze during `Hooks::register`; hot-reloaded config edits are flagged as pending restart.
3. `RegistrationContext::instance_dir()` is data-only; native reads `config/attributefix/` read-only with symlink, traversal, and 4 MiB checks.
4. Upstream NeoForge deps (`bookshelf`, `prickle`) are unnecessary on Horizon.
