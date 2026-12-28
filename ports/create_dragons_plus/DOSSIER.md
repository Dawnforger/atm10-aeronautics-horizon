# Dossier: Create: Dragons Plus (`create_dragons_plus`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/CreateDragonsPlus-1.11.9.jar`
- **SHA-512:** `43299e49afe7132515aa8ad545b8c9566d90f12cfb39456b3d6e1ebc8e03f05787fbc420e7cc9495df4d6b585d13e7a4c4c7385f82f20aeb829c9491b725af53`
- **Size:** 1,085,674 bytes
- **Loader:** neoforge | **Version:** 1.11.9
- **License:** LGPL-3.0-or-later → **Policy:** `PERMISSIVE_EXTRACT`
- **Authors:** DragonsPlus
- **URL:** https://github.com/DragonsPlusMinecraft/CreateDragonsPlus
- **Dependencies:** create
- **Totals:** 388 classes, 56 blockstates, 59 item models, 356 en_us lang keys

## Description

Library mod for DragonsPlusMinecraft Create-addons.

## License Rule

Permissive license detected. You may extract/convert `assets/` and `data/` via `tools/build_content.py` while keeping the original `LICENSE` / `NOTICE` attribution.

## Data Inventory (`data/`)

- **`data/c/`**: `tags`: 107
- **`data/create/`**: `tags`: 2
- **`data/create_dragons_plus/`**: `recipe`: 119, `tags`: 57, `data_maps`: 7, `advancement`: 4, `loot_table`: 4, `floating_materials`: 1, `physics_block_properties`: 1
- **`data/minecraft/`**: `tags`: 1
- **`data/sable/`**: `tags`: 2

## Asset Inventory (`assets/`)

- **`assets/create_dragons_plus/`**: `models`: 118, `blockstates`: 56, `textures`: 19, `lang`: 11, `ponder`: 9
- **`assets/minecraft/`**: `atlases`: 1

## Recipe Types

- `create:mixing`: 102
- `create_dragons_plus:ending`: 7
- `create_dragons_plus:freezing`: 4
- `minecraft:crafting_shaped`: 3
- `minecraft:crafting_shapeless`: 1
- `create:emptying`: 1
- `create:filling`: 1

## Top Java Packages

- `plus.dragons.createdragonsplus.common.registry` (24 classes)
- `plus.dragons.createdragonsplus.config` (19 classes)
- `plus.dragons.createdragonsplus.client.ponder` (16 classes)
- `plus.dragons.createdragonsplus.mixin.create` (12 classes)
- `plus.dragons.createdragonsplus.integration.simulated.common.registry` (12 classes)
- `plus.dragons.createdragonsplus.common.kinetics.fan.coloring` (11 classes)
- `plus.dragons.createdragonsplus.util` (11 classes)
- `plus.dragons.createdragonsplus.mixin.simulated` (11 classes)
- `plus.dragons.createdragonsplus.integration.jei.category` (10 classes)
- `plus.dragons.createdragonsplus.integration.simulated.common.fluids.tank` (10 classes)
- `plus.dragons.createdragonsplus.common.fluids.dye` (9 classes)
- `plus.dragons.createdragonsplus.common.fluids.hatch` (9 classes)
- `plus.dragons.createdragonsplus.data.recipe` (9 classes)
- `plus.dragons.createdragonsplus.data.recipe.integration` (8 classes)
- `plus.dragons.createdragonsplus.integration.simulated.config` (8 classes)
- `plus.dragons.createdragonsplus.data.internal` (7 classes)
- `plus.dragons.createdragonsplus.integration.create_garnished` (7 classes)
- `plus.dragons.createdragonsplus.integration.create_dnd` (7 classes)
- `plus.dragons.createdragonsplus.common.fluids` (6 classes)
- `plus.dragons.createdragonsplus.common.processing.blaze` (6 classes)

## Key Java Classes (Sample)

### block_entities
- `plus/dragons/createdragonsplus/client/renderer/blockentity/PartialModelBlockEntityRenderer`
- `plus/dragons/createdragonsplus/client/renderer/blockentity/package-info`
- `plus/dragons/createdragonsplus/common/behaviours/SmartBlockEntityBehaviourProvider`
- `plus/dragons/createdragonsplus/common/fluids/hatch/FluidHatchBlockEntity`
- `plus/dragons/createdragonsplus/common/processing/blaze/BlazeBlockEntity`
- `plus/dragons/createdragonsplus/mixin/create/BlockEntityBehaviourMixin`
- `plus/dragons/createdragonsplus/mixin/create/MechanicalMixerBlockEntityMixin`
- `plus/dragons/createdragonsplus/integration/simulated/common/fluids/tank/FragileFluidTankBlockEntity`

