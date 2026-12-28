# Dossier: The Aether (`aether`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/aether-1.21.1-1.5.10-neoforge.jar`
- **SHA-512:** `6265af9d4bb6595db11909bbe0c8a17898f6630e1ef98b1930d3d7d61a90921fa76f26422535242f284155c6301559312933453d3866b2f480f0110a8a1d07b1`
- **Size:** 40,223,909 bytes
- **Loader:** neoforge | **Version:** 1.5.10
- **License:** Assets: All Rights Reserved; Code: LGPL-3.0 → **Policy:** `ARR_USE_JAR`
- **Authors:** AlphaMode, baguchi, bconlon, Blodhgarm, Burning Cactus, Drullkus, Hugo Payn, Jaryt, Katie 'Oz' Payn, quek, Raptor, reetam, RENREN, sunsette
- **URL:** https://modrinth.com/mod/aether
- **Dependencies:** none
- **Totals:** 935 classes, 131 blockstates, 609 item models, 1238 en_us lang keys

## Description

The Aether Team presents the original Aether mod! Up to date for modern Minecraft versions and fully compatible with multiplayer. The Aether is a dimension of floating islands high in the sky. Ascend through a Glowstone portal and begin a new survival adventure packed with new ores, mythical creatures and perilous Dungeons!

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/aether/`**: `recipe`: 368, `advancement`: 343, `loot_table`: 191, `tags`: 171, `worldgen`: 75, `structure`: 34, `loot_modifiers`: 10, `damage_type`: 8, `jukebox_song`: 6, `aether`: 3, `trim_material`: 3, `function`: 3, `data_maps`: 3, `dimension_type`: 1, `dimension`: 1
- **`data/c/`**: `tags`: 51
- **`data/jeed/`**: `recipe`: 2
- **`data/minecraft/`**: `tags`: 106
- **`data/neoforge/`**: `data_maps`: 2, `loot_modifiers`: 1
- **`data/randomium/`**: `tags`: 1
- **`data/supplementaries/`**: `recipe`: 1

## Asset Inventory (`assets/`)

- **`assets/aether/`**: `models`: 812, `textures`: 587, `blockstates`: 131, `sounds`: 73, `lang`: 40, `particles`: 9, `font`: 1, `shaders`: 1, `sounds.json`: 1
- **`assets/minecraft/`**: `atlases`: 3

## Recipe Types

- `minecraft:crafting_shaped`: 130
- `aether:repairing`: 97
- `minecraft:stonecutting`: 40
- `aether:placement_conversion`: 38
- `minecraft:crafting_shapeless`: 14
- `aether:enchanting`: 10
- `aether:freezing`: 9
- `aether:swet_ball_conversion`: 6
- `minecraft:smelting`: 5
- `minecraft:blasting`: 4
- `aether:item_placement_ban`: 4
- `aether:incubation`: 3
- `aether:block_placement_ban`: 3
- `aether:icestone_freezable`: 2
- `aether:accessory_freezable`: 2
- `jeed:effect_provider`: 2
- `minecraft:smithing_transform`: 1
- `aether:ambrosium_enchanting`: 1

## Top Java Packages

- `com.aetherteam.aether.client.renderer.entity` (37 classes)
- `com.aetherteam.aether.network.packet.clientbound` (30 classes)
- `com.aetherteam.aether.mixin.mixins.common.accessor` (24 classes)
- `com.aetherteam.aether.client.renderer.entity.model` (21 classes)
- `com.aetherteam.aether` (19 classes)
- `com.aetherteam.aether.event` (18 classes)
- `com.aetherteam.aether.network.packet.serverbound` (18 classes)
- `com.aetherteam.aether.client.particle` (18 classes)
- `com.aetherteam.aether.block.construction` (17 classes)
- `com.aetherteam.aether.entity.monster` (17 classes)
- `com.aetherteam.aether.block.natural` (16 classes)
- `com.aetherteam.aether.blockentity` (16 classes)
- `com.aetherteam.aether.entity.passive` (15 classes)
- `com.aetherteam.aether.data.resources.registries` (15 classes)
- `com.aetherteam.aether.mixin.mixins.client.accessor` (15 classes)
- `com.aetherteam.aether.client.renderer.entity.layers` (14 classes)
- `com.aetherteam.aether.event.hooks` (13 classes)
- `com.aetherteam.aether.entity.monster.dungeon` (12 classes)
- `com.aetherteam.aether.recipe.recipes.block` (12 classes)
- `com.aetherteam.aether.client` (11 classes)

## Key Java Classes (Sample)

### blocks
- `com/aetherteam/aether/integration/rei/categories/block/AetherBlockStateRecipeCategory`
- `com/aetherteam/aether/integration/rei/categories/block/BiomeParameterRecipeCategory`
- `com/aetherteam/aether/integration/jei/categories/block/AccessoryFreezableRecipeCategory`
- `com/aetherteam/aether/integration/jei/categories/block/PlacementConversionRecipeCategory`
- `com/aetherteam/aether/integration/jei/categories/block/AbstractBiomeParameterRecipeCategory`
- `com/aetherteam/aether/integration/jei/categories/block/IcestoneFreezableRecipeCategory`
- `com/aetherteam/aether/integration/jei/categories/block/AbstractAetherBlockStateRecipeCategory`
- `com/aetherteam/aether/integration/jei/categories/block/AmbrosiumRecipeCategory`
- `com/aetherteam/aether/integration/jei/categories/block/SwetBallRecipeCategory`
- `com/aetherteam/aether/block/FreezingBehavior`
- `com/aetherteam/aether/block/dungeon/DoorwayBlock`
- `com/aetherteam/aether/block/dungeon/TrappedBlock`
- `com/aetherteam/aether/block/dungeon/TreasureDoorwayBlock`
- `com/aetherteam/aether/block/dungeon/ChestMimicBlock`
- `com/aetherteam/aether/block/dungeon/TreasureChestBlock`
- `com/aetherteam/aether/block/MeltingBehavior`
- `com/aetherteam/aether/block/AetherBlocks`
- `com/aetherteam/aether/block/Floatable`
- `com/aetherteam/aether/block/dispenser/SkyrootBoatDispenseBehavior`
- `com/aetherteam/aether/block/dispenser/AetherDispenseBehaviors`
- `com/aetherteam/aether/block/dispenser/DispenseUsableItemBehavior`
- `com/aetherteam/aether/block/portal/AetherPortalShape`
- `com/aetherteam/aether/block/portal/AetherPortalBlock`
- `com/aetherteam/aether/block/portal/AetherPortalForcer`
- `com/aetherteam/aether/block/portal/PortalClientUtil`

### items
- `com/aetherteam/aether/integration/rei/categories/item/AetherCookingRecipeDisplay`
- `com/aetherteam/aether/integration/rei/categories/item/AetherCookingRecipeCategory`
- `com/aetherteam/aether/integration/jei/categories/item/EnchantingRecipeCategory`
- `com/aetherteam/aether/integration/jei/categories/item/AbstractAetherCookingRecipeCategory`
- `com/aetherteam/aether/integration/jei/categories/item/FreezingRecipeCategory`
- `com/aetherteam/aether/integration/jei/categories/item/IncubationRecipeCategory`
- `com/aetherteam/aether/integration/jei/categories/item/AltarRepairRecipeCategory`
- `com/aetherteam/aether/recipe/recipes/item/AltarRepairRecipe`
- `com/aetherteam/aether/recipe/recipes/item/IncubationRecipe`
- `com/aetherteam/aether/recipe/recipes/item/FreezingRecipe`
- `com/aetherteam/aether/recipe/recipes/item/AbstractAetherCookingRecipe`
- `com/aetherteam/aether/recipe/recipes/item/EnchantingRecipe`
- `com/aetherteam/aether/item/AetherCreativeTabs`
- `com/aetherteam/aether/item/food/GummySwetItem`
- `com/aetherteam/aether/item/food/WhiteAppleItem`
- `com/aetherteam/aether/item/food/AetherFoods`
- `com/aetherteam/aether/item/food/HealingStoneItem`
- `com/aetherteam/aether/item/AetherItems`
- `com/aetherteam/aether/item/components/AetherDataComponents`
- `com/aetherteam/aether/item/components/DungeonKind`
- `com/aetherteam/aether/item/miscellaneous/SliderSpawnEggItem`
- `com/aetherteam/aether/item/miscellaneous/AetherPortalItem`
- `com/aetherteam/aether/item/miscellaneous/bucket/SkyrootPoisonBucketItem`
- `com/aetherteam/aether/item/miscellaneous/bucket/SkyrootSolidBucketItem`
- `com/aetherteam/aether/item/miscellaneous/bucket/SkyrootMobBucketItem`

### config
- `com/aetherteam/aether/loot/conditions/ConfigEnabled`
- `com/aetherteam/aether/data/resources/registries/AetherConfiguredFeatures`
- `com/aetherteam/aether/data/resources/builders/AetherConfiguredFeatureBuilders`
- `com/aetherteam/aether/data/ConfigSerializationUtil`
- `com/aetherteam/aether/AetherConfig`
- `com/aetherteam/aether/world/configuration/AetherLakeConfiguration`
- `com/aetherteam/aether/world/configuration/ShelfConfiguration`
- `com/aetherteam/aether/world/configuration/AercloudConfiguration`
- `com/aetherteam/aether/world/placementmodifier/ConfigFilter`

### events
- `com/aetherteam/aether/event/BossFightEvent`
- `com/aetherteam/aether/event/TriggerTrapEvent`
- `com/aetherteam/aether/event/FreezeEvent`
- `com/aetherteam/aether/event/AetherEventDispatch`
- `com/aetherteam/aether/event/ValkyrieTeleportEvent`
- `com/aetherteam/aether/event/PlacementBanEvent`
- `com/aetherteam/aether/event/ItemUseConvertEvent`
- `com/aetherteam/aether/event/hooks/EntityHooks`
- `com/aetherteam/aether/event/hooks/PerkHooks`
- `com/aetherteam/aether/event/hooks/AbilityHooks`
- `com/aetherteam/aether/event/hooks/RecipeHooks`
- `com/aetherteam/aether/event/hooks/DimensionHooks`
- `com/aetherteam/aether/event/hooks/CapabilityHooks`
- `com/aetherteam/aether/event/hooks/ItemHooks`
- `com/aetherteam/aether/event/listeners/abilities/WeaponAbilityListener`
- `com/aetherteam/aether/event/listeners/abilities/ArmorAbilityListener`
- `com/aetherteam/aether/event/listeners/abilities/ToolAbilityListener`
- `com/aetherteam/aether/event/listeners/abilities/AccessoryAbilityListener`
- `com/aetherteam/aether/event/listeners/capability/AetherTimeListener`
- `com/aetherteam/aether/event/listeners/capability/AetherPlayerListener`
- `com/aetherteam/aether/event/listeners/RecipeListener`
- `com/aetherteam/aether/event/listeners/DimensionListener`
- `com/aetherteam/aether/event/listeners/ItemListener`
- `com/aetherteam/aether/event/listeners/PerkListener`
- `com/aetherteam/aether/event/listeners/EntityListener`

### network
- `com/aetherteam/aether/network/packet/PhoenixArrowSyncPacket`
- `com/aetherteam/aether/network/packet/AetherTimeSyncPacket`
- `com/aetherteam/aether/network/packet/clientbound/QueenDialoguePacket`
- `com/aetherteam/aether/network/packet/clientbound/CloudMinionPacket`
- `com/aetherteam/aether/network/packet/clientbound/ToolDebuffPacket`
- `com/aetherteam/aether/network/packet/clientbound/LeavingAetherPacket`
- `com/aetherteam/aether/network/packet/clientbound/ClientMoaSkinPacket`
- `com/aetherteam/aether/network/packet/clientbound/ClientHaloPacket`
- `com/aetherteam/aether/network/packet/clientbound/SetInvisibilityPacket`
- `com/aetherteam/aether/network/packet/clientbound/ClientGrabItemPacket`
- `com/aetherteam/aether/network/packet/clientbound/PortalInteractPacket`
- `com/aetherteam/aether/network/packet/clientbound/AetherTravelPacket`
- `com/aetherteam/aether/network/packet/clientbound/HealthResetPacket`
- `com/aetherteam/aether/network/packet/clientbound/PortalTravelSoundPacket`
- `com/aetherteam/aether/network/packet/clientbound/RegisterMoaSkinsPacket`
- `com/aetherteam/aether/network/packet/clientbound/BossInfoPacket`
- `com/aetherteam/aether/network/packet/clientbound/ClientDeveloperGlowPacket`
- `com/aetherteam/aether/network/packet/clientbound/OpenSunAltarPacket`
- `com/aetherteam/aether/network/packet/clientbound/ZephyrSnowballHitPacket`
- `com/aetherteam/aether/network/packet/clientbound/RemountAerbunnyPacket`
- `com/aetherteam/aether/network/packet/clientbound/MoaInteractPacket`
- `com/aetherteam/aether/network/packet/serverbound/StepHeightPacket`
- `com/aetherteam/aether/network/packet/serverbound/ServerMoaSkinPacket`
- `com/aetherteam/aether/network/packet/serverbound/SunAltarUpdatePacket`
- `com/aetherteam/aether/network/packet/serverbound/HammerProjectileLaunchPacket`

### menus_screens
- `com/aetherteam/aether/client/gui/screen/menu/CustomBranding`
- `com/aetherteam/aether/client/gui/screen/menu/AetherReceivingLevelScreen`
- `com/aetherteam/aether/client/gui/screen/menu/TitleScreenBehavior`
- `com/aetherteam/aether/client/gui/screen/menu/splash/AetherSplashRenderer`
- `com/aetherteam/aether/client/gui/screen/menu/splash/LeftSplashRenderer`
- `com/aetherteam/aether/client/gui/screen/menu/logo/LeftLogoRenderer`
- `com/aetherteam/aether/client/gui/screen/menu/logo/AetherLogoRenderer`
- `com/aetherteam/aether/client/gui/screen/menu/VanillaLeftTitleScreen`
- `com/aetherteam/aether/client/gui/screen/menu/AetherTitleScreen`
- `com/aetherteam/aether/client/gui/screen/menu/CustomPosition`
- `com/aetherteam/aether/client/gui/screen/inventory/AbstractAetherFurnaceScreen`
- `com/aetherteam/aether/client/gui/screen/inventory/FreezerScreen`
- `com/aetherteam/aether/client/gui/screen/inventory/IncubatorScreen`
- `com/aetherteam/aether/client/gui/screen/inventory/LoreBookScreen`
- `com/aetherteam/aether/client/gui/screen/inventory/AltarScreen`
- `com/aetherteam/aether/client/gui/screen/inventory/AbstractRecipeBookScreen`
- `com/aetherteam/aether/client/gui/screen/inventory/recipebook/IncubatorRecipeBookComponent`
- `com/aetherteam/aether/client/gui/screen/inventory/recipebook/FreezerRecipeBookComponent`
- `com/aetherteam/aether/client/gui/screen/inventory/recipebook/AltarRecipeBookComponent`
- `com/aetherteam/aether/client/gui/screen/inventory/RecipeBookBehavior`
- `com/aetherteam/aether/client/gui/screen/inventory/SunAltarScreen`
- `com/aetherteam/aether/client/gui/screen/inventory/AetherAccessoriesScreen`
- `com/aetherteam/aether/client/gui/screen/ValkyrieQueenDialogueScreen`
- `com/aetherteam/aether/client/gui/screen/perks/MoaSkinsScreen`
- `com/aetherteam/aether/client/gui/screen/perks/AetherCustomizationsScreen`

### block_entities
- `com/aetherteam/aether/client/renderer/blockentity/ChestMimicRenderer`
- `com/aetherteam/aether/client/renderer/blockentity/SkyrootBedRenderer`
- `com/aetherteam/aether/client/renderer/blockentity/TreasureChestRenderer`
- `com/aetherteam/aether/blockentity/IncubatorBlockEntity`
- `com/aetherteam/aether/blockentity/SkyrootSignBlockEntity`
- `com/aetherteam/aether/blockentity/IcestoneBlockEntity`
- `com/aetherteam/aether/blockentity/ChestMimicBlockEntity`
- `com/aetherteam/aether/blockentity/SkyrootHangingSignBlockEntity`
- `com/aetherteam/aether/blockentity/SunAltarBlockEntity`
- `com/aetherteam/aether/blockentity/AetherBlockEntityTypes`
- `com/aetherteam/aether/blockentity/SkyrootBedBlockEntity`
- `com/aetherteam/aether/blockentity/AetherFlowerBlockEntity`
- `com/aetherteam/aether/blockentity/AltarBlockEntity`
- `com/aetherteam/aether/blockentity/AbstractAetherFurnaceBlockEntity`
- `com/aetherteam/aether/blockentity/FreezerBlockEntity`
- `com/aetherteam/aether/blockentity/TreasureChestBlockEntity`
- `com/aetherteam/aether/entity/block/FloatingBlockEntity`
- `com/aetherteam/aether/mixin/mixins/common/accessor/AbstractFurnaceBlockEntityAccessor`

### entities
- `com/aetherteam/aether/client/renderer/entity/FireCrystalRenderer`
- `com/aetherteam/aether/client/renderer/entity/SheepuffRenderer`
- `com/aetherteam/aether/client/renderer/entity/EnchantedDartRenderer`
- `com/aetherteam/aether/client/renderer/entity/GoldenDartRenderer`
- `com/aetherteam/aether/client/renderer/entity/MultiModelRenderer`
- `com/aetherteam/aether/client/renderer/entity/model/MimicModel`
- `com/aetherteam/aether/client/renderer/entity/model/ZephyrModel`
- `com/aetherteam/aether/client/renderer/entity/model/AechorPlantModel`
- `com/aetherteam/aether/client/renderer/entity/model/CloudMinionModel`
- `com/aetherteam/aether/client/renderer/entity/model/SunSpiritModel`
- `com/aetherteam/aether/client/renderer/entity/model/ClassicZephyrModel`
- `com/aetherteam/aether/client/renderer/entity/model/HaloModel`
- `com/aetherteam/aether/client/renderer/entity/model/MoaModel`
- `com/aetherteam/aether/client/renderer/entity/model/ValkyrieWingsModel`
- `com/aetherteam/aether/client/renderer/entity/model/BipedBirdModel`
- `com/aetherteam/aether/client/renderer/entity/model/SheepuffModel`
- `com/aetherteam/aether/client/renderer/entity/model/CrystalModel`
- `com/aetherteam/aether/client/renderer/entity/model/FireMinionModel`
- `com/aetherteam/aether/client/renderer/entity/model/SliderModel`
- `com/aetherteam/aether/client/renderer/entity/model/CockatriceModel`
- `com/aetherteam/aether/client/renderer/entity/model/AerwhaleModel`
- `com/aetherteam/aether/client/renderer/entity/model/ValkyrieModel`
- `com/aetherteam/aether/client/renderer/entity/model/ClassicAerwhaleModel`
- `com/aetherteam/aether/client/renderer/entity/model/QuadrupedWingsModel`
- `com/aetherteam/aether/client/renderer/entity/model/AerbunnyModel`

### commands
- `com/aetherteam/aether/command/AetherTimeCommand`
- `com/aetherteam/aether/command/SunAltarWhitelistCommand`
- `com/aetherteam/aether/command/AetherCommands`
- `com/aetherteam/aether/command/EternalDayCommand`
- `com/aetherteam/aether/command/SunAltarWhitelist`
- `com/aetherteam/aether/command/PlayerCapabilityCommand`

### recipes
- `com/aetherteam/aether/recipe/recipes/block/SwetBallRecipe`
- `com/aetherteam/aether/recipe/recipes/block/AmbrosiumRecipe`
- `com/aetherteam/aether/recipe/recipes/block/AbstractBiomeParameterRecipe`
- `com/aetherteam/aether/recipe/recipes/block/AccessoryFreezableRecipe`
- `com/aetherteam/aether/recipe/recipes/block/PlacementConversionRecipe`
- `com/aetherteam/aether/recipe/recipes/block/MatchEventRecipe`
- `com/aetherteam/aether/recipe/recipes/block/IcestoneFreezableRecipe`
- `com/aetherteam/aether/recipe/recipes/item/AltarRepairRecipe`
- `com/aetherteam/aether/recipe/recipes/item/IncubationRecipe`
- `com/aetherteam/aether/recipe/recipes/item/FreezingRecipe`
- `com/aetherteam/aether/recipe/recipes/item/AbstractAetherCookingRecipe`
- `com/aetherteam/aether/recipe/recipes/item/EnchantingRecipe`
- `com/aetherteam/aether/recipe/recipes/ban/ItemBanRecipe`
- `com/aetherteam/aether/recipe/recipes/ban/AbstractPlacementBanRecipe`
- `com/aetherteam/aether/recipe/recipes/ban/BlockBanRecipe`
- `com/aetherteam/aether/recipe/builder/IncubationBuilder`
- `com/aetherteam/aether/recipe/builder/ItemBanBuilder`
- `com/aetherteam/aether/recipe/builder/AetherCookingRecipeBuilder`
- `com/aetherteam/aether/recipe/builder/BiomeParameterRecipeBuilder`
- `com/aetherteam/aether/recipe/builder/PlacementBanBuilder`
- `com/aetherteam/aether/recipe/builder/BlockBanBuilder`
- `com/aetherteam/aether/recipe/builder/AltarRepairBuilder`
- `com/aetherteam/aether/recipe/AetherRecipeSerializers`
- `com/aetherteam/aether/recipe/AetherRecipeTypes`
- `com/aetherteam/aether/recipe/serializer/AetherCookingSerializer`

## Nested JarJar Modules

- `META-INF/jarjar/cumulus_menus-1.21.1-2.0.7-neoforge.jar` — `cumulus_menus` (54 classes, license: LGPL-3.0)
- `META-INF/jarjar/accessories-neoforge-1.1.0-beta.48+1.21.1.jar` — `accessories` (411 classes, license: MIT)
- `META-INF/jarjar/nitrogen_internals-1.21.1-1.1.25-neoforge.jar` — `nitrogen_internals` (85 classes, license: Assets: All Rights Reserved; Code: LGPL-3.0)

