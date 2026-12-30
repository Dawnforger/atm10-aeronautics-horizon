# Testing — AttributeFix

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (17/17) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (5/5; exercises `register_configs`, `register_commands`, `run_mod_command`, `tab_complete`, and `game::load_config_overrides`) |
| 3 | `tools/build_content.py` | Content | PASS (0 data, 0 upstream assets, upstream LGPL-2.1 license + logo extracted, 12 `en_us.json` keys) |
| 4 | `scaffold/texture_audit.py attributefix` | Assets | PASS (`tex=100% ok=True blk=0/0 itm=0/0 arr=0`, 0 declared blocks) |
| 5 | `cargo-horizon-mod build` + `check` | Package | PASS (`dist/attributefix.hmod`, 28,075 bytes, SHA-256 `5668fadc853da7d1dd9d9314f1a69fbaf0a7006c97e59a8af6bded0342a11ca0`, portable, `libattributefix.so` compiled) |
| 6 | Headless `horizon-client --headless --control` | Live | Ready for `@verifier` rerun (expanded `tests/headless_spec.json` tests `list`, legacy `info minecraft:generic.max_health`, unmanaged `info minecraft:step_height`, `errors`, and all 5 core attributes set/get/reset beyond vanilla caps: `max_health=2000`, `armor=100`, `armor_toughness=150`, `attack_damage=5000`, `attack_knockback=50`) |

## Port Scope vs Upstream (`attributefix-neoforge-1.21.1-21.1.3.jar`)

Upstream jar contains 5 classes (`Constants`, `AttributeFixMod`, `RangeConfig`, `AccessorRangedAttribute`, `NeoForgeMod`), 0 data files, 0 blockstates/models, 0 lang keys, `logo_attributefix.png`, and `license_attributefix.txt` (LGPL 2.1).

- **Default widenings (exact match, updated for MC 26.4.1 unprefixed IDs):**
  - `minecraft:max_health` (`minecraft:generic.max_health`): `[1..1024]` -> `[1..1000000]`
  - `minecraft:armor` (`minecraft:generic.armor`): `[0..30]` -> `[0..1000000]`
  - `minecraft:armor_toughness` (`minecraft:generic.armor_toughness`): `[0..20]` -> `[0..1000000]`
  - `minecraft:attack_damage` (`minecraft:generic.attack_damage`): `[0..2048]` -> `[0..1000000]`
  - `minecraft:attack_knockback` (`minecraft:generic.attack_knockback`): `[0..5]` -> `[0..1000000]`
- **Per-attribute configs:** Registers all 40 vanilla MC 26.4.1 attributes as `config/attributefix/minecraft/<name>.json` matching Prickle's `{modify_range, min, max}` schema, with strict zero-dependency JSON parsing and upstream-identical validation error messages.
- **Horizon-native QoL:** Options > Mods settings (`enabled` + 5 core cap sliders with safe lower bounds `slider_min_for` preventing `min == vanilla_min`) and `/attributefix [list | info <attribute> | errors]` command with canonical + legacy-alias tab completion.

## Known Horizon 0342a42 API Differences / Gaps

1. `Registrar::widen_attribute_bounds` only widens (union of bounds) and cannot narrow inside vanilla `[min, max]`.
2. Bounds freeze during `Hooks::register`; hot-reloaded config edits are flagged as pending restart.
3. `RegistrationContext::instance_dir()` is data-only; native reads `config/attributefix/` read-only with symlink, traversal, and 4 MiB checks.
4. Upstream NeoForge deps (`bookshelf`, `prickle`) are unnecessary on Horizon.
