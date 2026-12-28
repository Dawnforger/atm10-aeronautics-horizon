# Dossier: reliquified_artifacts (`reliquified_artifacts`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/reliquified_artifacts-1.21.1-1.0.9.jar`
- **SHA-512:** `8797ce1a64d483f74fccc380fbaa64821d04505e930b199c1300bbb6c1acfaa40ee2268b926802f3592915320ff500dd509a00308bfd7b69dd0f8c9e8f3172fb`
- **Size:** 699,259 bytes
- **Loader:** neoforge | **Version:** 1.0.9
- **License:** All Rights Reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** Octo-Studios
- **URL:** https://www.curseforge.com/minecraft/mc-mods/reliquified_artifacts
- **Dependencies:** artifacts, curios, octolib, relics
- **Totals:** 146 classes, 0 blockstates, 1 item models, 572 en_us lang keys

## Description

Compat addon between Relics and Artifacts

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/artifacts/`**: `loot_table`: 12, `tags`: 5
- **`data/curios/`**: `tags`: 4
- **`data/reliquified_artifacts/`**: `tags`: 3, `curios`: 1, `recipe`: 1

## Asset Inventory (`assets/`)

- **`assets/relics/`**: `textures`: 54
- **`assets/reliquified_artifacts/`**: `lang`: 4, `models`: 1, `textures`: 1

## Recipe Types

- `minecraft:crafting_shaped`: 1

## Top Java Packages

- `it.hurts.shatterbyte.reliquified_artifacts.items.feet` (19 classes)
- `it.hurts.shatterbyte.reliquified_artifacts.items.charm` (18 classes)
- `it.hurts.shatterbyte.reliquified_artifacts.items.hands` (18 classes)
- `it.hurts.shatterbyte.reliquified_artifacts.items.hat` (18 classes)
- `it.hurts.shatterbyte.reliquified_artifacts.items.necklace` (18 classes)
- `it.hurts.shatterbyte.reliquified_artifacts.network.packets` (11 classes)
- `it.hurts.shatterbyte.reliquified_artifacts.items` (9 classes)
- `it.hurts.shatterbyte.reliquified_artifacts.mixin` (8 classes)
- `it.hurts.shatterbyte.reliquified_artifacts.init` (4 classes)
- `it.hurts.shatterbyte.reliquified_artifacts.items.bracelet` (4 classes)
- `it.hurts.shatterbyte.reliquified_artifacts.entities` (3 classes)
- `it.hurts.shatterbyte.reliquified_artifacts.handlers` (3 classes)
- `it.hurts.shatterbyte.reliquified_artifacts.mixin.render` (3 classes)
- `it.hurts.shatterbyte.reliquified_artifacts.items.base` (2 classes)
- `it.hurts.shatterbyte.reliquified_artifacts.mixin.config` (2 classes)
- `it.hurts.shatterbyte.reliquified_artifacts.client.handlers` (1 classes)
- `it.hurts.shatterbyte.reliquified_artifacts.mixin.accessor` (1 classes)
- `it.hurts.shatterbyte.reliquified_artifacts.mixin.compat.sophisticatedbackpacks` (1 classes)
- `it.hurts.shatterbyte.reliquified_artifacts.mixin.init` (1 classes)
- `it.hurts.shatterbyte.reliquified_artifacts.network` (1 classes)

## Key Java Classes (Sample)

### events
- `it/hurts/shatterbyte/reliquified_artifacts/client/handlers/ClientHandler`
- `it/hurts/shatterbyte/reliquified_artifacts/handlers/KnockbackHelper`
- `it/hurts/shatterbyte/reliquified_artifacts/handlers/MimicHandler`
- `it/hurts/shatterbyte/reliquified_artifacts/handlers/TooltipHandler`
- `it/hurts/shatterbyte/reliquified_artifacts/mixin/AbstractFurnaceBlockEntityMixin`
- `it/hurts/shatterbyte/reliquified_artifacts/mixin/AbstractVillagerMixin`
- `it/hurts/shatterbyte/reliquified_artifacts/mixin/accessor/CampfireBlockEntityAccessor`
- `it/hurts/shatterbyte/reliquified_artifacts/mixin/CampfireBlockEntityMixin`
- `it/hurts/shatterbyte/reliquified_artifacts/mixin/compat/sophisticatedbackpacks/CommonEventHandlerMixin`
- `it/hurts/shatterbyte/reliquified_artifacts/mixin/config/ConfigManagerMixin`
- `it/hurts/shatterbyte/reliquified_artifacts/mixin/config/ModConfigMixin`
- `it/hurts/shatterbyte/reliquified_artifacts/mixin/CreeperMixin`
- `it/hurts/shatterbyte/reliquified_artifacts/mixin/EntityMixin`
- `it/hurts/shatterbyte/reliquified_artifacts/mixin/init/ModItemsMixin`
- `it/hurts/shatterbyte/reliquified_artifacts/mixin/LivingEntityMixin`
- `it/hurts/shatterbyte/reliquified_artifacts/mixin/render/BeltModelMixin`
- `it/hurts/shatterbyte/reliquified_artifacts/mixin/render/GameRendererMixin`
- `it/hurts/shatterbyte/reliquified_artifacts/mixin/render/HumanoidModelMixin`
- `it/hurts/shatterbyte/reliquified_artifacts/mixin/RollLootTableModifierMixin`
- `it/hurts/shatterbyte/reliquified_artifacts/mixin/VillagerMixin`
- `it/hurts/shatterbyte/reliquified_artifacts/network/NetworkHandler`

### items
- `it/hurts/shatterbyte/reliquified_artifacts/init/RAItems`

### block_entities
- `it/hurts/shatterbyte/reliquified_artifacts/mixin/AbstractFurnaceBlockEntityMixin`
- `it/hurts/shatterbyte/reliquified_artifacts/mixin/accessor/CampfireBlockEntityAccessor`
- `it/hurts/shatterbyte/reliquified_artifacts/mixin/CampfireBlockEntityMixin`

### config
- `it/hurts/shatterbyte/reliquified_artifacts/mixin/config/ConfigManagerMixin`
- `it/hurts/shatterbyte/reliquified_artifacts/mixin/config/ModConfigMixin`

### network
- `it/hurts/shatterbyte/reliquified_artifacts/network/NetworkHandler`
- `it/hurts/shatterbyte/reliquified_artifacts/network/packets/BunnyJumpReleasePacket`
- `it/hurts/shatterbyte/reliquified_artifacts/network/packets/DoubleJumpPacket`
- `it/hurts/shatterbyte/reliquified_artifacts/network/packets/FlamingoSwimPacket`
- `it/hurts/shatterbyte/reliquified_artifacts/network/packets/PowerJumpPacket`
- `it/hurts/shatterbyte/reliquified_artifacts/network/packets/SteadfastSpikesPacket`
- `it/hurts/shatterbyte/reliquified_artifacts/network/packets/UmbrellaBouncePacket`

