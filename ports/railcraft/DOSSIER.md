# Dossier: Railcraft Reborn (`railcraft`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/railcraft-reborn-1.21.1-1.2.16.jar`
- **SHA-512:** `4ce5f018d81c286e4470dbef57cbf4ec8cbc11fa49fbc424267184edd8700fa80723e738d6a68c8c9cc470cbf77b240310dc7eef585291098578f64b0d475185`
- **Size:** 5,337,576 bytes
- **Loader:** neoforge | **Version:** 1.2.16
- **License:** https://github.com/railcraft-reborn/railcraft/blob/1.21.x/LICENSE.md → **Policy:** `ARR_USE_JAR`
- **Authors:** Sm0keySa1m0n, Edivad99
- **URL:** https://github.com/railcraft-reborn/railcraft/issues
- **Dependencies:** jei
- **Totals:** 1214 classes, 374 blockstates, 538 item models, 1083 en_us lang keys

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/c/`**: `tags`: 111
- **`data/minecraft/`**: `advancement`: 32, `recipe`: 32, `tags`: 22
- **`data/neoforge/`**: `data_maps`: 1, `loot_modifiers`: 1, `tags`: 1
- **`data/railcraft/`**: `recipe`: 672, `advancement`: 544, `loot_table`: 375, `tags`: 52, `worldgen`: 30, `neoforge`: 14, `damage_type`: 7, `loot_modifiers`: 5, `enchantment`: 4, `data_maps`: 3, `structure`: 2, `patchouli_books`: 1

## Asset Inventory (`assets/`)

- **`assets/minecraft/`**: `atlases`: 1
- **`assets/railcraft/`**: `models`: 1433, `textures`: 1096, `blockstates`: 374, `patchouli_books`: 42, `lang`: 30, `sounds`: 12, `particles`: 8, `sounds.json`: 1

## Recipe Types

- `minecraft:crafting_shaped`: 343
- `minecraft:crafting_shapeless`: 151
- `railcraft:crusher`: 87
- `railcraft:rolling`: 49
- `railcraft:blasting`: 26
- `minecraft:blasting`: 15
- `minecraft:smelting`: 15
- `minecraft:stonecutting`: 4
- `railcraft:coking`: 3
- `railcraft:bed_minecart_disassembly`: 1
- `railcraft:chest_minecart_disassembly`: 1
- `railcraft:locomotive_painting`: 1
- `minecraft:smithing_transform`: 1
- `railcraft:patchouli_book_crafting`: 1
- `railcraft:rotor_repair`: 1
- `railcraft:stone_tie`: 1
- `railcraft:ticket_duplicate`: 1
- `railcraft:void_chest_minecart_disassembly`: 1
- `railcraft:wooden_tie`: 1
- `railcraft:worldspike_minecart_disassembly`: 1

## Top Java Packages

- `mods.railcraft.client.gui.screen.inventory` (46 classes)
- `mods.railcraft.world.inventory` (42 classes)
- `mods.railcraft.world.item` (42 classes)
- `mods.railcraft.world.level.block.track.outfitted` (38 classes)
- `mods.railcraft.world.level.block.entity` (35 classes)
- `mods.railcraft.util` (32 classes)
- `mods.railcraft.world.entity.vehicle` (32 classes)
- `mods.railcraft.world.module` (30 classes)
- `mods.railcraft.world.level.block` (29 classes)
- `mods.railcraft` (28 classes)
- `mods.railcraft.network.to_server` (25 classes)
- `mods.railcraft.advancements` (24 classes)
- `mods.railcraft.world.item.crafting` (24 classes)
- `mods.railcraft.world.level.block.entity.signal` (23 classes)
- `mods.railcraft.client.renderer.blockentity` (22 classes)
- `mods.railcraft.world.level.block.entity.detector` (22 classes)
- `mods.railcraft.api.signal` (22 classes)
- `mods.railcraft.client.particle` (20 classes)
- `mods.railcraft.client.renderer.entity.cart` (20 classes)
- `mods.railcraft.world.level.block.signal` (20 classes)

## Key Java Classes (Sample)

### config
- `mods/railcraft/RailcraftConfig`
- `mods/railcraft/world/level/levelgen/feature/configuration/QuarriedConfiguration`
- `mods/railcraft/world/level/levelgen/feature/configuration/package-info`

### events
- `mods/railcraft/client/TuningAuraHandlerImpl`
- `mods/railcraft/integrations/jei/GhostIngredientHandler`
- `mods/railcraft/mixin/AbstractMinecartMixin`
- `mods/railcraft/mixin/AnvilBlockMixin`
- `mods/railcraft/mixin/FenceBlockMixin`
- `mods/railcraft/mixin/MinecartChestMixin`
- `mods/railcraft/mixin/MinecartFurnaceMixin`
- `mods/railcraft/mixin/MinecartHopperMixin`
- `mods/railcraft/mixin/MinecartMixin`
- `mods/railcraft/mixin/SlotMixin`
- `mods/railcraft/mixin/WallBlockMixin`
- `mods/railcraft/mixin/package-info`
- `mods/railcraft/network/PacketHandler`
- `mods/railcraft/sounds/RailcraftSoundEvents`
- `mods/railcraft/util/container/ItemHandlerFactory`
- `mods/railcraft/util/fluids/AdvancedFluidHandler`
- `mods/railcraft/util/fluids/CompositeFluidHandler`
- `mods/railcraft/world/entity/vehicle/MinecartHandler`
- `mods/railcraft/world/item/CrowbarHandler`
- `mods/railcraft/world/level/block/entity/tank/ValveFluidHandler`
- `mods/railcraft/world/level/block/track/behaivor/CollisionHandler`
- `mods/railcraft/world/level/gameevent/RailcraftGameEvents`
- `mods/railcraft/world/level/gameevent/package-info`
- `mods/railcraft/api/carts/FluidTransferHandler`
- `mods/railcraft/api/carts/ItemTransferHandler`

### menus_screens
- `mods/railcraft/client/gui/screen/ActionSignalBoxScreen`
- `mods/railcraft/client/gui/screen/AnalogSignalControllerBoxScreen`
- `mods/railcraft/client/gui/screen/EmbarkingTrackScreen`
- `mods/railcraft/client/gui/screen/GoldenTicketScreen`
- `mods/railcraft/client/gui/screen/IngameWindowScreen`
- `mods/railcraft/client/gui/screen/LauncherTrackScreen`
- `mods/railcraft/client/gui/screen/RoutingTableBookScreen`
- `mods/railcraft/client/gui/screen/SignalCapacitorBoxScreen`
- `mods/railcraft/client/gui/screen/SignalControllerBoxScreen`
- `mods/railcraft/client/gui/screen/SwitchTrackMotorScreen`
- `mods/railcraft/client/gui/screen/TrainDetectorScreen`
- `mods/railcraft/client/gui/screen/package-info`
- `mods/railcraft/client/gui/screen/inventory/BlastFurnaceScreen`
- `mods/railcraft/client/gui/screen/inventory/CargoMinecartScreen`
- `mods/railcraft/client/gui/screen/inventory/CartDispenserScreen`
- `mods/railcraft/client/gui/screen/inventory/CokeOvenScreen`
- `mods/railcraft/client/gui/screen/inventory/CreativeLocomotiveScreen`
- `mods/railcraft/client/gui/screen/inventory/CrusherScreen`
- `mods/railcraft/client/gui/screen/inventory/DumpingTrackScreen`
- `mods/railcraft/client/gui/screen/inventory/ElectricLocomotiveScreen`
- `mods/railcraft/client/gui/screen/inventory/EnergyMinecartScreen`
- `mods/railcraft/client/gui/screen/inventory/FeedStationScreen`
- `mods/railcraft/client/gui/screen/inventory/FluidFueledSteamBoilerScreen`
- `mods/railcraft/client/gui/screen/inventory/FluidManipulatorScreen`
- `mods/railcraft/client/gui/screen/inventory/ItemManipulatorScreen`

### block_entities
- `mods/railcraft/client/renderer/blockentity/AbstractSignalBoxRenderer`
- `mods/railcraft/client/renderer/blockentity/AbstractSignalRenderer`
- `mods/railcraft/client/renderer/blockentity/AnalogSignalControllerBoxRenderer`
- `mods/railcraft/client/renderer/blockentity/DualSignalRenderer`
- `mods/railcraft/client/renderer/blockentity/FluidLoaderRenderer`
- `mods/railcraft/client/renderer/blockentity/FluidManipulatorRenderer`
- `mods/railcraft/client/renderer/blockentity/RailcraftBlockEntityRenderers`
- `mods/railcraft/client/renderer/blockentity/RitualBlockRenderer`
- `mods/railcraft/client/renderer/blockentity/SignalAuraRenderUtil`
- `mods/railcraft/client/renderer/blockentity/SignalBlockRelayBoxRenderer`
- `mods/railcraft/client/renderer/blockentity/SignalCapacitorBoxRenderer`
- `mods/railcraft/client/renderer/blockentity/SignalControllerBoxRenderer`
- `mods/railcraft/client/renderer/blockentity/SignalInterlockBoxRenderer`
- `mods/railcraft/client/renderer/blockentity/SignalReceiverBoxRenderer`
- `mods/railcraft/client/renderer/blockentity/SignalRenderer`
- `mods/railcraft/client/renderer/blockentity/SignalSequencerBoxRenderer`
- `mods/railcraft/client/renderer/blockentity/SteamTurbineRenderer`
- `mods/railcraft/client/renderer/blockentity/TankRenderer`
- `mods/railcraft/client/renderer/blockentity/TokenSignalBoxRenderer`
- `mods/railcraft/client/renderer/blockentity/VoidChestRenderer`
- `mods/railcraft/client/renderer/blockentity/package-info`
- `mods/railcraft/util/AdjacentBlockEntityCache`
- `mods/railcraft/util/routing/RouterBlockEntity`
- `mods/railcraft/world/level/block/entity/BlastFurnaceBlockEntity`
- `mods/railcraft/world/level/block/entity/ChimneyBlockEntity`

### entities
- `mods/railcraft/client/renderer/entity/RailcraftEntityRenderers`
- `mods/railcraft/client/renderer/entity/package-info`
- `mods/railcraft/client/renderer/entity/cart/BedMinecartRenderer`
- `mods/railcraft/client/renderer/entity/cart/CargoMinecartRenderer`
- `mods/railcraft/client/renderer/entity/cart/ContentsMinecartRenderer`
- `mods/railcraft/client/renderer/entity/cart/CustomMinecartRenderer`
- `mods/railcraft/client/renderer/entity/cart/DefaultLocomotiveRenderer`
- `mods/railcraft/client/renderer/entity/cart/ElectricLocomotiveRenderer`
- `mods/railcraft/client/renderer/entity/cart/EnergyMinecartRenderer`
- `mods/railcraft/client/renderer/entity/cart/LocomotiveRenderer`
- `mods/railcraft/client/renderer/entity/cart/MaintenanceMinecartRenderer`
- `mods/railcraft/client/renderer/entity/cart/StandardMinecartRenderer`
- `mods/railcraft/client/renderer/entity/cart/SteamLocomotiveRenderer`
- `mods/railcraft/client/renderer/entity/cart/TankMinecartRenderer`
- `mods/railcraft/client/renderer/entity/cart/TrackLayerMinecartRenderer`
- `mods/railcraft/client/renderer/entity/cart/TrackRelayerMinecartRenderer`
- `mods/railcraft/client/renderer/entity/cart/TrackRemoverMinecartRenderer`
- `mods/railcraft/client/renderer/entity/cart/TrackUndercutterMinecartRenderer`
- `mods/railcraft/client/renderer/entity/cart/TunnelBoreRenderer`
- `mods/railcraft/client/renderer/entity/cart/VoidChestMinecartRenderer`
- `mods/railcraft/client/renderer/entity/cart/WorldSpikeMinecartRenderer`
- `mods/railcraft/client/renderer/entity/cart/package-info`
- `mods/railcraft/world/entity/FirestoneItemEntity`
- `mods/railcraft/world/entity/RailcraftEntityTypes`
- `mods/railcraft/world/entity/package-info`

### items
- `mods/railcraft/client/renderer/item/VoidChestItemRenderer`
- `mods/railcraft/client/renderer/item/package-info`
- `mods/railcraft/world/item/CartItem`
- `mods/railcraft/world/item/ChargeMeterItem`
- `mods/railcraft/world/item/CrackedFirestoneItem`
- `mods/railcraft/world/item/CrowbarHandler`
- `mods/railcraft/world/item/CrowbarItem`
- `mods/railcraft/world/item/FirestoneItem`
- `mods/railcraft/world/item/FirestoneOreBlockItem`
- `mods/railcraft/world/item/FueledFireboxBlockItem`
- `mods/railcraft/world/item/GogglesItem`
- `mods/railcraft/world/item/GoldenTicketItem`
- `mods/railcraft/world/item/LocomotiveItem`
- `mods/railcraft/world/item/Magnifiable`
- `mods/railcraft/world/item/OverallsItem`
- `mods/railcraft/world/item/PairingToolItem`
- `mods/railcraft/world/item/PressureBoilerTankBlockItem`
- `mods/railcraft/world/item/RailcraftArmorMaterials`
- `mods/railcraft/world/item/RailcraftCreativeModeTabs`
- `mods/railcraft/world/item/RailcraftItemTier`
- `mods/railcraft/world/item/RailcraftItems`
- `mods/railcraft/world/item/RefinedFirestoneItem`
- `mods/railcraft/world/item/RoutingTableBookItem`
- `mods/railcraft/world/item/SeasonsCrowbarItem`
- `mods/railcraft/world/item/SignalBlockSurveyorItem`

### recipes
- `mods/railcraft/integrations/jei/recipe/FluidBoilerJEIRecipe`
- `mods/railcraft/integrations/jei/recipe/SolidBoilerJEIRecipe`
- `mods/railcraft/integrations/jei/recipe/package-info`

### network
- `mods/railcraft/network/PacketHandler`
- `mods/railcraft/network/RailcraftDataSerializers`
- `mods/railcraft/network/package-info`
- `mods/railcraft/network/to_client/LinkedCartsMessage`
- `mods/railcraft/network/to_client/OpenLogBookScreen`
- `mods/railcraft/network/to_client/SyncWidgetMessage`
- `mods/railcraft/network/to_client/package-info`
- `mods/railcraft/network/to_server/EditRoutingTableBookMessage`
- `mods/railcraft/network/to_server/EditTicketMessage`
- `mods/railcraft/network/to_server/SetActionSignalBoxMessage`
- `mods/railcraft/network/to_server/SetAnalogSignalControllerBoxMessage`
- `mods/railcraft/network/to_server/SetEmbarkingTrackMessage`
- `mods/railcraft/network/to_server/SetFilterSlotMessage`
- `mods/railcraft/network/to_server/SetFluidManipulatorMessage`
- `mods/railcraft/network/to_server/SetItemDetectorMessage`
- `mods/railcraft/network/to_server/SetItemManipulatorMessage`
- `mods/railcraft/network/to_server/SetLauncherTrackMessage`
- `mods/railcraft/network/to_server/SetLocomotiveByKeyMessage`
- `mods/railcraft/network/to_server/SetLocomotiveMessage`
- `mods/railcraft/network/to_server/SetMaintenanceMinecartMessage`
- `mods/railcraft/network/to_server/SetRoutingDetectorMessage`
- `mods/railcraft/network/to_server/SetRoutingTrackMessage`
- `mods/railcraft/network/to_server/SetSignalCapacitorBoxMessage`
- `mods/railcraft/network/to_server/SetSignalControllerBoxMessage`
- `mods/railcraft/network/to_server/SetSwitchTrackMotorMessage`

### blocks
- `mods/railcraft/world/level/block/AbstractStrengthenedGlassBlock`
- `mods/railcraft/world/level/block/BlastFurnaceBricksBlock`
- `mods/railcraft/world/level/block/ChimneyBlock`
- `mods/railcraft/world/level/block/CoalCokeBlock`
- `mods/railcraft/world/level/block/CokeOvenBricksBlock`
- `mods/railcraft/world/level/block/CreosoteLiquidBlock`
- `mods/railcraft/world/level/block/CrushedObsidian`
- `mods/railcraft/world/level/block/CrusherMultiblockBlock`
- `mods/railcraft/world/level/block/DecorativeBlock`
- `mods/railcraft/world/level/block/FeedStationBlock`
- `mods/railcraft/world/level/block/FirestoneBlock`
- `mods/railcraft/world/level/block/ForceTrackEmitterBlock`
- `mods/railcraft/world/level/block/FurnaceMultiblockBlock`
- `mods/railcraft/world/level/block/LogBookBlock`
- `mods/railcraft/world/level/block/ManualRollingMachineBlock`
- `mods/railcraft/world/level/block/MultiblockBlock`
- `mods/railcraft/world/level/block/PoweredRollingMachineBlock`
- `mods/railcraft/world/level/block/RailcraftBlocks`
- `mods/railcraft/world/level/block/RitualBlock`
- `mods/railcraft/world/level/block/SteamOvenBlock`
- `mods/railcraft/world/level/block/SteamTurbineBlock`
- `mods/railcraft/world/level/block/StrengthenedGlassBlock`
- `mods/railcraft/world/level/block/VoidChestBlock`
- `mods/railcraft/world/level/block/WaterTankSiding`
- `mods/railcraft/world/level/block/package-info`

