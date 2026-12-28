# Dossier: Modular Force Field System (`mffs`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/mffs-5.4.44.jar`
- **SHA-512:** `a63689819b43d8a73a76ed6bf341cfbf4183841e3165969ba7c1cd6b7f83b5a0205f68075cf2edb48d826e75d1172f51413a580d1287f4130ba05bd1093df70b`
- **Size:** 3,328,937 bytes
- **Loader:** neoforge | **Version:** ${file.jarVersion}
- **License:** Code: MIT, Assets: All Rights Reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** Su5eD, Built Broken Modding
- **URL:** https://github.com/BuiltBrokenModding/MFFS_Classic
- **Dependencies:** theoneprobe
- **Totals:** 245 classes, 6 blockstates, 47 item models, 186 en_us lang keys

## Description

Modular Force Field System is a mod that adds force fields, high tech machinery and defensive measures to Minecraft.
Ever tired of nuclear explosions blowing up your house or want to keep people out of your secret bases? May the force (fields) be with you!

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/c/`**: `tags`: 1
- **`data/mffs/`**: `advancement`: 55, `recipe`: 45, `loot_table`: 5, `tags`: 2, `damage_type`: 1, `patchouli_books`: 1, `recipes`: 1
- **`data/minecraft/`**: `tags`: 3
- **`data/neoforge/`**: `tags`: 1

## Asset Inventory (`assets/`)

- **`assets/mffs/`**: `textures`: 84, `models`: 61, `patchouli_books`: 49, `blockstates`: 6, `sounds`: 5, `lang`: 4, `particles`: 2, `shaders`: 2, `sounds.json`: 1
- **`assets/minecraft/`**: `atlases`: 1
- **`assets/oracle_index/`**: `books`: 147

## Recipe Types

- `minecraft:crafting_shaped`: 43
- `minecraft:crafting_shapeless`: 1
- `minecraft:smelting`: 1
- `patchouli:shapeless_book_recipe`: 1

## Top Java Packages

- `dev.su5ed.mffs.render` (25 classes)
- `dev.su5ed.mffs.util` (22 classes)
- `dev.su5ed.mffs.network` (18 classes)
- `dev.su5ed.mffs.blockentity` (16 classes)
- `dev.su5ed.mffs.item` (16 classes)
- `dev.su5ed.mffs.screen` (16 classes)
- `dev.su5ed.mffs.setup` (14 classes)
- `dev.su5ed.mffs.util.module` (12 classes)
- `dev.su5ed.mffs.datagen` (12 classes)
- `dev.su5ed.mffs.util.inventory` (9 classes)
- `dev.su5ed.mffs.render.model` (9 classes)
- `dev.su5ed.mffs.render.particle` (9 classes)
- `dev.su5ed.mffs.util.projector` (8 classes)
- `dev.su5ed.mffs.util.loot` (8 classes)
- `dev.su5ed.mffs.menu` (7 classes)
- `dev.su5ed.mffs.api` (7 classes)
- `dev.su5ed.mffs.api.module` (7 classes)
- `dev.su5ed.mffs.block` (6 classes)
- `dev.su5ed.mffs` (5 classes)
- `dev.su5ed.mffs.compat` (5 classes)

## Key Java Classes (Sample)

### config
- `dev/su5ed/mffs/MFFSConfig`

### events
- `dev/su5ed/mffs/compat/BasicGhostIngredientHandler`
- `dev/su5ed/mffs/util/SetBlockEvent`
- `dev/su5ed/mffs/util/inventory/InventorySlotItemHandler`
- `dev/su5ed/mffs/network/ClientPacketHandler`
- `dev/su5ed/mffs/mixin/MinecraftMixin`
- `dev/su5ed/mffs/mixin/ExplosionMixin`
- `dev/su5ed/mffs/mixin/LevelChunkMixin`
- `dev/su5ed/mffs/mixin/LevelMixin`
- `dev/su5ed/mffs/render/CustomProjectorModeClientHandler`
- `dev/su5ed/mffs/render/RenderTickHandler`
- `dev/su5ed/mffs/api/EventForceManipulate`
- `dev/su5ed/mffs/ForgeEventHandler`

### network
- `dev/su5ed/mffs/network/DrawBeamPacket`
- `dev/su5ed/mffs/network/InitialDataRequestPacket`
- `dev/su5ed/mffs/network/StructureDataRequestPacket`
- `dev/su5ed/mffs/network/UpdateBlockEntityPacket`
- `dev/su5ed/mffs/network/SwitchConfiscationModePacket`
- `dev/su5ed/mffs/network/Network`
- `dev/su5ed/mffs/network/SetBlocktItemInSlotPacket`
- `dev/su5ed/mffs/network/SetStructureShapePacket`
- `dev/su5ed/mffs/network/SetItemInSlotPacket`
- `dev/su5ed/mffs/network/SwitchTransferModePacket`
- `dev/su5ed/mffs/network/ClientPacketHandler`
- `dev/su5ed/mffs/network/UpdateFrequencyPacket`
- `dev/su5ed/mffs/network/ToggleFieldPermissionPacket`
- `dev/su5ed/mffs/network/UpdateAnimationSpeed`
- `dev/su5ed/mffs/network/DrawHologramPacket`
- `dev/su5ed/mffs/network/SwitchEnergyModePacket`
- `dev/su5ed/mffs/network/ToggleModePacket`

### block_entities
- `dev/su5ed/mffs/network/UpdateBlockEntityPacket`
- `dev/su5ed/mffs/render/BlockEntityRenderDelegate`
- `dev/su5ed/mffs/render/ForceFieldBlockEntityRenderer`
- `dev/su5ed/mffs/blockentity/ProjectorBlockEntity`
- `dev/su5ed/mffs/blockentity/FortronCapacitorBlockEntity`
- `dev/su5ed/mffs/blockentity/ElectricTileEntity`
- `dev/su5ed/mffs/blockentity/InventoryBlockEntity`
- `dev/su5ed/mffs/blockentity/ForceFieldBlockEntity`
- `dev/su5ed/mffs/blockentity/FortronBlockEntity`
- `dev/su5ed/mffs/blockentity/ModularBlockEntity`
- `dev/su5ed/mffs/blockentity/InterdictionMatrixBlockEntity`
- `dev/su5ed/mffs/blockentity/BaseBlockEntity`
- `dev/su5ed/mffs/blockentity/BiometricIdentifierBlockEntity`
- `dev/su5ed/mffs/blockentity/CoercionDeriverBlockEntity`

### items
- `dev/su5ed/mffs/setup/ModItems`
- `dev/su5ed/mffs/item/FrequencyCardItem`
- `dev/su5ed/mffs/item/BatteryItem`
- `dev/su5ed/mffs/item/RemoteControllerItem`
- `dev/su5ed/mffs/item/IdentificationCardItem`
- `dev/su5ed/mffs/item/CustomProjectorModeItem`
- `dev/su5ed/mffs/item/InterdictionMatrixModuleItem`
- `dev/su5ed/mffs/item/ProjectorModeItem`
- `dev/su5ed/mffs/item/BaseItem`
- `dev/su5ed/mffs/item/ModuleItem`

### blocks
- `dev/su5ed/mffs/setup/ModBlocks`
- `dev/su5ed/mffs/block/BaseEntityBlock`
- `dev/su5ed/mffs/block/CoercionDeriverBlock`
- `dev/su5ed/mffs/block/BiometricIdentifierBlock`
- `dev/su5ed/mffs/block/ForceFieldBlockImpl`
- `dev/su5ed/mffs/block/FortronCapacitorBlock`
- `dev/su5ed/mffs/block/ProjectorBlock`

### menus_screens
- `dev/su5ed/mffs/screen/GuiColors`
- `dev/su5ed/mffs/screen/CoercionDeriverScreen`
- `dev/su5ed/mffs/screen/BiometricIdentifierScreen`
- `dev/su5ed/mffs/screen/ProjectorScreen`
- `dev/su5ed/mffs/screen/BaseScreen`
- `dev/su5ed/mffs/screen/IconToggleButton`
- `dev/su5ed/mffs/screen/InterdictionMatrixScreen`
- `dev/su5ed/mffs/screen/IconCycleButton`
- `dev/su5ed/mffs/screen/ToggleButton`
- `dev/su5ed/mffs/screen/TextButton`
- `dev/su5ed/mffs/screen/FortronScreen`
- `dev/su5ed/mffs/screen/BaseButton`
- `dev/su5ed/mffs/screen/FortronCapacitorScreen`
- `dev/su5ed/mffs/screen/NumericEditBox`
- `dev/su5ed/mffs/screen/FortronChargeWidget`
- `dev/su5ed/mffs/menu/FortronMenu`
- `dev/su5ed/mffs/menu/FortronCapacitorMenu`
- `dev/su5ed/mffs/menu/CoercionDeriverMenu`
- `dev/su5ed/mffs/menu/BiometricIdentifierMenu`
- `dev/su5ed/mffs/menu/InterdictionMatrixMenu`
- `dev/su5ed/mffs/menu/ProjectorMenu`

## Nested JarJar Modules

- `META-INF/jarjar/streamex-0.8.4.jar` — `?` (137 classes, license: ?)

