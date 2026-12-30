//! Pure domain rules for Jonn's Trophies (`trophymanager`).
//!
//! Zero Horizon types — unit-tested standalone in `tests/logic/`.
//! Clean-room Rust implementation matching the documented mechanics and
//! default parameters of `trophymanager-1.21.1-3.0.0`.

use std::collections::BTreeMap;

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "trophymanager";

/// Block and item registry ID for the trophy pedestal.
pub const TROPHY_BLOCK_ID: &str = "trophymanager:trophy";

/// Block entity type registry ID.
pub const TROPHY_BE_ID: &str = "trophymanager:trophy";

/// Custom crafting recipe serializer ID.
pub const ITEM_TROPHY_RECIPE_ID: &str = "trophymanager:item_trophy";

/// Entity type sentinel stored in player trophies.
pub const PLAYER_ENTITY_TYPE: &str = "trophymanager:player";

/// Default base block ID for mob/player trophies.
pub const DEFAULT_BASE_BLOCK: &str = "minecraft:smooth_stone_slab";

/// Default translation key for uncustomized trophies.
pub const DEFAULT_TROPHY_NAME_KEY: &str = "block.trophymanager.trophy";

/// Vanilla entity IDs listed in the OP creative tab (78 entries).
pub const CREATIVE_ENTITY_TROPHIES: &[&str] = &[
    "allay",
    "axolotl",
    "bat",
    "bee",
    "blaze",
    "camel",
    "cat",
    "cave_spider",
    "chicken",
    "cow",
    "creeper",
    "dolphin",
    "donkey",
    "drowned",
    "elder_guardian",
    "ender_dragon",
    "enderman",
    "endermite",
    "evoker",
    "fox",
    "frog",
    "ghast",
    "glow_squid",
    "goat",
    "guardian",
    "hoglin",
    "horse",
    "husk",
    "illusioner",
    "iron_golem",
    "llama",
    "magma_cube",
    "mule",
    "mooshroom",
    "ocelot",
    "panda",
    "parrot",
    "phantom",
    "pig",
    "piglin",
    "piglin_brute",
    "pillager",
    "polar_bear",
    "pufferfish",
    "rabbit",
    "ravager",
    "sheep",
    "shulker",
    "silverfish",
    "skeleton",
    "skeleton_horse",
    "slime",
    "snow_golem",
    "spider",
    "squid",
    "stray",
    "strider",
    "tadpole",
    "trader_llama",
    "tropical_fish",
    "turtle",
    "vex",
    "villager",
    "vindicator",
    "wandering_trader",
    "warden",
    "witch",
    "wither",
    "wither_skeleton",
    "wolf",
    "zoglin",
    "zombie",
    "zombie_horse",
    "zombie_villager",
    "zombified_piglin",
    "sniffer",
    "bogged",
    "breeze",
];

/// Server configuration mirroring `TrophyManagerConfig.General` defaults.
#[derive(Clone, Debug, PartialEq)]
pub struct TrophyConfig {
    /// Should trophies drop from players when killed by another player?
    pub drop_from_players: bool,
    /// Should trophies drop from mobs when killed by a player?
    pub drop_from_mobs: bool,
    /// Does Looting increase drop chance (adds `1 + looting` extra rolls)?
    pub apply_looting: bool,
    /// Allow fake players (machines) to receive trophy drops?
    pub allow_fake_player: bool,
    /// Drop chance (0.0..=1.0) for player-vs-player kills.
    pub drop_chance_players: f64,
    /// Drop chance (0.0..=1.0) for boss mobs (`#c:bosses`).
    pub drop_chance_boss: f64,
    /// Drop chance (0.0..=1.0) for regular mobs.
    pub drop_chance_mobs: f64,
    /// Allow non-op players to edit placed trophies.
    pub allow_non_op_edit: bool,
    /// Maximum allowed trophy scale multiplier.
    pub max_size: f64,
    /// Maximum allowed trophy Y offset.
    pub max_y_offset: f64,
    /// Base block ID assigned to dropped trophies.
    pub default_base_block: String,
    /// Default Y offset assigned to dropped trophies.
    pub default_y_offset: f64,
    /// Default scale assigned to dropped trophies.
    pub default_scale: f64,
}

impl Default for TrophyConfig {
    fn default() -> Self {
        Self {
            drop_from_players: false,
            drop_from_mobs: true,
            apply_looting: true,
            allow_fake_player: true,
            drop_chance_players: 1.0,
            drop_chance_boss: 0.2,
            drop_chance_mobs: 0.02,
            allow_non_op_edit: true,
            max_size: 20.0,
            max_y_offset: 2000.0,
            default_base_block: DEFAULT_BASE_BLOCK.to_owned(),
            default_y_offset: 0.5,
            default_scale: 0.5,
        }
    }
}

