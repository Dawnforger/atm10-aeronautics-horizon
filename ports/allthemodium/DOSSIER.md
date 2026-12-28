# Dossier: Allthemodium (`allthemodium`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/allthemodium-3.2.1_mc_1.21.1.jar`
- **SHA-512:** `836967c2e535a27d35bd4db035d5006b122823a70caafe4a5cc1fc87b4b4e1082a30f6dc0794aac2f8be328358f2aa7a66837b15f5fc2acd40de62732f7a4a88`
- **Size:** 1,914,549 bytes
- **Loader:** neoforge | **Version:** 3.2.1
- **License:** All Rights Reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** thevortex, whatthedrunk
- **URL:** -
- **Dependencies:** geckolib, lootr
- **Totals:** 169 classes, 108 blockstates, 207 item models, 310 en_us lang keys

## Description

Allthemodium!.
Brought to you by AllTheMods!

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/allthemodium/`**: `recipe`: 309, `advancement`: 142, `loot_table`: 103, `worldgen`: 74, `structure`: 39, `tags`: 36, `neoforge`: 34, `tinkering`: 9, `dimension`: 3, `dimension_type`: 3, `trim_material`: 3, `patchouli_books`: 1
- **`data/apotheosis/`**: `bosses`: 14, `boss_gear`: 4
- **`data/c/`**: `tags`: 94
- **`data/minecraft/`**: `tags`: 72, `trim_material`: 3, `worldgen`: 2
- **`data/mysticalagriculture/`**: `tags`: 4
- **`data/neoforge/`**: `tags`: 1

## Asset Inventory (`assets/`)

- **`assets/allthemodium/`**: `models`: 417, `textures`: 277, `blockstates`: 105, `patchouli_books`: 57, `lang`: 8, `tinkering`: 3, `animations`: 1, `geo`: 1
- **`assets/iceandfire/`**: `blockstates`: 3, `models`: 3
- **`assets/minecraft/`**: `textures`: 12, `atlases`: 1, `models`: 1

## Recipe Types

- `minecraft:crafting_shaped`: 71
- `tconstruct:melting`: 48
- `minecraft:crafting_shapeless`: 34
- `minecraft:smithing_transform`: 30
- `minecraft:stonecutting`: 21
- `mekanism:purifying`: 12
- `mekanism:enriching`: 12
- `mekanism:injecting`: 12
- `minecraft:blasting`: 10
- `minecraft:smelting`: 10
- `tconstruct:casting_table`: 9
- `mekanism:dissolution`: 9
- `tconstruct:material`: 9
- `mekanism:crushing`: 6
- `tconstruct:alloy`: 3
- `tconstruct:casting_basin`: 3
- `tconstruct:material_fluid`: 3
- `mekanism:crystallizing`: 3
- `mekanism:washing`: 3
- `tconstruct:melting_fuel`: 1

## Top Java Packages

- `com.thevortex.allthemodium.blocks` (36 classes)
- `com.thevortex.allthemodium.items` (26 classes)
- `com.thevortex.allthemodium.fluid` (12 classes)
- `com.thevortex.allthemodium.entity` (9 classes)
- `com.thevortex.allthemodium.registry` (9 classes)
- `com.thevortex.allthemodium.datagen.builder` (8 classes)
- `com.thevortex.allthemodium.registry.resource` (8 classes)
- `com.thevortex.allthemodium.compat.lootr` (5 classes)
- `com.thevortex.allthemodium.datagen.server` (5 classes)
- `com.thevortex.allthemodium.items.toolitems.armor` (5 classes)
- `com.thevortex.allthemodium.items.toolitems.tools` (5 classes)
- `com.thevortex.allthemodium.registry.mek_reg` (5 classes)
- `com.thevortex.allthemodium.events` (4 classes)
- `com.thevortex.allthemodium.reference` (4 classes)
- `com.thevortex.allthemodium.datagen` (3 classes)
- `com.thevortex.allthemodium.datagen.client` (3 classes)
- `com.thevortex.allthemodium.mixins` (3 classes)
- `com.thevortex.allthemodium.worldgen.structures` (3 classes)
- `com.thevortex.allthemodium` (2 classes)
- `com.thevortex.allthemodium.compat.jade` (2 classes)

## Key Java Classes (Sample)

### block_entities
- `com/thevortex/allthemodium/blocks/entity/ATMBrushableBlockEntity`
- `com/thevortex/allthemodium/compat/lootr/mixin/LootrBrushableBlockEntityAccessor`
- `com/thevortex/allthemodium/compat/lootr/mixin/LootrBrushableBlockEntityMixin`

### entities
- `com/thevortex/allthemodium/blocks/entity/ATMBrushableBlockEntity`
- `com/thevortex/allthemodium/entity/PiglichEntity`
- `com/thevortex/allthemodium/entity/PiglichGlowLayer`
- `com/thevortex/allthemodium/entity/PiglichModel`
- `com/thevortex/allthemodium/entity/PiglichRenderer`
- `com/thevortex/allthemodium/entity/ThrownTrident`
- `com/thevortex/allthemodium/entity/ThrownTridentRenderer`
- `com/thevortex/allthemodium/entity/TridentItemRenderer`
- `com/thevortex/allthemodium/entity/alloy_trident`

### events
- `com/thevortex/allthemodium/compat/lootr/mixin/LootrBrushableBlockEntityAccessor`
- `com/thevortex/allthemodium/compat/lootr/mixin/LootrBrushableBlockEntityMixin`
- `com/thevortex/allthemodium/events/ArmorEvents`
- `com/thevortex/allthemodium/events/BlockBreak`
- `com/thevortex/allthemodium/events/ClientEvents`
- `com/thevortex/allthemodium/events/PlayerHarvest`
- `com/thevortex/allthemodium/mixins/HarvestToolProviderMixin`
- `com/thevortex/allthemodium/mixins/MixinConnector`
- `com/thevortex/allthemodium/mixins/MixinLocalPlayer`

