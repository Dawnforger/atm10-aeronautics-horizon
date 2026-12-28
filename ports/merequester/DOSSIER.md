# Dossier: ME Requester (`merequester`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/merequester-neoforge-1.21.1-1.5.0.jar`
- **SHA-512:** `59df36d4af6248a391463847f24062cb5197837df53eb53e9ba635f1e1d1045301c901103d0d336c416dbac4d0f5afc39679e678756d85cae7b61dfcf98caace`
- **Size:** 186,826 bytes
- **Loader:** neoforge | **Version:** 1.21.1-1.5.0
- **License:** GNU Lesser General Public License v3.0 → **Policy:** `ARR_USE_JAR`
- **Authors:** Almost Reliable
- **URL:** https://github.com/AlmostReliable/merequester/issues
- **Dependencies:** ae2, ae2wtlib
- **Totals:** 75 classes, 1 blockstates, 3 item models, 27 en_us lang keys

## Description

Keep resources in your ME-System in stock.

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/ae2/`**: `tags`: 1
- **`data/merequester/`**: `recipe`: 7, `advancement`: 3, `loot_table`: 1
- **`data/minecraft/`**: `tags`: 1

## Asset Inventory (`assets/`)

- **`assets/ae2/`**: `screens`: 4
- **`assets/merequester/`**: `textures`: 12, `lang`: 11, `models`: 7, `ae2guide`: 2, `blockstates`: 1

## Recipe Types

- `ae2wtlib:combine`: 3
- `minecraft:crafting_shaped`: 2
- `minecraft:crafting_shapeless`: 1
- `ae2wtlib:upgrade`: 1

## Top Java Packages

- `com.almostreliable.merequester.requester.status` (11 classes)
- `com.almostreliable.merequester.requester` (10 classes)
- `com.almostreliable.merequester.compat.wtlib` (8 classes)
- `com.almostreliable.merequester.client.widgets` (7 classes)
- `com.almostreliable.merequester.network` (6 classes)
- `com.almostreliable.merequester.client.abstraction` (5 classes)
- `com.almostreliable.merequester` (5 classes)
- `com.almostreliable.merequester.requester.abstraction` (5 classes)
- `com.almostreliable.merequester.terminal` (5 classes)
- `com.almostreliable.merequester.core` (5 classes)
- `com.almostreliable.merequester.client` (4 classes)
- `com.almostreliable.merequester.mixin.accessors` (4 classes)

## Key Java Classes (Sample)

### block_entities
- `com/almostreliable/merequester/requester/RequesterBlockEntity`

### config
- `com/almostreliable/merequester/core/Config`

### network
- `com/almostreliable/merequester/network/PacketHandler`
- `com/almostreliable/merequester/network/RequesterSyncPacket`
- `com/almostreliable/merequester/network/RequestUpdatePacket`
- `com/almostreliable/merequester/network/DragAndDropPacket`
- `com/almostreliable/merequester/network/package-info`

### events
- `com/almostreliable/merequester/network/PacketHandler`
- `com/almostreliable/merequester/mixin/accessors/EditBoxMixin`
- `com/almostreliable/merequester/mixin/accessors/WidgetContainerMixin`
- `com/almostreliable/merequester/mixin/accessors/SlotMixin`
- `com/almostreliable/merequester/mixin/accessors/package-info`