impl TrophyConfig {
    /// Update a single configuration field by name (case-insensitive snake or camel).
    pub fn set_field(&mut self, key: &str, raw_value: &str) -> Result<String, String> {
        let normalized = key.to_ascii_lowercase().replace('_', "");
        match normalized.as_str() {
            "dropfromplayers" => {
                let v = parse_bool(raw_value)?;
                self.drop_from_players = v;
                Ok(format!("dropFromPlayers = {v}"))
            }
            "dropfrommobs" => {
                let v = parse_bool(raw_value)?;
                self.drop_from_mobs = v;
                Ok(format!("dropFromMobs = {v}"))
            }
            "applylooting" => {
                let v = parse_bool(raw_value)?;
                self.apply_looting = v;
                Ok(format!("applyLooting = {v}"))
            }
            "allowfakeplayer" => {
                let v = parse_bool(raw_value)?;
                self.allow_fake_player = v;
                Ok(format!("allowFakePlayer = {v}"))
            }
            "allownonopedit" => {
                let v = parse_bool(raw_value)?;
                self.allow_non_op_edit = v;
                Ok(format!("allowNonOpEdit = {v}"))
            }
            "dropchanceplayers" => {
                let v = parse_unit_f64(raw_value)?;
                self.drop_chance_players = v;
                Ok(format!("dropChancePlayers = {v:.4}"))
            }
            "dropchanceboss" => {
                let v = parse_unit_f64(raw_value)?;
                self.drop_chance_boss = v;
                Ok(format!("dropChanceBoss = {v:.4}"))
            }
            "dropchancemobs" => {
                let v = parse_unit_f64(raw_value)?;
                self.drop_chance_mobs = v;
                Ok(format!("dropChanceMobs = {v:.4}"))
            }
            "maxsize" => {
                let v = parse_non_neg_f64(raw_value, i32::MAX as f64)?;
                self.max_size = v;
                Ok(format!("maxSize = {v:.2}"))
            }
            "maxyoffset" => {
                let v = parse_non_neg_f64(raw_value, i32::MAX as f64)?;
                self.max_y_offset = v;
                Ok(format!("maxYOffset = {v:.2}"))
            }
            "defaultyoffset" => {
                let v = parse_non_neg_f64(raw_value, self.max_y_offset)?;
                self.default_y_offset = v;
                Ok(format!("defaultYOffset = {v:.2}"))
            }
            "defaultscale" => {
                let v = parse_non_neg_f64(raw_value, self.max_size)?;
                self.default_scale = v;
                Ok(format!("defaultScale = {v:.2}"))
            }
            "defaultbaseblock" => {
                let v = normalize_id(raw_value);
                if !is_valid_id(&v) {
                    return Err(format!("invalid block id: {raw_value}"));
                }
                self.default_base_block = v.clone();
                Ok(format!("defaultBaseBlock = {v}"))
            }
            _ => Err(format!(
                "unknown config key `{key}` (expected dropFromMobs, dropFromPlayers, applyLooting, allowFakePlayer, allowNonOpEdit, dropChanceMobs, dropChanceBoss, dropChancePlayers, maxSize, maxYOffset, defaultBaseBlock, defaultYOffset, defaultScale)"
            )),
        }
    }

    /// Format all configuration fields as human-readable lines.
    pub fn summary_lines(&self) -> Vec<String> {
        vec![
            format!(
                "drops: mobs={} ({:.1}%), bosses={:.1}%, players={} ({:.1}%), looting={}, fakePlayer={}",
                self.drop_from_mobs,
                self.drop_chance_mobs * 100.0,
                self.drop_chance_boss * 100.0,
                self.drop_from_players,
                self.drop_chance_players * 100.0,
                self.apply_looting,
                self.allow_fake_player
            ),
            format!(
                "edit: allowNonOpEdit={}, maxSize={:.1}, maxYOffset={:.1}",
                self.allow_non_op_edit, self.max_size, self.max_y_offset
            ),
            format!(
                "defaults: base={}, yOffset={:.2}, scale={:.2}",
                self.default_base_block, self.default_y_offset, self.default_scale
            ),
        ]
    }
}

/// Entity pose cycle matching `TrophyPose`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TrophyPose {
    #[default]
    Standing,
    Sitting,
    Flying,
}

impl TrophyPose {
    /// Serialized pose name matching `TrophyPose.name()`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Standing => "STANDING",
            Self::Sitting => "SITTING",
            Self::Flying => "FLYING",
        }
    }

    /// Parse a pose name, defaulting to `Standing` for unknown values.
    pub fn from_pose_str(s: &str) -> Self {
        match s.trim().to_ascii_uppercase().as_str() {
            "SITTING" => Self::Sitting,
            "FLYING" | "FALL_FLYING" => Self::Flying,
            _ => Self::Standing,
        }
    }

    /// Strict parse returning an error on unrecognized names.
    pub fn parse_strict(s: &str) -> Result<Self, String> {
        match s.trim().to_ascii_uppercase().as_str() {
            "STANDING" => Ok(Self::Standing),
            "SITTING" => Ok(Self::Sitting),
            "FLYING" | "FALL_FLYING" => Ok(Self::Flying),
            _ => Err(format!("invalid pose `{s}` (expected standing, sitting, flying)")),
        }
    }

    /// Cycle forward: Standing -> Sitting -> Flying -> Standing.
    pub fn next(self) -> Self {
        match self {
            Self::Standing => Self::Sitting,
            Self::Sitting => Self::Flying,
            Self::Flying => Self::Standing,
        }
    }

    /// Cycle backward: Standing -> Flying -> Sitting -> Standing.
    pub fn prev(self) -> Self {
        match self {
            Self::Standing => Self::Flying,
            Self::Sitting => Self::Standing,
            Self::Flying => Self::Sitting,
        }
    }

    /// Human-readable label.
    pub fn display_name(self) -> &'static str {
        match self {
            Self::Standing => "Standing",
            Self::Sitting => "Sitting",
            Self::Flying => "Flying",
        }
    }
}

/// Discriminator between entity trophies and item trophies.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TrophyType {
    Entity,
    #[default]
    Item,
}

impl TrophyType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Entity => "entity",
            Self::Item => "item",
        }
    }

    pub fn from_type_str(s: &str) -> Self {
        if s.eq_ignore_ascii_case("entity") {
            Self::Entity
        } else {
            Self::Item
        }
    }
}

/// Per-entity default rendering overrides from `properties_map.json`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EntityProperties {
    pub offset_y: f64,
    pub rot_x: f32,
    pub scale: f32,
}

/// Lookup vanilla entity rendering defaults from `data_maps/entity_type/properties_map.json`.
pub fn entity_properties(entity_type: &str) -> Option<EntityProperties> {
    match normalize_id(entity_type).as_str() {
        "minecraft:bee" => Some(EntityProperties {
            offset_y: 0.8,
            rot_x: 0.0,
            scale: 1.0,
        }),
        "minecraft:ender_dragon" => Some(EntityProperties {
            offset_y: 0.8,
            rot_x: 180.0,
            scale: 0.1,
        }),
        "minecraft:ghast" => Some(EntityProperties {
            offset_y: 1.4,
            rot_x: 0.0,
            scale: 0.4,
        }),
        "minecraft:glow_squid" => Some(EntityProperties {
            offset_y: 0.7,
            rot_x: 70.0,
            scale: 0.4,
        }),
        "minecraft:phantom" => Some(EntityProperties {
            offset_y: 0.8,
            rot_x: 0.0,
            scale: 1.0,
        }),
        "minecraft:vex" => Some(EntityProperties {
            offset_y: 0.8,
            rot_x: 0.0,
            scale: 1.0,
        }),
        _ => None,
    }
}

