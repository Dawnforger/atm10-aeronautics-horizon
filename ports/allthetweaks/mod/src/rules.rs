//! Pure domain rules for AllTheTweaks (zero Horizon types; unit-tested in `tests/logic`).
//!
//! Covers:
//! - Exact block & item catalogs matching `TweakBlocks.class` (8 blocks, 13 standalone items).
//! - Packmode identity profiles matching `Configuration.packModeProfile(int)` and `cfg*` classes.
//! - Horizontal portal placement facing matching `MiniPortalBlock.getStateForPlacement`.
//! - Wither's Compass tick rule matching `WitherCompass.inventoryTick`.
//! - Documented compatibility rule helpers corresponding to upstream mixins.
//! - Command parsing and formatting for `/allthetweaks`.

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "allthetweaks";

/// Item id of Wither's Compass.
pub const WITHER_COMPASS_ID: &str = "allthetweaks:withers_compass";

/// Vanilla mob effect applied while holding Wither's Compass in the selected slot.
pub const WITHER_EFFECT_ID: &str = "minecraft:wither";

/// Duration (ticks) of the Wither effect applied by Wither's Compass (10 seconds).
pub const WITHER_DURATION_TICKS: i32 = 200;

/// Amplifier (0 = Wither I) of the Wither effect applied by Wither's Compass.
pub const WITHER_AMPLIFIER: i32 = 0;

/// Block id of the facing-enabled miniature nether portal.
pub const MINI_NETHER_ID: &str = "allthetweaks:mini_nether";

/// Default idle messages shown on the menu in upstream `Configuration.Common`.
pub const DEFAULT_IDLE_MESSAGES: &[&str] = &[
    "Getting coffee",
    "Making a sandwich",
    "Reading the changelog",
    "Searching for the matching button",
    "Doomscrolling",
];

/// Block definition matching upstream `TweakBlocks.class`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BlockSpec {
    pub id: &'static str,
    pub path: &'static str,
    pub hardness: f32,
    pub explosion_resistance: f32,
    pub sound_block_id: &'static str,
    pub occludes: bool,
    pub has_horizontal_facing: bool,
}

/// Standalone item definition matching upstream `TweakBlocks.class`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ItemSpec {
    pub id: &'static str,
    pub path: &'static str,
    pub shiny: bool,
    pub applies_wither_when_held: bool,
}

/// All 8 blocks registered by AllTheTweaks.
pub const BLOCKS: &[BlockSpec] = &[
    BlockSpec {
        id: "allthetweaks:ender_pearl_block",
        path: "ender_pearl_block",
        hardness: 0.85,
        explosion_resistance: 1.0,
        sound_block_id: "minecraft:glass",
        occludes: true,
        has_horizontal_facing: false,
    },
    BlockSpec {
        id: "allthetweaks:nether_star_block",
        path: "nether_star_block",
        hardness: 0.85,
        explosion_resistance: 1.0,
        sound_block_id: "minecraft:glass",
        occludes: true,
        has_horizontal_facing: false,
    },
    BlockSpec {
        id: "allthetweaks:atm_star_block",
        path: "atm_star_block",
        hardness: 0.85,
        explosion_resistance: 1.0,
        sound_block_id: "minecraft:iron_block",
        occludes: true,
        has_horizontal_facing: false,
    },
    BlockSpec {
        id: "allthetweaks:greg_star_block",
        path: "greg_star_block",
        hardness: 0.85,
        explosion_resistance: 1.0,
        sound_block_id: "minecraft:iron_block",
        occludes: true,
        has_horizontal_facing: false,
    },
    BlockSpec {
        id: "allthetweaks:mini_end",
        path: "mini_end",
        hardness: 0.75,
        explosion_resistance: 0.75,
        sound_block_id: "minecraft:stone",
        occludes: false,
        has_horizontal_facing: false,
    },
    BlockSpec {
        id: "allthetweaks:mini_exit",
        path: "mini_exit",
        hardness: 0.75,
        explosion_resistance: 0.75,
        sound_block_id: "minecraft:stone",
        occludes: false,
        has_horizontal_facing: false,
    },
    BlockSpec {
        id: "allthetweaks:mini_nether",
        path: "mini_nether",
        hardness: 0.75,
        explosion_resistance: 0.75,
        sound_block_id: "minecraft:netherrack",
        occludes: false,
        has_horizontal_facing: true,
    },
    BlockSpec {
        id: "allthetweaks:trophy_atm",
        path: "trophy_atm",
        hardness: 0.75,
        explosion_resistance: 0.75,
        sound_block_id: "minecraft:netherrack",
        occludes: false,
        has_horizontal_facing: false,
    },
];

