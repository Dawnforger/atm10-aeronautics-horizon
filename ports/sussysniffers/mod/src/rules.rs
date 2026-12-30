//! Pure domain rules for Sussy Sniffers (`sussysniffers`).
//!
//! Zero Horizon types — unit-tested standalone in `tests/logic/`.
//! Every constant, priority rule, probability, and formula mirrors
//! `sussysniffers-1.21.1-0.1.3.jar` (`cy.jdkdigital.sussysniffers`).

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "sussysniffers";

/// Entity id for vanilla sniffers.
pub const SNIFFER_ENTITY_ID: &str = "minecraft:sniffer";

/// Item tag listing items that can tame a sniffer.
pub const TAME_ITEM_TAG: &str = "sussysniffers:sniffer_tame";

/// Vanilla block tag expanded by this mod to include suspicious sand/gravel.
pub const DIGGABLE_BLOCK_TAG: &str = "minecraft:sniffer_diggable_block";

/// Default items in `#sussysniffers:sniffer_tame` (clean-room fallback when tags are unavailable).
pub const DEFAULT_TAME_ITEMS: [&str; 2] = ["minecraft:pitcher_plant", "minecraft:torchflower"];

/// Item ids considered shears for removing a sniffer's saddle.
pub const SHEARS_ITEM_ID: &str = "minecraft:shears";

/// Saddle item id.
pub const SADDLE_ITEM_ID: &str = "minecraft:saddle";

/// Fake player name used upstream when unpacking a `BrushableBlockEntity` loot table.
pub const FAKE_PLAYER_NAME: &str = "sussy_sniffer";

/// Exact Java `UUID.nameUUIDFromBytes("sussy_sniffer".getBytes(StandardCharsets.UTF_8))`.
pub const FAKE_PLAYER_UUID: u128 = 0x34e6_6ce1_9047_3af1_ae70_b2a4_48ea_e53c;

/// Vanilla entity event id broadcast on successful taming (hearts).
pub const EVENT_TAME_SUCCESS: u8 = 7;

/// Vanilla entity event id broadcast on failed taming (smoke).
pub const EVENT_TAME_FAIL: u8 = 6;

/// Sound played when equipping a saddle onto a tamed sniffer.
pub const SOUND_EQUIP_SADDLE: &str = "minecraft:entity.camel.saddle";

/// Sound volume when equipping a saddle.
pub const SOUND_EQUIP_SADDLE_VOLUME: f32 = 0.5;

/// Sound pitch when equipping a saddle.
pub const SOUND_EQUIP_SADDLE_PITCH: f32 = 1.0;

/// Sound played when shearing a saddle off a tamed sniffer.
pub const SOUND_UNEQUIP_SADDLE: &str = "minecraft:item.armor.unequip_wolf";

/// Attribute id used for scaling a sniffer's entity scale.
pub const SCALE_ATTRIBUTE_ID: &str = "minecraft:scale";

/// Attribute modifier id for Sussy Sniffers' variant scale multiplier.
pub const VARIANT_SCALE_MODIFIER_ID: &str = "sussysniffers:variant_scale";

/// Attribute id for movement speed.
pub const MOVEMENT_SPEED_ATTRIBUTE_ID: &str = "minecraft:movement_speed";

/// Ridden speed multiplier (`MOVEMENT_SPEED * 1.2f`).
pub const RIDDEN_SPEED_MULTIPLIER: f32 = 1.2;

/// Number of taming particles spawned on success/fail.
pub const TAMING_PARTICLE_COUNT: u32 = 7;

/// Chance threshold for the rare purple sniffer variant (`(double) nextFloat() < 0.05d`).
pub const PURPLE_VARIANT_CHANCE: f64 = 0.05;

/// Minimum ticks between consecutive suspicious-block excavation checks for one sniffer.
pub const DIG_CHECK_COOLDOWN_TICKS: i32 = 100;

