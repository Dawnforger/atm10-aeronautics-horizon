# Dossier: AE2:Crafting Tree (`ae2ct`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/ae2ct-1.21.1-1.1.1.jar`
- **SHA-512:** `e3972c2eadbb643c2be9ad0d4bf409f32c8aa60774084ac7c27593af41be555fc4fceaa7004a6198a14caa8dd878cd7a94a7374408520e3aeaa26231b3470bf6`
- **Size:** 437,906 bytes
- **Loader:** neoforge | **Version:** 1.21.1-1.1.1
- **License:** All Rights Reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** Neuvillette
- **URL:** -
- **Dependencies:** ae2
- **Totals:** 21 classes, 0 blockstates, 0 item models, 19 en_us lang keys

## Description

AE2:Crafting Tree

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Asset Inventory (`assets/`)

- **`assets/ae2/`**: `screens`: 5
- **`assets/ae2ct/`**: `lang`: 3, `icon.png`: 1

## Top Java Packages

- `com.neuvillette.ae2ct.api` (10 classes)
- `com.neuvillette.ae2ct.gui` (4 classes)
- `com.neuvillette.ae2ct` (2 classes)
- `com.neuvillette.ae2ct.mixin` (2 classes)
- `com.neuvillette.ae2ct.api.xei` (1 classes)
- `com.neuvillette.ae2ct.api.xei.emi` (1 classes)
- `com.neuvillette.ae2ct.api.xei.jei` (1 classes)

## Key Java Classes (Sample)

### config
- `com/neuvillette/ae2ct/Config`

### menus_screens
- `com/neuvillette/ae2ct/gui/ChangeButton`
- `com/neuvillette/ae2ct/gui/CraftingTreeScreen`
- `com/neuvillette/ae2ct/gui/CraftingTreeWidget`
- `com/neuvillette/ae2ct/gui/SettingScreen`

### events
- `com/neuvillette/ae2ct/mixin/Ae2CraftConfirmScreen`
- `com/neuvillette/ae2ct/mixin/AE2CraftingPlanSummary`

