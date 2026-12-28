# Dossier: Ars Elemancy (`ars_elemancy`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/ars_elemancy-1.21.1-1.18.3.jar`
- **SHA-512:** `e2c545433d6f2ec1473ed6873f8ca352c1fa4824bd3e27f1100a82a2bc495f361faacf181a1624ba9e9ee463b19afece5f46fc958dd088808418a86be0e4f146`
- **Size:** 792,016 bytes
- **Loader:** neoforge | **Version:** ${file.jarVersion}
- **License:** GNU Lesser General Public License v3.0 → **Policy:** `ARR_USE_JAR`
- **Authors:** Lyrellion
- **URL:** https://www.curseforge.com/minecraft/mc-mods/ars-elemancy
- **Dependencies:** ars_elemental, ars_nouveau
- **Totals:** 67 classes, 0 blockstates, 107 item models, 195 en_us lang keys

## Description

This Ars Nouveau add-on expands on Ars Elemental, adding new dual- and quad- elemental gear.

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/ars_elemancy/`**: `recipe`: 250
- **`data/curios/`**: `tags`: 2
- **`data/minecraft/`**: `tags`: 11

## Asset Inventory (`assets/`)

- **`assets/ars_elemancy/`**: `textures`: 142, `models`: 107, `geo`: 16, `lang`: 15, `animations`: 1
- **`assets/ars_nouveau/`**: `patchouli_books`: 1

## Recipe Types

- `sauce:armor_upgrade`: 215
- `ars_nouveau:enchanting_apparatus`: 27
- `ars_nouveau:imbuement`: 7
- `ars_elemancy:armor_upgrade`: 1

## Top Java Packages

- `lyrellion.ars_elemancy.datagen` (22 classes)
- `lyrellion.ars_elemancy.common.items.armor` (12 classes)
- `lyrellion.ars_elemancy.common.items` (8 classes)
- `lyrellion.ars_elemancy` (5 classes)
- `lyrellion.ars_elemancy.api` (3 classes)
- `lyrellion.ars_elemancy.api.item` (3 classes)
- `lyrellion.ars_elemancy.util` (3 classes)
- `lyrellion.ars_elemancy.client.armor` (2 classes)
- `lyrellion.ars_elemancy.client` (2 classes)
- `lyrellion.ars_elemancy.network` (2 classes)
- `lyrellion.ars_elemancy.registry` (2 classes)
- `lyrellion.ars_elemancy.common.items.bangles` (1 classes)
- `lyrellion.ars_elemancy.common.items.foci` (1 classes)
- `lyrellion.ars_elemancy.mixin` (1 classes)

## Key Java Classes (Sample)

### items
- `lyrellion/ars_elemancy/api/item/IElemancyArmor`
- `lyrellion/ars_elemancy/api/item/ISchoolProvider`
- `lyrellion/ars_elemancy/api/item/SpellPrismLens`
- `lyrellion/ars_elemancy/registry/ModItems`

### events
- `lyrellion/ars_elemancy/ConfigHandler`
- `lyrellion/ars_elemancy/mixin/SchoolFocusMixin`

### config
- `lyrellion/ars_elemancy/ConfigHandler`

### network
- `lyrellion/ars_elemancy/network/NetworkManager`

## Nested JarJar Modules

- `META-INF/jarjar/sauce-1.21.1-0.0.29.73.jar` — `sauce` (98 classes, license: GNU Lesser General Public License v3.0)