/// All 13 standalone items registered by AllTheTweaks.
pub const ITEMS: &[ItemSpec] = &[
    ItemSpec {
        id: "allthetweaks:atm_star",
        path: "atm_star",
        shiny: true,
        applies_wither_when_held: false,
    },
    ItemSpec {
        id: "allthetweaks:greg_star",
        path: "greg_star",
        shiny: true,
        applies_wither_when_held: false,
    },
    ItemSpec {
        id: "allthetweaks:atm_star_shard",
        path: "atm_star_shard",
        shiny: true,
        applies_wither_when_held: false,
    },
    ItemSpec {
        id: "allthetweaks:allthecatalystium",
        path: "allthecatalystium",
        shiny: true,
        applies_wither_when_held: false,
    },
    ItemSpec {
        id: "allthetweaks:dimensional_seed",
        path: "dimensional_seed",
        shiny: false,
        applies_wither_when_held: false,
    },
    ItemSpec {
        id: "allthetweaks:dragon_soul",
        path: "dragon_soul",
        shiny: false,
        applies_wither_when_held: false,
    },
    ItemSpec {
        id: "allthetweaks:improbable_probability_device",
        path: "improbable_probability_device",
        shiny: false,
        applies_wither_when_held: false,
    },
    ItemSpec {
        id: "allthetweaks:nexium_emitter",
        path: "nexium_emitter",
        shiny: false,
        applies_wither_when_held: false,
    },
    ItemSpec {
        id: "allthetweaks:oblivion_shard",
        path: "oblivion_shard",
        shiny: false,
        applies_wither_when_held: false,
    },
    ItemSpec {
        id: "allthetweaks:patrick_star",
        path: "patrick_star",
        shiny: false,
        applies_wither_when_held: false,
    },
    ItemSpec {
        id: "allthetweaks:philosophers_fuel",
        path: "philosophers_fuel",
        shiny: false,
        applies_wither_when_held: false,
    },
    ItemSpec {
        id: "allthetweaks:pulsating_black_hole",
        path: "pulsating_black_hole",
        shiny: false,
        applies_wither_when_held: false,
    },
    ItemSpec {
        id: "allthetweaks:withers_compass",
        path: "withers_compass",
        shiny: false,
        applies_wither_when_held: true,
    },
];

/// Packmode identifiers matching `Configuration.Common.mainmode` (`0..=8`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PackMode {
    Atm = 0,
    Slop = 1,
    Sky = 2,
    Magic = 3,
    Expert = 4,
    Gravitas = 5,
    Lite = 6,
    AoA = 7,
    Mon = 8,
}

impl PackMode {
    /// Convert an integer config value to a `PackMode`, defaulting unknown values to `Atm`.
    pub const fn from_int(value: i32) -> Self {
        match value {
            1 => Self::Slop,
            2 => Self::Sky,
            3 => Self::Magic,
            4 => Self::Expert,
            5 => Self::Gravitas,
            6 => Self::Lite,
            7 => Self::AoA,
            8 => Self::Mon,
            _ => Self::Atm,
        }
    }

    /// Return the integer id (`0..=8`).
    pub const fn as_int(self) -> i32 {
        self as i32
    }

