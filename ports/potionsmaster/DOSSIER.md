# Dossier: PotionsMaster (`potionsmaster`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/potionsmaster-21.1.113-1.0.1.jar`
- **SHA-512:** `2e48b0f803da444f23f6b152637f0c62fd6cd1ce4fbe37d6cace7ae59830119bd8bd8967ee4b4b77bf16af3a63822ad9a46082448f2453ed1e9cb6450559ed10`
- **Size:** 216,980 bytes
- **Loader:** neoforge | **Version:** 1.0.1
- **License:** All Rights Reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** thevortex, whatthedrunk
- **URL:** -
- **Dependencies:** none
- **Totals:** 75 classes, 1 blockstates, 74 item models, 15 en_us lang keys

## Description

Potions Master

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/potionsmaster/`**: `recipe`: 3

## Asset Inventory (`assets/`)

- **`assets/minecraft/`**: `atlases`: 1
- **`assets/potionsmaster/`**: `models`: 75, `textures`: 75, `lang`: 4, `blockstates`: 1

## Recipe Types

- `minecraft:crafting_shaped`: 2
- `minecraft:crafting_shapeless`: 1

## Top Java Packages

- `com.thevortex.potionsmaster.items.powders.calcinated` (25 classes)
- `com.thevortex.potionsmaster.render.util` (9 classes)
- `com.thevortex.potionsmaster.render.util.xray` (9 classes)
- `com.thevortex.potionsmaster.events` (4 classes)
- `com.thevortex.potionsmaster.items` (4 classes)
- `com.thevortex.potionsmaster.init` (3 classes)
- `com.thevortex.potionsmaster.items.powders.base` (3 classes)
- `com.thevortex.potionsmaster.network` (3 classes)
- `com.thevortex.potionsmaster` (3 classes)
- `com.thevortex.potionsmaster.proxy` (3 classes)
- `com.thevortex.potionsmaster.client` (2 classes)
- `com.thevortex.potionsmaster.reference` (2 classes)
- `com.thevortex.potionsmaster.blocks` (1 classes)
- `com.thevortex.potionsmaster.capabilities` (1 classes)
- `com.thevortex.potionsmaster.datapack` (1 classes)
- `com.thevortex.potionsmaster.items.potions.effect.oresight` (1 classes)
- `com.thevortex.potionsmaster.util` (1 classes)

## Key Java Classes (Sample)

### events
- `com/thevortex/potionsmaster/events/ClientEvents`
- `com/thevortex/potionsmaster/events/PotionExpiry`
- `com/thevortex/potionsmaster/events/ServerEvents`
- `com/thevortex/potionsmaster/network/PacketHandler`
- `com/thevortex/potionsmaster/render/util/xray/Events`

### network
- `com/thevortex/potionsmaster/network/PacketHandler`
- `com/thevortex/potionsmaster/network/PotionPacket`

