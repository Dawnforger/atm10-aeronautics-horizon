# Dossier: Entangled (`entangled`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/entangled-1.3.21-neoforge-mc1.21.jar`
- **SHA-512:** `23c003f4c96435b3faf8a7ec705b6afae768a613d34b09844e5a4944c6c80fe82e7bc56f85f07b0fcf7c6c24844b7327ffba21f82f70c7f32d6d61406798707f`
- **Size:** 130,872 bytes
- **Loader:** neoforge | **Version:** 1.3.21
- **License:** All rights reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** SuperMartijn642
- **URL:** https://www.curseforge.com/minecraft/mc-mods/entangled
- **Dependencies:** supermartijn642configlib, supermartijn642corelib
- **Totals:** 28 classes, 1 blockstates, 2 item models, 24 en_us lang keys

## Description

Entangled allows you to 'entangle' two blocks together!

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/entangled/`**: `recipe`: 3, `tags`: 3, `advancement`: 2, `loot_table`: 1
- **`data/minecraft/`**: `tags`: 1

## Asset Inventory (`assets/`)

- **`assets/entangled/`**: `lang`: 12, `models`: 5, `textures`: 3, `blockstates`: 1
- **`assets/minecraft/`**: `atlases`: 1

## Recipe Types

- `minecraft:crafting_shaped`: 2
- `minecraft:crafting_shapeless`: 1

## Top Java Packages

- `com.supermartijn642.entangled` (13 classes)
- `com.supermartijn642.entangled.generators` (7 classes)
- `com.supermartijn642.entangled.integration` (3 classes)
- `com.supermartijn642.entangled.mixin.neoforge` (3 classes)
- `com.supermartijn642.entangled.extensions` (2 classes)

## Key Java Classes (Sample)

### block_entities
- `com/supermartijn642/entangled/EntangledBlockEntity`
- `com/supermartijn642/entangled/EntangledBlockEntityRenderer`

### events
- `com/supermartijn642/entangled/extensions/RegisterCapabilitiesEventExtension`
- `com/supermartijn642/entangled/mixin/neoforge/BlockCapabilityMixin`
- `com/supermartijn642/entangled/mixin/neoforge/CapabilityHooksMixin`
- `com/supermartijn642/entangled/mixin/neoforge/RegisterCapabilitiesEventMixin`

### config
- `com/supermartijn642/entangled/EntangledConfig`

