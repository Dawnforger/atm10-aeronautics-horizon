# Dossier: Rechiseled (`rechiseled`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/rechiseled-1.2.6-neoforge-mc1.21.jar`
- **SHA-512:** `fc7556e42439e526edddafdbde108cd1326fd5742d75ae73fe9519f57af18b75cd2861053247b65fa3acd9c58e186bc540496d1e7095a3206b401d9459958e34`
- **Size:** 11,526,036 bytes
- **Loader:** neoforge | **Version:** 1.2.6
- **License:** All rights reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** SuperMartijn642
- **URL:** https://www.curseforge.com/minecraft/mc-mods/rechiseled
- **Dependencies:** fusion, supermartijn642configlib, supermartijn642corelib
- **Totals:** 120 classes, 3627 blockstates, 3628 item models, 3656 en_us lang keys

## Description

Rechiseled allows you to exchange between various decorative blocks!

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/minecraft/`**: `tags`: 7
- **`data/rechiseled/`**: `loot_table`: 3627, `tags`: 264, `chiseling_recipes`: 44, `advancement`: 1, `recipe`: 1

## Asset Inventory (`assets/`)

- **`assets/minecraft/`**: `atlases`: 1
- **`assets/rechiseled/`**: `models`: 13855, `blockstates`: 3627, `textures`: 1272, `lang`: 4

## Recipe Types

- `minecraft:crafting_shaped`: 1

## Top Java Packages

- `com.supermartijn642.rechiseled.chiseling` (11 classes)
- `com.supermartijn642.rechiseled.screen` (11 classes)
- `com.supermartijn642.rechiseled` (9 classes)
- `com.supermartijn642.rechiseled.blocks` (8 classes)
- `com.supermartijn642.rechiseled.registration` (8 classes)
- `com.supermartijn642.rechiseled.api.blocks` (7 classes)
- `com.supermartijn642.rechiseled.mixin` (7 classes)
- `com.supermartijn642.rechiseled.registration.data` (7 classes)
- `com.supermartijn642.rechiseled.screen.preview` (7 classes)
- `com.supermartijn642.rechiseled.api.chiseling.plugin` (6 classes)
- `com.supermartijn642.rechiseled.api` (5 classes)
- `com.supermartijn642.rechiseled.api.chiseling` (5 classes)
- `com.supermartijn642.rechiseled.chiseling.plugin` (5 classes)
- `com.supermartijn642.rechiseled.compat.rei` (5 classes)
- `com.supermartijn642.rechiseled.data` (5 classes)
- `com.supermartijn642.rechiseled.compat.jei` (3 classes)
- `com.supermartijn642.rechiseled.packet` (3 classes)
- `com.supermartijn642.rechiseled.api.chiseling.conversion` (2 classes)
- `com.supermartijn642.rechiseled.util` (2 classes)
- `com.supermartijn642.rechiseled.api.chiseling.data` (1 classes)

## Key Java Classes (Sample)

### blocks
- `com/supermartijn642/rechiseled/RechiseledBlocks`
- `com/supermartijn642/rechiseled/packet/PacketChiselBlocks`

### config
- `com/supermartijn642/rechiseled/RechiseledConfig`

### network
- `com/supermartijn642/rechiseled/chiseling/PacketUpdateChiselingRecipes`
- `com/supermartijn642/rechiseled/packet/PacketChiselAll`
- `com/supermartijn642/rechiseled/packet/PacketChiselBlocks`
- `com/supermartijn642/rechiseled/packet/PacketSelectEntry`

### events
- `com/supermartijn642/rechiseled/mixin/BushBlockMixin`
- `com/supermartijn642/rechiseled/mixin/MinecraftMixin`
- `com/supermartijn642/rechiseled/mixin/MinecraftServerMixin`
- `com/supermartijn642/rechiseled/mixin/MultiPlayerGameModeMixin`
- `com/supermartijn642/rechiseled/mixin/PlayerListMixin`
- `com/supermartijn642/rechiseled/mixin/ReloadableServerResourcesMixin`
- `com/supermartijn642/rechiseled/mixin/ServerMainMixin`

### menus_screens
- `com/supermartijn642/rechiseled/screen/BaseChiselingContainer`
- `com/supermartijn642/rechiseled/screen/BaseChiselingContainerScreen`
- `com/supermartijn642/rechiseled/screen/ChiselAllWidget`
- `com/supermartijn642/rechiseled/screen/ChiselContainer`
- `com/supermartijn642/rechiseled/screen/ConnectingToggleWidget`
- `com/supermartijn642/rechiseled/screen/DisplayEntry`
- `com/supermartijn642/rechiseled/screen/EntryButtonWidget`
- `com/supermartijn642/rechiseled/screen/FilterOptionsWidget`
- `com/supermartijn642/rechiseled/screen/ShapeSelectionWidget`
- `com/supermartijn642/rechiseled/screen/ToggleRotationButton`
- `com/supermartijn642/rechiseled/screen/preview/BlockCapture`
- `com/supermartijn642/rechiseled/screen/preview/BlockCaptureLevel`
- `com/supermartijn642/rechiseled/screen/preview/EntryPreviewWidget`
- `com/supermartijn642/rechiseled/screen/preview/PreviewMode`
- `com/supermartijn642/rechiseled/screen/preview/PreviewModeButtonWidget`
- `com/supermartijn642/rechiseled/screen/preview/ScreenBlockRenderer`
- `com/supermartijn642/rechiseled/screen/preview/ScreenItemRenderer`

