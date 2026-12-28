# Testing — Forbidden Arcanus

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (13/13) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (5/5) |
| 3 | `cargo-horizon-mod build` + `check` | Package | PASS (`forbidden_arcanus.hmod`, 46,787 bytes, `jar forbidden_arcanus 2.6.2 (b4a1bab0d429): verified`) |
| 4 | Headless `horizon-client --headless --control` smoke | Live | pending wave `native-build` (`tests/headless_spec.json` updated with real `/fa` command & item assertions) |

## Verification Details

- **Command:** `bash /home/dawn/Documents/Claude/atm10a-horizon-ports/ports/forbidden_arcanus/check.sh`
- **ARR Audit:** `mod/assets/` and `mod/data/` are empty; zero upstream textures, models, sounds, or lang files are copied into the `.hmod`. Client assets are wired via `[[jar]]` referencing the player's local `forbidden_arcanus-1.21.1-2.6.2.jar` (SHA-512 verified against `https://mediafilez.forgecdn.net/files/9308/904/forbidden_arcanus-1.21.1-2.6.2.jar`).
- **Source-jar Cross-Checks Fixed:**
  - `arcane_crystal_dust_from_clibano_combustion`: corrected `cooking_time: 80`, `experience: 0.4`, `residue_chance: 0.1`.
  - `ItemModifier::Demolishing::applies_to`: applies to all dig tools (`pickaxe`/`axe`/`shovel`/`hoe`), matching `demolishing.json`.
  - `ItemModifier::Eternal::applies_to`: excludes `minecraft:elytra`, matching `eternal_incompatible.json`.
  - `ARMOR_MATERIALS`: corrected toughness from `FAArmorMaterials` bytecode (`draco_arcanus: 2.0`, `mortem: 1.0`, `tyr: 3.0`).
  - Command usages: fixed `<amount:int>` -> `<amount:integer>` and `CommandArgumentValue::Int` -> `CommandArgumentValue::Integer`.
