# Dossier: FTB Ranks (`ftbranks`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/ftb-ranks-neoforge-2101.1.4.jar`
- **SHA-512:** `b8db1c61b9a594c37359599f5f66d42e23d7b1dcf0bc053ddf00fe53db373fd0588b3832787d9d3c6052ae684532f58b5dc4785652707ef92118733819bcfd87`
- **Size:** 88,517 bytes
- **Loader:** neoforge | **Version:** 2101.1.4
- **License:** All Rights Reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** FTB Team
- **URL:** https://go.ftb.team/support-mod-issues
- **Dependencies:** architectury, ftblibrary
- **Totals:** 53 classes, 0 blockstates, 0 item models, 0 en_us lang keys

## Description

A simple mod that lets you create ranks for players, similar to Discord roles, and manage permissions for them

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Top Java Packages

- `dev.ftb.mods.ftbranks.impl.condition` (15 classes)
- `dev.ftb.mods.ftbranks.api.event` (10 classes)
- `dev.ftb.mods.ftbranks.api` (9 classes)
- `dev.ftb.mods.ftbranks.impl` (7 classes)
- `dev.ftb.mods.ftbranks` (3 classes)
- `dev.ftb.mods.ftbranks.impl.permission` (3 classes)
- `dev.ftb.mods.ftbranks.impl.decorate` (2 classes)
- `dev.ftb.mods.ftbranks.neoforge` (2 classes)
- `architectury_inject_FTBRanks121_common_bd0ff5b784f84a20bd97f4429ee8221e_223718304b532e69826d760bf8d64a5be6d038c50442bcd6bd635a09e4a6631dftbranks210114devjar` (1 classes)
- `dev.ftb.mods.ftbranks.core.mixin` (1 classes)

## Key Java Classes (Sample)

### commands
- `dev/ftb/mods/ftbranks/FTBRanksCommands`
- `dev/ftb/mods/ftbranks/core/mixin/CommandsMixin`
- `dev/ftb/mods/ftbranks/impl/FTBRanksCommandManager`
- `dev/ftb/mods/ftbranks/impl/RankCommandPredicate`

### events
- `dev/ftb/mods/ftbranks/api/event/ConditionChangedEvent`
- `dev/ftb/mods/ftbranks/api/event/PermissionNodeChangedEvent`
- `dev/ftb/mods/ftbranks/api/event/PlayerAddedToRankEvent`
- `dev/ftb/mods/ftbranks/api/event/PlayerRemovedFromRankEvent`
- `dev/ftb/mods/ftbranks/api/event/RankCreatedEvent`
- `dev/ftb/mods/ftbranks/api/event/RankDeletedEvent`
- `dev/ftb/mods/ftbranks/api/event/RankEvent`
- `dev/ftb/mods/ftbranks/api/event/RanksReloadedEvent`
- `dev/ftb/mods/ftbranks/api/event/RegisterConditionsEvent`
- `dev/ftb/mods/ftbranks/core/mixin/CommandsMixin`

