# Dossier: Domum Ornamentum (`domum_ornamentum`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/domum-ornamentum-1.0.236-snapshot-main.jar`
- **SHA-512:** `0d00bcaf1d2dc234f8a166f8af30ec1bde3c4c1dd8c5e8a05d77368276d5b7115043cc0a14cf7a747e43490e71a82456ccaadb55b24f26171fd890c070d9c890`
- **Size:** 1,151,579 bytes
- **Loader:** neoforge | **Version:** ${file.jarVersion}
- **License:** GPL3 → **Policy:** `PERMISSIVE_EXTRACT`
- **Authors:** LDTTeam, OrionDevelopment
- **URL:** https://github.com/ldtteam/Domum-Ornamentum/issues/new/choose
- **Dependencies:** none
- **Totals:** 275 classes, 100 blockstates, 117 item models, 214 en_us lang keys

## Description

Home decorations made easy. Out of several materials

## License Rule

Permissive license detected. You may extract/convert `assets/` and `data/` via `tools/build_content.py` while keeping the original `LICENSE` / `NOTICE` attribution.

## Data Inventory (`data/`)

- **`data/domum_ornamentum/`**: `recipe`: 138, `loot_table`: 100, `advancement`: 56, `tags`: 29
- **`data/minecraft/`**: `tags`: 15

## Asset Inventory (`assets/`)

- **`assets/domum_ornamentum/`**: `models`: 548, `blockstates`: 100, `textures`: 57, `lang`: 1
- **`assets/minecraft/`**: `textures`: 2

## Recipe Types

- `domum_ornamentum:architects_cutter`: 82
- `minecraft:crafting_shaped`: 30
- `minecraft:crafting_shapeless`: 26

## Top Java Packages

- `com.ldtteam.domumornamentum.block` (28 classes)
- `com.ldtteam.domumornamentum.block.decorative` (19 classes)
- `com.ldtteam.domumornamentum.block.types` (16 classes)
- `com.ldtteam.domumornamentum.item.decoration` (14 classes)
- `com.ldtteam.domumornamentum.util` (10 classes)
- `com.ldtteam.domumornamentum.client.render` (9 classes)
- `com.ldtteam.domumornamentum.jei` (8 classes)
- `com.ldtteam.domumornamentum.block.vanilla` (7 classes)
- `com.ldtteam.domumornamentum.datagen.global` (7 classes)
- `com.ldtteam.domumornamentum.item.vanilla` (7 classes)
- `com.ldtteam.domumornamentum.client.model.baked` (6 classes)
- `com.ldtteam.domumornamentum.datagen.fencegate` (6 classes)
- `com.ldtteam.domumornamentum.entity.block` (6 classes)
- `com.ldtteam.domumornamentum.container` (5 classes)
- `com.ldtteam.domumornamentum.datagen.allbrick` (5 classes)
- `com.ldtteam.domumornamentum.datagen.bricks` (5 classes)
- `com.ldtteam.domumornamentum.datagen.extra` (5 classes)
- `com.ldtteam.domumornamentum.datagen.fence` (5 classes)
- `com.ldtteam.domumornamentum.datagen.stair` (5 classes)
- `com.ldtteam.domumornamentum.datagen.trapdoor` (5 classes)

## Key Java Classes (Sample)

### blocks
- `com/ldtteam/domumornamentum/block/AbstractBlock`
- `com/ldtteam/domumornamentum/block/AbstractBlockDirectional`
- `com/ldtteam/domumornamentum/block/AbstractBlockDoor`
- `com/ldtteam/domumornamentum/block/AbstractBlockFence`
- `com/ldtteam/domumornamentum/block/AbstractBlockFenceGate`
- `com/ldtteam/domumornamentum/block/AbstractBlockPane`
- `com/ldtteam/domumornamentum/block/AbstractBlockSlab`
- `com/ldtteam/domumornamentum/block/AbstractBlockStairs`
- `com/ldtteam/domumornamentum/block/AbstractBlockTrapdoor`
- `com/ldtteam/domumornamentum/block/AbstractBlockWall`
- `com/ldtteam/domumornamentum/block/AbstractPanelBlockTrapdoor`
- `com/ldtteam/domumornamentum/block/AbstractPostBlock`
- `com/ldtteam/domumornamentum/block/ArchitectsCutterBlock`
- `com/ldtteam/domumornamentum/block/DOStairBlock`
- `com/ldtteam/domumornamentum/block/MateriallyTexturedBlockManager`
- `com/ldtteam/domumornamentum/block/ModBlocks`
- `com/ldtteam/domumornamentum/block/ModCreativeTabs`
- `com/ldtteam/domumornamentum/block/components/SimpleRetexturableComponent`
- `com/ldtteam/domumornamentum/block/decorative/AllBrickBlock`
- `com/ldtteam/domumornamentum/block/decorative/AllBrickStairBlock`
- `com/ldtteam/domumornamentum/block/decorative/BarrelBlock`
- `com/ldtteam/domumornamentum/block/decorative/BrickBlock`
- `com/ldtteam/domumornamentum/block/decorative/DynamicTimberFrameBlock`
- `com/ldtteam/domumornamentum/block/decorative/ExtraBlock`
- `com/ldtteam/domumornamentum/block/decorative/FancyDoorBlock`