/// Lookup explicit drop-rate overrides from `data_maps/entity_type/drop_rate_map.json`.
pub fn entity_drop_rate_override(entity_type: &str) -> Option<f64> {
    match normalize_id(entity_type).as_str() {
        "minecraft:ender_dragon" => Some(1.0),
        _ => None,
    }
}

/// Fallback boss check matching vanilla bosses (`#c:bosses`).
pub fn is_vanilla_boss(entity_type: &str) -> bool {
    matches!(
        normalize_id(entity_type).as_str(),
        "minecraft:ender_dragon" | "minecraft:wither"
    )
}

/// Vanilla entity NBT keys preserved when creating a trophy (`data_maps/entity_type/nbt_map.json`).
/// Mod-gated entries (`shiny` on `ender_dragon`, `sussysniffers` on `sniffer`, etc.) are omitted.
pub fn preserved_nbt_keys(entity_type: &str) -> &'static [&'static str] {
    match normalize_id(entity_type).as_str() {
        "minecraft:axolotl" => &["Variant"],
        "minecraft:bee" => &["HasNectar"],
        "minecraft:bogged" => &["sheared"],
        "minecraft:cat" => &["variant", "CollarColor"],
        "minecraft:creeper" => &["powered"],
        "minecraft:drowned" => &["IsBaby"],
        "minecraft:fox" => &["Type"],
        "minecraft:frog" => &["variant"],
        "minecraft:goat" => &["HasLeftHorn", "HasRightHorn", "IsScreamingGoat"],
        "minecraft:horse" => &["Variant"],
        "minecraft:husk" => &["IsBaby"],
        "minecraft:llama" => &["Variant"],
        "minecraft:mooshroom" => &["Type"],
        "minecraft:panda" => &["MainGene", "HiddenGene"],
        "minecraft:parrot" => &["Variant"],
        "minecraft:piglin" => &["IsBaby"],
        "minecraft:pufferfish" => &["PuffState"],
        "minecraft:rabbit" => &["RabbitType"],
        "minecraft:sheep" => &["Color", "Sheared"],
        "minecraft:shulker" => &["Color", "Peek"],
        "minecraft:snow_golem" => &["Pumpkin"],
        "minecraft:strider" => &["Suffocating"],
        "minecraft:trader_llama" => &["Variant"],
        "minecraft:tropical_fish" => &["Variant"],
        "minecraft:villager" => &["VillagerData"],
        "minecraft:wolf" => &["variant", "CollarColor"],
        "minecraft:zoglin" => &["IsBaby"],
        "minecraft:zombie" => &["IsBaby"],
        "minecraft:zombie_horse" => &["Age", "ForcedAge"],
        "minecraft:zombie_villager" => &["VillagerData", "IsBaby"],
        "minecraft:zombified_piglin" => &["IsBaby"],
        _ => &[],
    }
}

/// Complete serializable trophy state (mirrors `TrophyBlockEntity` + item `custom_data`).
#[derive(Clone, Debug, PartialEq)]
pub struct TrophyData {
    pub trophy_type: TrophyType,
    pub subject: String,
    pub name: String,
    pub base_block: String,
    pub offset_y: f64,
    pub scale: f32,
    pub rot_x: f32,
    pub rot_y: f32,
    pub rot_z: f32,
    pub spin: bool,
    pub is_on_head: bool,
    pub entity_type: Option<String>,
    pub pose: TrophyPose,
    pub baby: bool,
    pub suffocating: bool,
    pub screaming: bool,
    pub custom_name: Option<String>,
    pub player_name: Option<String>,
    pub preserved_nbt: BTreeMap<String, String>,
    /// Equipped armor slots indexed by EquipmentSlot index: 0=feet, 1=legs, 2=chest, 3=head.
    pub armor_items: [Option<String>; 4],
    /// Equipped hand slots: 0=mainhand (tool), 1=offhand (shield).
    pub hand_items: [Option<String>; 2],
    /// Displayed item ID for item trophies.
    pub item_id: Option<String>,
}

impl Default for TrophyData {
    fn default() -> Self {
        Self::default_item()
    }
}

impl TrophyData {
    /// Default unconfigured item trophy (`TrophyBlock.createDefaultItemTrophy`).
    pub fn default_item() -> Self {
        Self {
            trophy_type: TrophyType::Item,
            subject: String::new(),
            name: DEFAULT_TROPHY_NAME_KEY.to_owned(),
            base_block: DEFAULT_BASE_BLOCK.to_owned(),
            offset_y: 0.0,
            scale: 1.0,
            rot_x: 0.0,
            rot_y: 0.0,
            rot_z: 0.0,
            spin: false,
            is_on_head: false,
            entity_type: None,
            pose: TrophyPose::Standing,
            baby: false,
            suffocating: false,
            screaming: false,
            custom_name: None,
            player_name: None,
            preserved_nbt: BTreeMap::new(),
            armor_items: [None, None, None, None],
            hand_items: [None, None],
            item_id: None,
        }
    }

    /// Create an entity trophy applying `properties_map` overrides when defined.
    pub fn for_entity(
        entity_type: &str,
        subject: Option<&str>,
        config: &TrophyConfig,
        baby: bool,
        suffocating: bool,
        custom_name: Option<String>,
    ) -> Self {
        let normalized = normalize_id(entity_type);
        let props = entity_properties(&normalized);
        let resolved_subject = subject
            .filter(|s| !s.trim().is_empty())
            .map(ToOwned::to_owned)
            .or_else(|| custom_name.clone())
            .unwrap_or_else(|| format_entity_subject(&normalized));

        Self {
            trophy_type: TrophyType::Entity,
            subject: resolved_subject,
            name: String::new(),
            base_block: config.default_base_block.clone(),
            offset_y: props.map_or(config.default_y_offset, |p| p.offset_y),
            scale: props.map_or(config.default_scale as f32, |p| p.scale),
            rot_x: props.map_or(0.0, |p| p.rot_x),
            rot_y: 0.0,
            rot_z: 0.0,
            spin: false,
            is_on_head: false,
            entity_type: Some(normalized),
            pose: TrophyPose::Standing,
            baby,
            suffocating,
            screaming: false,
            custom_name,
            player_name: None,
            preserved_nbt: BTreeMap::new(),
            armor_items: [None, None, None, None],
            hand_items: [None, None],
            item_id: None,
        }
    }

