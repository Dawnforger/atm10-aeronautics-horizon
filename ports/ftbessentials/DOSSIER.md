# Dossier: FTB Essentials (`ftbessentials`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/ftb-essentials-neoforge-2101.1.10.jar`
- **SHA-512:** `430dfff9d26840d3b08c07dc819deab5c93f3619b83d03b98d448213b4fc9ea87b44680522d55b954fbe5e29d5d05306e6fc0be77bfcdbbef96c4322115ad3dd`
- **Size:** 217,288 bytes
- **Loader:** neoforge | **Version:** 2101.1.10
- **License:** All Rights Reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** FTB Team
- **URL:** https://go.ftb.team/support-mod-issues
- **Dependencies:** ftblibrary, ftbranks, luckperms
- **Totals:** 92 classes, 0 blockstates, 0 item models, 94 en_us lang keys

## Description

Adds many essential utility commands for servers

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/ftbessentials/`**: `tags`: 2

## Asset Inventory (`assets/`)

- **`assets/ftbessentials/`**: `lang`: 7, `sidebar_buttons`: 1

## Top Java Packages

- `dev.ftb.mods.ftbessentials.util` (18 classes)
- `dev.ftb.mods.ftbessentials.commands.groups` (8 classes)
- `dev.ftb.mods.ftbessentials` (7 classes)
- `dev.ftb.mods.ftbessentials.api.event` (7 classes)
- `dev.ftb.mods.ftbessentials.commands.impl.cheat` (7 classes)
- `dev.ftb.mods.ftbessentials.commands` (6 classes)
- `dev.ftb.mods.ftbessentials.integration` (6 classes)
- `dev.ftb.mods.ftbessentials.api` (5 classes)
- `dev.ftb.mods.ftbessentials.config` (5 classes)
- `dev.ftb.mods.ftbessentials.commands.impl.teleporting` (4 classes)
- `dev.ftb.mods.ftbessentials.util.neoforge` (3 classes)
- `dev.ftb.mods.ftbessentials.commands.impl.chat` (2 classes)
- `dev.ftb.mods.ftbessentials.commands.impl.kit` (2 classes)
- `dev.ftb.mods.ftbessentials.commands.impl.misc` (2 classes)
- `dev.ftb.mods.ftbessentials.kit` (2 classes)
- `dev.ftb.mods.ftbessentials.neoforge` (2 classes)
- `dev.ftb.mods.ftbessentials.net` (2 classes)
- `architectury_inject_FTBEssentials121_common_98aa2ed7afd540678fc25586b384662a_4252e2f60dbf6f78aa278df947f42d59fcf167b0da7c0c7f9434cfa8ce1a283fftbessentials2101110devjar` (1 classes)
- `dev.ftb.mods.ftbessentials.api.records` (1 classes)
- `dev.ftb.mods.ftbessentials.commands.impl.admin` (1 classes)

## Key Java Classes (Sample)

### events
- `dev/ftb/mods/ftbessentials/FTBEEventHandler`
- `dev/ftb/mods/ftbessentials/FTBEssentialsEvents`
- `dev/ftb/mods/ftbessentials/api/event/RTPEvent`
- `dev/ftb/mods/ftbessentials/api/event/SavedTeleportEvent`
- `dev/ftb/mods/ftbessentials/api/event/TeleportEvent`
- `dev/ftb/mods/ftbessentials/api/event/TeleportImmediateEvent`
- `dev/ftb/mods/ftbessentials/mixin/PlayerListAccess`

### commands
- `dev/ftb/mods/ftbessentials/commands/CommandUtils`
- `dev/ftb/mods/ftbessentials/commands/FTBCommand`
- `dev/ftb/mods/ftbessentials/commands/FTBCommands`
- `dev/ftb/mods/ftbessentials/commands/SimpleCommandPlayer`
- `dev/ftb/mods/ftbessentials/commands/SimpleConfigurableCommand`
- `dev/ftb/mods/ftbessentials/commands/groups/AdminCommands`
- `dev/ftb/mods/ftbessentials/commands/groups/ChatCommands`
- `dev/ftb/mods/ftbessentials/commands/groups/CheatCommands`
- `dev/ftb/mods/ftbessentials/commands/groups/FeatureCommands`
- `dev/ftb/mods/ftbessentials/commands/groups/MiscCommands`
- `dev/ftb/mods/ftbessentials/commands/groups/TeleportingCommands`
- `dev/ftb/mods/ftbessentials/commands/impl/admin/NicknameForCommand`
- `dev/ftb/mods/ftbessentials/commands/impl/chat/MuteCommand`
- `dev/ftb/mods/ftbessentials/commands/impl/chat/NicknameCommand`
- `dev/ftb/mods/ftbessentials/commands/impl/cheat/SpeedCommand`
- `dev/ftb/mods/ftbessentials/commands/impl/cheat/VirtualInventoryCommand`
- `dev/ftb/mods/ftbessentials/commands/impl/kit/GiveMeKitCommand`
- `dev/ftb/mods/ftbessentials/commands/impl/kit/KitCommand`
- `dev/ftb/mods/ftbessentials/commands/impl/misc/LeaderboardCommand`
- `dev/ftb/mods/ftbessentials/commands/impl/misc/NearCommand`
- `dev/ftb/mods/ftbessentials/commands/impl/teleporting/HomeCommand`
- `dev/ftb/mods/ftbessentials/commands/impl/teleporting/OfflineTeleportCommand`
- `dev/ftb/mods/ftbessentials/commands/impl/teleporting/TPACommand`
- `dev/ftb/mods/ftbessentials/commands/impl/teleporting/WarpCommand`
- `dev/ftb/mods/ftbessentials/config/TimedCommandConfig`

### config
- `dev/ftb/mods/ftbessentials/commands/SimpleConfigurableCommand`
- `dev/ftb/mods/ftbessentials/config/FTBEConfig`
- `dev/ftb/mods/ftbessentials/config/PermissionBasedBooleanValue`
- `dev/ftb/mods/ftbessentials/config/PermissionBasedIntValue`
- `dev/ftb/mods/ftbessentials/config/TimedCommandConfig`
- `dev/ftb/mods/ftbessentials/config/ToggleableConfig`

