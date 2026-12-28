# Dossier: Create Aquatic Ambitions (`create_aquatic_ambitions`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/create_aquatic_ambitions-1.21.1-2.0.4.jar`
- **SHA-512:** `2150402262c8aefed2e4ce2dbf193fddcac61837983ebb7fe0a78d035c33229015033a63ff568fc1cfcf3914b4c5a3b511ebd8b1a8dc6e824a7a1d1639166c12`
- **Size:** 1,074,131 bytes
- **Loader:** neoforge | **Version:** 2.0.4
- **License:** MIT → **Policy:** `PERMISSIVE_EXTRACT`
- **Authors:** Davi Oliva
- **URL:** https://github.com/davioliva16/create-aquatic-ambitions/issues
- **Dependencies:** create, jei, kubejs
- **Totals:** 81 classes, 3 blockstates, 10 item models, 39 en_us lang keys

## Description

Create Mod Addon that adds new, unique bulk processing along with fun recipes.

## License Rule

Permissive license detected. You may extract/convert `assets/` and `data/` via `tools/build_content.py` while keeping the original `LICENSE` / `NOTICE` attribution.

## Data Inventory (`data/`)

- **`data/c/`**: `tags`: 4
- **`data/create/`**: `recipe`: 1, `tags`: 1
- **`data/create_aquatic_ambitions/`**: `recipe`: 95, `loot_modifiers`: 60, `tags`: 26, `create_aquatic_ambitions`: 24, `advancement`: 12, `loot_table`: 3
- **`data/minecraft/`**: `tags`: 3
- **`data/neoforge/`**: `loot_modifiers`: 1

## Asset Inventory (`assets/`)

- **`assets/create_aquatic_ambitions/`**: `models`: 18, `textures`: 13, `lang`: 8, `ponder`: 4, `blockstates`: 3

## Recipe Types

- `create_aquatic_ambitions:channeling`: 77
- `minecraft:crafting_shaped`: 10
- `create:crushing`: 3
- `create:milling`: 1
- `create:compacting`: 1
- `minecraft:crafting_shapeless`: 1
- `create:mixing`: 1
- `minecraft:smelting`: 1
- `create:splashing`: 1

## Top Java Packages

- `net.davio.aquaticambitions.infrastructure.data.recipe` (17 classes)
- `net.davio.aquaticambitions.registry` (16 classes)
- `net.davio.aquaticambitions.content.processing.conduit` (12 classes)
- `net.davio.aquaticambitions.infrastructure.config` (5 classes)
- `net.davio.aquaticambitions.ponder.util.fakeConduitEntity` (3 classes)
- `net.davio.aquaticambitions.content.kinetics.fan.processing` (2 classes)
- `net.davio.aquaticambitions` (2 classes)
- `net.davio.aquaticambitions.events` (2 classes)
- `net.davio.aquaticambitions.infrastructure.data` (2 classes)
- `net.davio.aquaticambitions.infrastructure.loot` (2 classes)
- `net.davio.aquaticambitions.ponder` (2 classes)
- `net.davio.aquaticambitions.ponder.scenes` (2 classes)
- `net.davio.aquaticambitions.util` (2 classes)
- `net.davio.aquaticambitions.api.data.recipe` (1 classes)
- `net.davio.aquaticambitions.compat.JEI` (1 classes)
- `net.davio.aquaticambitions.compat.JEI.category.animations` (1 classes)
- `net.davio.aquaticambitions.compat.JEI.category` (1 classes)
- `net.davio.aquaticambitions.compat.KubeJS` (1 classes)
- `net.davio.aquaticambitions.compat.KubeJS.create` (1 classes)
- `net.davio.aquaticambitions.compat.KubeJS.schemas` (1 classes)

## Key Java Classes (Sample)

### recipes
- `net/davio/aquaticambitions/api/data/recipe/ChannelingRecipeGen`
- `net/davio/aquaticambitions/infrastructure/data/recipe/CAAChannelingRecipeGen`
- `net/davio/aquaticambitions/infrastructure/data/recipe/CAACompactingRecipeGen`
- `net/davio/aquaticambitions/infrastructure/data/recipe/CAACrushingRecipeGen`
- `net/davio/aquaticambitions/infrastructure/data/recipe/CAAMillingRecipeGen`
- `net/davio/aquaticambitions/infrastructure/data/recipe/CAAMixingRecipeGen`
- `net/davio/aquaticambitions/infrastructure/data/recipe/CAARecipeProvider`
- `net/davio/aquaticambitions/infrastructure/data/recipe/CAAStandardRecipeGen`
- `net/davio/aquaticambitions/infrastructure/data/recipe/CAAWashingDataGen`

### block_entities
- `net/davio/aquaticambitions/content/processing/conduit/MechanicalConduitBlockEntity`
- `net/davio/aquaticambitions/ponder/util/fakeConduitEntity/FakeActiveConduitBlockEntity`
- `net/davio/aquaticambitions/registry/CAABlockEntityTypes`

### events
- `net/davio/aquaticambitions/events/CAACommonEvents`
- `net/davio/aquaticambitions/infrastructure/data/recipe/CAAMixingRecipeGen`

### config
- `net/davio/aquaticambitions/infrastructure/config/CAAConduitCageConfig`
- `net/davio/aquaticambitions/infrastructure/config/CAAConfig`
- `net/davio/aquaticambitions/infrastructure/config/CAAServerConfig`

### blocks
- `net/davio/aquaticambitions/registry/CAABlocks`

### items
- `net/davio/aquaticambitions/registry/CAAItems`