    /// Return the default pack profile matching the corresponding `cfg*` class.
    pub const fn profile(self) -> PackProfileDefaults {
        match self {
            Self::Atm => PackProfileDefaults {
                display_name: "All The Mods 10",
                application_id: 1_252_859_134_282_432_572,
                large_image: "atm10",
            },
            Self::Slop => PackProfileDefaults {
                display_name: "ATM: Slice of Pi",
                application_id: 732_400_119_290_527_855,
                large_image: "atm-slop",
            },
            Self::Sky => PackProfileDefaults {
                display_name: "ATM10: To The Sky",
                application_id: 1_369_851_158_025_343_006,
                large_image: "tts10",
            },
            Self::Magic => PackProfileDefaults {
                display_name: "All The Magic: Arcana",
                application_id: 824_778_928_862_265_377,
                large_image: "atmar",
            },
            Self::Expert => PackProfileDefaults {
                display_name: "All The Mods 6: Expert",
                application_id: 824_778_928_862_265_377,
                large_image: "atm6e",
            },
            Self::Gravitas => PackProfileDefaults {
                display_name: "AllTheMods: Gravitas\u{00b2}",
                application_id: 1_167_635_066_638_323_832,
                large_image: "atmg2",
            },
            Self::Lite => PackProfileDefaults {
                display_name: "All The Mods 10 Lite",
                application_id: 1_366_174_525_926_150_154,
                large_image: "atm10l",
            },
            Self::AoA => PackProfileDefaults {
                display_name: "All The Mods Secret",
                application_id: 824_778_928_862_265_377,
                large_image: "atmaoa",
            },
            Self::Mon => PackProfileDefaults {
                display_name: "All The Mons",
                application_id: 1_424_203_501_411_500_064,
                large_image: "allthemons",
            },
        }
    }
}

/// Static defaults for a packmode profile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PackProfileDefaults {
    pub display_name: &'static str,
    pub application_id: u64,
    pub large_image: &'static str,
}

/// Resolved pack profile after applying optional overrides (`Configuration.resolvePackProfile`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackProfile {
    pub display_name: String,
    pub application_id: u64,
    pub curseforge_url: String,
    pub large_image: String,
    pub small_image: String,
    pub icon_16: String,
    pub icon_32: String,
    pub idle_messages: Vec<String>,
}

/// Optional config overrides mirroring `Configuration.Common`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PackOverrides<'a> {
    pub display_name: &'a str,
    pub application_id: u64,
    pub curseforge_url: &'a str,
    pub large_image: &'a str,
    pub small_image: &'a str,
    pub icon_16: &'a str,
    pub icon_32: &'a str,
    pub idle_messages: Option<&'a [&'a str]>,
}

fn or_fallback<'a>(value: &'a str, fallback: &'a str) -> &'a str {
    let trimmed = value.trim();
    if trimmed.is_empty() { fallback } else { trimmed }
}

/// Resolve a `PackProfile` from a `PackMode` and optional blank-able overrides.
pub fn resolve_pack_profile(mode: PackMode, overrides: PackOverrides<'_>) -> PackProfile {
    let base = mode.profile();
    let idle_messages = match overrides.idle_messages {
        Some(list) => list
            .iter()
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .map(ToOwned::to_owned)
            .collect(),
        None => DEFAULT_IDLE_MESSAGES.iter().map(|s| (*s).to_owned()).collect(),
    };
    PackProfile {
        display_name: or_fallback(overrides.display_name, base.display_name).to_owned(),
        application_id: if overrides.application_id != 0 {
            overrides.application_id
        } else {
            base.application_id
        },
        curseforge_url: overrides.curseforge_url.trim().to_owned(),
        large_image: or_fallback(overrides.large_image, base.large_image).to_owned(),
        small_image: overrides.small_image.trim().to_owned(),
        icon_16: overrides.icon_16.trim().to_owned(),
        icon_32: overrides.icon_32.trim().to_owned(),
        idle_messages,
    }
}

/// Horizontal facing values used by `MiniPortalBlock`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HorizontalFacing {
    North,
    East,
    South,
    West,
}

