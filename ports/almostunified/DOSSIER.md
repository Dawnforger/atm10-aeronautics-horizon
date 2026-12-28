# Dossier: AlmostUnified (`almostunified`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/almostunified-neoforge-1.21.1-1.4.2.jar`
- **SHA-512:** `82ddfb82b86dcbf62c729ebbb2ed571bf284d31a8ad494b7e10db2da24a87e7887969e6092b78e79053ea0279c75de58dc548d30eca6ba60c2816a9bd3e436fd`
- **Size:** 295,093 bytes
- **Loader:** neoforge | **Version:** 1.21.1-1.4.2
- **License:** All Rights Reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** Almost Reliable
- **URL:** https://github.com/AlmostReliable/almostunified/issues
- **Dependencies:** emi, jei, roughlyenoughitems
- **Totals:** 165 classes, 0 blockstates, 0 item models, 6 en_us lang keys

## Description

Unify all resources.

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/almostunified/`**: `neoforge`: 1

## Asset Inventory (`assets/`)

- **`assets/almostunified/`**: `lang`: 9, `textures`: 1

## Top Java Packages

- `com.almostreliable.unified.compat.viewer` (18 classes)
- `com.almostreliable.unified.config` (18 classes)
- `com.almostreliable.unified.utils` (18 classes)
- `com.almostreliable.unified.compat.unification` (12 classes)
- `com.almostreliable.unified.unification` (12 classes)
- `com.almostreliable.unified.core` (10 classes)
- `com.almostreliable.unified.unification.recipe` (10 classes)
- `com.almostreliable.unified.api.unification` (8 classes)
- `com.almostreliable.unified.api.unification.recipe` (8 classes)
- `com.almostreliable.unified` (7 classes)
- `com.almostreliable.unified.unification.worldgen` (6 classes)
- `com.almostreliable.unified.mixin.loot` (5 classes)
- `com.almostreliable.unified.api` (4 classes)
- `com.almostreliable.unified.api.unification.bundled` (4 classes)
- `com.almostreliable.unified.mixin.runtime` (4 classes)
- `com.almostreliable.unified.api.constant` (3 classes)
- `com.almostreliable.unified.api.plugin` (3 classes)
- `com.almostreliable.unified.mixin.neoforge.worldgen` (3 classes)
- `com.almostreliable.unified.mixin.unification` (3 classes)
- `com.almostreliable.unified.unification.loot` (3 classes)

## Key Java Classes (Sample)

### config
- `com/almostreliable/unified/BuildConfig`
- `com/almostreliable/unified/config/Config`
- `com/almostreliable/unified/config/DebugConfig`
- `com/almostreliable/unified/config/Defaults`
- `com/almostreliable/unified/config/DuplicateConfig`
- `com/almostreliable/unified/config/PlaceholderConfig`
- `com/almostreliable/unified/config/StartupConfig`
- `com/almostreliable/unified/config/TagConfig`
- `com/almostreliable/unified/config/UnificationConfig`
- `com/almostreliable/unified/config/package-info`
- `com/almostreliable/unified/mixin/neoforge/worldgen/OreConfigurationAccessor`

### recipes
- `com/almostreliable/unified/api/unification/recipe/CustomIngredientUnifier`
- `com/almostreliable/unified/api/unification/recipe/CustomIngredientUnifierRegistry`
- `com/almostreliable/unified/api/unification/recipe/RecipeData`
- `com/almostreliable/unified/api/unification/recipe/RecipeJson`
- `com/almostreliable/unified/api/unification/recipe/RecipeUnifier`
- `com/almostreliable/unified/api/unification/recipe/RecipeUnifierRegistry`
- `com/almostreliable/unified/api/unification/recipe/UnificationHelper`
- `com/almostreliable/unified/api/unification/recipe/package-info`
- `com/almostreliable/unified/unification/recipe/CustomIngredientUnifierRegistryImpl`
- `com/almostreliable/unified/unification/recipe/RecipeJsonImpl`
- `com/almostreliable/unified/unification/recipe/RecipeLink`
- `com/almostreliable/unified/unification/recipe/RecipeLinkFactory`
- `com/almostreliable/unified/unification/recipe/RecipeTransformer`
- `com/almostreliable/unified/unification/recipe/RecipeUnifierRegistryImpl`
- `com/almostreliable/unified/unification/recipe/UnificationHelperImpl`
- `com/almostreliable/unified/unification/recipe/package-info`

### commands
- `com/almostreliable/unified/core/AlmostUnifiedCommands`

### events
- `com/almostreliable/unified/core/TagReloadHandler`
- `com/almostreliable/unified/mixin/loot/CompositeEntryBaseMixin`
- `com/almostreliable/unified/mixin/loot/LootItemMixin`
- `com/almostreliable/unified/mixin/loot/LootPoolMixin`
- `com/almostreliable/unified/mixin/loot/LootTableMixin`
- `com/almostreliable/unified/mixin/loot/package-info`
- `com/almostreliable/unified/mixin/neoforge/ContextAwareReloadListenerAccessor`
- `com/almostreliable/unified/mixin/neoforge/package-info`
- `com/almostreliable/unified/mixin/neoforge/worldgen/OreConfigurationAccessor`
- `com/almostreliable/unified/mixin/neoforge/worldgen/ServerLifecycleHooksMixin`
- `com/almostreliable/unified/mixin/neoforge/worldgen/package-info`
- `com/almostreliable/unified/mixin/runtime/ClientPacketListenerMixin`
- `com/almostreliable/unified/mixin/runtime/RecipeManagerMixin`
- `com/almostreliable/unified/mixin/runtime/TagLoaderMixin`
- `com/almostreliable/unified/mixin/runtime/package-info`
- `com/almostreliable/unified/mixin/unification/ArmorItemMixin`
- `com/almostreliable/unified/mixin/unification/TieredItemMixin`
- `com/almostreliable/unified/mixin/unification/package-info`
- `com/almostreliable/unified/unification/loot/LootUnificationHandler`
- `com/almostreliable/unified/utils/ClientTagUpdateEvent`
- `com/almostreliable/unified/utils/DebugHandler`

### network
- `com/almostreliable/unified/mixin/runtime/ClientPacketListenerMixin`