/// Maximum durability of vanilla `minecraft:shears`.
pub const SHEARS_MAX_DAMAGE: u32 = 238;

/// Inverse probability of taming a sniffer per item (`random.nextInt(3) == 0`).
pub const TAME_ONE_IN_N: u32 = 3;

/// Suspicious blocks added to `#minecraft:sniffer_diggable_block` and the block each turns into.
pub const SUSPICIOUS_BLOCK_TURNS_INTO: [(&str, &str); 4] = [
    ("minecraft:suspicious_sand", "minecraft:sand"),
    ("minecraft:suspicious_gravel", "minecraft:gravel"),
    ("allthemodium:suspicious_soul_sand", "minecraft:soul_sand"),
    ("allthemodium:suspicious_clay", "minecraft:clay"),
];

/// Persistent entity tag prefix storing a sniffer's variant.
pub const TAG_VARIANT_PREFIX: &str = "sussysniffers:variant:";

/// Persistent entity tag prefix storing a sniffer's owner UUID (32 lowercase hex digits).
pub const TAG_OWNER_PREFIX: &str = "sussysniffers:owner:";

/// Persistent entity tag indicating a sniffer is saddled.
pub const TAG_SADDLED: &str = "sussysniffers:saddled";

/// All 9 upstream `SnifferVariant` definitions with exact texture paths and scale multipliers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SnifferVariant {
    Default,
    Dark,
    Purple,
    Azalea,
    Cherry,
    Nether,
    End,
    Sculk,
    Bedrock,
}

impl SnifferVariant {
    /// All variants in upstream registration order.
    pub const ALL: [SnifferVariant; 9] = [
        SnifferVariant::Default,
        SnifferVariant::Dark,
        SnifferVariant::Purple,
        SnifferVariant::Azalea,
        SnifferVariant::Cherry,
        SnifferVariant::Nether,
        SnifferVariant::End,
        SnifferVariant::Sculk,
        SnifferVariant::Bedrock,
    ];

