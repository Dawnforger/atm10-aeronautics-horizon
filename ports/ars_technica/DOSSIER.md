# Dossier: Ars Technica (`ars_technica`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/ars_technica-1.21.1-2.7.6.jar`
- **SHA-512:** `5b2e8f46fde75912e5e83fd1871b4d7fad1b020794939b1f564e3d55bc11593074a362d34866be71788524d8fe544b4fb39bd92eab5da1bf9f55c8f517dcc281`
- **Size:** 3,691,171 bytes
- **Loader:** neoforge | **Version:** 2.7.6
- **License:** GNU Lesser General Public License v3.0 → **Policy:** `ARR_USE_JAR`
- **Authors:** zeroregard
- **URL:** http://my.issue.tracker/
- **Dependencies:** ars_nouveau, create
- **Totals:** 206 classes, 3 blockstates, 36 item models, 169 en_us lang keys

## Description

This Ars Nouveau/Create add-on integrates machinery into magic. Become the Technomancer to build faster and summon entities that magically transform items.

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/allthearcanistgear/`**: `tags`: 4
- **`data/ars_nouveau/`**: `tags`: 5, `advancement`: 5
- **`data/ars_technica/`**: `recipe`: 61, `advancement`: 6, `loot_table`: 1, `jukebox_song`: 1
- **`data/c/`**: `tags`: 6
- **`data/create_enchantment_industry/`**: `recipe`: 2
- **`data/curios/`**: `tags`: 2
- **`data/minecraft/`**: `tags`: 11
- **`data/starbunclemania/`**: `recipe`: 1

## Asset Inventory (`assets/`)

- **`assets/ars_nouveau/`**: `textures`: 1
- **`assets/ars_technica/`**: `textures`: 124, `models`: 43, `sounds`: 21, `geo`: 8, `animations`: 5, `blockstates`: 3, `lang`: 2, `particles`: 1, `ponder`: 1, `sounds.json`: 1

## Recipe Types

- `sauce:armor_upgrade`: 24
- `ars_nouveau:dye`: 12
- `ars_nouveau:glyph`: 11
- `ars_nouveau:enchanting_apparatus`: 8
- `minecraft:crafting_shapeless`: 4
- `minecraft:crafting_shaped`: 2
- `create_enchantment_industry:grinding`: 2
- `create:mixing`: 1

## Top Java Packages

- `com.zeroregard.ars_technica.helpers` (20 classes)
- `com.zeroregard.ars_technica.glyphs` (19 classes)
- `com.zeroregard.ars_technica.mixin` (18 classes)
- `com.zeroregard.ars_technica.datagen` (16 classes)
- `com.zeroregard.ars_technica.client.entity` (13 classes)
- `com.zeroregard.ars_technica.registry` (12 classes)
- `com.zeroregard.ars_technica.block` (11 classes)
- `com.zeroregard.ars_technica.entity` (10 classes)
- `com.zeroregard.ars_technica.armor` (9 classes)
- `com.zeroregard.ars_technica.network` (9 classes)
- `com.zeroregard.ars_technica.entity.fusion` (7 classes)
- `com.zeroregard.ars_technica.client.gui` (7 classes)
- `com.zeroregard.ars_technica` (6 classes)
- `com.zeroregard.ars_technica.api` (4 classes)
- `com.zeroregard.ars_technica.client.particles` (4 classes)
- `com.zeroregard.ars_technica.client.item` (4 classes)
- `com.zeroregard.ars_technica.client.block` (4 classes)
- `com.zeroregard.ars_technica.helpers.mixin.droppers` (4 classes)
- `com.zeroregard.ars_technica.ponder` (4 classes)
- `com.zeroregard.ars_technica.item` (3 classes)

## Key Java Classes (Sample)

### config
- `com/zeroregard/ars_technica/Config`
- `com/zeroregard/ars_technica/network/ConfigureSourceMotorPacket`

### events
- `com/zeroregard/ars_technica/mixin/ContainmentJarMixin`
- `com/zeroregard/ars_technica/mixin/SchematicannonMixin`
- `com/zeroregard/ars_technica/mixin/ArcaneWrenchPartialItemModelRendererMixin`
- `com/zeroregard/ars_technica/mixin/RuneTileMixin`
- `com/zeroregard/ars_technica/mixin/GlyphItemMixin`
- `com/zeroregard/ars_technica/mixin/BacktankUtilMixin`
- `com/zeroregard/ars_technica/mixin/RuneBlockMixin`
- `com/zeroregard/ars_technica/mixin/GuiSpellBookMixin`
- `com/zeroregard/ars_technica/mixin/ArcaneWrenchEnchantingApparatusRecipeMixin`
- `com/zeroregard/ars_technica/mixin/CraftingButtonMixin`
- `com/zeroregard/ars_technica/mixin/RelayBlockMixin`
- `com/zeroregard/ars_technica/mixin/AnimatedMagicArmorMixin`
- `com/zeroregard/ars_technica/mixin/PedestalMixin`
- `com/zeroregard/ars_technica/mixin/GlyphButtonMixin`
- `com/zeroregard/ars_technica/mixin/TurretMixin`
- `com/zeroregard/ars_technica/mixin/CrushingCategoryMixin`
- `com/zeroregard/ars_technica/mixin/ArcaneWrenchItemStackMixin`
- `com/zeroregard/ars_technica/mixin/EffectCrushMixin`
- `com/zeroregard/ars_technica/client/ClientHandler`
- `com/zeroregard/ars_technica/client/events/SpyMonocleEvents`
- `com/zeroregard/ars_technica/client/ClientEvents`
- `com/zeroregard/ars_technica/events/LootTableEvents`
- `com/zeroregard/ars_technica/events/DocumentationEvents`
- `com/zeroregard/ars_technica/events/DamageEvents`
- `com/zeroregard/ars_technica/helpers/mixin/IArsTechnicaWrenchAdjustable`

### entities
- `com/zeroregard/ars_technica/entity/ArcanePackEntity`
- `com/zeroregard/ars_technica/entity/Colorable`
- `com/zeroregard/ars_technica/entity/ArcaneWhirlEntity`
- `com/zeroregard/ars_technica/entity/fusion/ArcaneFusionType`
- `com/zeroregard/ars_technica/entity/fusion/AllArcaneFusionTypes`
- `com/zeroregard/ars_technica/entity/fusion/ArcaneFusionParticles`
- `com/zeroregard/ars_technica/entity/fusion/fluids/FluidSourceProvider`
- `com/zeroregard/ars_technica/entity/fusion/fluids/ArcaneFusionFluids`
- `com/zeroregard/ars_technica/entity/fusion/ArcaneFusionEntity`
- `com/zeroregard/ars_technica/entity/ArcaneProcessEntity`
- `com/zeroregard/ars_technica/entity/ArcaneCompactEntity`
- `com/zeroregard/ars_technica/entity/AbstractDensificationEntity`
- `com/zeroregard/ars_technica/entity/ArcaneHammerEntity`
- `com/zeroregard/ars_technica/entity/ItemProjectileEntity`
- `com/zeroregard/ars_technica/entity/ArcanePolishEntity`
- `com/zeroregard/ars_technica/entity/ArcanePressEntity`
- `com/zeroregard/ars_technica/client/entity/ArcanePolishModel`
- `com/zeroregard/ars_technica/client/entity/ArcaneHammerModel`
- `com/zeroregard/ars_technica/client/entity/ArcaneFusionEntityRenderer`
- `com/zeroregard/ars_technica/client/entity/ArcaneHammerEntityRenderer`
- `com/zeroregard/ars_technica/client/entity/GenericRenderer`
- `com/zeroregard/ars_technica/client/entity/ArcanePolishEntityRenderer`
- `com/zeroregard/ars_technica/client/entity/ArcanePressModel`
- `com/zeroregard/ars_technica/client/entity/ItemProjectileRenderer`
- `com/zeroregard/ars_technica/client/entity/ArcaneWhirlModel`

### block_entities
- `com/zeroregard/ars_technica/entity/ItemProjectileEntity`
- `com/zeroregard/ars_technica/block/SourceMotorBlockEntity`

### items
- `com/zeroregard/ars_technica/item/TransmutationFocus`
- `com/zeroregard/ars_technica/item/SpyMonocle`
- `com/zeroregard/ars_technica/item/PressurePerk`
- `com/zeroregard/ars_technica/client/item/ArcaneWrenchRenderer`
- `com/zeroregard/ars_technica/client/item/TransmutationTurretItemRenderer`
- `com/zeroregard/ars_technica/client/item/SpyMonocleCurioRenderer`

### blocks
- `com/zeroregard/ars_technica/block/TransmutationTurretBlock`
- `com/zeroregard/ars_technica/block/PreciseRelayTile`
- `com/zeroregard/ars_technica/block/SourceMotorGenerator`
- `com/zeroregard/ars_technica/block/TransmutationTurretTile`
- `com/zeroregard/ars_technica/block/PreciseRelayRenderer`
- `com/zeroregard/ars_technica/block/SourceMotorBlock`
- `com/zeroregard/ars_technica/block/SourceMotorBlockEntity`
- `com/zeroregard/ars_technica/block/SourceMotorRenderer`
- `com/zeroregard/ars_technica/block/PreciseRelay`
- `com/zeroregard/ars_technica/client/block/AllPartialModels`
- `com/zeroregard/ars_technica/client/block/TransmutationTurretRenderer`
- `com/zeroregard/ars_technica/client/block/ArcaneSchematiccannonRenderer`

### network
- `com/zeroregard/ars_technica/network/TicksUntilChargePacket`
- `com/zeroregard/ars_technica/network/ParticleEffectPacket`
- `com/zeroregard/ars_technica/network/CustomCooldownPacket`
- `com/zeroregard/ars_technica/network/ATPackets`
- `com/zeroregard/ars_technica/network/TechnomancerNearbyPacket`
- `com/zeroregard/ars_technica/network/ConfigureSourceMotorPacket`
- `com/zeroregard/ars_technica/network/NetworkManager`

### menus_screens
- `com/zeroregard/ars_technica/client/gui/documentation/ProcessingGlyphsPage`
- `com/zeroregard/ars_technica/client/gui/documentation/ProcessingIntroWithGlyphsPage`
- `com/zeroregard/ars_technica/client/gui/documentation/GlyphDocTooltipHelper`
- `com/zeroregard/ars_technica/client/gui/RuneTileScreen`
- `com/zeroregard/ars_technica/client/gui/SpellCompositeContext`
- `com/zeroregard/ars_technica/client/gui/SourceMotorScreen`
- `com/zeroregard/ars_technica/client/gui/AllGuiTextures`
- `com/zeroregard/ars_technica/client/gui/RelayTileScreen`
- `com/zeroregard/ars_technica/client/gui/CooldownScreen`
- `com/zeroregard/ars_technica/client/gui/RenderableScrollInput`

## Nested JarJar Modules

- `META-INF/jarjar/sauce-1.21.1-0.0.16.46.jar` — `sauce` (74 classes, license: GNU Lesser General Public License v3.0)