impl HorizontalFacing {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::North => "north",
            Self::East => "east",
            Self::South => "south",
            Self::West => "west",
        }
    }

    pub const fn opposite(self) -> Self {
        match self {
            Self::North => Self::South,
            Self::South => Self::North,
            Self::East => Self::West,
            Self::West => Self::East,
        }
    }
}

/// Convert a player's yaw in degrees to vanilla's `Direction.fromYRot(yaw)`.
///
/// Minecraft yaw convention:
/// - `0`   = South (+Z)
/// - `90`  = West  (-X)
/// - `180` = North (-Z)
/// - `-90` / `270` = East (+X)
pub fn horizontal_from_yaw(yaw_deg: f32) -> HorizontalFacing {
    let wrapped = yaw_deg.rem_euclid(360.0);
    if (45.0..135.0).contains(&wrapped) {
        HorizontalFacing::West
    } else if (135.0..225.0).contains(&wrapped) {
        HorizontalFacing::North
    } else if (225.0..315.0).contains(&wrapped) {
        HorizontalFacing::East
    } else {
        HorizontalFacing::South
    }
}

/// Exact placement facing for `MiniPortalBlock.getStateForPlacement`:
/// `context.getHorizontalDirection().getOpposite()`.
pub fn facing_opposite_yaw(yaw_deg: f32) -> HorizontalFacing {
    horizontal_from_yaw(yaw_deg).opposite()
}

/// Whether Wither's Compass should apply `minecraft:wither` this tick.
///
/// Matches `WitherCompass.inventoryTick`: triggers only when the item is selected (held in main hand).
pub fn should_apply_wither_compass(selected_item_id: Option<&str>) -> bool {
    selected_item_id == Some(WITHER_COMPASS_ID)
}

/// Exact `PipezUpgradeMixin` override flags (all three unlocked on every Pipez upgrade tier).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PipezUpgradeFlags {
    pub can_change_redstone_mode: bool,
    pub can_change_filter: bool,
    pub can_change_distribution_mode: bool,
}

pub const fn pipez_upgrade_flags() -> PipezUpgradeFlags {
    PipezUpgradeFlags {
        can_change_redstone_mode: true,
        can_change_filter: true,
        can_change_distribution_mode: true,
    }
}

/// Exact `TreeFeatureMixin` rule for Villages & Pillages witch villages:
/// blocks tree generation inside `#villagesandpillages:village_witch` when the ground block
/// is moss OR the random float roll is strictly greater than `0.5`.
pub fn tree_in_witch_village_blocked(below_is_moss: bool, roll: f64, in_witch_village: bool) -> bool {
    in_witch_village && (below_is_moss || roll > 0.5)
}

/// Exact `IdDispatchCodecMixin` rule: suppresses disconnect error logging when packet id is `-1`.
pub const fn is_id_dispatch_suppressed(packet_id: i32) -> bool {
    packet_id == -1
}

/// Exact `MixinMeteoriteStructure` rule: AE2 meteorite crater type is forced to `NONE`.
pub const fn meteorite_crater_disabled() -> bool {
    true
}

/// Exact `MixinBaseMachineBlock` rule: strips `justdirethings:machine_handler` from attachments.
pub const fn is_stripped_attachment_key(key: &str) -> bool {
    let bytes = key.as_bytes();
    let target = b"justdirethings:machine_handler";
    if bytes.len() != target.len() {
        return false;
    }
    let mut i = 0;
    while i < target.len() {
        if bytes[i] != target[i] {
            return false;
        }
        i += 1;
    }
    true
}

/// The config file's name, `allthetweaks-common.toml`.
pub const CONFIG_FILE: &str = "allthetweaks-common.toml";

/// What a missing config file is written with: the keys this port reads.
pub const DEFAULT_CONFIG: &str = r#"[packmode]
	# ATM = 0, SLOP = 1, SKY = 2, MAGIC = 3, EXPERT = 4, GRAVITAS = 5, LITE = 6, AOA = 7, MON = 8
	enable = 0

