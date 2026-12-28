# Dossier: Better Advancements (`betteradvancements`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/BetterAdvancements-NeoForge-1.21.1-0.4.3.21.jar`
- **SHA-512:** `b3deafd146dc3ea6e879fbc92f00de5797319a1aa620fb3b39be64c19271dab2efa07f824cda7139f8c22f2524ea413949357f5469bb6de584d1386de069c6b7`
- **Size:** 98,641 bytes
- **Loader:** neoforge | **Version:** 0.4.3.21
- **License:** \ → **Policy:** `ARR_USE_JAR`
- **Authors:** way2muchnoise
- **URL:** https://www.curseforge.com/minecraft/mc-mods/better-advancements
- **Dependencies:** none
- **Totals:** 36 classes, 0 blockstates, 0 item models, 1 en_us lang keys

## Description

Improvements to the advancements screen.

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Asset Inventory (`assets/`)

- **`assets/betteradvancements/`**: `textures`: 3, `lang`: 2, `load_screens`: 1

## Top Java Packages

- `betteradvancements.common.gui` (6 classes)
- `betteradvancements.common.util` (6 classes)
- `betteradvancements.common.reference` (5 classes)
- `betteradvancements.common.platform` (4 classes)
- `betteradvancements.neoforge` (4 classes)
- `betteradvancements.common.advancements` (2 classes)
- `betteradvancements.common.api` (2 classes)
- `betteradvancements.common.api.event` (2 classes)
- `betteradvancements.neoforge.api.event` (2 classes)
- `betteradvancements.neoforge.config` (2 classes)
- `betteradvancements.neoforge.handler` (1 classes)

## Key Java Classes (Sample)

### events
- `betteradvancements/common/api/event/IAdvancementDrawConnectionsEvent`
- `betteradvancements/common/api/event/IAdvancementMovedEvent`
- `betteradvancements/common/platform/IEventHelper`
- `betteradvancements/neoforge/NeoForgeEventHelper`
- `betteradvancements/neoforge/api/event/AdvancementDrawConnectionsEvent`
- `betteradvancements/neoforge/api/event/AdvancementMovedEvent`
- `betteradvancements/neoforge/handler/GuiOpenHandler`

### menus_screens
- `betteradvancements/common/gui/BetterAdvancementTab`
- `betteradvancements/common/gui/BetterAdvancementTabType`
- `betteradvancements/common/gui/BetterAdvancementWidget`
- `betteradvancements/common/gui/BetterAdvancementsScreen`
- `betteradvancements/common/gui/BetterAdvancementsScreenButton`

### config
- `betteradvancements/neoforge/config/Config`
- `betteradvancements/neoforge/config/ConfigValues`

