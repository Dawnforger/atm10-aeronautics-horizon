# Dossier: Relics (`relics`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/relics-1.21.1-0.12.11.jar`
- **SHA-512:** `79be8b34655ae5590494120641dfcc48ecee886c210214348d0895725d1a634109e2440da72d6e04e478e657d0e6a47a7286856643205c79cc6bf446ca65474f`
- **Size:** 5,096,604 bytes
- **Loader:** neoforge | **Version:** 0.12.11
- **License:** All Rights Reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** SSKirillSS
- **URL:** https://www.curseforge.com/minecraft/mc-mods/relics-mod
- **Dependencies:** curios, octolib
- **Totals:** 730 classes, 1 blockstates, 94 item models, 547 en_us lang keys

## Description

Just a mod about useful relics with unique mechanics ;)

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/curios/`**: `tags`: 8
- **`data/minecraft/`**: `tags`: 3
- **`data/neoforge/`**: `loot_modifiers`: 1
- **`data/relics/`**: `curios`: 10, `recipe`: 5, `loot_modifiers`: 2, `tags`: 1
- **`data/reliquified_artifacts/`**: `tags`: 2

## Asset Inventory (`assets/`)

- **`assets/relics/`**: `textures`: 508, `models`: 95, `sounds`: 29, `shaders`: 17, `lang`: 7, `particles`: 2, `blockstates`: 1, `sounds.json`: 1

## Recipe Types

- `minecraft:crafting_shapeless`: 2
- `minecraft:campfire_cooking`: 1
- `minecraft:smelting`: 1
- `minecraft:smoking`: 1

## Top Java Packages

- `it.hurts.sskirillss.relics.api.relics` (41 classes)
- `it.hurts.sskirillss.relics.entities` (29 classes)
- `it.hurts.sskirillss.relics.mixin` (24 classes)
- `it.hurts.sskirillss.relics.init` (23 classes)
- `it.hurts.sskirillss.relics.client.screen.utils.misc` (21 classes)
- `it.hurts.sskirillss.relics.items.relics` (21 classes)
- `it.hurts.sskirillss.relics.client.style` (20 classes)
- `it.hurts.sskirillss.relics.effects` (20 classes)
- `it.hurts.sskirillss.relics.api.relics.data` (19 classes)
- `it.hurts.sskirillss.relics.client.screen.description.relic.widgets` (17 classes)
- `it.hurts.sskirillss.relics.client.models.items` (16 classes)
- `it.hurts.sskirillss.relics.client.particles` (13 classes)
- `it.hurts.sskirillss.relics.client.renderer.entities` (13 classes)
- `it.hurts.sskirillss.relics.client.screen.description.ability.widgets` (13 classes)
- `it.hurts.sskirillss.relics.client.screen.description.general.widgets` (13 classes)
- `it.hurts.sskirillss.relics.utils` (13 classes)
- `it.hurts.sskirillss.relics.api.relics.abilities` (12 classes)
- `it.hurts.sskirillss.relics.client.renderer.items` (12 classes)
- `it.hurts.sskirillss.relics.items.relics.feet` (12 classes)
- `it.hurts.sskirillss.relics.items.relics.back` (11 classes)

## Key Java Classes (Sample)

### events
- `it/hurts/sskirillss/relics/api/events/relic/abilities/ability/AbilityModeSwitchEvent`
- `it/hurts/sskirillss/relics/api/events/relic/abilities/ability/base/AbilityEvent`
- `it/hurts/sskirillss/relics/api/events/relic/abilities/synergy/base/SynergyEvent`
- `it/hurts/sskirillss/relics/api/events/relic/abilities/synergy/SynergyModeSwitchEvent`
- `it/hurts/sskirillss/relics/api/events/relic/base/RelicEvent`
- `it/hurts/sskirillss/relics/api/events/relic/GatherRelicTemplateCacheKeyEvent`
- `it/hurts/sskirillss/relics/api/events/relic/leveling/RelicExperienceChangeEvent`
- `it/hurts/sskirillss/relics/api/events/relic/leveling/RelicLevelChangeEvent`
- `it/hurts/sskirillss/relics/api/events/relic/leveling/RelicLevelingPointsChangeEvent`
- `it/hurts/sskirillss/relics/api/events/relic/ModifyRelicTemplateEvent`
- `it/hurts/sskirillss/relics/api/events/utility/ContainerSlotClickEvent`
- `it/hurts/sskirillss/relics/api/events/utility/EntityBlockSpeedFactorEvent`
- `it/hurts/sskirillss/relics/api/events/utility/FluidCollisionEvent`
- `it/hurts/sskirillss/relics/api/events/utility/LivingSlippingEvent`
- `it/hurts/sskirillss/relics/api/events/utility/TooltipDisplayEvent`
- `it/hurts/sskirillss/relics/client/handlers/ActiveAbilitiesClientHandler`
- `it/hurts/sskirillss/relics/client/handlers/ClientHandler`
- `it/hurts/sskirillss/relics/client/handlers/DescriptionHandler`
- `it/hurts/sskirillss/relics/client/tooltip/TooltipBorderHandler`
- `it/hurts/sskirillss/relics/handlers/CacheHandler`
- `it/hurts/sskirillss/relics/handlers/PlayerAbilityTargetingHandler`
- `it/hurts/sskirillss/relics/handlers/PlayerResearchHandler`
- `it/hurts/sskirillss/relics/handlers/RankHandler`
- `it/hurts/sskirillss/relics/misc/mixin/FluidWalkGraceAccessor`
- `it/hurts/sskirillss/relics/mixin/AbstractContainerMenuMixin`

### menus_screens
- `it/hurts/sskirillss/relics/client/gui/layers/ActiveAbilitiesLayer`
- `it/hurts/sskirillss/relics/client/gui/layers/InfoTileLayer`
- `it/hurts/sskirillss/relics/client/gui/layers/LeafyMantleHideLayer`
- `it/hurts/sskirillss/relics/client/gui/layers/PiglinMaskTeethLayer`
- `it/hurts/sskirillss/relics/client/gui/layers/StunEffectLayer`
- `it/hurts/sskirillss/relics/client/screen/base/IAutoScaledScreen`
- `it/hurts/sskirillss/relics/client/screen/base/IHoverableWidget`
- `it/hurts/sskirillss/relics/client/screen/base/IPagedDescriptionScreen`
- `it/hurts/sskirillss/relics/client/screen/base/IScrollableWidget`
- `it/hurts/sskirillss/relics/client/screen/base/ITabbedDescriptionScreen`
- `it/hurts/sskirillss/relics/client/screen/base/ITickingWidget`
- `it/hurts/sskirillss/relics/client/screen/description/ability/AbilityDescriptionScreen`
- `it/hurts/sskirillss/relics/client/screen/description/ability/misc/PointsRefundEffect`
- `it/hurts/sskirillss/relics/client/screen/description/ability/widgets/AbilityCardsContainerWidget`
- `it/hurts/sskirillss/relics/client/screen/description/ability/widgets/AbilityCardWidget`
- `it/hurts/sskirillss/relics/client/screen/description/ability/widgets/AbilityExperienceContainerWidget`
- `it/hurts/sskirillss/relics/client/screen/description/ability/widgets/AbilityModeWidget`
- `it/hurts/sskirillss/relics/client/screen/description/ability/widgets/AbilityPageScrollbarWidget`
- `it/hurts/sskirillss/relics/client/screen/description/ability/widgets/AbilityResearchWidget`
- `it/hurts/sskirillss/relics/client/screen/description/ability/widgets/AbilityStatisticContainerWidget`
- `it/hurts/sskirillss/relics/client/screen/description/ability/widgets/AbilityTargetingContainerWidget`
- `it/hurts/sskirillss/relics/client/screen/description/ability/widgets/base/AbstractAbilityActionWidget`
- `it/hurts/sskirillss/relics/client/screen/description/ability/widgets/BigAbilityCardWidget`
- `it/hurts/sskirillss/relics/client/screen/description/ability/widgets/RerollAbilityActionWidget`
- `it/hurts/sskirillss/relics/client/screen/description/ability/widgets/ResetAbilityActionWidget`

### commands
- `it/hurts/sskirillss/relics/commands/arguments/AbilityArgument`
- `it/hurts/sskirillss/relics/commands/arguments/AbilityStatArgument`
- `it/hurts/sskirillss/relics/commands/arguments/RelicAbilityStatisticMetricArgument`
- `it/hurts/sskirillss/relics/commands/arguments/RelicStatisticMetricArgument`
- `it/hurts/sskirillss/relics/commands/RelicsCommand`
- `it/hurts/sskirillss/relics/init/RelicsCommands`

### config
- `it/hurts/sskirillss/relics/config/data/AbilitiesConfigData`
- `it/hurts/sskirillss/relics/config/data/AbilityConfigData`
- `it/hurts/sskirillss/relics/config/data/LevelingConfigData`
- `it/hurts/sskirillss/relics/config/data/LootConfigData`
- `it/hurts/sskirillss/relics/config/data/LootEntryConfigData`
- `it/hurts/sskirillss/relics/config/data/RelicConfigData`
- `it/hurts/sskirillss/relics/config/data/StatConfigData`
- `it/hurts/sskirillss/relics/config/LootConfigData`
- `it/hurts/sskirillss/relics/config/RelicsConfigData`
- `it/hurts/sskirillss/relics/init/RelicsConfigs`

### network
- `it/hurts/sskirillss/relics/dev/chromatic_aberration/misc/ChromaticAberrationPacket`
- `it/hurts/sskirillss/relics/dev/shake/misc/ShakePacket`
- `it/hurts/sskirillss/relics/network/NetworkHandler`
- `it/hurts/sskirillss/relics/network/packets/abilities/C2SActivateAbility`
- `it/hurts/sskirillss/relics/network/packets/abilities/C2SSwitchSynergyMode`
- `it/hurts/sskirillss/relics/network/packets/capability/CapabilitySyncPacket`
- `it/hurts/sskirillss/relics/network/packets/description/ability/C2SChangeAbilityMode`
- `it/hurts/sskirillss/relics/network/packets/description/ability/C2SChangeAbilityRankModifier`
- `it/hurts/sskirillss/relics/network/packets/description/ability/C2SPacketAbilityUnlock`
- `it/hurts/sskirillss/relics/network/packets/description/IRelicValidator`
- `it/hurts/sskirillss/relics/network/packets/description/relic/C2SChangeRelicOptionFlawlessVisual`
- `it/hurts/sskirillss/relics/network/packets/description/synergy/C2SChangeSynergyMode`
- `it/hurts/sskirillss/relics/network/packets/description/synergy/C2SChangeSynergyRankModifier`
- `it/hurts/sskirillss/relics/network/packets/item/cut_glass_boot/C2SCycleFluid`
- `it/hurts/sskirillss/relics/network/packets/item/jellyfish_necklace/C2SChainedElectricityPacket`
- `it/hurts/sskirillss/relics/network/packets/item/kinetic_belt/C2SSetActive`
- `it/hurts/sskirillss/relics/network/packets/item/rider_flute/C2SCycleRiderFluteSlot`
- `it/hurts/sskirillss/relics/network/packets/item/ring_of_the_seven_deadly_sins/C2SHurtPlayer`
- `it/hurts/sskirillss/relics/network/packets/item/roller_skate/C2SCreateSpark`
- `it/hurts/sskirillss/relics/network/packets/item/shield_of_retaliation/C2SShieldOfRetaliationRelease`
- `it/hurts/sskirillss/relics/network/packets/item/springy_boot/S2CBounceFromSurface`
- `it/hurts/sskirillss/relics/network/packets/leveling/FixLevelingPoints`
- `it/hurts/sskirillss/relics/network/packets/leveling/PacketAbilityTweak`
- `it/hurts/sskirillss/relics/network/packets/leveling/PacketRelicTweak`
- `it/hurts/sskirillss/relics/network/packets/PacketItemActivation`

### block_entities
- `it/hurts/sskirillss/relics/entities/FallingStarShockwaveBlockEntity`
- `it/hurts/sskirillss/relics/entities/LeavesBlockEntity`
- `it/hurts/sskirillss/relics/entities/SelfSacrificeProjectileEntity`
- `it/hurts/sskirillss/relics/entities/ShockwaveBlockEntity`
- `it/hurts/sskirillss/relics/entities/SpringyBootShockwaveBlockEntity`

### blocks
- `it/hurts/sskirillss/relics/init/RelicsBlocks`

### items
- `it/hurts/sskirillss/relics/init/RelicsItems`
- `it/hurts/sskirillss/relics/network/packets/item/cut_glass_boot/C2SCycleFluid`
- `it/hurts/sskirillss/relics/network/packets/item/jellyfish_necklace/C2SChainedElectricityPacket`
- `it/hurts/sskirillss/relics/network/packets/item/kinetic_belt/C2SSetActive`
- `it/hurts/sskirillss/relics/network/packets/item/rider_flute/C2SCycleRiderFluteSlot`
- `it/hurts/sskirillss/relics/network/packets/item/ring_of_the_seven_deadly_sins/C2SHurtPlayer`
- `it/hurts/sskirillss/relics/network/packets/item/roller_skate/C2SCreateSpark`
- `it/hurts/sskirillss/relics/network/packets/item/shield_of_retaliation/C2SShieldOfRetaliationRelease`
- `it/hurts/sskirillss/relics/network/packets/item/springy_boot/S2CBounceFromSurface`

