# Dossier: Living Things (`livingthings`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/livingthings-neoforge-1.21.1-2.3.2.jar`
- **SHA-512:** `05e713f49430488a347a61380da279431dbcc1133754023e071f059e1daf3e53bc9d77dbc274c2257a94d150184316567b0b56752bb32e426728c0ec90f220ff`
- **Size:** 966,572 bytes
- **Loader:** neoforge | **Version:** 1.21.1-2.3.2
- **License:** CC BY-NC-ND 4.0 → **Policy:** `ARR_USE_JAR`
- **Authors:** Buecher_wurm
- **URL:** https://github.com/tristankechlo/LivingThings
- **Dependencies:** none
- **Totals:** 166 classes, 1 blockstates, 38 item models, 106 en_us lang keys

## Description

adds various new mobs to Minecraft

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/c/`**: `tags`: 9
- **`data/livingthings/`**: `tags`: 36, `loot_table`: 22, `advancement`: 18, `recipe`: 18, `patchouli_books`: 1, `neoforge`: 1
- **`data/minecraft/`**: `tags`: 9

## Asset Inventory (`assets/`)

- **`assets/livingthings/`**: `textures`: 62, `models`: 43, `patchouli_books`: 41, `sounds`: 28, `lang`: 3, `blockstates`: 1, `sounds.json`: 1

## Recipe Types

- `minecraft:campfire_cooking`: 5
- `minecraft:smoking`: 5
- `minecraft:smelting`: 5
- `minecraft:crafting_shapeless`: 2
- `minecraft:crafting_shaped`: 1

## Top Java Packages

- `com.tristankechlo.livingthings.entity` (30 classes)
- `com.tristankechlo.livingthings.client.model.entity` (23 classes)
- `com.tristankechlo.livingthings.config.entity` (20 classes)
- `com.tristankechlo.livingthings.client.renderer` (13 classes)
- `com.tristankechlo.livingthings.platform` (9 classes)
- `com.tristankechlo.livingthings.entity.ai` (8 classes)
- `com.tristankechlo.livingthings.util` (8 classes)
- `com.tristankechlo.livingthings.entity.misc` (7 classes)
- `com.tristankechlo.livingthings.init` (7 classes)
- `com.tristankechlo.livingthings.config.values` (6 classes)
- `com.tristankechlo.livingthings.client.renderer.layer` (5 classes)
- `com.tristankechlo.livingthings.client` (4 classes)
- `com.tristankechlo.livingthings.config.util` (4 classes)
- `com.tristankechlo.livingthings` (3 classes)
- `com.tristankechlo.livingthings.entity.projectile` (2 classes)
- `com.tristankechlo.livingthings.mixin.client` (2 classes)
- `com.tristankechlo.livingthings.mixin.entity` (2 classes)
- `com.tristankechlo.livingthings.mixin.worldgen` (2 classes)
- `com.tristankechlo.livingthings.mixin` (2 classes)
- `com.tristankechlo.livingthings.config` (2 classes)

## Key Java Classes (Sample)

### entities
- `com/tristankechlo/livingthings/client/model/entity/RaccoonModel`
- `com/tristankechlo/livingthings/client/model/entity/OstrichModel`
- `com/tristankechlo/livingthings/client/model/entity/KoalaModel`
- `com/tristankechlo/livingthings/client/model/entity/SharkModel`
- `com/tristankechlo/livingthings/client/model/entity/OwlModel`
- `com/tristankechlo/livingthings/client/model/entity/BabyEnderDragonModel`
- `com/tristankechlo/livingthings/client/model/entity/SeahorseModel`
- `com/tristankechlo/livingthings/client/model/entity/MonkeySittingModel`
- `com/tristankechlo/livingthings/client/model/entity/GiraffeModel`
- `com/tristankechlo/livingthings/client/model/entity/PenguinModel`
- `com/tristankechlo/livingthings/client/model/entity/ShroomieModel`
- `com/tristankechlo/livingthings/client/model/entity/AncientBlazeModel`
- `com/tristankechlo/livingthings/client/model/entity/PeacockModel`
- `com/tristankechlo/livingthings/client/model/entity/NetherKnightModel`
- `com/tristankechlo/livingthings/client/model/entity/MantarayModel`
- `com/tristankechlo/livingthings/client/model/entity/FlamingoModel`
- `com/tristankechlo/livingthings/client/model/entity/ElephantModel`
- `com/tristankechlo/livingthings/client/model/entity/BabyEnderDragonSittingModel`
- `com/tristankechlo/livingthings/client/model/entity/MonkeyModel`
- `com/tristankechlo/livingthings/client/model/entity/SnailModel`
- `com/tristankechlo/livingthings/client/model/entity/LionModel`
- `com/tristankechlo/livingthings/client/model/entity/CrabModel`
- `com/tristankechlo/livingthings/entity/SharkEntity`
- `com/tristankechlo/livingthings/entity/BabyEnderDragonEntity`
- `com/tristankechlo/livingthings/entity/KoalaEntity`

### events
- `com/tristankechlo/livingthings/events/BlockEvents`
- `com/tristankechlo/livingthings/mixin/client/LivingEntityRendererAccessor`
- `com/tristankechlo/livingthings/mixin/client/PlayerRendererMixin`
- `com/tristankechlo/livingthings/mixin/entity/PolarbearMixin`
- `com/tristankechlo/livingthings/mixin/entity/MobAccessor`
- `com/tristankechlo/livingthings/mixin/worldgen/StructureMixin`
- `com/tristankechlo/livingthings/mixin/worldgen/NetherFortressStructureAccessor`
- `com/tristankechlo/livingthings/mixin/PlayerMixin`
- `com/tristankechlo/livingthings/mixin/SpawnPlacementsInvoker`

### blocks
- `com/tristankechlo/livingthings/entity/ai/PeacockDestroyCropBlocks`
- `com/tristankechlo/livingthings/init/ModBlocks`
- `com/tristankechlo/livingthings/block/OstrichNestBlock`

### items
- `com/tristankechlo/livingthings/init/ModItems`
- `com/tristankechlo/livingthings/item/OstrichEggItem`
- `com/tristankechlo/livingthings/item/LexiconItem`

### config
- `com/tristankechlo/livingthings/config/ConfigManager`
- `com/tristankechlo/livingthings/config/entity/OwlConfig`
- `com/tristankechlo/livingthings/config/entity/BabyEnderDragonConfig`
- `com/tristankechlo/livingthings/config/entity/RaccoonConfig`
- `com/tristankechlo/livingthings/config/entity/ShroomieConfig`
- `com/tristankechlo/livingthings/config/entity/GiraffeConfig`
- `com/tristankechlo/livingthings/config/entity/LionConfig`
- `com/tristankechlo/livingthings/config/entity/CrabConfig`
- `com/tristankechlo/livingthings/config/entity/AncientBlazeConfig`
- `com/tristankechlo/livingthings/config/entity/PeacockConfig`
- `com/tristankechlo/livingthings/config/entity/MonkeyConfig`
- `com/tristankechlo/livingthings/config/entity/ElephantConfig`
- `com/tristankechlo/livingthings/config/entity/SnailConfig`
- `com/tristankechlo/livingthings/config/entity/FlamingoConfig`
- `com/tristankechlo/livingthings/config/entity/PenguinConfig`
- `com/tristankechlo/livingthings/config/entity/SharkConfig`
- `com/tristankechlo/livingthings/config/entity/KoalaConfig`
- `com/tristankechlo/livingthings/config/entity/SeahorseConfig`
- `com/tristankechlo/livingthings/config/entity/OstrichConfig`
- `com/tristankechlo/livingthings/config/entity/NetherKnightConfig`
- `com/tristankechlo/livingthings/config/entity/MantarayConfig`
- `com/tristankechlo/livingthings/config/GeneralConfig`
- `com/tristankechlo/livingthings/config/util/EntityConfig`
- `com/tristankechlo/livingthings/config/util/IConfig`
- `com/tristankechlo/livingthings/config/util/SpawnData`

### commands
- `com/tristankechlo/livingthings/commands/LivingThingsCommand`