### events
- `com/ldtteam/domumornamentum/client/event/handlers/ClientTickEventHandler`
- `com/ldtteam/domumornamentum/client/event/handlers/MateriallyTexturedBlockPreviewRenderHandler`
- `com/ldtteam/domumornamentum/client/event/handlers/ModBusEventHandler`
- `com/ldtteam/domumornamentum/client/event/handlers/RegisterColorHandlersEventHandler`
- `com/ldtteam/domumornamentum/event/handlers/ModBusEventHandler`
- `com/ldtteam/domumornamentum/jei/ArchitectsCutterGuiHandler`

### menus_screens
- `com/ldtteam/domumornamentum/container/ArchitectsCutterContainer`
- `com/ldtteam/domumornamentum/container/ModContainerTypes`

### block_entities
- `com/ldtteam/domumornamentum/entity/block/AbstractMateriallyTexturedBlockEntity`
- `com/ldtteam/domumornamentum/entity/block/DynamicTimberFrameBlockEntity`
- `com/ldtteam/domumornamentum/entity/block/MateriallyTexturedBlockEntity`
- `com/ldtteam/domumornamentum/entity/block/ModBlockEntityTypes`
- `com/ldtteam/domumornamentum/entity/block/IMateriallyTexturedBlockEntity`

### entities
- `com/ldtteam/domumornamentum/entity/block/AbstractMateriallyTexturedBlockEntity`
- `com/ldtteam/domumornamentum/entity/block/DynamicTimberFrameBlockEntity`
- `com/ldtteam/domumornamentum/entity/block/MateriallyTexturedBlockEntity`
- `com/ldtteam/domumornamentum/entity/block/ModBlockEntityTypes`
- `com/ldtteam/domumornamentum/entity/block/IMateriallyTexturedBlockEntity`

### items
- `com/ldtteam/domumornamentum/item/BlockItemWithClientBePlacement`
- `com/ldtteam/domumornamentum/item/DoubleHighBlockItemWithClientBePlacement`
- `com/ldtteam/domumornamentum/item/SelfUpgradingBlockItem`
- `com/ldtteam/domumornamentum/item/SelfUpgradingDoubleHighBlockItem`
- `com/ldtteam/domumornamentum/item/decoration/AllBrickBlockItem`
- `com/ldtteam/domumornamentum/item/decoration/AllBrickStairBlockItem`
- `com/ldtteam/domumornamentum/item/decoration/DynamicTimberFrameBlockItem`
- `com/ldtteam/domumornamentum/item/decoration/ExtraBlockItem`
- `com/ldtteam/domumornamentum/item/decoration/FancyDoorBlockItem`
- `com/ldtteam/domumornamentum/item/decoration/FancyTrapdoorBlockItem`
- `com/ldtteam/domumornamentum/item/decoration/FramedLightBlockItem`
- `com/ldtteam/domumornamentum/item/decoration/PanelBlockItem`
- `com/ldtteam/domumornamentum/item/decoration/PaperwallBlockItem`
- `com/ldtteam/domumornamentum/item/decoration/PillarBlockItem`
- `com/ldtteam/domumornamentum/item/decoration/PostBlockItem`
- `com/ldtteam/domumornamentum/item/decoration/ShingleBlockItem`
- `com/ldtteam/domumornamentum/item/decoration/ShingleSlabBlockItem`
- `com/ldtteam/domumornamentum/item/decoration/TimberFrameBlockItem`
- `com/ldtteam/domumornamentum/item/interfaces/IDoItem`
- `com/ldtteam/domumornamentum/item/vanilla/DoorBlockItem`
- `com/ldtteam/domumornamentum/item/vanilla/FenceBlockItem`
- `com/ldtteam/domumornamentum/item/vanilla/FenceGateBlockItem`
- `com/ldtteam/domumornamentum/item/vanilla/SlabBlockItem`
- `com/ldtteam/domumornamentum/item/vanilla/StairsBlockItem`
- `com/ldtteam/domumornamentum/item/vanilla/TrapdoorBlockItem`

### network
- `com/ldtteam/domumornamentum/network/IClientboundDistributor`
- `com/ldtteam/domumornamentum/network/IServerboundDistributor`
- `com/ldtteam/domumornamentum/network/messages/CreativeSetArchitectCutterSlotMessage`

### recipes
- `com/ldtteam/domumornamentum/recipe/ModRecipeSerializers`
- `com/ldtteam/domumornamentum/recipe/ModRecipeTypes`
- `com/ldtteam/domumornamentum/recipe/architectscutter/ArchitectsCutterRecipe`
- `com/ldtteam/domumornamentum/recipe/architectscutter/ArchitectsCutterRecipeBuilder`
- `com/ldtteam/domumornamentum/recipe/architectscutter/ArchitectsCutterRecipeInput`
- `com/ldtteam/domumornamentum/recipe/architectscutter/ArchitectsCutterRecipeSerializer`