[pack]
	# The pack's name in the window title. Blank takes the name of the pack mode.
	display_name = ""
"#;

/// The raw value of `key` in `[section]`: one line's text behind the `=`, without its comment.
fn config_value<'a>(text: &'a str, section: &str, key: &str) -> Option<&'a str> {
    let mut here = false;
    for line in text.lines().map(str::trim) {
        if let Some(name) = line.strip_prefix('[') {
            here = name.split(']').next().map(str::trim) == Some(section);
        } else if here
            && let Some((name, value)) = line.split_once('=')
            && name.trim() == key
        {
            let value = value.trim();
            return Some(match value.strip_prefix('"') {
                Some(quoted) => quoted.split('"').next().unwrap_or_default(),
                None => value.split('#').next().unwrap_or_default().trim(),
            });
        }
    }
    None
}

/// The pack's name the config `text` asks for (`Configuration.resolvePackProfile`).
pub fn configured_pack_name(text: &str) -> String {
    let mode = config_value(text, "packmode", "enable").and_then(|n| n.parse().ok());
    let overrides = PackOverrides {
        display_name: config_value(text, "pack", "display_name").unwrap_or_default(),
        ..PackOverrides::default()
    };
    resolve_pack_profile(PackMode::from_int(mode.unwrap_or(0)), overrides).display_name
}

/// Format the pack branding string matching `NameBrandsOnly` and `TitleWin`.
pub fn format_pack_branding(display_name: &str, bcc_version: Option<&str>) -> String {
    match bcc_version.map(str::trim).filter(|v| !v.is_empty()) {
        Some(ver) => format!("{display_name} {ver}"),
        None => display_name.to_owned(),
    }
}

/// Look up a block spec by full id (`allthetweaks:<path>`).
pub fn find_block(id: &str) -> Option<&'static BlockSpec> {
    BLOCKS.iter().find(|b| b.id == id)
}

/// Look up a standalone item spec by full id (`allthetweaks:<path>`).
pub fn find_item(id: &str) -> Option<&'static ItemSpec> {
    ITEMS.iter().find(|i| i.id == id)
}

/// Check whether a Horizon/Minecraft id contains only valid ASCII identifier characters.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':'))
}

/// Parsed `/allthetweaks` subcommand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommandAction {
    Info,
    ListItems,
    ListBlocks,
    PackMode(PackMode),
}

/// Parse `/allthetweaks ...` command literals and optional integer `mode` argument.
pub fn parse_command(literals: &[&str], mode_arg: Option<i32>) -> Option<CommandAction> {
    match literals {
        ["allthetweaks", "info"] => Some(CommandAction::Info),
        ["allthetweaks", "items"] => Some(CommandAction::ListItems),
        ["allthetweaks", "blocks"] => Some(CommandAction::ListBlocks),
        ["allthetweaks", "packmode"] => Some(CommandAction::PackMode(PackMode::from_int(
            mode_arg.unwrap_or(0),
        ))),
        _ => None,
    }
}

/// Format the plain-text response line for a `/allthetweaks` command action.
pub fn format_command_response(action: CommandAction) -> String {
    match action {
        CommandAction::Info => format!(
            "AllTheTweaks (allthetweaks) - {} blocks, {} standalone items, 9 packmode profiles",
            BLOCKS.len(),
            ITEMS.len()
        ),
        CommandAction::ListItems => {
            let ids: Vec<&str> = ITEMS.iter().map(|i| i.path).collect();
            format!("AllTheTweaks items ({}): {}", ids.len(), ids.join(", "))
        }
        CommandAction::ListBlocks => {
            let ids: Vec<&str> = BLOCKS.iter().map(|b| b.path).collect();
            format!("AllTheTweaks blocks ({}): {}", ids.len(), ids.join(", "))
        }
        CommandAction::PackMode(mode) => {
            let p = mode.profile();
            format!(
                "AllTheTweaks packmode {}: {} (key={}, app_id={})",
                mode.as_int(),
                p.display_name,
                p.large_image,
                p.application_id
            )
        }
    }
}