    /// Create a player trophy (`TrophyBlock.createPlayerTrophy`).
    pub fn for_player(player_name: &str, config: &TrophyConfig) -> Self {
        let clean = if player_name.trim().is_empty() {
            "Player".to_owned()
        } else {
            player_name.trim().to_owned()
        };
        Self {
            trophy_type: TrophyType::Entity,
            subject: clean.clone(),
            name: String::new(),
            base_block: config.default_base_block.clone(),
            offset_y: config.default_y_offset,
            scale: config.default_scale as f32,
            rot_x: 0.0,
            rot_y: 0.0,
            rot_z: 0.0,
            spin: false,
            is_on_head: false,
            entity_type: Some(PLAYER_ENTITY_TYPE.to_owned()),
            pose: TrophyPose::Standing,
            baby: false,
            suffocating: false,
            screaming: false,
            custom_name: None,
            player_name: Some(clean),
            preserved_nbt: BTreeMap::new(),
            armor_items: [None, None, None, None],
            hand_items: [None, None],
            item_id: None,
        }
    }

    /// Create an item trophy (`TrophyBlock.createItemTrophy`).
    pub fn for_item(
        item_id: &str,
        subject: Option<&str>,
        base_block: Option<&str>,
        spin: bool,
        config: &TrophyConfig,
    ) -> Self {
        let normalized_item = normalize_id(item_id);
        let normalized_base = base_block
            .map(normalize_id)
            .filter(|b| is_valid_id(b))
            .unwrap_or_else(|| config.default_base_block.clone());
        let resolved_subject = subject
            .filter(|s| !s.trim().is_empty())
            .map(ToOwned::to_owned)
            .unwrap_or_else(|| format_item_subject(&normalized_item));
        Self {
            trophy_type: TrophyType::Item,
            subject: resolved_subject,
            name: String::new(),
            base_block: normalized_base,
            offset_y: config.default_y_offset,
            scale: config.default_scale as f32,
            rot_x: 0.0,
            rot_y: 0.0,
            rot_z: 0.0,
            spin,
            is_on_head: false,
            entity_type: None,
            pose: TrophyPose::Standing,
            baby: false,
            suffocating: false,
            screaming: false,
            custom_name: None,
            player_name: None,
            preserved_nbt: BTreeMap::new(),
            armor_items: [None, None, None, None],
            hand_items: [None, None],
            item_id: Some(normalized_item),
        }
    }

    /// Compute the display name matching `TrophyBlock.trophyName(subject, name)`.
    pub fn display_name(&self) -> String {
        if !self.subject.trim().is_empty() {
            format!("{} Trophy", self.subject.trim())
        } else if !self.name.trim().is_empty() && self.name != DEFAULT_TROPHY_NAME_KEY {
            self.name.trim().to_owned()
        } else {
            "Trophy".to_owned()
        }
    }

    /// Clamp editable transform values to server config bounds (`PacketUpdateTrophy.serverHandle`).
    pub fn clamp_edit(&mut self, config: &TrophyConfig) {
        if !self.offset_y.is_finite() {
            self.offset_y = 0.0;
        }
        self.offset_y = self.offset_y.clamp(0.0, config.max_y_offset.max(0.0));

        if !self.scale.is_finite() {
            self.scale = 1.0;
        }
        self.scale = self.scale.clamp(0.0, config.max_size.max(0.0) as f32);

        self.rot_x = wrap_degrees(self.rot_x);
        self.rot_y = wrap_degrees(self.rot_y);
        self.rot_z = wrap_degrees(self.rot_z);
    }

    /// Apply a single named property edit and clamp to config bounds.
    pub fn apply_edit(
        &mut self,
        field: &str,
        raw_value: &str,
        config: &TrophyConfig,
    ) -> Result<String, String> {
        let key = field.to_ascii_lowercase().replace('_', "");
        let msg = match key.as_str() {
            "scale" | "size" => {
                let v = raw_value
                    .parse::<f32>()
                    .map_err(|_| format!("invalid scale `{raw_value}`"))?;
                if !v.is_finite() {
                    return Err("scale must be finite".into());
                }
                self.scale = v;
                self.clamp_edit(config);
                format!("Scale = {:.2}", self.scale)
            }
            "offsety" | "yoffset" | "offset" => {
                let v = raw_value
                    .parse::<f64>()
                    .map_err(|_| format!("invalid offset `{raw_value}`"))?;
                if !v.is_finite() {
                    return Err("offset must be finite".into());
                }
                self.offset_y = v;
                self.clamp_edit(config);
                format!("Y Offset = {:.2}", self.offset_y)
            }
            "rotx" => {
                let v = raw_value
                    .parse::<f32>()
                    .map_err(|_| format!("invalid rotX `{raw_value}`"))?;
                self.rot_x = v;
                self.clamp_edit(config);
                format!("RotX = {:.1}°", self.rot_x)
            }
            "roty" => {
                let v = raw_value
                    .parse::<f32>()
                    .map_err(|_| format!("invalid rotY `{raw_value}`"))?;
                self.rot_y = v;
                self.clamp_edit(config);
                format!("RotY = {:.1}°", self.rot_y)
            }
            "rotz" => {
                let v = raw_value
                    .parse::<f32>()
                    .map_err(|_| format!("invalid rotZ `{raw_value}`"))?;
                self.rot_z = v;
                self.clamp_edit(config);
                format!("RotZ = {:.1}°", self.rot_z)
            }
            "pose" | "posetype" => {
                let pose = TrophyPose::parse_strict(raw_value)?;
                self.pose = pose;
                format!("Pose = {}", pose.display_name())
            }
            "spin" => {
                let v = parse_bool(raw_value)?;
                self.spin = v;
                format!("Spin = {v}")
            }
            "base" | "baseblock" => {
                let id = normalize_id(raw_value);
                if !is_valid_id(&id) {
                    return Err(format!("invalid block id `{raw_value}`"));
                }
                self.base_block = id.clone();
                format!("Base = {id}")
            }
            "subject" => {
                self.subject = raw_value.trim().to_owned();
                format!("Subject = {}", self.subject)
            }
            _ => {
                return Err(format!(
                    "unknown field `{field}` (expected scale, offsetY, rotX, rotY, rotZ, pose, spin, base, subject)"
                ));
            }
        };
        Ok(msg)
    }

