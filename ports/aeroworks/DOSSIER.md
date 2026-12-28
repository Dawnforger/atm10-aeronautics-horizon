# Dossier: Create: Aeroworks (`aeroworks`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/aeroworks-1.5.0.jar`
- **SHA-512:** `5f42a42ffe2a5b910317939f2602b5ab1605cfe5685fa499852060dea757a45ab9e346a3821e8c0e5801844112e4645d891158b3871d7e34e4facd66ad686b3a`
- **Size:** 790,152 bytes
- **Loader:** neoforge | **Version:** 1.5.0
- **License:** MIT (code), All Rights Reserved (assets) → **Policy:** `ARR_USE_JAR`
- **Authors:** mred231
- **URL:** -
- **Dependencies:** create, drivebysable, drivebywire, sable, simulated
- **Totals:** 241 classes, 8 blockstates, 42 item models, 293 en_us lang keys

## Description

A collection of various addons for Create Aeronautics.

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/aeroworks/`**: `recipe`: 52, `loot_table`: 8, `physics_block_properties`: 2, `tags`: 1
- **`data/create/`**: `tags`: 1
- **`data/minecraft/`**: `tags`: 2

## Asset Inventory (`assets/`)

- **`assets/aeroworks/`**: `models`: 131, `textures`: 72, `blockstates`: 8, `ponder`: 6, `lang`: 4, `shaders`: 3

## Recipe Types

- `aeroworks:transform_module`: 34
- `minecraft:crafting_shaped`: 13
- `minecraft:crafting_shapeless`: 3
- `create:mechanical_crafting`: 1
- `aeroworks:reset_module`: 1

## Top Java Packages

- `com.mred231.aeroworks.content.controls.module` (62 classes)
- `com.mred231.aeroworks.content.controls.console` (42 classes)
- `com.mred231.aeroworks.content.servo` (21 classes)
- `com.mred231.aeroworks` (18 classes)
- `com.mred231.aeroworks.foundation.input` (14 classes)
- `com.mred231.aeroworks.content.controls.socket` (13 classes)
- `com.mred231.aeroworks.content.controls.channel` (10 classes)
- `com.mred231.aeroworks.content.gyroscope` (10 classes)
- `com.mred231.aeroworks.foundation.ponder` (6 classes)
- `com.mred231.aeroworks.compat.drivebywire` (6 classes)
- `com.mred231.aeroworks.compat.drivebysable` (6 classes)
- `com.mred231.aeroworks.foundation.mixin.compat.drivebysable` (4 classes)
- `com.mred231.aeroworks.compat.simulated` (4 classes)
- `com.mred231.aeroworks.foundation.mixin.client` (3 classes)
- `com.mred231.aeroworks.foundation.gui.widget` (3 classes)
- `com.mred231.aeroworks.content.controls` (3 classes)
- `com.mred231.aeroworks.content.joystick` (3 classes)
- `com.mred231.aeroworks.compat.jei` (3 classes)
- `com.mred231.aeroworks.foundation.data` (2 classes)
- `com.mred231.aeroworks.foundation.mixin.compat.drivebywire` (2 classes)

## Key Java Classes (Sample)

### events
- `com/mred231/aeroworks/foundation/mixin/client/MouseHandlerMixin`
- `com/mred231/aeroworks/foundation/mixin/client/GameRendererMixin`
- `com/mred231/aeroworks/foundation/mixin/client/KeyboardHandlerMixin`
- `com/mred231/aeroworks/foundation/mixin/compat/drivebywire/ConsoleBlockEntityWireMixin`
- `com/mred231/aeroworks/foundation/mixin/compat/drivebywire/ClientWireNetworkHandlerMixin`
- `com/mred231/aeroworks/foundation/mixin/compat/drivebysable/ClientCableNetworkHandlerMixin`
- `com/mred231/aeroworks/foundation/mixin/compat/drivebysable/ConsoleBlockCableEndpointMixin`
- `com/mred231/aeroworks/foundation/mixin/compat/drivebysable/ConsoleBlockEntityCableMixin`
- `com/mred231/aeroworks/foundation/mixin/compat/drivebysable/ClientCableChannelLabelMixin`
- `com/mred231/aeroworks/foundation/mixin/compat/simulated/LinkedTypewriterInteractionHandlerMixin`
- `com/mred231/aeroworks/foundation/mixin/compat/simulated/LinkedTypewriterBlockEntityMixin`
- `com/mred231/aeroworks/compat/drivebywire/DriveByWireMixinPlugin`
- `com/mred231/aeroworks/compat/drivebysable/DriveBySableMixinPlugin`
- `com/mred231/aeroworks/compat/simulated/SimulatedMixinPlugin`
- `com/mred231/aeroworks/compat/jei/ModuleGhostIngredientHandler`
- `com/mred231/aeroworks/compat/GatedMixinPlugin`

### block_entities
- `com/mred231/aeroworks/foundation/mixin/compat/drivebywire/ConsoleBlockEntityWireMixin`
- `com/mred231/aeroworks/foundation/mixin/compat/drivebysable/ConsoleBlockEntityCableMixin`
- `com/mred231/aeroworks/foundation/mixin/compat/simulated/LinkedTypewriterBlockEntityMixin`
- `com/mred231/aeroworks/content/controls/console/ConsoleBlockEntity`
- `com/mred231/aeroworks/content/servo/StepperServoBlockEntity`
- `com/mred231/aeroworks/content/servo/MechanicalServoBlockEntity`
- `com/mred231/aeroworks/content/servo/AbstractServoBlockEntity`
- `com/mred231/aeroworks/content/joystick/JoystickBlockEntity`
- `com/mred231/aeroworks/content/gyroscope/GyroscopeBlockEntity`
- `com/mred231/aeroworks/AeroworksBlockEntityTypes`

### menus_screens
- `com/mred231/aeroworks/foundation/gui/widget/ToggleButton`
- `com/mred231/aeroworks/foundation/gui/widget/HoverTintIconButton`
- `com/mred231/aeroworks/foundation/gui/widget/WrappingScrollInput`
- `com/mred231/aeroworks/foundation/gui/AeroworksGuiTextures`
- `com/mred231/aeroworks/foundation/gui/AeroworksIcons`

### config
- `com/mred231/aeroworks/content/controls/module/C2SModuleItemConfig`
- `com/mred231/aeroworks/content/controls/module/ModuleConfigScreen`
- `com/mred231/aeroworks/content/controls/module/ModuleConfig`
- `com/mred231/aeroworks/content/servo/C2SServoUpdateConfig`
- `com/mred231/aeroworks/Config`

### blocks
- `com/mred231/aeroworks/AeroworksBlocks`

### network
- `com/mred231/aeroworks/AeroworksPackets`