    /// Short registry path name (`"default"`, `"sculk"`, etc.).
    pub const fn short_name(self) -> &'static str {
        match self {
            SnifferVariant::Default => "default",
            SnifferVariant::Dark => "dark",
            SnifferVariant::Purple => "purple",
            SnifferVariant::Azalea => "azalea",
            SnifferVariant::Cherry => "cherry",
            SnifferVariant::Nether => "nether",
            SnifferVariant::End => "end",
            SnifferVariant::Sculk => "sculk",
            SnifferVariant::Bedrock => "bedrock",
        }
    }

    /// Full namespaced variant id (`"sussysniffers:default"`, etc.).
    pub const fn id(self) -> &'static str {
        match self {
            SnifferVariant::Default => "sussysniffers:default",
            SnifferVariant::Dark => "sussysniffers:dark",
            SnifferVariant::Purple => "sussysniffers:purple",
            SnifferVariant::Azalea => "sussysniffers:azalea",
            SnifferVariant::Cherry => "sussysniffers:cherry",
            SnifferVariant::Nether => "sussysniffers:nether",
            SnifferVariant::End => "sussysniffers:end",
            SnifferVariant::Sculk => "sussysniffers:sculk",
            SnifferVariant::Bedrock => "sussysniffers:bedrock",
        }
    }

    /// Texture resource location matching upstream `SnifferVariant`.
    ///
    /// Upstream ARR textures are never copied into this mod or its `.hmod`.
    /// Horizon 0342a42 cannot currently swap a vanilla `SnifferRenderer`'s base texture,
    /// and the CurseForge jar SHA-512 is not indexed on Modrinth.
    pub const fn texture(self) -> &'static str {
        match self {
            SnifferVariant::Default => "minecraft:textures/entity/sniffer/sniffer.png",
            SnifferVariant::Dark => "sussysniffers:textures/entity/sniffer/dark.png",
            SnifferVariant::Purple => "sussysniffers:textures/entity/sniffer/purple.png",
            SnifferVariant::Azalea => "sussysniffers:textures/entity/sniffer/azalea.png",
            SnifferVariant::Cherry => "sussysniffers:textures/entity/sniffer/cherry.png",
            SnifferVariant::Nether => "sussysniffers:textures/entity/sniffer/nether.png",
            SnifferVariant::End => "sussysniffers:textures/entity/sniffer/end.png",
            SnifferVariant::Sculk => "sussysniffers:textures/entity/sniffer/sculk.png",
            SnifferVariant::Bedrock => "sussysniffers:textures/entity/sniffer/bedrock.png",
        }
    }

    /// Exact scale multiplier from upstream `SnifferVariant.size()`.
    pub const fn size(self) -> f32 {
        match self {
            SnifferVariant::Default => 1.0,
            SnifferVariant::Dark => 1.02,
            SnifferVariant::Purple => 0.8,
            SnifferVariant::Azalea => 0.95,
            SnifferVariant::Cherry => 0.78,
            SnifferVariant::Nether => 0.6,
            SnifferVariant::End => 0.98,
            SnifferVariant::Sculk => 1.1,
            SnifferVariant::Bedrock => 1.0,
        }
    }

    /// Delta for `AttributeOperation::AddMultipliedBase` to achieve `self.size()`.
    pub const fn scale_modifier_amount(self) -> f64 {
        (self.size() as f64) - 1.0
    }

    /// Parse a variant from either its short name (`"sculk"`) or full id (`"sussysniffers:sculk"`).
    pub fn parse(raw: &str) -> Option<Self> {
        let lower = raw.trim().to_ascii_lowercase();
        let short = lower.strip_prefix("sussysniffers:").unwrap_or(&lower);
        match short {
            "default" => Some(SnifferVariant::Default),
            "dark" => Some(SnifferVariant::Dark),
            "purple" => Some(SnifferVariant::Purple),
            "azalea" => Some(SnifferVariant::Azalea),
            "cherry" => Some(SnifferVariant::Cherry),
            "nether" => Some(SnifferVariant::Nether),
            "end" => Some(SnifferVariant::End),
            "sculk" => Some(SnifferVariant::Sculk),
            "bedrock" => Some(SnifferVariant::Bedrock),
            _ => None,
        }
    }
}

/// Biome tag flags queried during `SnifferVariant::select_variant`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BiomeFlags {
    /// Biome is in `#c:is_lush` (`Tags.Biomes.IS_LUSH`).
    pub is_lush: bool,
    /// Biome is in `#minecraft:is_nether`.
    pub is_nether: bool,
    /// Biome is in `#minecraft:is_end`.
    pub is_end: bool,
}

/// Exact variant selection matching `SnifferVariant.getVariant(level, pos)`.
///
/// Random rolls are passed explicitly for determinism:
/// - `lush_roll`: `random.nextBoolean()` (used only if `flags.is_lush`)
/// - `purple_roll`: `random.nextFloat()` in `[0.0, 1.0)` (widened to `f64`, checked `< 0.05d`)
/// - `dark_roll`: `random.nextBoolean()` (fallback dark vs default)
pub fn select_variant(
    below_block: &str,
    biome: &str,
    flags: BiomeFlags,
    lush_roll: bool,
    purple_roll: f32,
    dark_roll: bool,
) -> SnifferVariant {
    let below = normalize_mc_id(below_block);
    let biome_id = normalize_mc_id(biome);

    if below == "minecraft:bedrock" {
        return SnifferVariant::Bedrock;
    }
    if flags.is_lush && lush_roll {
        return SnifferVariant::Azalea;
    }
    if biome_id == "minecraft:cherry_grove" {
        return SnifferVariant::Cherry;
    }
    if biome_id == "minecraft:deep_dark" {
        return SnifferVariant::Sculk;
    }
    if flags.is_nether {
        return SnifferVariant::Nether;
    }
    if flags.is_end {
        return SnifferVariant::End;
    }
    if f64::from(purple_roll) < PURPLE_VARIANT_CHANCE {
        return SnifferVariant::Purple;
    }
    if dark_roll {
        return SnifferVariant::Dark;
    }
    SnifferVariant::Default
}