    /// Check whether a player may edit a trophy (`allowNonOpEdit` or op level >= 2).
    pub fn can_edit(config: &TrophyConfig, permission_level: u8) -> bool {
        config.allow_non_op_edit || permission_level >= 2
    }

    /// Equip an armor item onto an entity trophy, returning the previously equipped item ID.
    pub fn equip_armor_slot(&mut self, slot_idx: usize, item_id: &str) -> Result<Option<String>, &'static str> {
        if self.trophy_type != TrophyType::Entity {
            return Err("only entity trophies can equip armor");
        }
        if slot_idx >= self.armor_items.len() {
            return Err("invalid armor slot index");
        }
        let prev = self.armor_items[slot_idx].replace(normalize_id(item_id));
        Ok(prev)
    }

    /// Equip a tool (mainhand slot 0) or shield (offhand slot 1) onto an entity trophy.
    pub fn equip_hand_slot(&mut self, is_shield: bool, item_id: &str) -> Result<Option<String>, &'static str> {
        if self.trophy_type != TrophyType::Entity {
            return Err("only entity trophies can equip tools or shields");
        }
        let idx = usize::from(is_shield);
        let prev = self.hand_items[idx].replace(normalize_id(item_id));
        Ok(prev)
    }

    /// Human-readable summary lines for inspection/chat feedback.
    pub fn summary_lines(&self) -> Vec<String> {
        let mut lines = vec![format!(
            "{} [type={}, scale={:.2}, yOffset={:.2}, base={}]",
            self.display_name(),
            self.trophy_type.as_str(),
            self.scale,
            self.offset_y,
            self.base_block
        )];
        match self.trophy_type {
            TrophyType::Entity => {
                let kind = self.entity_type.as_deref().unwrap_or("unknown");
                lines.push(format!(
                    "entity={kind}, pose={}, rot=({:.0}°, {:.0}°, {:.0}°), baby={}",
                    self.pose.display_name(),
                    self.rot_x,
                    self.rot_y,
                    self.rot_z,
                    self.baby
                ));
                let equipped_armor: Vec<&str> = self.armor_items.iter().filter_map(|s| s.as_deref()).collect();
                let equipped_hands: Vec<&str> = self.hand_items.iter().filter_map(|s| s.as_deref()).collect();
                if !equipped_armor.is_empty() || !equipped_hands.is_empty() {
                    lines.push(format!(
                        "gear: armor=[{}], hands=[{}]",
                        equipped_armor.join(", "),
                        equipped_hands.join(", ")
                    ));
                }
            }
            TrophyType::Item => {
                let item = self.item_id.as_deref().unwrap_or("none");
                lines.push(format!(
                    "item={item}, spin={}, rot=({:.0}°, {:.0}°, {:.0}°)",
                    self.spin, self.rot_x, self.rot_y, self.rot_z
                ));
            }
        }
        lines
    }
}

/// Base drop chance for `entity_type` before looting rolls.
pub fn drop_chance_for_entity(entity_type: &str, is_boss_tag: bool, config: &TrophyConfig) -> f64 {
    if let Some(rate) = entity_drop_rate_override(entity_type) {
        return rate.clamp(0.0, 1.0);
    }
    if is_boss_tag || is_vanilla_boss(entity_type) {
        config.drop_chance_boss.clamp(0.0, 1.0)
    } else {
        config.drop_chance_mobs.clamp(0.0, 1.0)
    }
}

/// Roll whether a mob drops a trophy using the exact upstream `onEntityDeath` algorithm:
/// 1 initial roll + (`1 + looting_level`) extra rolls when `apply_looting` is enabled.
pub fn roll_mob_drop<F>(
    drop_rate: f64,
    apply_looting: bool,
    looting_level: u32,
    mut next_unit_f64: F,
) -> bool
where
    F: FnMut() -> f64,
{
    let rate = drop_rate.clamp(0.0, 1.0);
    let mut drop = rate >= next_unit_f64();
    if apply_looting {
        for _ in 0..(1 + looting_level) {
            if !drop && rate >= next_unit_f64() {
                drop = true;
            }
        }
    }
    drop
}

/// Exact analytical probability that `roll_mob_drop` returns `true`.
pub fn effective_drop_probability(drop_rate: f64, apply_looting: bool, looting_level: u32) -> f64 {
    let p = drop_rate.clamp(0.0, 1.0);
    if p <= 0.0 {
        return 0.0;
    }
    if p >= 1.0 {
        return 1.0;
    }
    let rolls = if apply_looting { 2 + looting_level } else { 1 };
    1.0 - (1.0 - p).powi(rolls as i32)
}

/// Decide whether a PvP player kill drops a player trophy.
pub fn should_drop_from_player_kill<F>(
    config: &TrophyConfig,
    killer_is_player: bool,
    killer_is_fake: bool,
    mut next_unit_f64: F,
) -> bool
where
    F: FnMut() -> f64,
{
    if !config.drop_from_players || !killer_is_player || killer_is_fake {
        return false;
    }
    config.drop_chance_players.clamp(0.0, 1.0) >= next_unit_f64()
}

/// Sound source channel used by `TrophyBlock.neighborChanged`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RedstoneSoundSource {
    Hostile,
    Neutral,
}

/// Sound channel matching upstream `TrophyBlock.neighborChanged` (`NEUTRAL` for iron golem & goat, `HOSTILE` otherwise).
pub fn redstone_sound_source_for_entity(entity_type: &str) -> RedstoneSoundSource {
    match normalize_id(entity_type).as_str() {
        "minecraft:iron_golem" | "minecraft:goat" => RedstoneSoundSource::Neutral,
        _ => RedstoneSoundSource::Hostile,
    }
}

