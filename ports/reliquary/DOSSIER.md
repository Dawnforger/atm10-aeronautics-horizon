# Dossier: Reliquary Reincarnations (`reliquary`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/reliquary-1.21.1-2.0.81.1579.jar`
- **SHA-512:** `da8683e2ce9fee8f3eef3c057e2125c7b0b53a28547e6b58336b7399e876c8734d5b81e2059b4e50ac1e87ff4ff246b0b69833b41e36eb675a5a3e0f2d6e5e32`
- **Size:** 2,239,779 bytes
- **Loader:** neoforge | **Version:** 2.0.81
- **License:** All Rights Reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** P3pp3rF1y
- **URL:** https://www.curseforge.com/minecraft/mc-mods/reliquary-reincarnations
- **Dependencies:** none
- **Totals:** 456 classes, 39 blockstates, 138 item models, 551 en_us lang keys

## Description

Two words: magical swag. Oh, and a gun.

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/accessories/`**: `tags`: 4
- **`data/c/`**: `tags`: 3
- **`data/curios/`**: `tags`: 4
- **`data/minecraft/`**: `tags`: 6
- **`data/neoforge/`**: `loot_modifiers`: 1
- **`data/reliquary/`**: `recipe`: 227, `advancement`: 148, `loot_table`: 70, `loot_modifiers`: 31, `damage_type`: 1, `curios`: 1, `enchantment`: 1

## Asset Inventory (`assets/`)

- **`assets/minecraft/`**: `atlases`: 1
- **`assets/reliquary/`**: `models`: 185, `textures`: 185, `blockstates`: 39, `lang`: 7, `sounds`: 4, `particles`: 2, `sounds.json`: 1

## Recipe Types

- `minecraft:crafting_shaped`: 89
- `minecraft:crafting_shapeless`: 58
- `reliquary:infernal_tear_value`: 32
- `reliquary:alkahestry_crafting`: 22
- `reliquary:potion_effects`: 19
- `reliquary:alkahestry_charging`: 4
- `reliquary:mob_charm`: 1
- `reliquary:alkahestry_drain`: 1
- `reliquary:fragment_to_spawn_egg`: 1

## Top Java Packages

- `reliquary.item` (73 classes)
- `reliquary.reference` (47 classes)
- `reliquary.util` (27 classes)
- `reliquary.crafting` (25 classes)
- `reliquary.data` (19 classes)
- `reliquary.init` (15 classes)
- `reliquary.entity.shot` (13 classes)
- `reliquary.client.gui.hud` (13 classes)
- `reliquary.entity` (11 classes)
- `reliquary.handler` (11 classes)
- `reliquary.pedestal.wrappers` (11 classes)
- `reliquary.block` (10 classes)
- `reliquary.block.tile` (10 classes)
- `reliquary.network` (9 classes)
- `reliquary.client.gui.components` (9 classes)
- `reliquary.crafting.conditions` (9 classes)
- `reliquary.client.render` (8 classes)
- `reliquary.compat.jade.provider` (8 classes)
- `reliquary.util.potions` (8 classes)
- `reliquary.client.particle` (7 classes)

## Key Java Classes (Sample)

### entities
- `reliquary/entity/potion/ThrownPotionBase`
- `reliquary/entity/potion/AphroditePotion`
- `reliquary/entity/potion/FertilePotion`
- `reliquary/entity/potion/package-info`
- `reliquary/entity/potion/ThrownPotion`
- `reliquary/entity/ConcussiveExplosion`
- `reliquary/entity/SpecialSnowball`
- `reliquary/entity/TippedArrow`
- `reliquary/entity/LyssaHook`
- `reliquary/entity/ReliquaryFakePlayer`
- `reliquary/entity/EnderStaffProjectile`
- `reliquary/entity/HolyHandGrenade`
- `reliquary/entity/shot/StormShot`
- `reliquary/entity/shot/SandShot`
- `reliquary/entity/shot/EnderShot`
- `reliquary/entity/shot/SeekerShot`
- `reliquary/entity/shot/NeutralShot`
- `reliquary/entity/shot/BlazeShot`
- `reliquary/entity/shot/ExorcismShot`
- `reliquary/entity/shot/BusterShot`
- `reliquary/entity/shot/ConcussiveShot`
- `reliquary/entity/shot/package-info`
- `reliquary/entity/shot/ShotBase`
- `reliquary/entity/KrakenSlime`
- `reliquary/entity/package-info`

### events
- `reliquary/handler/HandlerPriorityComparator`
- `reliquary/handler/HandlerPriority`
- `reliquary/handler/IPlayerDeathHandler`
- `reliquary/handler/IPlayerHurtHandler`
- `reliquary/handler/IPrioritizedHandler`
- `reliquary/handler/CommonEventHandler`
- `reliquary/handler/package-info`
- `reliquary/handler/ClientEventHandler`
- `reliquary/item/component/OversizedComponentItemHandler`
- `reliquary/item/util/fluid/FluidHandlerInfernalChalice`
- `reliquary/item/util/fluid/FluidHandlerHeroMedallion`
- `reliquary/item/util/fluid/FluidHandlerEmperorChalice`
- `reliquary/util/CombinedItemHandler`
- `reliquary/util/PlayerInventoryHandler`
- `reliquary/block/tile/PedestalFluidHandler`

### network
- `reliquary/network/SpawnAngelheartVialParticlesPayload`
- `reliquary/network/SpawnConcussiveExplosionParticlesPayload`
- `reliquary/network/SpawnPhoenixDownParticlesPayload`
- `reliquary/network/PedestalFishHookPayload`
- `reliquary/network/SpawnThrownPotionImpactParticlesPayload`
- `reliquary/network/FortuneCoinTogglePressedPayload`
- `reliquary/network/MobCharmDamagePayload`
- `reliquary/network/package-info`
- `reliquary/network/ScrolledItemPayload`
- `reliquary/init/ModPayloads`

### config
- `reliquary/reference/Config`

### items
- `reliquary/item/AngelheartVialItem`
- `reliquary/item/AngelicFeatherItem`
- `reliquary/item/MobCharmBeltItem`
- `reliquary/item/ChargeableItem`
- `reliquary/item/PhoenixDownItem`
- `reliquary/item/FortuneCoinToggler`
- `reliquary/item/MercyCrossItem`
- `reliquary/item/SerpentStaffItem`
- `reliquary/item/SalamanderEyeItem`
- `reliquary/item/RendingGaleItem`
- `reliquary/item/MobDropItem`
- `reliquary/item/EnderStaffItem`
- `reliquary/item/MobCharmDefinition`
- `reliquary/item/InfernalTearItem`
- `reliquary/item/GlacialStaffItem`
- `reliquary/item/EmperorChaliceItem`
- `reliquary/item/MobCharmFragmentItem`
- `reliquary/item/VoidTearItem`
- `reliquary/item/HolyHandGrenadeItem`
- `reliquary/item/HandgunItem`
- `reliquary/item/PotionEssenceItem`
- `reliquary/item/SojournerStaffItem`
- `reliquary/item/TwilightCloakItem`
- `reliquary/item/PotionItemBase`
- `reliquary/item/component/OversizedItemContainerContents`

### blocks
- `reliquary/item/block/InterdictionTorchItem`
- `reliquary/item/block/BlockItemBase`
- `reliquary/item/block/FertileLilyPadItem`
- `reliquary/item/block/package-info`
- `reliquary/init/ModBlocks`
- `reliquary/block/ApothecaryCauldronBlock`
- `reliquary/block/PassivePedestalBlock`
- `reliquary/block/WraithNodeBlock`
- `reliquary/block/InterdictionTorchBlock`
- `reliquary/block/WallInterdictionTorchBlock`
- `reliquary/block/PedestalBlock`
- `reliquary/block/AlkahestryAltarBlock`
- `reliquary/block/tile/ApothecaryMortarBlockEntity`
- `reliquary/block/tile/PedestalFluidHandler`
- `reliquary/block/tile/PedestalBlockEntity`
- `reliquary/block/tile/BlockEntityBase`
- `reliquary/block/tile/PassivePedestalBlockEntity`
- `reliquary/block/tile/AlkahestryAltarBlockEntity`
- `reliquary/block/tile/package-info`
- `reliquary/block/tile/ApothecaryCauldronBlockEntity`
- `reliquary/block/ApothecaryMortarBlock`
- `reliquary/block/package-info`
- `reliquary/block/FertileLilyPadBlock`

### menus_screens
- `reliquary/client/gui/components/ItemStackCountPane`
- `reliquary/client/gui/components/ItemStackPane`
- `reliquary/client/gui/components/TextPane`
- `reliquary/client/gui/components/Box`
- `reliquary/client/gui/components/XPBarPane`
- `reliquary/client/gui/components/package-info`
- `reliquary/client/gui/components/Component`
- `reliquary/client/gui/BaseScreen`
- `reliquary/client/gui/hud/ChargeableItemInfoPane`
- `reliquary/client/gui/hud/HUDPosition`
- `reliquary/client/gui/hud/HeroMedallionPane`
- `reliquary/client/gui/hud/CharmPane`
- `reliquary/client/gui/hud/ChargePane`
- `reliquary/client/gui/hud/DynamicChargePane`
- `reliquary/client/gui/hud/HandgunPane`
- `reliquary/client/gui/hud/package-info`
- `reliquary/client/gui/hud/HUDRenderrer`
- `reliquary/client/gui/AlkahestryTomeScreen`
- `reliquary/client/gui/package-info`
- `reliquary/client/gui/MobCharmBeltScreen`
- `reliquary/common/gui/AlkahestTomeMenu`
- `reliquary/common/gui/SlotMobCharm`
- `reliquary/common/gui/MobCharmBeltMenu`
- `reliquary/common/gui/package-info`

### block_entities
- `reliquary/util/BlockEntityHelper`
- `reliquary/block/tile/ApothecaryMortarBlockEntity`
- `reliquary/block/tile/PedestalBlockEntity`
- `reliquary/block/tile/BlockEntityBase`
- `reliquary/block/tile/PassivePedestalBlockEntity`
- `reliquary/block/tile/AlkahestryAltarBlockEntity`
- `reliquary/block/tile/ApothecaryCauldronBlockEntity`