/// Persistent per-sniffer state corresponding to `MixinSniffer`'s NBT fields
/// (`variant`, `owner`, `isSaddled`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SnifferData {
    pub variant: SnifferVariant,
    pub owner: Option<u128>,
    pub saddled: bool,
}

impl Default for SnifferData {
    fn default() -> Self {
        Self {
            variant: SnifferVariant::Default,
            owner: None,
            saddled: false,
        }
    }
}

impl SnifferData {
    /// Upstream `isSaddleable()`: `isAlive() && !isBaby() && getOwnerUUID() != null`.
    pub fn is_saddleable(self, alive: bool, is_baby: bool) -> bool {
        alive && !is_baby && self.owner.is_some()
    }

    /// Encode this sniffer's state into persistent entity tags.
    pub fn to_tags(self) -> Vec<String> {
        let mut out = Vec::with_capacity(3);
        out.push(format!("{TAG_VARIANT_PREFIX}{}", self.variant.short_name()));
        if let Some(owner) = self.owner {
            out.push(format!("{TAG_OWNER_PREFIX}{owner:032x}"));
        }
        if self.saddled {
            out.push(TAG_SADDLED.to_string());
        }
        out
    }

    /// Decode a sniffer's state from an entity's persistent tag list.
    /// Returns `(data, has_variant_tag)`.
    pub fn from_tags(tags: &[String]) -> (Self, bool) {
        let mut data = Self::default();
        let mut has_variant = false;
        for tag in tags {
            if let Some(v) = tag.strip_prefix(TAG_VARIANT_PREFIX) {
                if let Some(parsed) = SnifferVariant::parse(v) {
                    data.variant = parsed;
                    has_variant = true;
                }
            } else if let Some(hex) = tag.strip_prefix(TAG_OWNER_PREFIX) {
                if let Ok(uuid) = u128::from_str_radix(hex, 16) {
                    data.owner = Some(uuid);
                }
            } else if tag == TAG_SADDLED {
                data.saddled = true;
            }
        }
        (data, has_variant)
    }

    /// Whether `player_uuid` owns this sniffer.
    pub fn is_owned_by(self, player_uuid: u128) -> bool {
        self.owner == Some(player_uuid)
    }
}

/// Normalize a block/item/biome id to always include the `minecraft:` namespace when omitted.
pub fn normalize_mc_id(id: &str) -> String {
    let trimmed = id.trim();
    if trimmed.contains(':') {
        trimmed.to_ascii_lowercase()
    } else {
        format!("minecraft:{}", trimmed.to_ascii_lowercase())
    }
}

/// Returns true if `id` is a valid lowercase namespaced Horizon identifier.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':'))
}

/// Returns true when `item_id` is in the default `#sussysniffers:sniffer_tame` set.
pub fn is_default_tame_item(item_id: &str) -> bool {
    let norm = normalize_mc_id(item_id);
    DEFAULT_TAME_ITEMS.iter().any(|&t| t == norm)
}

/// Returns true when `item_id` is shears.
pub fn is_shears(item_id: &str) -> bool {
    normalize_mc_id(item_id) == SHEARS_ITEM_ID
}

/// Returns true when `item_id` is a saddle.
pub fn is_saddle(item_id: &str) -> bool {
    normalize_mc_id(item_id) == SADDLE_ITEM_ID
}

