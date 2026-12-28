# Dossier: WaystonesSable (`waystonessable`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/waystonessable-1.0.7.jar`
- **SHA-512:** `20b677c77baf5fd33cccf1ac2bf80220d7162d30ca33dc04516285690f8fac9392a4789b57545b5fd20014213a1f55812ad6e2efd3518a2ba77a9a54bc6ab51a`
- **Size:** 113,903 bytes
- **Loader:** neoforge | **Version:** 1.0.7
- **License:** MIT → **Policy:** `PERMISSIVE_EXTRACT`
- **Authors:** Shinonome Shakusora
- **URL:** -
- **Dependencies:** sable, waystones
- **Totals:** 40 classes, 0 blockstates, 0 item models, 4 en_us lang keys

## Description

A compatibility mod that allows Waystones to work properly within Sable's SubLevel system. Fixes teleportation, validation, distance calculation, and client synchronization for waystones placed inside or targeting SubLevels.

## License Rule

Permissive license detected. You may extract/convert `assets/` and `data/` via `tools/build_content.py` while keeping the original `LICENSE` / `NOTICE` attribution.

## Data Inventory (`data/`)

- **`data/waystonessable/`**: `structure`: 5

## Asset Inventory (`assets/`)

- **`assets/waystones/`**: `textures`: 1
- **`assets/waystonessable/`**: `lang`: 2

## Top Java Packages

- `com.sshakusora.waystonessable.compat` (13 classes)
- `com.sshakusora.waystonessable.gametest` (12 classes)
- `com.sshakusora.waystonessable.mixin` (4 classes)
- `com.sshakusora.waystonessable.mixin.client` (3 classes)
- `com.sshakusora.waystonessable.network` (3 classes)
- `com.sshakusora.waystonessable.client` (2 classes)
- `com.sshakusora.waystonessable.command` (1 classes)
- `com.sshakusora.waystonessable.compat.create` (1 classes)
- `com.sshakusora.waystonessable` (1 classes)

## Key Java Classes (Sample)

### events
- `com/sshakusora/waystonessable/client/SableWaystoneClientHandler`
- `com/sshakusora/waystonessable/compat/SableWaystoneEventHandler`
- `com/sshakusora/waystonessable/mixin/client/ClientboundStartTrackingSubLevelPacketMixin`
- `com/sshakusora/waystonessable/mixin/client/ClientboundStopTrackingSubLevelPacketMixin`
- `com/sshakusora/waystonessable/mixin/client/ClientPacketListenerMixin`
- `com/sshakusora/waystonessable/mixin/SubLevelAssemblyHelperMixin`
- `com/sshakusora/waystonessable/mixin/WaystoneBlockBaseMixin`
- `com/sshakusora/waystonessable/mixin/WaystoneBlockEntityBaseMixin`
- `com/sshakusora/waystonessable/mixin/WaystonesSableMixinPlugin`

### commands
- `com/sshakusora/waystonessable/command/ActivateAllWaystonesCommand`

### blocks

### network
- `com/sshakusora/waystonessable/mixin/client/ClientboundStartTrackingSubLevelPacketMixin`
- `com/sshakusora/waystonessable/mixin/client/ClientboundStopTrackingSubLevelPacketMixin`
- `com/sshakusora/waystonessable/mixin/client/ClientPacketListenerMixin`
- `com/sshakusora/waystonessable/network/ModPayloads`
- `com/sshakusora/waystonessable/network/SableTeleportPayload`
- `com/sshakusora/waystonessable/network/SubLevelGuardPayload`

### block_entities
- `com/sshakusora/waystonessable/mixin/WaystoneBlockEntityBaseMixin`

