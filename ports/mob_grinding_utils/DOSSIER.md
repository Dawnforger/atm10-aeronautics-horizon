# Dossier: Mob Grinding Utils (`mob_grinding_utils`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/mob_grinding_utils-1.1.10+mc1.21.1.jar`
- **SHA-512:** `c26927f18957b270b1135c2121ef818a0b90370c5308d87295c2d69292f63dd467b8703af827df3bbd243c59f0f93ba60c4bae731826df319115326816a56e4f`
- **Size:** 1,370,085 bytes
- **Loader:** neoforge | **Version:** ${file.jarVersion}
- **License:** All rights reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** vadis365, flanks255
- **URL:** -
- **Dependencies:** none
- **Totals:** 174 classes, 21 blockstates, 46 item models, 146 en_us lang keys

## Description

A mod that adds a fun ways to farm mobs

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/c/`**: `tags`: 2
- **`data/minecraft/`**: `tags`: 4
- **`data/mob_grinding_utils/`**: `recipe`: 47, `loot_table`: 20, `recipes`: 9, `tags`: 7, `damage_type`: 1

## Asset Inventory (`assets/`)

- **`assets/mob_grinding_utils/`**: `textures`: 101, `models`: 79, `blockstates`: 21, `sounds`: 4, `lang`: 3, `particles`: 1, `sounds.json`: 1

## Recipe Types

- `minecraft:crafting_shaped`: 32
- `mob_grinding_utils:beheading`: 14
- `minecraft:crafting_shapeless`: 8
- `mob_grinding_utils:chicken_feed`: 1
- `mob_grinding_utils:solidify`: 1

## Top Java Packages

- `mob_grinding_utils.blocks` (25 classes)
- `mob_grinding_utils` (22 classes)
- `mob_grinding_utils.items` (18 classes)
- `mob_grinding_utils.events` (14 classes)
- `mob_grinding_utils.tile` (14 classes)
- `mob_grinding_utils.client.render` (12 classes)
- `mob_grinding_utils.recipe` (11 classes)
- `mob_grinding_utils.datagen` (10 classes)
- `mob_grinding_utils.inventory.server` (10 classes)
- `mob_grinding_utils.inventory.client` (9 classes)
- `mob_grinding_utils.models` (6 classes)
- `mob_grinding_utils.network` (6 classes)
- `mob_grinding_utils.util` (5 classes)
- `mob_grinding_utils.client.jei` (2 classes)
- `mob_grinding_utils.client.particles` (2 classes)
- `mob_grinding_utils.components` (2 classes)
- `mob_grinding_utils.itemblocks` (2 classes)
- `mob_grinding_utils.client` (1 classes)
- `mob_grinding_utils.config` (1 classes)
- `mob_grinding_utils.entity` (1 classes)

## Key Java Classes (Sample)

### block_entities
- `mob_grinding_utils/blocks/BlockEntityConveyor`
- `mob_grinding_utils/blocks/BlockEntitySpawner`
- `mob_grinding_utils/client/render/TileEntityAbsorptionRenderer`
- `mob_grinding_utils/client/render/TileEntityFanRenderer`
- `mob_grinding_utils/client/render/TileEntityMGUSpawnerRenderer`
- `mob_grinding_utils/client/render/TileEntitySawRenderer`
- `mob_grinding_utils/client/render/TileEntityTankRenderer`
- `mob_grinding_utils/client/render/TileEntityXPSolidifierRenderer`
- `mob_grinding_utils/tile/TileEntityAbsorptionHopper`
- `mob_grinding_utils/tile/TileEntityFan`
- `mob_grinding_utils/tile/TileEntityInventoryHelper`
- `mob_grinding_utils/tile/TileEntityJumboTank`
- `mob_grinding_utils/tile/TileEntityMGUSpawner`
- `mob_grinding_utils/tile/TileEntitySaw`
- `mob_grinding_utils/tile/TileEntitySinkTank`
- `mob_grinding_utils/tile/TileEntityTank`
- `mob_grinding_utils/tile/TileEntityXPSolidifier`
- `mob_grinding_utils/tile/TileEntityXPTap`

### config
- `mob_grinding_utils/config/ServerConfig`

### entities
- `mob_grinding_utils/entity/EntityXPOrbFalling`

### events
- `mob_grinding_utils/events/BossBarHidingEvent`
- `mob_grinding_utils/events/ChickenFuseEvent`
- `mob_grinding_utils/events/DirtSpawnEvent`
- `mob_grinding_utils/events/EntityHeadDropEvent`
- `mob_grinding_utils/events/EntityInteractionEvent`
- `mob_grinding_utils/events/FillXPBottleEvent`
- `mob_grinding_utils/events/FluidTextureStitchEvent`
- `mob_grinding_utils/events/GlobalDragonSoundEvent`
- `mob_grinding_utils/events/GlobalWitherSoundEvent`
- `mob_grinding_utils/events/LocalDragonSoundEvent`
- `mob_grinding_utils/events/LocalWitherSoundEvent`
- `mob_grinding_utils/events/MGUEndermanInhibitEvent`
- `mob_grinding_utils/events/RenderChickenSwell`
- `mob_grinding_utils/inventory/server/RestrictedHandlerSlot`
- `mob_grinding_utils/mixin/ZombieMixin`
- `mob_grinding_utils/util/FakePlayerHandler`

### blocks
- `mob_grinding_utils/ModBlocks`

### items
- `mob_grinding_utils/ModItems`

### network
- `mob_grinding_utils/network/BEGuiClick`
- `mob_grinding_utils/network/ChickenSyncPacket`
- `mob_grinding_utils/network/FlagSyncPacket`
- `mob_grinding_utils/network/MGUClientPackets`
- `mob_grinding_utils/network/MGUNetwork`
- `mob_grinding_utils/network/TapParticlePacket`

### recipes
- `mob_grinding_utils/recipe/BeheadingRecipe`
- `mob_grinding_utils/recipe/ChickenFeedRecipe`
- `mob_grinding_utils/recipe/EmptyInput`
- `mob_grinding_utils/recipe/FluidIngredient`
- `mob_grinding_utils/recipe/SolidifyRecipe`