/// If `block_id` is a known suspicious brushable block, return the block it turns into when dug.
pub fn suspicious_turns_into(block_id: &str) -> Option<&'static str> {
    let norm = normalize_mc_id(block_id);
    SUSPICIOUS_BLOCK_TURNS_INTO
        .iter()
        .find(|(suspicious, _)| *suspicious == norm)
        .map(|(_, turns_into)| *turns_into)
}

/// Upstream `random.nextInt(3) == 0` taming success test.
pub fn tame_roll_succeeds(next_int_3: u32) -> bool {
    next_int_3 % TAME_ONE_IN_N == 0
}

/// Upstream `canDigWhenVehicle`: `original && getFirstPassenger() == null`.
pub fn can_dig_when_vehicle(original_can_dig: bool, has_passenger: bool) -> bool {
    original_can_dig && !has_passenger
}

/// Upstream `getRiddenInput(player, vec)`: `xxa * 0.5`, `zza` (scaled by `0.25` when `<= 0`).
pub fn ridden_input(xxa: f32, zza: f32) -> [f32; 3] {
    let strafe = xxa * 0.5;
    let forward = if zza <= 0.0 { zza * 0.25 } else { zza };
    [strafe, 0.0, forward]
}

/// Upstream `getRiddenSpeed(player)`: `MOVEMENT_SPEED * 1.2f`.
pub fn ridden_speed(base_movement_speed: f32) -> f32 {
    base_movement_speed * RIDDEN_SPEED_MULTIPLIER
}

/// Upstream `tickRidden(player)`: returns `(yaw, pitch)` for the ridden sniffer.
pub fn ridden_rotation(player_yaw: f32, player_pitch: f32) -> (f32, f32) {
    (player_yaw, player_pitch * 0.5)
}

/// Scale entity dimensions `[width, height, eye_height]` by `variant.size()`.
pub fn scaled_dimensions(vanilla: [f32; 3], variant: SnifferVariant) -> [f32; 3] {
    let s = variant.size();
    [vanilla[0] * s, vanilla[1] * s, vanilla[2] * s]
}

/// Returns true when the variant scale attribute modifier is already present on `minecraft:scale`,
/// preventing `entity_size` from double-scaling dimensions on top of vanilla's attribute scaling.
pub fn has_variant_scale_modifier(modifier_ids: &[&str]) -> bool {
    modifier_ids.contains(&VARIANT_SCALE_MODIFIER_ID)
}

/// Cooldown gate for suspicious-block excavation checks in `entity_tick_pre`.
/// Also resets cleanly when an entity id is recycled with a lower `tick_count`.
pub fn should_check_dig_tick(prev_tick: Option<i32>, current_tick: i32) -> bool {
    match prev_tick {
        None => true,
        Some(prev) => current_tick < prev || current_tick.saturating_sub(prev) >= DIG_CHECK_COOLDOWN_TICKS,
    }
}

/// Upstream `Sniffer.getHeadBlock()` (2.25 blocks along forward vector, `y + 0.2`).
pub fn head_block(pos: [f64; 3], yaw_deg: f32, head_pitch_deg: f32) -> [i32; 3] {
    let to_rad = std::f32::consts::PI / 180.0;
    let y = -yaw_deg * to_rad - std::f32::consts::PI;
    let x = -head_pitch_deg * to_rad;
    let y_cos = y.cos();
    let y_sin = y.sin();
    let x_cos = -x.cos();
    let forward_x = f64::from(y_sin * x_cos);
    let forward_z = f64::from(y_cos * x_cos);
    [
        (pos[0] + forward_x * 2.25).floor() as i32,
        (pos[1] + f64::from(0.2_f32)).floor() as i32,
        (pos[2] + forward_z * 2.25).floor() as i32,
    ]
}

/// Block below `head_block` that a sniffer digs into.
pub fn dig_target_block(pos: [f64; 3], yaw_deg: f32, head_pitch_deg: f32) -> [i32; 3] {
    let h = head_block(pos, yaw_deg, head_pitch_deg);
    [h[0], h[1] - 1, h[2]]
}

