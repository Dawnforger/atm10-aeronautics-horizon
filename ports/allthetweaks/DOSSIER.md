# Dossier: AllTheTweaks (`allthetweaks`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/allthetweaks-1.21.1-2.12.1.jar`
- **SHA-512:** `0281a730712c191fe02078b0b2b27c9f38483b3d4c04be1c7b2210a3dbe4c1260d8a978747bdebce3035cdfb6270cce7998890ca699cf11ff36fd260d5bf0c55`
- **Size:** 4,826,461 bytes
- **Loader:** neoforge | **Version:** 2.12.1
- **License:** All Rights Reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** thevortex, whatthedrunk
- **URL:** -
- **Dependencies:** ae2, bcc
- **Totals:** 110 classes, 8 blockstates, 21 item models, 50 en_us lang keys

## Description

Tweaks for ATM Modpacks!.
Brought to you by AllTheMods!

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/allthetweaks/`**: `advancement`: 8, `loot_table`: 8, `recipe`: 8, `tags`: 2
- **`data/c/`**: `tags`: 9
- **`data/mekanism/`**: `recipe`: 1
- **`data/silentgear/`**: `tags`: 1
- **`data/villagesandpillages/`**: `tags`: 1

## Asset Inventory (`assets/`)

- **`assets/allthetweaks/`**: `textures`: 54, `models`: 29, `blockstates`: 8, `lang`: 7
- **`assets/minecraft/`**: `textures`: 1

## Recipe Types

- `minecraft:crafting_shaped`: 4
- `minecraft:crafting_shapeless`: 4
- `mekanism:crushing`: 1

## Top Java Packages

- `com.thevortex.allthetweaks.shadow.jdrpc.connection` (20 classes)
- `com.thevortex.allthetweaks.mixin` (15 classes)
- `com.thevortex.allthetweaks.config` (13 classes)
- `com.thevortex.allthetweaks.shadow.jdrpc.activity` (8 classes)
- `com.thevortex.allthetweaks.shadow.jdrpc.protocol` (6 classes)
- `com.thevortex.allthetweaks.datagen.server` (5 classes)
- `com.thevortex.allthetweaks.shadow.jdrpc.error` (5 classes)
- `com.thevortex.allthetweaks.blocks` (4 classes)
- `com.thevortex.allthetweaks.client.discord` (4 classes)
- `com.thevortex.allthetweaks.proxy` (4 classes)
- `com.thevortex.allthetweaks.shadow.jdrpc` (4 classes)
- `com.thevortex.allthetweaks.shadow.jdrpc.event` (4 classes)
- `com.thevortex.allthetweaks.shadow.jdrpc.util` (4 classes)
- `com.thevortex.allthetweaks` (3 classes)
- `com.thevortex.allthetweaks.datagen` (2 classes)
- `com.thevortex.allthetweaks.datagen.client` (2 classes)
- `com.thevortex.allthetweaks.shadow.jdrpc.command` (2 classes)
- `com.thevortex.allthetweaks.shadow.jdrpc.entity` (2 classes)
- `com.thevortex.allthetweaks.api` (1 classes)
- `com.thevortex.allthetweaks.mods` (1 classes)

## Key Java Classes (Sample)

### blocks
- `com/thevortex/allthetweaks/blocks/TweakBlocks`

### config
- `com/thevortex/allthetweaks/config/Configuration`
- `com/thevortex/allthetweaks/config/Reference`
- `com/thevortex/allthetweaks/config/cfgAoA`
- `com/thevortex/allthetweaks/config/cfgExpert`
- `com/thevortex/allthetweaks/config/cfgGrav`
- `com/thevortex/allthetweaks/config/cfgLite`
- `com/thevortex/allthetweaks/config/cfgMAGIC`
- `com/thevortex/allthetweaks/config/cfgMain`
- `com/thevortex/allthetweaks/config/cfgMon`
- `com/thevortex/allthetweaks/config/cfgSKY`
- `com/thevortex/allthetweaks/config/cfgSLOP`
- `com/thevortex/allthetweaks/shadow/jdrpc/DiscordIPCConfig`

### events
- `com/thevortex/allthetweaks/mixin/CreativeModeInventoryScreenMixin`
- `com/thevortex/allthetweaks/mixin/IdDispatchCodecMixin`
- `com/thevortex/allthetweaks/mixin/MixinBaseMachineBlock`
- `com/thevortex/allthetweaks/mixin/MixinConnector`
- `com/thevortex/allthetweaks/mixin/MixinContinuousOBBCollider`
- `com/thevortex/allthetweaks/mixin/MixinDonationPromptClient`
- `com/thevortex/allthetweaks/mixin/MixinMeteoriteStructure`
- `com/thevortex/allthetweaks/mixin/MixinServerLevelPlot`
- `com/thevortex/allthetweaks/mixin/MixinSpawnInterdictionHandler`
- `com/thevortex/allthetweaks/mixin/NameBrandsOnly`
- `com/thevortex/allthetweaks/mixin/PipezUpgradeMixin`
- `com/thevortex/allthetweaks/mixin/ShaderPackScreenMixin`
- `com/thevortex/allthetweaks/mixin/TitleWin`
- `com/thevortex/allthetweaks/mixin/TreeFeatureMixin`
- `com/thevortex/allthetweaks/mixin/YACLNuclearBombMixin`
- `com/thevortex/allthetweaks/shadow/jdrpc/event/DiscordEventListener`
- `com/thevortex/allthetweaks/shadow/jdrpc/event/EventDispatcher`
- `com/thevortex/allthetweaks/shadow/jdrpc/event/EventType`

### commands
- `com/thevortex/allthetweaks/shadow/jdrpc/command/CommandExecutor`
- `com/thevortex/allthetweaks/shadow/jdrpc/error/CommandException`

### entities
- `com/thevortex/allthetweaks/shadow/jdrpc/entity/DiscordBuild`
- `com/thevortex/allthetweaks/shadow/jdrpc/entity/User`