/// Sound event played when a powered redstone signal reaches an entity trophy.
/// Mirrors `TrophyBlock.neighborChanged` (15 special overrides + `Mob.getAmbientSound()` fallback).
pub fn redstone_sound_for_entity(entity_type: &str, screaming: bool, alt_variant: bool) -> Option<&'static str> {
    let sound = match normalize_id(entity_type).as_str() {
        "minecraft:creeper" => "minecraft:entity.creeper.primed",
        "minecraft:iron_golem" => "minecraft:entity.iron_golem.damage",
        "minecraft:snow_golem" => "minecraft:entity.snow_golem.shoot",
        "minecraft:ender_dragon" => "minecraft:entity.ender_dragon.growl",
        "minecraft:bee" => "minecraft:block.beehive.work",
        "minecraft:hoglin" => "minecraft:entity.hoglin.angry",
        "minecraft:zoglin" => "minecraft:entity.zoglin.angry",
        "minecraft:slime" => "minecraft:entity.slime.squish",
        "minecraft:turtle" => "minecraft:entity.turtle.ambient_land",
        "minecraft:llama" | "minecraft:trader_llama" => "minecraft:entity.llama.spit",
        "minecraft:tropical_fish" | "minecraft:pufferfish" => "minecraft:entity.generic.splash",
        "minecraft:ghast" => {
            if alt_variant {
                "minecraft:entity.ghast.shoot"
            } else {
                "minecraft:entity.ghast.warn"
            }
        }
        "minecraft:goat" => {
            if screaming {
                "minecraft:entity.goat.screaming.ambient"
            } else {
                "minecraft:entity.goat.ambient"
            }
        }
        // Vanilla Mob.getAmbientSound() fallbacks for the remaining CREATIVE_ENTITY_TROPHIES.
        "minecraft:allay" => "minecraft:entity.allay.ambient_without_item",
        "minecraft:axolotl" => "minecraft:entity.axolotl.idle_water",
        "minecraft:bat" => "minecraft:entity.bat.ambient",
        "minecraft:blaze" => "minecraft:entity.blaze.ambient",
        "minecraft:bogged" => "minecraft:entity.bogged.ambient",
        "minecraft:breeze" => "minecraft:entity.breeze.idle_ground",
        "minecraft:camel" => "minecraft:entity.camel.ambient",
        "minecraft:cat" => "minecraft:entity.cat.ambient",
        "minecraft:chicken" => "minecraft:entity.chicken.ambient",
        "minecraft:cow" | "minecraft:mooshroom" => "minecraft:entity.cow.ambient",
        "minecraft:dolphin" => "minecraft:entity.dolphin.ambient",
        "minecraft:donkey" => "minecraft:entity.donkey.ambient",
        "minecraft:drowned" => "minecraft:entity.drowned.ambient",
        "minecraft:elder_guardian" => "minecraft:entity.elder_guardian.ambient",
        "minecraft:enderman" => "minecraft:entity.enderman.ambient",
        "minecraft:endermite" => "minecraft:entity.endermite.ambient",
        "minecraft:evoker" => "minecraft:entity.evoker.ambient",
        "minecraft:fox" => "minecraft:entity.fox.ambient",
        "minecraft:frog" => "minecraft:entity.frog.ambient",
        "minecraft:glow_squid" => "minecraft:entity.glow_squid.ambient",
        "minecraft:guardian" => "minecraft:entity.guardian.ambient",
        "minecraft:horse" => "minecraft:entity.horse.ambient",
        "minecraft:husk" => "minecraft:entity.husk.ambient",
        "minecraft:illusioner" => "minecraft:entity.illusioner.ambient",
        "minecraft:magma_cube" => "minecraft:entity.magma_cube.squish",
        "minecraft:mule" => "minecraft:entity.mule.ambient",
        "minecraft:ocelot" => "minecraft:entity.ocelot.ambient",
        "minecraft:panda" => "minecraft:entity.panda.ambient",
        "minecraft:parrot" => "minecraft:entity.parrot.ambient",
        "minecraft:phantom" => "minecraft:entity.phantom.ambient",
        "minecraft:pig" => "minecraft:entity.pig.ambient",
        "minecraft:piglin" => "minecraft:entity.piglin.ambient",
        "minecraft:piglin_brute" => "minecraft:entity.piglin_brute.ambient",
        "minecraft:pillager" => "minecraft:entity.pillager.ambient",
        "minecraft:polar_bear" => "minecraft:entity.polar_bear.ambient",
        "minecraft:rabbit" => "minecraft:entity.rabbit.ambient",
        "minecraft:ravager" => "minecraft:entity.ravager.ambient",
        "minecraft:sheep" => "minecraft:entity.sheep.ambient",
        "minecraft:shulker" => "minecraft:entity.shulker.ambient",
        "minecraft:silverfish" => "minecraft:entity.silverfish.ambient",
        "minecraft:skeleton" => "minecraft:entity.skeleton.ambient",
        "minecraft:skeleton_horse" => "minecraft:entity.skeleton_horse.ambient",
        "minecraft:sniffer" => "minecraft:entity.sniffer.idle",
        "minecraft:spider" | "minecraft:cave_spider" => "minecraft:entity.spider.ambient",
        "minecraft:squid" => "minecraft:entity.squid.ambient",
        "minecraft:stray" => "minecraft:entity.stray.ambient",
        "minecraft:strider" => "minecraft:entity.strider.ambient",
        "minecraft:vex" => "minecraft:entity.vex.ambient",
        "minecraft:villager" => "minecraft:entity.villager.ambient",
        "minecraft:vindicator" => "minecraft:entity.vindicator.ambient",
        "minecraft:wandering_trader" => "minecraft:entity.wandering_trader.ambient",
        "minecraft:warden" => "minecraft:entity.warden.ambient",
        "minecraft:witch" => "minecraft:entity.witch.ambient",
        "minecraft:wither" => "minecraft:entity.wither.ambient",
        "minecraft:wither_skeleton" => "minecraft:entity.wither_skeleton.ambient",
        "minecraft:wolf" => "minecraft:entity.wolf.ambient",
        "minecraft:zombie" => "minecraft:entity.zombie.ambient",
        "minecraft:zombie_horse" => "minecraft:entity.zombie_horse.ambient",
        "minecraft:zombie_villager" => "minecraft:entity.zombie_villager.ambient",
        "minecraft:zombified_piglin" => "minecraft:entity.zombified_piglin.ambient",
        _ => return None,
    };
    Some(sound)
}

