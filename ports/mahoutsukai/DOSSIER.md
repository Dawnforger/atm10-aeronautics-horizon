# Dossier: Mahou Tsukai (`mahoutsukai`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/mahoutsukai-1.21.1-v1.36.29.jar`
- **SHA-512:** `32d4e76e1f1a1bce1517aff1b135ae558e0121331bd222f3238880cc153ac802222cf97bd48c0ddb288ae29fd28e2a2c245171f0a5d2f40bb5cd1389c54fcc4f`
- **Size:** 5,108,386 bytes
- **Loader:** neoforge | **Version:** 1.21.1-v1.36.29
- **License:** All Rights Reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** stepsword
- **URL:** -
- **Dependencies:** none
- **Totals:** 823 classes, 62 blockstates, 120 item models, 1931 en_us lang keys

## Description

A magic mod inspired loosely by Fate/stay night and other media.

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/mahoutsukai/`**: `recipe`: 36, `advancement`: 19, `worldgen`: 6, `loot_table`: 5, `dimension`: 1, `dimension_type`: 1
- **`data/minecraft/`**: `tags`: 8

## Asset Inventory (`assets/`)

- **`assets/emi/`**: `recipe`: 1
- **`assets/mahoutsukai/`**: `textures`: 193, `models`: 172, `blockstates`: 62, `lang`: 47, `shaders`: 18, `sounds`: 14, `particles`: 9, `loot_tables`: 1, `sounds.json`: 1

## Recipe Types

- `minecraft:crafting_shapeless`: 20
- `minecraft:crafting_shaped`: 12
- `mahoutsukai:william_bookcloning`: 1

## Top Java Packages

- `stepsword.mahoutsukai.networking` (71 classes)
- `stepsword.mahoutsukai.potion` (44 classes)
- `stepsword.mahoutsukai.util` (38 classes)
- `stepsword.mahoutsukai.render.entity` (26 classes)
- `stepsword.mahoutsukai.render.item` (24 classes)
- `stepsword.mahoutsukai.integration.jei` (23 classes)
- `stepsword.mahoutsukai.render` (21 classes)
- `stepsword.mahoutsukai.render.gui` (21 classes)
- `stepsword.mahoutsukai.client` (19 classes)
- `stepsword.mahoutsukai.render.particle` (17 classes)
- `stepsword.mahoutsukai.item` (15 classes)
- `stepsword.mahoutsukai.entity.mahoujin` (14 classes)
- `stepsword.mahoutsukai.mixin` (14 classes)
- `stepsword.mahoutsukai.commands` (13 classes)
- `stepsword.mahoutsukai.entity` (12 classes)
- `stepsword.mahoutsukai.integration.emi` (11 classes)
- `stepsword.mahoutsukai.tile` (11 classes)
- `stepsword.mahoutsukai.item.william` (10 classes)
- `stepsword.mahoutsukai.render.overlay` (10 classes)
- `stepsword.mahoutsukai.effects.projection` (9 classes)

## Key Java Classes (Sample)

### blocks
- `stepsword/mahoutsukai/block/BlackFireBlock`
- `stepsword/mahoutsukai/block/BlockBase`
- `stepsword/mahoutsukai/block/BlockTileEntity`
- `stepsword/mahoutsukai/block/circuits/ManaCircuitBlock`
- `stepsword/mahoutsukai/block/circuits/ManaCircuitMagitechBlock`
- `stepsword/mahoutsukai/block/FogProjector`
- `stepsword/mahoutsukai/block/itemblock/FogProjectorBlockItem`
- `stepsword/mahoutsukai/block/itemblock/MahoujinBlockItem`
- `stepsword/mahoutsukai/block/itemblock/MahoujinProjectorBlockItem`
- `stepsword/mahoutsukai/block/itemblock/ManaCircuitBlockItem`
- `stepsword/mahoutsukai/block/MahoujinProjector`
- `stepsword/mahoutsukai/block/ModBlocks`
- `stepsword/mahoutsukai/block/spells/boundary/AlarmBoundaryMahoujin`
- `stepsword/mahoutsukai/block/spells/boundary/DisplacementBoundaryMahoujin`
- `stepsword/mahoutsukai/block/spells/boundary/DrainLifeBoundaryMahoujin`
- `stepsword/mahoutsukai/block/spells/boundary/GravityBoundaryMahoujin`
- `stepsword/mahoutsukai/block/spells/boundary/InvisibleBarrierBlock`
- `stepsword/mahoutsukai/block/spells/boundary/RaiseEnclosureBoundaryMahoujin`
- `stepsword/mahoutsukai/block/spells/boundary/TangibleBoundaryMahoujin`
- `stepsword/mahoutsukai/block/spells/BoundaryBlockTileEntity`
- `stepsword/mahoutsukai/block/spells/displacement/AscensionMahoujin`
- `stepsword/mahoutsukai/block/spells/displacement/EquivalentDisplacementMahoujin`
- `stepsword/mahoutsukai/block/spells/displacement/MentalDisplacementMahoujin`
- `stepsword/mahoutsukai/block/spells/displacement/OrderedDisplacementMahoujin`
- `stepsword/mahoutsukai/block/spells/displacement/ProjectileDisplacementMahoujin`

### block_entities
- `stepsword/mahoutsukai/block/BlockTileEntity`
- `stepsword/mahoutsukai/block/spells/BoundaryBlockTileEntity`
- `stepsword/mahoutsukai/block/spells/MahoujinBlockTileEntity`
- `stepsword/mahoutsukai/block/spells/SingleUseMahoujinBlockTileEntity`
- `stepsword/mahoutsukai/entity/GateWeaponProjectileEntity`
- `stepsword/mahoutsukai/entity/mahoujin/BeamProjectileEntity`
- `stepsword/mahoutsukai/entity/mahoujin/GunBeamProjectileEntity`
- `stepsword/mahoutsukai/entity/WeaponProjectileEntity`
- `stepsword/mahoutsukai/mixin/MixinLecternBlockEntity`
- `stepsword/mahoutsukai/render/entity/RenderBeamProjectileEntity`
- `stepsword/mahoutsukai/tile/boundary/AlarmBoundaryMahoujinTileEntity`
- `stepsword/mahoutsukai/tile/boundary/BoundaryMahoujinTileEntity`
- `stepsword/mahoutsukai/tile/boundary/DisplacementBoundaryMahoujinTileEntity`
- `stepsword/mahoutsukai/tile/boundary/DrainLifeBoundaryMahoujinTileEntity`
- `stepsword/mahoutsukai/tile/boundary/GravityBoundaryMahoujinTileEntity`
- `stepsword/mahoutsukai/tile/boundary/InvisibleBarrierBlockTileEntity`
- `stepsword/mahoutsukai/tile/boundary/RaiseEnclosureBarrierMahoujinTileEntity`
- `stepsword/mahoutsukai/tile/boundary/TangibleBoundaryMahoujinTileEntity`
- `stepsword/mahoutsukai/tile/circuits/ManaCircuitMagitechTileEntity`
- `stepsword/mahoutsukai/tile/circuits/ManaCircuitTileEntity`
- `stepsword/mahoutsukai/tile/displacement/AscensionMahoujinTileEntity`
- `stepsword/mahoutsukai/tile/displacement/EquivalentDisplacementMahoujinTileEntity`
- `stepsword/mahoutsukai/tile/displacement/MentalDisplacementMahoujinTileEntity`
- `stepsword/mahoutsukai/tile/displacement/OrderedDisplacementMahoujinTileEntity`
- `stepsword/mahoutsukai/tile/displacement/ProjectileDisplacementMahoujinTileEntity`

### events
- `stepsword/mahoutsukai/client/ClientHandler`
- `stepsword/mahoutsukai/client/ClientHandlerModEventBus`
- `stepsword/mahoutsukai/client/ManaClientEvents`
- `stepsword/mahoutsukai/handlers/ServerHandler`
- `stepsword/mahoutsukai/handlers/ServerHandlerModEventBus`
- `stepsword/mahoutsukai/mana/ManaEvents`
- `stepsword/mahoutsukai/mixin/MixinAbstractVillager`
- `stepsword/mahoutsukai/mixin/MixinAbstractVillagerLibrarian`
- `stepsword/mahoutsukai/mixin/MixinBookViewScreen`
- `stepsword/mahoutsukai/mixin/MixinCancelLogging`
- `stepsword/mahoutsukai/mixin/MixinEnderMan`
- `stepsword/mahoutsukai/mixin/MixinEntityFireImmunity`
- `stepsword/mahoutsukai/mixin/MixinItemDestroy`
- `stepsword/mahoutsukai/mixin/MixinItemRenderer`
- `stepsword/mahoutsukai/mixin/MixinItemStack`
- `stepsword/mahoutsukai/mixin/MixinLecternBlockEntity`
- `stepsword/mahoutsukai/mixin/MixinMob`
- `stepsword/mahoutsukai/mixin/MixinRenderChunkRegion`
- `stepsword/mahoutsukai/mixin/MixinShulker`
- `stepsword/mahoutsukai/mixin/MixinWitherBoss`
- `stepsword/mahoutsukai/networking/ClientPacketHandler`
- `stepsword/mahoutsukai/networking/PacketHandler`

### commands
- `stepsword/mahoutsukai/commands/AddMana`
- `stepsword/mahoutsukai/commands/AddMaxMana`
- `stepsword/mahoutsukai/commands/CancelBoundaries`
- `stepsword/mahoutsukai/commands/ClearFictions`
- `stepsword/mahoutsukai/commands/ClearPlayerFictions`
- `stepsword/mahoutsukai/commands/GetMana`
- `stepsword/mahoutsukai/commands/GetMaxMana`
- `stepsword/mahoutsukai/commands/MahouSummon`
- `stepsword/mahoutsukai/commands/ModCommands`
- `stepsword/mahoutsukai/commands/SetKodoku`
- `stepsword/mahoutsukai/commands/SetMahouVisible`
- `stepsword/mahoutsukai/commands/SetMahouX`
- `stepsword/mahoutsukai/commands/SetMaxMana`

### config
- `stepsword/mahoutsukai/config/Config`
- `stepsword/mahoutsukai/config/MandatoryFun`
- `stepsword/mahoutsukai/config/MTConfig`
- `stepsword/mahoutsukai/mana/ActiveCircleConfig`

### entities
- `stepsword/mahoutsukai/entity/butterfly/ButterflyEntity`
- `stepsword/mahoutsukai/entity/butterfly/SafeFakePlayer`
- `stepsword/mahoutsukai/entity/butterfly/SerializableBlockBreak`
- `stepsword/mahoutsukai/entity/butterfly/SerializableBlockPlace`
- `stepsword/mahoutsukai/entity/butterfly/SerializableHit`
- `stepsword/mahoutsukai/entity/ExcaliburSmiteEntity`
- `stepsword/mahoutsukai/entity/fae/FaeAIFollow`
- `stepsword/mahoutsukai/entity/fae/FaeAIWander`
- `stepsword/mahoutsukai/entity/fae/FaeEntity`
- `stepsword/mahoutsukai/entity/fae/FaeMoveControl`
- `stepsword/mahoutsukai/entity/FamiliarEntity`
- `stepsword/mahoutsukai/entity/GateChainEntity`
- `stepsword/mahoutsukai/entity/GateWeaponProjectileEntity`
- `stepsword/mahoutsukai/entity/kodoku/KodokuEntity`
- `stepsword/mahoutsukai/entity/LightningEntity`
- `stepsword/mahoutsukai/entity/mahoujin/AuthorityMahoujinEntity`
- `stepsword/mahoutsukai/entity/mahoujin/BeamProjectileEntity`
- `stepsword/mahoutsukai/entity/mahoujin/FallenDownBeamEntity`
- `stepsword/mahoutsukai/entity/mahoujin/FallenDownEntity`
- `stepsword/mahoutsukai/entity/mahoujin/GandrEntity`
- `stepsword/mahoutsukai/entity/mahoujin/GunBeamProjectileEntity`
- `stepsword/mahoutsukai/entity/mahoujin/GunEntity`
- `stepsword/mahoutsukai/entity/mahoujin/MysticStaffAOEMahoujinEntity`
- `stepsword/mahoutsukai/entity/mahoujin/MysticStaffBeamMahoujinEntity`
- `stepsword/mahoutsukai/entity/mahoujin/MysticStaffMahoujinEntity`

### items
- `stepsword/mahoutsukai/item/attunedgems/AttunedDiamond`
- `stepsword/mahoutsukai/item/attunedgems/AttunedEmerald`
- `stepsword/mahoutsukai/item/attunedgems/AttunedGem`
- `stepsword/mahoutsukai/item/attunedgems/Attuner`
- `stepsword/mahoutsukai/item/caliburn/Caliburn`
- `stepsword/mahoutsukai/item/catalysts/PowderedCatalyst`
- `stepsword/mahoutsukai/item/catalysts/PowderedDiamond`
- `stepsword/mahoutsukai/item/catalysts/PowderedEmerald`
- `stepsword/mahoutsukai/item/catalysts/PowderedEnder`
- `stepsword/mahoutsukai/item/catalysts/PowderedEye`
- `stepsword/mahoutsukai/item/catalysts/PowderedGold`
- `stepsword/mahoutsukai/item/catalysts/PowderedIron`
- `stepsword/mahoutsukai/item/catalysts/PowderedQuartz`
- `stepsword/mahoutsukai/item/clarent/Clarent`
- `stepsword/mahoutsukai/item/Dagger`
- `stepsword/mahoutsukai/item/EmptyProjectileWeaponItem`
- `stepsword/mahoutsukai/item/emrys/StaffEmrys`
- `stepsword/mahoutsukai/item/Faecake`
- `stepsword/mahoutsukai/item/FaeEssence`
- `stepsword/mahoutsukai/item/GrowSwordItem`
- `stepsword/mahoutsukai/item/guide/ContentsPage`
- `stepsword/mahoutsukai/item/guide/DoubleInfoPage`
- `stepsword/mahoutsukai/item/guide/GuidebookInstance`
- `stepsword/mahoutsukai/item/guide/InfoPage`
- `stepsword/mahoutsukai/item/guide/Page`

### network
- `stepsword/mahoutsukai/networking/ActingPacket`
- `stepsword/mahoutsukai/networking/AuthorityAttackPacket`
- `stepsword/mahoutsukai/networking/AuthorityJumpPacket`
- `stepsword/mahoutsukai/networking/AuthorityPacket`
- `stepsword/mahoutsukai/networking/AuthoritySmokeRingPacket`
- `stepsword/mahoutsukai/networking/AuthorityStickPacket`
- `stepsword/mahoutsukai/networking/BakuretsuPacket`
- `stepsword/mahoutsukai/networking/BeamPacket`
- `stepsword/mahoutsukai/networking/BlackFirePacket`
- `stepsword/mahoutsukai/networking/ButterflyHitPacket`
- `stepsword/mahoutsukai/networking/ChunkMahouPacket`
- `stepsword/mahoutsukai/networking/ChunkMahouRequestPacket`
- `stepsword/mahoutsukai/networking/ClientPacketHandler`
- `stepsword/mahoutsukai/networking/DataManagerPacket`
- `stepsword/mahoutsukai/networking/DoneMentalPacket`
- `stepsword/mahoutsukai/networking/DonePossessingPacket`
- `stepsword/mahoutsukai/networking/EntityPathPacket`
- `stepsword/mahoutsukai/networking/FaeNoisePacket`
- `stepsword/mahoutsukai/networking/FogPacket`
- `stepsword/mahoutsukai/networking/FogProjectorUpdatePacket`
- `stepsword/mahoutsukai/networking/GardenPacket`
- `stepsword/mahoutsukai/networking/InsightPacket`
- `stepsword/mahoutsukai/networking/ItemAbilityPacket`
- `stepsword/mahoutsukai/networking/KeyPressPacket`
- `stepsword/mahoutsukai/networking/LongDistanceAttackPacket`

### menus_screens
- `stepsword/mahoutsukai/render/gui/ButtonList`
- `stepsword/mahoutsukai/render/gui/FogProjectorScreen`
- `stepsword/mahoutsukai/render/gui/guide/ContentsPageGui`
- `stepsword/mahoutsukai/render/gui/guide/DoubleInfoPageGui`
- `stepsword/mahoutsukai/render/gui/guide/InfoPageGui`
- `stepsword/mahoutsukai/render/gui/guide/LinkGuiButton`
- `stepsword/mahoutsukai/render/gui/guide/PageGui`
- `stepsword/mahoutsukai/render/gui/guide/SpellPageGui`
- `stepsword/mahoutsukai/render/gui/MahouEditBox`
- `stepsword/mahoutsukai/render/gui/MahouGui`
- `stepsword/mahoutsukai/render/gui/MahouImageButton`
- `stepsword/mahoutsukai/render/gui/MahoujinHUD`
- `stepsword/mahoutsukai/render/gui/MahoujinProjectorScreen`
- `stepsword/mahoutsukai/render/gui/ModScreens`
- `stepsword/mahoutsukai/render/gui/MysticCodeInventoryGui`
- `stepsword/mahoutsukai/render/gui/NoActionCheckbox`
- `stepsword/mahoutsukai/render/gui/PlayerSettingsGUI`
- `stepsword/mahoutsukai/render/gui/RenderPowerConsolidationInnateCap`
- `stepsword/mahoutsukai/render/gui/RenderRuleBreakerModulus`
- `stepsword/mahoutsukai/render/gui/RenderStrengthening`
- `stepsword/mahoutsukai/render/gui/RenderWilliamStats`
- `stepsword/mahoutsukai/render/gui/ReplicaGui`
- `stepsword/mahoutsukai/render/gui/ScrollWidget`
- `stepsword/mahoutsukai/render/gui/SpellSettingGUI`
- `stepsword/mahoutsukai/render/gui/WheelGui`