### events
- `plus/dragons/createdragonsplus/common/fluids/dye/RegisterDyeVariantsEvent`
- `plus/dragons/createdragonsplus/common/fluids/pipe/ConsumingOpenPipeEffectHandler`
- `plus/dragons/createdragonsplus/common/kinetics/fan/coloring/DyeFluidMixingRecipes`
- `plus/dragons/createdragonsplus/common/recipe/UpdateRecipesEvent`
- `plus/dragons/createdragonsplus/mixin/CDPMixinConfigPlugin`
- `plus/dragons/createdragonsplus/mixin/package-info`
- `plus/dragons/createdragonsplus/mixin/create/AirCurrentMixin`
- `plus/dragons/createdragonsplus/mixin/create/AirFlowParticleMixin`
- `plus/dragons/createdragonsplus/mixin/create/BlockEntityBehaviourMixin`
- `plus/dragons/createdragonsplus/mixin/create/ContraptionMixin`
- `plus/dragons/createdragonsplus/mixin/create/FluidFillingBehaviourMixin`
- `plus/dragons/createdragonsplus/mixin/create/MechanicalMixerBlockEntityMixin`
- `plus/dragons/createdragonsplus/mixin/create/OpenEndFluidHandlerMixin`
- `plus/dragons/createdragonsplus/mixin/create/OpenEndedPipeMixin`
- `plus/dragons/createdragonsplus/mixin/create/PotionMixingRecipesMixin`
- `plus/dragons/createdragonsplus/mixin/create/VanillaFluidTargetsMixin`
- `plus/dragons/createdragonsplus/mixin/create/package-info`
- `plus/dragons/createdragonsplus/mixin/minecraft/BottleItemMixin`
- `plus/dragons/createdragonsplus/mixin/minecraft/ConcretePowderBlockMixin`
- `plus/dragons/createdragonsplus/mixin/minecraft/IngredientValueMixin`
- `plus/dragons/createdragonsplus/mixin/minecraft/RecipeManagerAccessor`
- `plus/dragons/createdragonsplus/mixin/minecraft/ReloadableServerResourcesMixin`
- `plus/dragons/createdragonsplus/mixin/minecraft/package-info`
- `plus/dragons/createdragonsplus/mixin/neoforge/ExistingFileHelperAccessor`
- `plus/dragons/createdragonsplus/mixin/neoforge/package-info`

### config
- `plus/dragons/createdragonsplus/common/fluids/tank/ConfigurableFluidTank`
- `plus/dragons/createdragonsplus/config/CDPClientConfig`
- `plus/dragons/createdragonsplus/config/CDPCommonConfig`
- `plus/dragons/createdragonsplus/config/CDPConfig`
- `plus/dragons/createdragonsplus/config/CDPDragonBreathConfig`
- `plus/dragons/createdragonsplus/config/CDPDyeFluidConfig`
- `plus/dragons/createdragonsplus/config/CDPFeaturesConfig`
- `plus/dragons/createdragonsplus/config/CDPRecipesConfig`
- `plus/dragons/createdragonsplus/config/CDPServerConfig`
- `plus/dragons/createdragonsplus/config/FeaturesConfig`
- `plus/dragons/createdragonsplus/config/StressConfig`
- `plus/dragons/createdragonsplus/config/package-info`
- `plus/dragons/createdragonsplus/mixin/CDPMixinConfigPlugin`
- `plus/dragons/createdragonsplus/integration/simulated/config/CDPAirCurrentBlockInteractionConfig`
- `plus/dragons/createdragonsplus/integration/simulated/config/CDPSEConfig`
- `plus/dragons/createdragonsplus/integration/simulated/config/CDPSEFluidConfig`
- `plus/dragons/createdragonsplus/integration/simulated/config/CDPSEServerConfig`
- `plus/dragons/createdragonsplus/integration/simulated/config/package-info`
- `plus/dragons/createdragonsplus/integration/aether/config/CDPAetherConfig`
- `plus/dragons/createdragonsplus/integration/aether/config/CDPAetherServerConfig`

### recipes
- `plus/dragons/createdragonsplus/common/recipe/BaseRecipeBuilder`
- `plus/dragons/createdragonsplus/common/recipe/RecipeConverter`
- `plus/dragons/createdragonsplus/common/recipe/RecipeTypeInfo`
- `plus/dragons/createdragonsplus/common/recipe/UpdateRecipesEvent`
- `plus/dragons/createdragonsplus/common/recipe/package-info`
- `plus/dragons/createdragonsplus/data/recipe/BaseShapelessRecipeBuilder`
- `plus/dragons/createdragonsplus/data/recipe/BaseSingleItemRecipeBuilder`
- `plus/dragons/createdragonsplus/data/recipe/CookingRecipeBuilder`
- `plus/dragons/createdragonsplus/data/recipe/CreateRecipeBuilders`
- `plus/dragons/createdragonsplus/data/recipe/ShapedRecipeBuilder`
- `plus/dragons/createdragonsplus/data/recipe/ShapelessRecipeBuilder`
- `plus/dragons/createdragonsplus/data/recipe/SingleItemRecipeBuilder`
- `plus/dragons/createdragonsplus/data/recipe/VanillaRecipeBuilders`
- `plus/dragons/createdragonsplus/data/recipe/package-info`
- `plus/dragons/createdragonsplus/data/recipe/integration/IntegrationIngredient`
- `plus/dragons/createdragonsplus/data/recipe/integration/IntegrationResult`
- `plus/dragons/createdragonsplus/data/recipe/integration/IntegrationResultRecipe`
- `plus/dragons/createdragonsplus/data/recipe/integration/package-info`

### blocks
- `plus/dragons/createdragonsplus/common/registry/CDPBlocks`
- `plus/dragons/createdragonsplus/integration/simulated/common/registry/CDPSEBlocks`

### items
- `plus/dragons/createdragonsplus/common/registry/CDPItems`

## Nested JarJar Modules

- `META-INF/jarjar/conditional-mixin-neoforge-0.6.4.jar` — `conditional_mixin` (19 classes, license: LGPL-3.0-only)