/// Complete list of vanilla Minecraft 1.21.1 slab block/item IDs accepted as trophy bases.
pub const VANILLA_SLAB_IDS: &[&str] = &[
    "minecraft:oak_slab",
    "minecraft:spruce_slab",
    "minecraft:birch_slab",
    "minecraft:jungle_slab",
    "minecraft:acacia_slab",
    "minecraft:dark_oak_slab",
    "minecraft:mangrove_slab",
    "minecraft:cherry_slab",
    "minecraft:bamboo_slab",
    "minecraft:bamboo_mosaic_slab",
    "minecraft:crimson_slab",
    "minecraft:warped_slab",
    "minecraft:stone_slab",
    "minecraft:smooth_stone_slab",
    "minecraft:sandstone_slab",
    "minecraft:cut_sandstone_slab",
    "minecraft:petrified_oak_slab",
    "minecraft:cobblestone_slab",
    "minecraft:brick_slab",
    "minecraft:stone_brick_slab",
    "minecraft:mud_brick_slab",
    "minecraft:nether_brick_slab",
    "minecraft:quartz_slab",
    "minecraft:red_sandstone_slab",
    "minecraft:cut_red_sandstone_slab",
    "minecraft:purpur_slab",
    "minecraft:prismarine_slab",
    "minecraft:prismarine_brick_slab",
    "minecraft:dark_prismarine_slab",
    "minecraft:polished_granite_slab",
    "minecraft:smooth_red_sandstone_slab",
    "minecraft:mossy_stone_brick_slab",
    "minecraft:polished_diorite_slab",
    "minecraft:mossy_cobblestone_slab",
    "minecraft:end_stone_brick_slab",
    "minecraft:smooth_sandstone_slab",
    "minecraft:smooth_quartz_slab",
    "minecraft:granite_slab",
    "minecraft:andesite_slab",
    "minecraft:red_nether_brick_slab",
    "minecraft:polished_andesite_slab",
    "minecraft:diorite_slab",
    "minecraft:cobbled_deepslate_slab",
    "minecraft:polished_deepslate_slab",
    "minecraft:deepslate_brick_slab",
    "minecraft:deepslate_tile_slab",
    "minecraft:blackstone_slab",
    "minecraft:polished_blackstone_slab",
    "minecraft:polished_blackstone_brick_slab",
    "minecraft:tuff_slab",
    "minecraft:polished_tuff_slab",
    "minecraft:tuff_brick_slab",
    "minecraft:cut_copper_slab",
    "minecraft:exposed_cut_copper_slab",
    "minecraft:weathered_cut_copper_slab",
    "minecraft:oxidized_cut_copper_slab",
    "minecraft:waxed_cut_copper_slab",
    "minecraft:waxed_exposed_cut_copper_slab",
    "minecraft:waxed_weathered_cut_copper_slab",
    "minecraft:waxed_oxidized_cut_copper_slab",
];

/// Compute the minimal bounding box `(min_x, min_y, trim_w, trim_h)` of occupied cells.
pub fn trim_grid_bounds<T>(width: usize, height: usize, cells: &[Option<T>]) -> Option<(usize, usize, usize, usize)> {
    if width == 0 || height == 0 || cells.len() != width * height {
        return None;
    }
    let mut min_x = width;
    let mut max_x = 0usize;
    let mut min_y = height;
    let mut max_y = 0usize;
    let mut any = false;
    for y in 0..height {
        for x in 0..width {
            if cells[y * width + x].is_some() {
                any = true;
                min_x = min_x.min(x);
                max_x = max_x.max(x);
                min_y = min_y.min(y);
                max_y = max_y.max(y);
            }
        }
    }
    if !any {
        return None;
    }
    Some((min_x, min_y, max_x - min_x + 1, max_y - min_y + 1))
}

/// Lightweight check whether a top-level JSON object contains `"<key>"` mapped to a non-null value.
pub fn json_has_non_null_key(json: &str, key: &str) -> bool {
    let needle = format!("\"{key}\"");
    let bytes = json.as_bytes();
    let mut depth = 0i32;
    let mut in_str = false;
    let mut escape = false;
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        if in_str {
            if escape {
                escape = false;
            } else if b == b'\\' {
                escape = true;
            } else if b == b'"' {
                in_str = false;
            }
            i += 1;
            continue;
        }
        match b {
            b'{' | b'[' => {
                depth += 1;
                i += 1;
            }
            b'}' | b']' => {
                depth -= 1;
                i += 1;
            }
            b'"' if depth == 1 => {
                if json[i..].starts_with(&needle) {
                    let mut j = i + needle.len();
                    while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                        j += 1;
                    }
                    if j < bytes.len() && bytes[j] == b':' {
                        j += 1;
                        while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                            j += 1;
                        }
                        return !json[j..].starts_with("null");
                    }
                }
                in_str = true;
                i += 1;
            }
            b'"' => {
                in_str = true;
                i += 1;
            }
            _ => i += 1,
        }
    }
    false
}

/// Match result for the `trophymanager:item_trophy` crafting recipe.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ItemTrophyMatch {
    pub subject_item: String,
    pub base_block: String,
    pub spin: bool,
}

