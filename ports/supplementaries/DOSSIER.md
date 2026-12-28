# Dossier: Supplementaries (`supplementaries`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/supplementaries-1.21.1-4.0.2-neoforge.jar`
- **SHA-512:** `092034ac007c327c9dd58c68ae585df59fa523a5ca40da88b34ad8f1c6347523d302e490acc1650eae6837f46979442ea8a8c151802074de2da99c396ec28894`
- **Size:** 13,840,377 bytes
- **Loader:** neoforge | **Version:** 1.21.1-4.0.2
- **License:** Supplementaries Team License v.1.5 → **Policy:** `ARR_USE_JAR`
- **Authors:** MehVahdJukaar, Plantkillable
- **URL:** https://github.com/MehVahdJukaar/supplementaries/issues
- **Dependencies:** amendments, create, farmersdelight, moonlight, sodium
- **Totals:** 1242 classes, 274 blockstates, 305 item models, 1394 en_us lang keys

## Description

Many functional and useful Vanilla+ blocks

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/c/`**: `tags`: 75
- **`data/create/`**: `tags`: 7
- **`data/curios/`**: `tags`: 1
- **`data/farmersdelight/`**: `tags`: 4
- **`data/minecraft/`**: `tags`: 85, `moonlight`: 8
- **`data/neapolitan/`**: `tags`: 1
- **`data/neoforge/`**: `data_maps`: 3, `loot_modifiers`: 1
- **`data/quark/`**: `tags`: 2
- **`data/sable/`**: `tags`: 9, `block`: 1
- **`data/sereneseasons/`**: `tags`: 3
- **`data/supplementaries/`**: `advancement`: 330, `recipe`: 321, `loot_table`: 228, `moonlight`: 155, `tags`: 141, `catchable_mobs_properties`: 102, `flute_songs`: 38, `worldgen`: 29, `structure`: 18, `hourglass_dusts`: 12, `unused_songs`: 10, `damage_type`: 7, `supplementaries`: 6, `loot_modifiers`: 5, `neoforge`: 5, `recipes`: 3, `jukebox_song`: 2, `painting_variant`: 2, `banner_pattern`: 1, `curios`: 1, `enchantment`: 1, `item_contents_provider`: 1, `trim_pattern`: 1, `weapon_attributes`: 1
- **`data/trinkets/`**: `entities`: 2, `slots`: 2, `tags`: 2

## Asset Inventory (`assets/`)

- **`assets/amendments/`**: `textures`: 3
- **`assets/dynamictrees/`**: `blockstates`: 2
- **`assets/minecraft/`**: `models`: 6, `atlases`: 1, `optifine`: 1
- **`assets/supplementaries/`**: `models`: 1808, `textures`: 1247, `blockstates`: 276, `sounds`: 160, `flower_box_plants`: 76, `shaders`: 33, `lang`: 29, `particles`: 29, `mob_head_effects`: 10, `nautilus_studio`: 7, `placeable_books_visuals`: 6, `font`: 2, `sounds.json`: 1, `texts`: 1
- **`assets/vslab_compat/`**: `models`: 2, `blockstates`: 1

## Recipe Types

- `minecraft:crafting_shaped`: 187
- `minecraft:crafting_shapeless`: 77
- `minecraft:stonecutting`: 15
- `farmersdelight:cutting`: 6
- `supplementaries:add_charges`: 3
- `supplementaries:sus_crafting`: 3
- `neoforge:conditional`: 3
- `supplementaries:antique_book`: 2
- `supplementaries:weathered_map`: 2
- `supplementaries:item_lore`: 2
- `jeed:effect_provider`: 2
- `minecraft:smelting`: 1
- `supplementaries:bamboo_spikes_tipped`: 1
- `supplementaries:blackboard_duplicate`: 1
- `minecraft:smithing_trim`: 1
- `supplementaries:confetti_dye`: 1
- `supplementaries:present_dye`: 1
- `supplementaries:safe`: 1
- `supplementaries:trapped_present`: 1
- `supplementaries:flag_from_banner`: 1
- `create:mixing`: 1
- `create:haunting`: 1
- `create:splashing`: 1
- `jeed:potion_provider`: 1
- `supplementaries:soap_clearing`: 1

## Top Java Packages

- `net.mehvahdjukaar.supplementaries.common.block.blocks` (131 classes)
- `net.mehvahdjukaar.supplementaries.mixins` (95 classes)
- `net.mehvahdjukaar.supplementaries.integration` (60 classes)
- `net.mehvahdjukaar.supplementaries.common.block.tiles` (57 classes)
- `net.mehvahdjukaar.supplementaries.client.particles` (56 classes)
- `net.mehvahdjukaar.supplementaries.common.items` (45 classes)
- `net.mehvahdjukaar.supplementaries.common.network` (43 classes)
- `net.mehvahdjukaar.supplementaries.reg` (31 classes)
- `net.mehvahdjukaar.supplementaries.common.block.faucet` (30 classes)
- `net.mehvahdjukaar.supplementaries.common.worldgen` (28 classes)
- `net.mehvahdjukaar.supplementaries.client.screens` (27 classes)
- `net.mehvahdjukaar.supplementaries.client.renderers.tiles` (26 classes)
- `net.mehvahdjukaar.supplementaries.common.entities` (25 classes)
- `net.mehvahdjukaar.supplementaries.common.items.crafting` (24 classes)
- `net.mehvahdjukaar.supplementaries.common.utils` (24 classes)
- `net.mehvahdjukaar.supplementaries.client` (23 classes)
- `net.mehvahdjukaar.supplementaries.common.block` (23 classes)
- `net.mehvahdjukaar.supplementaries.integration.platform` (22 classes)
- `net.mehvahdjukaar.supplementaries.common.misc.mob_container` (21 classes)
- `net.mehvahdjukaar.supplementaries.configs` (20 classes)

## Key Java Classes (Sample)

### events
- `net/mehvahdjukaar/supplementaries/api/platform/RegisterFireBehaviorsEvent`
- `net/mehvahdjukaar/supplementaries/common/entities/dispenser_minecart/ILevelEventRedirect`
- `net/mehvahdjukaar/supplementaries/common/entities/trades/AdventurerMapsHandler`
- `net/mehvahdjukaar/supplementaries/common/events/ClientEvents`
- `net/mehvahdjukaar/supplementaries/common/events/ServerEvents`
- `net/mehvahdjukaar/supplementaries/common/events/overrides/AntiqueInkBehavior`
- `net/mehvahdjukaar/supplementaries/common/events/overrides/BlockUseBehavior`
- `net/mehvahdjukaar/supplementaries/common/events/overrides/ClockItemBehavior`
- `net/mehvahdjukaar/supplementaries/common/events/overrides/CompassItemBehavior`
- `net/mehvahdjukaar/supplementaries/common/events/overrides/FDStickBehavior`
- `net/mehvahdjukaar/supplementaries/common/events/overrides/InteractEventsHandler`
- `net/mehvahdjukaar/supplementaries/common/events/overrides/ItemUseBehavior`
- `net/mehvahdjukaar/supplementaries/common/events/overrides/ItemUseOnBlockBehavior`
- `net/mehvahdjukaar/supplementaries/common/events/overrides/LightUpLumiseneLiquidBehavior`
- `net/mehvahdjukaar/supplementaries/common/events/overrides/MapMarkerBehavior`
- `net/mehvahdjukaar/supplementaries/common/events/overrides/SoapBehavior`
- `net/mehvahdjukaar/supplementaries/common/events/overrides/SuppAdditionalPlacement`
- `net/mehvahdjukaar/supplementaries/common/events/overrides/ThrowableBricksBehavior`
- `net/mehvahdjukaar/supplementaries/common/events/overrides/ThrowableSlimeballBehavior`
- `net/mehvahdjukaar/supplementaries/common/events/overrides/WrenchBehavior`
- `net/mehvahdjukaar/supplementaries/common/events/overrides/WrittenBookHackBehavior`
- `net/mehvahdjukaar/supplementaries/common/events/overrides/XPBottlingBehavior`
- `net/mehvahdjukaar/supplementaries/common/events/platform/ClientEventsForge`
- `net/mehvahdjukaar/supplementaries/common/events/platform/ServerEventsForge`
- `net/mehvahdjukaar/supplementaries/common/misc/map_data/DepthDataHandler`

### config
- `net/mehvahdjukaar/supplementaries/client/screens/ConfigButton`
- `net/mehvahdjukaar/supplementaries/common/commands/OpenConfiguredCommand`
- `net/mehvahdjukaar/supplementaries/common/commands/ReloadConfigsCommand`
- `net/mehvahdjukaar/supplementaries/common/network/ClientBoundOpenConfigsPacket`
- `net/mehvahdjukaar/supplementaries/configs/ClientConfigs`
- `net/mehvahdjukaar/supplementaries/configs/CommonConfigs`
- `net/mehvahdjukaar/supplementaries/configs/ConfigUtils`
- `net/mehvahdjukaar/supplementaries/configs/platform/ConfigUtilsImpl`
- `net/mehvahdjukaar/supplementaries/platform/ReplaceRopeByConfigModifier`

### blocks
- `net/mehvahdjukaar/supplementaries/common/block/IAntiquable`
- `net/mehvahdjukaar/supplementaries/common/block/IConvertableHorse`
- `net/mehvahdjukaar/supplementaries/common/block/IFluidFillableOnMove`
- `net/mehvahdjukaar/supplementaries/common/block/IGlowable`
- `net/mehvahdjukaar/supplementaries/common/block/IKeyLockable`
- `net/mehvahdjukaar/supplementaries/common/block/ILavaAndWaterLoggable`
- `net/mehvahdjukaar/supplementaries/common/block/IMapDisplay`
- `net/mehvahdjukaar/supplementaries/common/block/IRopeConnection`
- `net/mehvahdjukaar/supplementaries/common/block/ISimpleBrushable`
- `net/mehvahdjukaar/supplementaries/common/block/ITextHolderProvider`
- `net/mehvahdjukaar/supplementaries/common/block/IWeakContainer`
- `net/mehvahdjukaar/supplementaries/common/block/ModBlockProperties`
- `net/mehvahdjukaar/supplementaries/common/block/TextHolder`
- `net/mehvahdjukaar/supplementaries/common/block/blocks/AbstractPresentBlock`
- `net/mehvahdjukaar/supplementaries/common/block/blocks/AbstractRopeBlock`
- `net/mehvahdjukaar/supplementaries/common/block/blocks/AbstractRopeKnotBlock`
- `net/mehvahdjukaar/supplementaries/common/block/blocks/AshLayerBlock`
- `net/mehvahdjukaar/supplementaries/common/block/blocks/AshenBasaltBlock`
- `net/mehvahdjukaar/supplementaries/common/block/blocks/AwningBlock`
- `net/mehvahdjukaar/supplementaries/common/block/blocks/BambooSpikesBlock`
- `net/mehvahdjukaar/supplementaries/common/block/blocks/BarnaclesBlock`
- `net/mehvahdjukaar/supplementaries/common/block/blocks/BellowsBlock`
- `net/mehvahdjukaar/supplementaries/common/block/blocks/BlackboardBlock`
- `net/mehvahdjukaar/supplementaries/common/block/blocks/BlazeRodBlock`
- `net/mehvahdjukaar/supplementaries/common/block/blocks/BlockGeneratorBlock`

### block_entities
- `net/mehvahdjukaar/supplementaries/common/block/tiles/MovingPulleyBlockEntity`
- `net/mehvahdjukaar/supplementaries/common/block/tiles/MovingSlidyBlockEntity`
- `net/mehvahdjukaar/supplementaries/common/entities/SlingshotProjectileEntity`
- `net/mehvahdjukaar/supplementaries/common/entities/dispenser_minecart/MovingDispenserBlockEntity`
- `net/mehvahdjukaar/supplementaries/common/network/ClientBoundSetSlidingBlockEntityPacket`
- `net/mehvahdjukaar/supplementaries/mixins/FallingBlockEntityMixin`
- `net/mehvahdjukaar/supplementaries/mixins/PistonMovingBlockEntityMixin`
- `net/mehvahdjukaar/supplementaries/mixins/ShulkerBoxBlockEntityMixin`
- `net/mehvahdjukaar/supplementaries/mixins/neoforge/BlockEntityRendererDispatcherMixin`

### commands
- `net/mehvahdjukaar/supplementaries/common/commands/AddCageMobCommand`
- `net/mehvahdjukaar/supplementaries/common/commands/ChangeGlobeSeedCommand`
- `net/mehvahdjukaar/supplementaries/common/commands/OpenConfiguredCommand`
- `net/mehvahdjukaar/supplementaries/common/commands/RecordSongCommand`
- `net/mehvahdjukaar/supplementaries/common/commands/ReloadConfigsCommand`
- `net/mehvahdjukaar/supplementaries/common/commands/ResetGlobeSeedCommand`
- `net/mehvahdjukaar/supplementaries/common/commands/StructureMapCommand`
- `net/mehvahdjukaar/supplementaries/common/commands/platform/RecordSongCommandImpl`
- `net/mehvahdjukaar/supplementaries/reg/ModCommands`
- `net/mehvahdjukaar/supplementaries/reg/platform/ModCommandsImpl`

### network
- `net/mehvahdjukaar/supplementaries/common/network/ClientBoundCannonAnimationPacket`
- `net/mehvahdjukaar/supplementaries/common/network/ClientBoundCannonballExplosionPacket`
- `net/mehvahdjukaar/supplementaries/common/network/ClientBoundControlCannonPacket`
- `net/mehvahdjukaar/supplementaries/common/network/ClientBoundDisplayClockTimePacket`
- `net/mehvahdjukaar/supplementaries/common/network/ClientBoundFinalizeBookDataPacket`
- `net/mehvahdjukaar/supplementaries/common/network/ClientBoundFluteParrotsPacket`
- `net/mehvahdjukaar/supplementaries/common/network/ClientBoundLaunchCannonRiderPacket`
- `net/mehvahdjukaar/supplementaries/common/network/ClientBoundOpenConfigsPacket`
- `net/mehvahdjukaar/supplementaries/common/network/ClientBoundParticlePacket`
- `net/mehvahdjukaar/supplementaries/common/network/ClientBoundPistonCooperatorsPacket`
- `net/mehvahdjukaar/supplementaries/common/network/ClientBoundPlaySongNotesPacket`
- `net/mehvahdjukaar/supplementaries/common/network/ClientBoundPlaySpeakerMessagePacket`
- `net/mehvahdjukaar/supplementaries/common/network/ClientBoundPulleyAttemptPacket`
- `net/mehvahdjukaar/supplementaries/common/network/ClientBoundSendCapturedMobsPacket`
- `net/mehvahdjukaar/supplementaries/common/network/ClientBoundSendHourglassDataPacket`
- `net/mehvahdjukaar/supplementaries/common/network/ClientBoundSendKnockbackPacket`
- `net/mehvahdjukaar/supplementaries/common/network/ClientBoundSendLoginPacket`
- `net/mehvahdjukaar/supplementaries/common/network/ClientBoundSetSlidingBlockEntityPacket`
- `net/mehvahdjukaar/supplementaries/common/network/ClientBoundSetSongPacket`
- `net/mehvahdjukaar/supplementaries/common/network/ClientBoundSyncAmbientLightPacket`
- `net/mehvahdjukaar/supplementaries/common/network/ClientBoundSyncAntiqueInk`
- `net/mehvahdjukaar/supplementaries/common/network/ClientBoundSyncTradesPacket`
- `net/mehvahdjukaar/supplementaries/common/network/ClientBoundUpdateCannonBoatPacket`
- `net/mehvahdjukaar/supplementaries/common/network/ClientReceivers`
- `net/mehvahdjukaar/supplementaries/common/network/ModNetwork`

### items

## Nested JarJar Modules

- `META-INF/jarjar/mixinsquared-forge-0.3.7.jar` — `mixinsquared` (3 classes, license: MIT)
- `META-INF/jarjar/sable-companion-common-1.21.1-1.6.0.jar` — `sablecompanion` (14 classes, license: MIT)

