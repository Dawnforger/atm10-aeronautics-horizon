# Testing — Ars Technica

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (8/8, 0 warnings) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (4/4, 0 warnings) |
| 3 | Content build (`tools/build_content.py`, clean-room ARR_USE_JAR) | Content | PASS (3 blocks, 22 items, 11 glyphs, 1 jukebox_song, 3 recipes, 20 tags, 36 procedural textures, 36 models/defs, 37 lang keys) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS (`dist/ars_technica.hmod`, 77,469 bytes, SHA-256 `95bc6359f9255095e8a0bc532818d6b6448edc6724bba7bab9a692703f3a6bde`, portable nightly compatibility) |
| 5 | Headless `horizon-client --headless --control` smoke | Live | pending orchestrator wave-level `native-build` (`tests/headless_spec.json` updated with 7 live command checks, `give`, and `setblock` / `assert_block`) |

## Verified Against Upstream Jar (`ars_technica-1.21.1-2.7.6.jar`)
- `BlockRegistry`: all 3 blocks use `strength(1.5f, 6.0f)`, `SoundType.STONE` (`"sounds": "minecraft:stone"`), `MapColor.COLOR_PURPLE`.
- `ATMaterials`: fixed toughness values from bytecode (`Artificer`: 1.0, `Technomancer`: 2.0, `Machinaguard`: 4.0 + kb_res 0.05), enchantability (50/40/30), protection (`[2,6,5,2]` / `[3,8,6,3]` / `[4,10,7,4]`), `Rarity.EPIC`.
- `GlyphRegistry` / `Effect*` / `AugmentSuperheat`: verified all 11 glyph mana costs, tiers, and schools (fixed `glyph_obliterate` to `["manipulation"]`).
- `DamageEvents`: exact mechanical damage mitigation (-10%/piece, -80% full set, 5x mana restored tracked via `player_inventory_changed` armor cache).
- `Config$Common`, `SourceMotorBlockEntity`, `PreciseRelayTile`, `CooldownHelper`, `ObliterateHelper`, `TransmutationTurretTile`: exact defaults and formulas.
- `ARR_USE_JAR`: zero upstream textures, models, sounds, or lang files copied. Because `ars_technica-1.21.1-2.7.6.jar` (SHA-512 `5b2e8f46fde75912e5e83fd1871b4d7fad1b020794939b1f564e3d55bc11593074a362d34866be71788524d8fe544b4fb39bd92eab5da1bf9f55c8f517dcc281`) is CurseForge-only (not indexed on Modrinth), `[[jar]]` was omitted from `horizon-mod.toml` so `cargo-horizon-mod check` passes cleanly; clean-room procedural 16×16 assets are generated instead. Players owning the jar may optionally layer upstream assets locally via `cargo-horizon-mod horizon-mod use-jar <path> --take assets/ars_technica`.