/// Decision produced by right-clicking a sniffer (`MixinSniffer.useTameItem`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InteractAction {
    /// Attempt to tame an untamed sniffer with a tame item (1/3 success chance).
    TameAttempt { consume: bool },
    /// Equip a saddle onto an owned, alive, adult, unsaddled sniffer.
    EquipSaddle { consume: bool },
    /// Remove a saddle from an owned, saddled sniffer with shears.
    Unsaddle { damage_shears: bool, drop_saddle: bool },
    /// Mount an owned, saddled sniffer.
    Mount,
    /// Fall through to vanilla sniffer interaction.
    Pass,
}

/// Context passed into [`resolve_sniffer_interaction`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InteractContext {
    pub data: SnifferData,
    pub player_uuid: u128,
    pub alive: bool,
    pub is_baby: bool,
    pub is_creative: bool,
    pub is_tame_item: bool,
    pub is_shears: bool,
    pub is_saddle: bool,
}

/// Resolve right-click interaction on a sniffer matching `MixinSniffer.useTameItem`
/// plus saddle equipping for owned adult sniffers.
pub fn resolve_sniffer_interaction(ctx: InteractContext) -> InteractAction {
    if ctx.data.owner.is_none() {
        if ctx.is_tame_item {
            return InteractAction::TameAttempt {
                consume: !ctx.is_creative,
            };
        }
        return InteractAction::Pass;
    }

    if !ctx.data.is_owned_by(ctx.player_uuid) {
        return InteractAction::Pass;
    }

    if ctx.data.saddled {
        if ctx.is_shears {
            return InteractAction::Unsaddle {
                damage_shears: !ctx.is_creative,
                drop_saddle: true,
            };
        }
        return InteractAction::Mount;
    }

    if ctx.is_saddle && ctx.data.is_saddleable(ctx.alive, ctx.is_baby) {
        return InteractAction::EquipSaddle {
            consume: !ctx.is_creative,
        };
    }

    InteractAction::Pass
}

/// Split a `u64` deterministic seed value into a reproducible pseudo-random triple
/// `(lush_bool, purple_float, dark_bool)` matching upstream `getVariant` draw types.
pub fn variant_rolls_from_seed(seed: u64) -> (bool, f32, bool) {
    let mut x = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut next = || {
        x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        x ^ (x >> 31)
    };
    let lush = (next() & 1) == 1;
    let purple_u24 = (next() >> 40) as u32; // 24 bits in [0, 2^24)
    let purple = (purple_u24 as f32) / ((1u32 << 24) as f32);
    let dark = (next() & 1) == 1;
    (lush, purple, dark)
}

/// Split a `u64` value into a deterministic `nextInt(3)` roll in `0..3`.
pub fn tame_roll_from_seed(seed: u64) -> u32 {
    let mut x = seed.wrapping_add(0x517C_C1B7_2722_0A95);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    ((x ^ (x >> 31)) % (TAME_ONE_IN_N as u64)) as u32
}

/// Render human-readable variant summary for `/sussysniffers variant <name>`.
pub fn format_variant_info(variant: SnifferVariant) -> String {
    format!(
        "sussysniffers: variant={} scale={:.2} texture={}",
        variant.id(),
        variant.size(),
        variant.texture()
    )
}

/// Render human-readable mod summary for `/sussysniffers info`.
pub fn format_mod_info(tracked_sniffers: usize, tamed_count: usize, saddled_count: usize) -> String {
    format!(
        "sussysniffers: {} variants | tame_tag=#{} ({}) | diggable_tag=#{} | tracked={} (tamed={}, saddled={})",
        SnifferVariant::ALL.len(),
        TAME_ITEM_TAG,
        DEFAULT_TAME_ITEMS.join(", "),
        DIGGABLE_BLOCK_TAG,
        tracked_sniffers,
        tamed_count,
        saddled_count
    )
}
