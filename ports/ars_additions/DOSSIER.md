# Dossier: Ars Additions (`ars_additions`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/ars_additions-1.21.1-21.3.0.jar`
- **SHA-512:** `3f06e6e838c6a5bb14cb1f475f393c0ceeb7b78a7faf9f73df008adae69f68410382cde4511d2b73c0e99dd38732ba1e5d192aac941bb26f2ab771f8bbdbcc43`
- **Size:** 1,458,261 bytes
- **Loader:** neoforge | **Version:** 1.21.1-21.3.0
- **License:** LGPLv3 → **Policy:** `PERMISSIVE_EXTRACT`
- **Authors:** Jarva
- **URL:** https://github.com/Jarva/Ars-Additions/issues
- **Dependencies:** ars_nouveau, curios
- **Totals:** 199 classes, 34 blockstates, 102 item models, 235 en_us lang keys

## Description

An Ars Nouveau addon focused on small tweaks and quality of life additions.

## License Rule

Permissive license detected. You may extract/convert `assets/` and `data/` via `tools/build_content.py` while keeping the original `LICENSE` / `NOTICE` attribution.

## Data Inventory (`data/`)

- **`data/ars_additions/`**: `recipe`: 115, `advancement`: 61, `loot_table`: 38, `structure`: 25, `tags`: 24, `worldgen`: 14, `loot_modifiers`: 3, `curios`: 2, `enchantment`: 1, `painting_variant`: 1
- **`data/ars_nouveau/`**: `tags`: 7
- **`data/c/`**: `tags`: 1
- **`data/carryon/`**: `tags`: 1
- **`data/curios/`**: `tags`: 2
- **`data/minecraft/`**: `tags`: 8
- **`data/neoforge/`**: `loot_modifiers`: 1

## Asset Inventory (`assets/`)

- **`assets/ars_additions/`**: `models`: 192, `textures`: 132, `blockstates`: 34, `lang`: 2, `animations`: 1, `geo`: 1

## Recipe Types

- `minecraft:crafting_shaped`: 22
- `ars_nouveau:enchanting_apparatus`: 20
- `minecraft:crafting_shapeless`: 19
- `minecraft:stonecutting`: 18
- `ars_additions:locate_structure`: 15
- `ars_additions:charm_charging`: 12
- `ars_nouveau:glyph`: 3
- `ars_nouveau:enchantment`: 3
- `ars_additions:source_spawner`: 1
- `ars_additions:imbue_scroll`: 1
- `ars_additions:bulk_scribing`: 1

## Top Java Packages

- `com.github.jarva.arsadditions.setup.registry` (27 classes)
- `com.github.jarva.arsadditions.common.item` (14 classes)
- `com.github.jarva.arsadditions.datagen` (12 classes)
- `com.github.jarva.arsadditions.setup.networking` (11 classes)
- `com.github.jarva.arsadditions.common.item.data` (10 classes)
- `com.github.jarva.arsadditions.server.util` (8 classes)
- `com.github.jarva.arsadditions.common.util` (7 classes)
- `com.github.jarva.arsadditions.common.recipe.imbuement` (6 classes)
- `com.github.jarva.arsadditions.event` (6 classes)
- `com.github.jarva.arsadditions.common.item.data.mark` (5 classes)
- `com.github.jarva.arsadditions.common.block` (5 classes)
- `com.github.jarva.arsadditions.common.block.tile` (5 classes)
- `com.github.jarva.arsadditions.common.memory.handlers` (5 classes)
- `com.github.jarva.arsadditions.datagen.recipes` (5 classes)
- `com.github.jarva.arsadditions.common.recipe` (4 classes)
- `com.github.jarva.arsadditions` (4 classes)
- `com.github.jarva.arsadditions.mixin.wixie` (4 classes)
- `com.github.jarva.arsadditions.setup.registry.names` (4 classes)
- `com.github.jarva.arsadditions.datagen.tags` (4 classes)
- `com.github.jarva.arsadditions.common.item.curios` (3 classes)

## Key Java Classes (Sample)

### recipes
- `com/github/jarva/arsadditions/common/recipe/imbuement/BulkScribingRecipe`
- `com/github/jarva/arsadditions/common/recipe/imbuement/ImbueSpellScrollRecipe`
- `com/github/jarva/arsadditions/common/recipe/imbuement/CharmChargingRecipe`
- `com/github/jarva/arsadditions/common/recipe/wixie/EnchantingApparatusRecipeWrapper`
- `com/github/jarva/arsadditions/common/recipe/LocateStructureRecipe`
- `com/github/jarva/arsadditions/common/recipe/SourceSpawnerRecipe`

