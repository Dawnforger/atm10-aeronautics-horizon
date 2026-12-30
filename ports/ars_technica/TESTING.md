# Testing — Ars Technica

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (9/9, 0 warnings) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (7/7, 0 warnings) |
| 3 | Content build (`tools/build_content.py`, clean-room `ARR_USE_JAR`) | Content | PASS (3 blocks, 22 items, 11 glyphs, 1 jukebox_song, 3 recipes, 2 advancements, 20 tags, 36 procedural textures, 36 models/defs, 36 atlas sources, 40 lang keys) |
| 4 | `texture_audit.py ars_technica` | Assets | PASS (`tex=100% ok=True blk=3/3 itm=36/36 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`) |
| 5 | `cargo-horizon-mod build` + `check` | Package | PASS (`dist/ars_technica.hmod`, 85,570 bytes, SHA-256 `13b0dcffbd53d7b5ce2000b3f1b6b36b1c7b63c029a64833180f193f89f97830`, portable native, `jar ars_technica 2.7.6 (5b2e8f46fde7): verified`, `NOTICE` bundled) |
| 6 | Headless `horizon-client --headless --control` smoke | Live | pending `@verifier` `wave_verify.py` (`tests/headless_spec.json`: 8 commands, open-air `y=100`, all 3 blocks placed + `loot give @p mine`, strict `forbidden_log_patterns`) |

## Deep Audit Fixes & Verification Against Upstream Jar (`ars_technica-1.21.1-2.7.6.jar`)
- **CurseForge `[[jar]]` URL**: pinned `url = "https://mediafilez.forgecdn.net/files/7642/730/ars_technica-1.21.1-2.7.6.jar"` (exact `3,691,171` bytes, SHA-512 `5b2e8f46fde75912e5e83fd1871b4d7fad1b020794939b1f564e3d55bc11593074a362d34866be71788524d8fe544b4fb39bd92eab5da1bf9f55c8f517dcc281`); `cargo-horizon-mod check` now verifies the jar cleanly (`EXIT=0`).
- **MC 26.4.1 schemas**: fixed all 3 block loot tables from legacy 1.21 format (`rolls: 1.0`, `bonus_rolls`, `conditions: [...]`) to MC 26.4.1 (`rolls: 1`, singular `condition: {"type": "minecraft:survives_explosion"}`); added 2 valid recipe-unlock advancements (`gargantuan_experience_gem`, `giant_from_gargantuan_experience_gem`) with plural `conditions.recipes: [...]` and `rewards.recipes`; added optional `{"id": "etched:blank_music_disc", "required": false}` to `data/c/tags/item/blank_music_disc.json`.
- **Texture atlas & lang**: generated `assets/minecraft/atlases/blocks.json` listing all 36 `ars_technica:*` block/item textures; removed orphaned `items/arcane_gear.json` (partial model, not a registered item); added clean-room `itemGroup.ars_technica`, `item.ars_technica.transmutation_turret`, and `item.ars_technica.spy_monocle.tooltip` keys.
- **Block-entity persistence**: `SourceMotorPart` and `PreciseRelayPart` now initialize and persist their state in block-entity NBT (`Compound`) via `BlockEntityPart` (with `BlockEntityTickReply::Unchanged` on non-boundary ticks to avoid unnecessary chunk dirties). `BlockEntityPart` is attached once per block entity type.
- **Dungeon loot injection**: wired `Hooks::loot_table_load` to idempotently inject the upstream 50% `ars_technica:pocket_factory` pool into `minecraft:chests/simple_dungeon` (matching `LootTableEvents.class`, MC 26.4.1 schema).
- **Tooltips & command**: wired `ItemPart::tooltip` across all 36 items with clean-room stats/usage lines, and added `/ars_technica info <item:id>` accepting both `CommandArgumentValue::Id` and `String`.
- **Bytecode parity retained**: `BlockRegistry` (`strength(1.5, 6.0)`, `SoundType.STONE`), `ATMaterials` (Artificer tough 1.0 / Technomancer 2.0 / Machinaguard 4.0 + kb 0.05, ench 50/40/30, prot `[2,6,5,2]`/`[3,8,6,3]`/`[4,10,7,4]`), `DamageEvents` (-10%/pc, -80% full + 5x mana), `GlyphRegistry` (all 11 glyphs), `SourceMotorBlockEntity`, `PreciseRelayTile`, `CooldownHelper`, `ObliterateHelper`, and `TransmutationTurretTile`.
- **`ARR_USE_JAR` compliance**: zero byte-identical upstream assets copied into `mod/assets/`; `NOTICE` bundled in `dist/ars_technica.hmod`.