/// Pure matcher mirroring `ItemTrophyRecipe.find()`.
///
/// Expected grid layout (trimmed):
/// - Row 0: `[empty, <any non-trophy item>, empty]` (or 1x2 / 1x3 if `has_side` is false)
/// - Row 1: `[<side nugget>, <base slab>, <side nugget>]`
/// - Row 2 (optional, sets `spin = true`): `[empty, <spin dust>, empty]`
pub fn match_item_trophy_recipe<FBase, FSide, FSpin>(
    width: usize,
    height: usize,
    cells: &[Option<&str>],
    has_side: bool,
    has_spin: bool,
    is_base: FBase,
    is_side: FSide,
    is_spin: FSpin,
) -> Option<ItemTrophyMatch>
where
    FBase: Fn(&str) -> bool,
    FSide: Fn(&str) -> bool,
    FSpin: Fn(&str) -> bool,
{
    let (min_x, min_y, trim_w, trim_h) = trim_grid_bounds(width, height, cells)?;
    let expected_width = if has_side { 3 } else { 1 };
    if trim_w != expected_width {
        return None;
    }
    let spin = trim_h == 3;
    if trim_h != 2 && !spin {
        return None;
    }
    if spin && !has_spin {
        return None;
    }
    let non_empty = cells.iter().filter(|c| c.is_some()).count();
    let expected_count = if expected_width == 3 { 4 } else { 2 } + usize::from(spin);
    if non_empty != expected_count {
        return None;
    }
    let get = |x: usize, y: usize| cells[(min_y + y) * width + (min_x + x)];
    let center = expected_width / 2;

    if expected_width == 3 && (get(0, 0).is_some() || get(2, 0).is_some()) {
        return None;
    }
    let subject = get(center, 0)?;
    if normalize_id(subject) == TROPHY_BLOCK_ID {
        return None;
    }
    if has_side {
        let left = get(0, 1)?;
        let right = get(2, 1)?;
        if !is_side(left) || !is_side(right) {
            return None;
        }
    }
    let base = get(center, 1)?;
    if !is_base(base) {
        return None;
    }
    if spin {
        if expected_width == 3 && (get(0, 2).is_some() || get(2, 2).is_some()) {
            return None;
        }
        let dust = get(center, 2)?;
        if !is_spin(dust) {
            return None;
        }
    }
    Some(ItemTrophyMatch {
        subject_item: normalize_id(subject),
        base_block: normalize_id(base),
        spin,
    })
}

/// Armor EquipmentSlot index for common vanilla armor items (0=feet, 1=legs, 2=chest, 3=head).
pub fn armor_slot_for_item(item_id: &str) -> Option<usize> {
    let path = item_id.split(':').next_back().unwrap_or(item_id);
    if path.ends_with("_boots") {
        Some(0)
    } else if path.ends_with("_leggings") {
        Some(1)
    } else if path.ends_with("_chestplate") || path == "elytra" {
        Some(2)
    } else if path.ends_with("_helmet") || path == "turtle_helmet" {
        Some(3)
    } else {
        None
    }
}

/// Whether an item ID is a shield (equipped to offhand slot 1).
pub fn is_shield_id(item_id: &str) -> bool {
    let path = item_id.split(':').next_back().unwrap_or(item_id);
    path == "shield" || path.ends_with("_shield")
}

/// Whether an item ID is a tiered tool/weapon (equipped to mainhand slot 0).
pub fn is_tool_id(item_id: &str) -> bool {
    let path = item_id.split(':').next_back().unwrap_or(item_id);
    path.ends_with("_sword")
        || path.ends_with("_pickaxe")
        || path.ends_with("_axe")
        || path.ends_with("_shovel")
        || path.ends_with("_hoe")
        || path == "trident"
        || path == "mace"
}

/// Heuristic fallback for slab block/item IDs.
pub fn is_slab_id(id: &str) -> bool {
    let path = id.split(':').next_back().unwrap_or(id);
    path.ends_with("_slab")
}

/// Whether a string is a valid Horizon/Minecraft namespace or namespaced identifier.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':' | b'/')
        })
}

/// Ensure an identifier has a namespace (defaults to `minecraft:` when absent).
pub fn normalize_id(raw: &str) -> String {
    let trimmed = raw.trim().to_ascii_lowercase();
    if trimmed.contains(':') {
        trimmed
    } else if trimmed.is_empty() {
        String::new()
    } else {
        format!("minecraft:{trimmed}")
    }
}

/// Human-friendly title-cased name from a resource ID path (`"minecraft:ender_dragon"` -> `"Ender Dragon"`).
pub fn format_entity_subject(entity_type: &str) -> String {
    title_case_id(entity_type)
}

/// Human-friendly title-cased name from an item ID (`"minecraft:diamond_sword"` -> `"Diamond Sword"`).
pub fn format_item_subject(item_id: &str) -> String {
    title_case_id(item_id)
}

fn title_case_id(id: &str) -> String {
    let path = id.split(':').next_back().unwrap_or(id);
    path.split('_')
        .filter(|s| !s.is_empty())
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                None => String::new(),
                Some(first) => first.to_ascii_uppercase().to_string() + chars.as_str(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Wrap an angle into `[0.0, 360.0)`.
pub fn wrap_degrees(deg: f32) -> f32 {
    if !deg.is_finite() {
        return 0.0;
    }
    let m = deg % 360.0;
    if m < 0.0 {
        m + 360.0
    } else {
        m
    }
}

/// Parse a boolean from common CLI representations.
pub fn parse_bool(raw: &str) -> Result<bool, String> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" | "on" => Ok(true),
        "false" | "0" | "no" | "off" => Ok(false),
        _ => Err(format!("invalid boolean `{raw}` (expected true/false)")),
    }
}

fn parse_unit_f64(raw: &str) -> Result<f64, String> {
    let v = raw
        .parse::<f64>()
        .map_err(|_| format!("invalid number `{raw}`"))?;
    if !v.is_finite() || !(0.0..=1.0).contains(&v) {
        return Err(format!("value `{raw}` must be in 0.0..=1.0"));
    }
    Ok(v)
}

fn parse_non_neg_f64(raw: &str, max: f64) -> Result<f64, String> {
    let v = raw
        .parse::<f64>()
        .map_err(|_| format!("invalid number `{raw}`"))?;
    if !v.is_finite() || v < 0.0 || v > max {
        return Err(format!("value `{raw}` must be in 0.0..={max}"));
    }
    Ok(v)
}

/// Tiny deterministic xorshift64 PRNG (zero external crates).
#[derive(Clone, Debug)]
pub struct XorShift64(pub u64);

impl XorShift64 {
    pub fn new(seed: u64) -> Self {
        Self(if seed == 0 { 0x9E37_79B9_7F4A_7C15 } else { seed })
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    /// Uniform value in `[0.0, 1.0)`.
    pub fn next_unit_f64(&mut self) -> f64 {
        ((self.next_u64() >> 11) as f64) / ((1u64 << 53) as f64)
    }
}