### items
- `com/github/jarva/arsadditions/common/item/CodexEntryLost`
- `com/github/jarva/arsadditions/common/item/MemoryCrystal`
- `com/github/jarva/arsadditions/common/item/Wayfinder`
- `com/github/jarva/arsadditions/common/item/curios/StabilizedWarpIndex`
- `com/github/jarva/arsadditions/common/item/curios/WarpIndex`
- `com/github/jarva/arsadditions/common/item/curios/Charm`
- `com/github/jarva/arsadditions/common/item/EnderSourceJarItem`
- `com/github/jarva/arsadditions/common/item/XPJar`
- `com/github/jarva/arsadditions/common/item/NexusWarpScroll`
- `com/github/jarva/arsadditions/common/item/ImbuedSpellParchment`
- `com/github/jarva/arsadditions/common/item/data/MemoryCrystalData`
- `com/github/jarva/arsadditions/common/item/data/WayfinderData`
- `com/github/jarva/arsadditions/common/item/data/AdvancedDominionData`
- `com/github/jarva/arsadditions/common/item/data/CharmData`
- `com/github/jarva/arsadditions/common/item/data/WarpBindData`
- `com/github/jarva/arsadditions/common/item/data/ExplorationScrollData`
- `com/github/jarva/arsadditions/common/item/data/HaversackData`
- `com/github/jarva/arsadditions/common/item/data/mark/EntityMarkData`
- `com/github/jarva/arsadditions/common/item/data/mark/BrokenMarkData`
- `com/github/jarva/arsadditions/common/item/data/mark/EmptyMarkData`
- `com/github/jarva/arsadditions/common/item/data/mark/MarkData`
- `com/github/jarva/arsadditions/common/item/data/mark/LocationMarkData`
- `com/github/jarva/arsadditions/common/item/ExplorationWarpScroll`
- `com/github/jarva/arsadditions/common/item/CodexEntryAncient`
- `com/github/jarva/arsadditions/common/item/AdvancedDominionWand`

### blocks
- `com/github/jarva/arsadditions/common/block/SourceSpawner`
- `com/github/jarva/arsadditions/common/block/tile/EnchantingWixieCauldronTile`
- `com/github/jarva/arsadditions/common/block/tile/MagelightLanternTile`
- `com/github/jarva/arsadditions/common/block/tile/EnderSourceJarTile`
- `com/github/jarva/arsadditions/common/block/tile/WarpNexusTile`
- `com/github/jarva/arsadditions/common/block/tile/SourceSpawnerTile`
- `com/github/jarva/arsadditions/common/block/EnchantingWixieCauldron`
- `com/github/jarva/arsadditions/common/block/EnderSourceJar`
- `com/github/jarva/arsadditions/common/block/WarpNexus`
- `com/github/jarva/arsadditions/common/block/MagelightLantern`

### commands
- `com/github/jarva/arsadditions/common/commands/SetLootTableCommand`
- `com/github/jarva/arsadditions/common/commands/ArsChunksCommand`

### events
- `com/github/jarva/arsadditions/common/memory/MemoryHandlerRegistry`
- `com/github/jarva/arsadditions/common/memory/handlers/SpellSensorMemoryHandler`
- `com/github/jarva/arsadditions/common/memory/handlers/StarbuncleMemoryHandler`
- `com/github/jarva/arsadditions/common/memory/handlers/TurretMemoryHandler`
- `com/github/jarva/arsadditions/common/memory/handlers/ItemDetectorMemoryHandler`
- `com/github/jarva/arsadditions/common/memory/handlers/RuneMemoryHandler`
- `com/github/jarva/arsadditions/common/memory/MemoryHandler`
- `com/github/jarva/arsadditions/mixin/GuiAccessor`
- `com/github/jarva/arsadditions/mixin/EffectBlinkMixin`
- `com/github/jarva/arsadditions/mixin/charms/PiglinAiMixin`
- `com/github/jarva/arsadditions/mixin/charms/PiglinBruteAiMixin`
- `com/github/jarva/arsadditions/mixin/CasterTomeRegistryMixin`
- `com/github/jarva/arsadditions/mixin/spellweave/AlterationTableMixin`
- `com/github/jarva/arsadditions/mixin/spellweave/EnchantmentMixin`
- `com/github/jarva/arsadditions/mixin/spellweave/PerkRegistryMixin`
- `com/github/jarva/arsadditions/mixin/wixie/WixieCauldronMixin`
- `com/github/jarva/arsadditions/mixin/wixie/WixieCharmMixin`
- `com/github/jarva/arsadditions/mixin/wixie/WixieCauldronAccessor`
- `com/github/jarva/arsadditions/mixin/wixie/CraftingManagerMixin`
- `com/github/jarva/arsadditions/event/ChunkLoadingEvents`
- `com/github/jarva/arsadditions/event/ModEvents`
- `com/github/jarva/arsadditions/setup/networking/NetworkHandler`

### menus_screens
- `com/github/jarva/arsadditions/common/menu/WarpNexusMenu`
- `com/github/jarva/arsadditions/client/gui/WarpNexusScreen`

### config
- `com/github/jarva/arsadditions/setup/config/CommonConfig`
- `com/github/jarva/arsadditions/setup/config/ServerConfig`
- `com/github/jarva/arsadditions/datagen/conditions/ConfigCondition`

### network
- `com/github/jarva/arsadditions/setup/networking/OpenTerminalPacket`
- `com/github/jarva/arsadditions/setup/networking/PacketRequestEntitySearch`
- `com/github/jarva/arsadditions/setup/networking/PacketUpdateAdvancedDominionWand`
- `com/github/jarva/arsadditions/setup/networking/PacketMultiTargetConnection`
- `com/github/jarva/arsadditions/setup/networking/OpenNexusPacket`
- `com/github/jarva/arsadditions/setup/networking/PacketMemoryCrystalAction`
- `com/github/jarva/arsadditions/setup/networking/TeleportNexusPacket`

