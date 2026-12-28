# Dossier: Forbidden Arcanus (`forbidden_arcanus`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/forbidden_arcanus-1.21.1-2.6.2.jar`
- **SHA-512:** `b4a1bab0d4299abe52cafe5f41f299aeb243484d96b5c205f8d937a45f9abd3080353c91d49cc51713083dc144267b186015821b37e92d9a7024fabe963c87cf`
- **Size:** 3,408,442 bytes
- **Loader:** neoforge | **Version:** 2.6.2
- **License:** All Rights Reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** ?
- **URL:** -
- **Dependencies:** valhelsia_core
- **Totals:** 480 classes, 142 blockstates, 258 item models, 288 en_us lang keys

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/c/`**: `tags`: 50
- **`data/forbidden_arcanus/`**: `advancement`: 188, `recipe`: 188, `loot_table`: 153, `forbidden_arcanus`: 53, `tags`: 43, `worldgen`: 20, `loot_modifiers`: 14, `neoforge`: 7, `datapacks`: 1, `enchantment`: 1
- **`data/forge/`**: `tags`: 13
- **`data/minecraft/`**: `tags`: 61, `recipe`: 2, `advancement`: 1
- **`data/neoforge/`**: `loot_modifiers`: 1

## Asset Inventory (`assets/`)

- **`assets/forbidden_arcanus/`**: `textures`: 628, `models`: 553, `blockstates`: 142, `sounds`: 27, `particles`: 12, `lang`: 9, `shaders`: 6, `ponder`: 1, `sounds.json`: 1

## Recipe Types

- `minecraft:crafting_shaped`: 115
- `minecraft:crafting_shapeless`: 29
- `forbidden_arcanus:clibano_combustion`: 15
- `minecraft:stonecutting`: 14
- `minecraft:smelting`: 6
- `forbidden_arcanus:apply_modifier`: 6
- `minecraft:blasting`: 3
- `minecraft:smithing_transform`: 1
- `forbidden_arcanus:combine_aureal_tank`: 1

## Top Java Packages

- `com.stal111.forbidden_arcanus.common.block` (27 classes)
- `com.stal111.forbidden_arcanus.common.item` (26 classes)
- `com.stal111.forbidden_arcanus.core.init` (17 classes)
- `com.stal111.forbidden_arcanus.core.init.other` (14 classes)
- `com.stal111.forbidden_arcanus.client.particle` (13 classes)
- `com.stal111.forbidden_arcanus.common.item.mundabitur` (12 classes)
- `com.stal111.forbidden_arcanus.common.block.entity.clibano` (10 classes)
- `com.stal111.forbidden_arcanus.common.event` (10 classes)
- `com.stal111.forbidden_arcanus.core.mixin` (10 classes)
- `com.stal111.forbidden_arcanus.client.model` (9 classes)
- `com.stal111.forbidden_arcanus.client.renderer.entity` (8 classes)
- `com.stal111.forbidden_arcanus.common.advancements.critereon` (8 classes)
- `com.stal111.forbidden_arcanus.common.block.entity.forge.ritual` (8 classes)
- `com.stal111.forbidden_arcanus.data.model` (8 classes)
- `com.stal111.forbidden_arcanus.client.animation` (7 classes)
- `com.stal111.forbidden_arcanus.client.event` (7 classes)
- `com.stal111.forbidden_arcanus.client.renderer.block` (7 classes)
- `com.stal111.forbidden_arcanus.common.block.clibano` (7 classes)
- `com.stal111.forbidden_arcanus.common.block.entity` (7 classes)
- `com.stal111.forbidden_arcanus.common.block.entity.forge.essence` (7 classes)

## Key Java Classes (Sample)

### network
- `com/stal111/forbidden_arcanus/client/ClientPayloadHandler`
- `com/stal111/forbidden_arcanus/common/network/clientbound/AdvancedBlockEventPayload`
- `com/stal111/forbidden_arcanus/common/network/clientbound/package-info`
- `com/stal111/forbidden_arcanus/common/network/clientbound/SetClibanoResiduesPayload`
- `com/stal111/forbidden_arcanus/common/network/clientbound/SpawnParticlePayload`
- `com/stal111/forbidden_arcanus/common/network/clientbound/TransformPedestalPayload`
- `com/stal111/forbidden_arcanus/common/network/clientbound/UpdateEssencePayload`
- `com/stal111/forbidden_arcanus/common/network/NetworkEvents`
- `com/stal111/forbidden_arcanus/common/network/package-info`

### events
- `com/stal111/forbidden_arcanus/client/ClientPayloadHandler`
- `com/stal111/forbidden_arcanus/client/event/ClientPlayerEvents`
- `com/stal111/forbidden_arcanus/client/event/ColorEvents`
- `com/stal111/forbidden_arcanus/client/event/EntityRendererEvents`
- `com/stal111/forbidden_arcanus/client/event/RegisterExtensionEvents`
- `com/stal111/forbidden_arcanus/client/event/TooltipEvents`
- `com/stal111/forbidden_arcanus/common/block/entity/clibano/ClibanoItemHandler`
- `com/stal111/forbidden_arcanus/common/event/CapabilityEvents`
- `com/stal111/forbidden_arcanus/common/event/DataComponentEvents`
- `com/stal111/forbidden_arcanus/common/event/DeathEvents`
- `com/stal111/forbidden_arcanus/common/event/EntityEvents`
- `com/stal111/forbidden_arcanus/common/event/PlayerEvents`
- `com/stal111/forbidden_arcanus/common/event/RecipeEvents`
- `com/stal111/forbidden_arcanus/common/event/RegistryEvents`
- `com/stal111/forbidden_arcanus/common/event/SpawnPlacementEvents`
- `com/stal111/forbidden_arcanus/common/event/TooltipEvents`
- `com/stal111/forbidden_arcanus/common/event/TradeEvents`
- `com/stal111/forbidden_arcanus/common/item/bucket/CapacityBucketFluidHandler`
- `com/stal111/forbidden_arcanus/common/network/clientbound/AdvancedBlockEventPayload`
- `com/stal111/forbidden_arcanus/common/network/NetworkEvents`
- `com/stal111/forbidden_arcanus/core/mixin/AccessorFireBlock`
- `com/stal111/forbidden_arcanus/core/mixin/BubbleColumnBlockMixin`
- `com/stal111/forbidden_arcanus/core/mixin/client/GuiMixin`
- `com/stal111/forbidden_arcanus/core/mixin/client/HugeExplosionParticleAccessor`
- `com/stal111/forbidden_arcanus/core/mixin/client/MinecraftMixin`

### menus_screens
- `com/stal111/forbidden_arcanus/client/gui/label/BlockFlyingLabel`
- `com/stal111/forbidden_arcanus/client/gui/label/EntityFlyingLabel`
- `com/stal111/forbidden_arcanus/client/gui/label/FlyingLabel`
- `com/stal111/forbidden_arcanus/client/gui/label/JarFlyingLabel`
- `com/stal111/forbidden_arcanus/client/gui/label/QuantumCatcherFlyingLabel`
- `com/stal111/forbidden_arcanus/client/gui/overlay/AurealMeterOverlay`
- `com/stal111/forbidden_arcanus/client/gui/overlay/FlyingLabelOverlay`
- `com/stal111/forbidden_arcanus/client/gui/overlay/WandIndicatorLayer`
- `com/stal111/forbidden_arcanus/client/gui/screen/ClibanoScreen`
- `com/stal111/forbidden_arcanus/client/gui/screen/HephaestusForgeScreen`
- `com/stal111/forbidden_arcanus/client/gui/screen/research/ConfirmPopupScreen`
- `com/stal111/forbidden_arcanus/client/gui/screen/research/KnowledgeWidget`
- `com/stal111/forbidden_arcanus/client/gui/screen/research/ResearchCategory`
- `com/stal111/forbidden_arcanus/client/gui/screen/research/ResearchScreen`
- `com/stal111/forbidden_arcanus/client/gui/screen/research/tab/AbstractTab`
- `com/stal111/forbidden_arcanus/client/gui/screen/research/tab/EmptyTab`
- `com/stal111/forbidden_arcanus/client/gui/screen/research/tab/ResearchTab`
- `com/stal111/forbidden_arcanus/client/gui/screen/research/tab/ResearchTabButton`

### blocks
- `com/stal111/forbidden_arcanus/client/renderer/block/BlackHoleRenderer`
- `com/stal111/forbidden_arcanus/client/renderer/block/EssenceUtremJarRenderer`
- `com/stal111/forbidden_arcanus/client/renderer/block/HephaestusForgeRenderer`
- `com/stal111/forbidden_arcanus/client/renderer/block/ObsidianSkullRenderer`
- `com/stal111/forbidden_arcanus/client/renderer/block/PedestalRenderer`
- `com/stal111/forbidden_arcanus/client/renderer/block/QuantumInjectorRenderer`
- `com/stal111/forbidden_arcanus/client/renderer/block/ResearchDeskRenderer`
- `com/stal111/forbidden_arcanus/common/block/ArcaneCrystalObeliskBlock`
- `com/stal111/forbidden_arcanus/common/block/ArcaneDragonEggBlock`
- `com/stal111/forbidden_arcanus/common/block/BlackHoleBlock`
- `com/stal111/forbidden_arcanus/common/block/CarvedEdelwoodLogBlock`
- `com/stal111/forbidden_arcanus/common/block/clibano/AbstractClibanoFrameBlock`
- `com/stal111/forbidden_arcanus/common/block/clibano/ClibanoCenterBlock`
- `com/stal111/forbidden_arcanus/common/block/clibano/ClibanoCoreBlock`
- `com/stal111/forbidden_arcanus/common/block/clibano/ClibanoCornerBlock`
- `com/stal111/forbidden_arcanus/common/block/clibano/ClibanoMainPartBlock`
- `com/stal111/forbidden_arcanus/common/block/clibano/ClibanoSideBlock`
- `com/stal111/forbidden_arcanus/common/block/clibano/package-info`
- `com/stal111/forbidden_arcanus/common/block/DeskBlock`
- `com/stal111/forbidden_arcanus/common/block/dispenser/ArcaneBoneMealDispenseBehavior`
- `com/stal111/forbidden_arcanus/common/block/dispenser/SoulDispenseBehavior`
- `com/stal111/forbidden_arcanus/common/block/EdelwoodBranchBlock`
- `com/stal111/forbidden_arcanus/common/block/EdelwoodLogBlock`
- `com/stal111/forbidden_arcanus/common/block/entity/ArcaneCrystalObeliskBlockEntity`
- `com/stal111/forbidden_arcanus/common/block/entity/BlackHoleBlockEntity`

### entities
- `com/stal111/forbidden_arcanus/client/renderer/entity/AurealMissileRenderer`
- `com/stal111/forbidden_arcanus/client/renderer/entity/BoomArrowRenderer`
- `com/stal111/forbidden_arcanus/client/renderer/entity/CrimsonLightningBoltRenderer`
- `com/stal111/forbidden_arcanus/client/renderer/entity/DarkTraderRenderer`
- `com/stal111/forbidden_arcanus/client/renderer/entity/DracoArcanusArrowRenderer`
- `com/stal111/forbidden_arcanus/client/renderer/entity/EnergyBallRenderer`
- `com/stal111/forbidden_arcanus/client/renderer/entity/LostSoulRenderer`
- `com/stal111/forbidden_arcanus/client/renderer/entity/ModBoatRenderer`
- `com/stal111/forbidden_arcanus/common/block/entity/ArcaneCrystalObeliskBlockEntity`
- `com/stal111/forbidden_arcanus/common/block/entity/BlackHoleBlockEntity`
- `com/stal111/forbidden_arcanus/common/block/entity/clibano/ClibanoCookingTimes`
- `com/stal111/forbidden_arcanus/common/block/entity/clibano/ClibanoFireType`
- `com/stal111/forbidden_arcanus/common/block/entity/clibano/ClibanoFrameBlockEntity`
- `com/stal111/forbidden_arcanus/common/block/entity/clibano/ClibanoInputSlot`
- `com/stal111/forbidden_arcanus/common/block/entity/clibano/ClibanoItemHandler`
- `com/stal111/forbidden_arcanus/common/block/entity/clibano/ClibanoMainBlockEntity`
- `com/stal111/forbidden_arcanus/common/block/entity/clibano/logic/ClibanoAccessor`
- `com/stal111/forbidden_arcanus/common/block/entity/clibano/logic/ClibanoSmeltLogic`
- `com/stal111/forbidden_arcanus/common/block/entity/clibano/logic/DefaultSmeltLogic`
- `com/stal111/forbidden_arcanus/common/block/entity/clibano/logic/DoubleSmeltLogic`
- `com/stal111/forbidden_arcanus/common/block/entity/clibano/residue/ResidueChance`
- `com/stal111/forbidden_arcanus/common/block/entity/clibano/residue/ResidueType`
- `com/stal111/forbidden_arcanus/common/block/entity/clibano/ResiduesStorage`
- `com/stal111/forbidden_arcanus/common/block/entity/desk/ResearchDeskBlockEntity`
- `com/stal111/forbidden_arcanus/common/block/entity/EssenceUtremJarBlockEntity`

### block_entities
- `com/stal111/forbidden_arcanus/common/block/entity/ArcaneCrystalObeliskBlockEntity`
- `com/stal111/forbidden_arcanus/common/block/entity/BlackHoleBlockEntity`
- `com/stal111/forbidden_arcanus/common/block/entity/clibano/ClibanoFrameBlockEntity`
- `com/stal111/forbidden_arcanus/common/block/entity/clibano/ClibanoMainBlockEntity`
- `com/stal111/forbidden_arcanus/common/block/entity/desk/ResearchDeskBlockEntity`
- `com/stal111/forbidden_arcanus/common/block/entity/EssenceUtremJarBlockEntity`
- `com/stal111/forbidden_arcanus/common/block/entity/forge/HephaestusForgeBlockEntity`
- `com/stal111/forbidden_arcanus/common/block/entity/ObsidianSkullBlockEntity`
- `com/stal111/forbidden_arcanus/common/block/entity/PedestalBlockEntity`
- `com/stal111/forbidden_arcanus/common/block/entity/QuantumInjectorBlockEntity`

### items
- `com/stal111/forbidden_arcanus/common/item/ArcaneBoneMealItem`
- `com/stal111/forbidden_arcanus/common/item/AurealBottleItem`
- `com/stal111/forbidden_arcanus/common/item/AurealTankItem`
- `com/stal111/forbidden_arcanus/common/item/BloodTestTubeItem`
- `com/stal111/forbidden_arcanus/common/item/bucket/BucketFamily`
- `com/stal111/forbidden_arcanus/common/item/bucket/CapacityBucket`
- `com/stal111/forbidden_arcanus/common/item/bucket/CapacityBucketFluidHandler`
- `com/stal111/forbidden_arcanus/common/item/bucket/CapacityBucketItem`
- `com/stal111/forbidden_arcanus/common/item/bucket/CapacityFluidBucket`
- `com/stal111/forbidden_arcanus/common/item/bucket/CapacityMilkBucketItem`
- `com/stal111/forbidden_arcanus/common/item/bucket/SolidCapacityBucketItem`
- `com/stal111/forbidden_arcanus/common/item/component/AurealCost`
- `com/stal111/forbidden_arcanus/common/item/component/EffectGrantingRule`
- `com/stal111/forbidden_arcanus/common/item/component/package-info`
- `com/stal111/forbidden_arcanus/common/item/component/RitualStarter`
- `com/stal111/forbidden_arcanus/common/item/component/StoredEntity`
- `com/stal111/forbidden_arcanus/common/item/component/ToggleableState`
- `com/stal111/forbidden_arcanus/common/item/component/WandParts`
- `com/stal111/forbidden_arcanus/common/item/crafting/ApplyModifierRecipe`
- `com/stal111/forbidden_arcanus/common/item/crafting/ClibanoRecipe`
- `com/stal111/forbidden_arcanus/common/item/crafting/ClibanoRecipeInput`
- `com/stal111/forbidden_arcanus/common/item/crafting/CombineAurealTankRecipe`
- `com/stal111/forbidden_arcanus/common/item/DarkMatterItem`
- `com/stal111/forbidden_arcanus/common/item/DarkSoulItem`
- `com/stal111/forbidden_arcanus/common/item/DracoArcanusScepterItem`

### config
- `com/stal111/forbidden_arcanus/common/world/feature/config/BigFungyssFeatureConfig`
- `com/stal111/forbidden_arcanus/common/world/structure/config/NipaConfig`
- `com/stal111/forbidden_arcanus/core/config/BlockConfig`
- `com/stal111/forbidden_arcanus/core/config/Config`
- `com/stal111/forbidden_arcanus/core/config/ItemConfig`
- `com/stal111/forbidden_arcanus/core/init/world/ModConfiguredFeatures`

