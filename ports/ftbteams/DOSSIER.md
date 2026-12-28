# Dossier: FTB Teams (`ftbteams`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/ftb-teams-neoforge-2101.1.10.jar`
- **SHA-512:** `203269a3ef53b47f497ab621527c78e7ff1912c488cab9247d68df5fb01f6212530f9929599befca302889257bf3cd6dba9b9ee9070f1ef51785f1e44774639f`
- **Size:** 302,712 bytes
- **Loader:** neoforge | **Version:** 2101.1.10
- **License:** All Rights Reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** FTB Team
- **URL:** https://go.ftb.team/support-mod-issues
- **Dependencies:** architectury, ftblibrary
- **Totals:** 131 classes, 0 blockstates, 0 item models, 107 en_us lang keys

## Description

FTB Teams adds ability to create your own teams that can be used for quests etc.

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Asset Inventory (`assets/`)

- **`assets/ftbteams/`**: `lang`: 11, `textures`: 7, `sidebar_buttons`: 2

## Top Java Packages

- `dev.ftb.mods.ftbteams.client.gui` (34 classes)
- `dev.ftb.mods.ftbteams.api.property` (26 classes)
- `dev.ftb.mods.ftbteams.data` (22 classes)
- `dev.ftb.mods.ftbteams.net` (15 classes)
- `dev.ftb.mods.ftbteams.api.event` (14 classes)
- `dev.ftb.mods.ftbteams.api` (9 classes)
- `dev.ftb.mods.ftbteams` (3 classes)
- `dev.ftb.mods.ftbteams.api.client` (2 classes)
- `dev.ftb.mods.ftbteams.client` (2 classes)
- `dev.ftb.mods.ftbteams.neoforge` (2 classes)
- `architectury_inject_FTBTeams121_common_8398905a4d6a419a8e489951fc7e3f58_07d49edeb1e7f5375db394665932fc8ceafc1e709d536833f97ba698e6e52ce0ftbteams2101110devjar` (1 classes)
- `dev.ftb.mods.ftbteams.config` (1 classes)

## Key Java Classes (Sample)

### events
- `dev/ftb/mods/ftbteams/api/CustomPartyCreationHandler`
- `dev/ftb/mods/ftbteams/api/event/ClientTeamPropertiesChangedEvent`
- `dev/ftb/mods/ftbteams/api/event/PlayerChangedTeamEvent`
- `dev/ftb/mods/ftbteams/api/event/PlayerJoinedPartyTeamEvent`
- `dev/ftb/mods/ftbteams/api/event/PlayerLeftPartyTeamEvent`
- `dev/ftb/mods/ftbteams/api/event/PlayerLoggedInAfterTeamEvent`
- `dev/ftb/mods/ftbteams/api/event/PlayerTransferredTeamOwnershipEvent`
- `dev/ftb/mods/ftbteams/api/event/TeamAllyEvent`
- `dev/ftb/mods/ftbteams/api/event/TeamCollectPropertiesEvent`
- `dev/ftb/mods/ftbteams/api/event/TeamCreatedEvent`
- `dev/ftb/mods/ftbteams/api/event/TeamEvent`
- `dev/ftb/mods/ftbteams/api/event/TeamInfoEvent`
- `dev/ftb/mods/ftbteams/api/event/TeamManagerEvent`
- `dev/ftb/mods/ftbteams/api/event/TeamPropertiesChangedEvent`
- `dev/ftb/mods/ftbteams/api/event/package-info`

### config
- `dev/ftb/mods/ftbteams/config/ServerConfig`

### menus_screens
- `dev/ftb/mods/ftbteams/client/gui/AllyScreen`
- `dev/ftb/mods/ftbteams/client/gui/BaseInvitationScreen`
- `dev/ftb/mods/ftbteams/client/gui/CreatePartyButton`
- `dev/ftb/mods/ftbteams/client/gui/CreatePartyScreen`
- `dev/ftb/mods/ftbteams/client/gui/InvitationSetup`
- `dev/ftb/mods/ftbteams/client/gui/InviteScreen`
- `dev/ftb/mods/ftbteams/client/gui/InvitedButton`
- `dev/ftb/mods/ftbteams/client/gui/MemberButton`
- `dev/ftb/mods/ftbteams/client/gui/MyTeamScreen`

### commands
- `dev/ftb/mods/ftbteams/data/FTBTeamsCommands`

