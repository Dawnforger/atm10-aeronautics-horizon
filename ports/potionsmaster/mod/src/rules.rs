//! Pure domain rules for PotionsMaster (zero Horizon types; unit-tested in tests/logic).

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "potionsmaster";

/// Duration of every OreSight potion in ticks (125 seconds at 20 TPS).
pub const ORE_SIGHT_DURATION_TICKS: i32 = 2500;

/// Search radius around the player in blocks (matches upstream Controller.distanceList[2]).
pub const ORE_SIGHT_RADIUS: i32 = 24;

/// Minimum ticks between automatic periodic OreSight rescans when stationary.
pub const SCAN_INTERVAL_TICKS: u32 = 20;

/// Squared horizontal distance a player must move to trigger an immediate rescan.
pub const RESCAN_MOVE_DIST_SQ: f64 = 4.0;

/// Blasting experience and cook time for calcinating OreSight powders.
pub const CALCINATE_XP: f32 = 0.1;
pub const CALCINATE_COOK_TICKS: i32 = 100;

/// Number of edges in a single wireframe block outline cube.
pub const EDGES_PER_BOX: usize = 12;

/// Small expansion around each block box to prevent z-fighting with ore faces.
pub const BOX_EXPAND: f64 = 0.002;

/// Mortar block bounding shape matching upstream `[3, 0, 3] -> [13, 5, 13]` in 1/16ths.
pub const MORTAR_SHAPE: [f64; 6] = [3.0 / 16.0, 0.0, 3.0 / 16.0, 13.0 / 16.0, 5.0 / 16.0, 13.0 / 16.0];

/// A single ATM10 Aeronautics OreSight definition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OreSpec {
    pub entry_name: &'static str,
    pub display_name: &'static str,
    pub ore_tag: &'static str,
    /// 24-bit RGB color (`0x00RRGGBB`), matching ATM10A `config/potionsmaster/*.json`.
    pub color_rgb: u32,
    /// Signed 32-bit Java ARGB color stored in the upstream config.
    pub java_color: i32,
    /// Upstream crafting ingredient item ID (vanilla or ATM10A mod item).
    pub recipe_item: &'static str,
    /// Vanilla ore block IDs used as fallback if `#c:ores/*` tags are incomplete.
    pub vanilla_blocks: &'static [&'static str],
}

impl OreSpec {
    /// Fully opaque packed ARGB color (`0xFFRRGGBB`) for world wireframe rendering.
    pub const fn argb(self, alpha: u8) -> u32 {
        ((alpha as u32) << 24) | (self.color_rgb & 0x00FF_FFFF)
    }

    /// Registry path for the base OreSight powder item.
    pub fn base_powder_path(&self) -> String {
        format!("{}_oresight_powder", self.entry_name)
    }

    /// Full namespaced ID for the base OreSight powder item.
    pub fn base_powder_id(&self) -> String {
        format!("{MOD_ID}:{}_oresight_powder", self.entry_name)
    }

    /// Full namespaced ID for the calcinated OreSight powder item.
    pub fn calcinated_powder_id(&self) -> String {
        format!("{MOD_ID}:calcinated_{}_oresight_powder", self.entry_name)
    }

    /// Full namespaced ID for the OreSight mob effect.
    pub fn effect_id(&self) -> String {
        format!("{MOD_ID}:{}_sight", self.entry_name)
    }

    /// Full namespaced ID for the OreSight potion.
    pub fn potion_id(&self) -> String {
        format!("{MOD_ID}:{}_sight_potion", self.entry_name)
    }

    /// Hex color string formatted as `#RRGGBB`.
    pub fn hex_color(&self) -> String {
        format!("#{:06X}", self.color_rgb & 0x00FF_FFFF)
    }
}

/// All 22 OreSight ore definitions matching ATM10 Aeronautics `config/potionsmaster/*.json`.
pub const ORES: &[OreSpec] = &[
    OreSpec {
        entry_name: "coal",
        display_name: "Coal",
        ore_tag: "c:ores/coal",
        color_rgb: 0x202020,
        java_color: -14671840,
        recipe_item: "minecraft:coal",
        vanilla_blocks: &["minecraft:coal_ore", "minecraft:deepslate_coal_ore"],
    },
    OreSpec {
        entry_name: "copper",
        display_name: "Copper",
        ore_tag: "c:ores/copper",
        color_rgb: 0xB7703A,
        java_color: -4755398,
        recipe_item: "minecraft:raw_copper",
        vanilla_blocks: &["minecraft:copper_ore", "minecraft:deepslate_copper_ore"],
    },
    OreSpec {
        entry_name: "iron",
        display_name: "Iron",
        ore_tag: "c:ores/iron",
        color_rgb: 0xE4C0AA,
        java_color: -1785686,
        recipe_item: "minecraft:raw_iron",
        vanilla_blocks: &["minecraft:iron_ore", "minecraft:deepslate_iron_ore"],
    },
    OreSpec {
        entry_name: "gold",
        display_name: "Gold",
        ore_tag: "c:ores/gold",
        color_rgb: 0xD4AF37,
        java_color: -2838729,
        recipe_item: "minecraft:raw_gold",
        vanilla_blocks: &[
            "minecraft:gold_ore",
            "minecraft:deepslate_gold_ore",
            "minecraft:nether_gold_ore",
        ],
    },
    OreSpec {
        entry_name: "redstone",
        display_name: "Redstone",
        ore_tag: "c:ores/redstone",
        color_rgb: 0xFF0000,
        java_color: -65536,
        recipe_item: "minecraft:redstone",
        vanilla_blocks: &["minecraft:redstone_ore", "minecraft:deepslate_redstone_ore"],
    },
    OreSpec {
        entry_name: "lapis",
        display_name: "Lapis Lazuli",
        ore_tag: "c:ores/lapis",
        color_rgb: 0x0000FF,
        java_color: -16776961,
        recipe_item: "minecraft:lapis_lazuli",
        vanilla_blocks: &["minecraft:lapis_ore", "minecraft:deepslate_lapis_ore"],
    },
    OreSpec {
        entry_name: "emerald",
        display_name: "Emerald",
        ore_tag: "c:ores/emerald",
        color_rgb: 0x00FF00,
        java_color: -16711936,
        recipe_item: "minecraft:emerald",
        vanilla_blocks: &["minecraft:emerald_ore", "minecraft:deepslate_emerald_ore"],
    },
    OreSpec {
        entry_name: "diamond",
        display_name: "Diamond",
        ore_tag: "c:ores/diamond",
        color_rgb: 0x3DDBE3,
        java_color: -12723229,
        recipe_item: "minecraft:diamond",
        vanilla_blocks: &["minecraft:diamond_ore", "minecraft:deepslate_diamond_ore"],
    },
    OreSpec {
        entry_name: "quartz",
        display_name: "Quartz",
        ore_tag: "c:ores/quartz",
        color_rgb: 0xFFFFFF,
        java_color: -1,
        recipe_item: "minecraft:quartz",
        vanilla_blocks: &["minecraft:nether_quartz_ore"],
    },
    OreSpec {
        entry_name: "netherite_scrap",
        display_name: "Netherite",
        ore_tag: "c:ores/netherite_scrap",
        color_rgb: 0xFFA500,
        java_color: -23296,
        recipe_item: "minecraft:netherite_scrap",
        vanilla_blocks: &["minecraft:ancient_debris"],
    },
    OreSpec {
        entry_name: "allthemodium",
        display_name: "Allthemodium",
        ore_tag: "c:ores/allthemodium",
        color_rgb: 0xFED95A,
        java_color: -75430,
        recipe_item: "allthemodium:raw_allthemodium",
        vanilla_blocks: &[],
    },
    OreSpec {
        entry_name: "aluminum",
        display_name: "Aluminum",
        ore_tag: "c:ores/aluminum",
        color_rgb: 0xE3E3E3,
        java_color: -1842205,
        recipe_item: "alltheores:raw_aluminum",
        vanilla_blocks: &[],
    },
    OreSpec {
        entry_name: "lead",
        display_name: "Lead",
        ore_tag: "c:ores/lead",
        color_rgb: 0x7C8CC6,
        java_color: -8614714,
        recipe_item: "alltheores:raw_lead",
        vanilla_blocks: &[],
    },
    OreSpec {
        entry_name: "nickel",
        display_name: "Nickel",
        ore_tag: "c:ores/nickel",
        color_rgb: 0xA9A984,
        java_color: -5658236,
        recipe_item: "alltheores:raw_nickel",
        vanilla_blocks: &[],
    },
    OreSpec {
        entry_name: "osmium",
        display_name: "Osmium",
        ore_tag: "c:ores/osmium",
        color_rgb: 0x0000CC,
        java_color: -16777012,
        recipe_item: "alltheores:raw_osmium",
        vanilla_blocks: &[],
    },
    OreSpec {
        entry_name: "platinum",
        display_name: "Platinum",
        ore_tag: "c:ores/platinum",
        color_rgb: 0xB5B5FF,
        java_color: -4868609,
        recipe_item: "alltheores:raw_platinum",
        vanilla_blocks: &[],
    },
    OreSpec {
        entry_name: "silver",
        display_name: "Silver",
        ore_tag: "c:ores/silver",
        color_rgb: 0xA4E0E7,
        java_color: -5971737,
        recipe_item: "alltheores:raw_silver",
        vanilla_blocks: &[],
    },
    OreSpec {
        entry_name: "tin",
        display_name: "Tin",
        ore_tag: "c:ores/tin",
        color_rgb: 0xF27273,
        java_color: -888205,
        recipe_item: "alltheores:raw_tin",
        vanilla_blocks: &[],
    },
    OreSpec {
        entry_name: "unobtainium",
        display_name: "Unobtainium",
        ore_tag: "c:ores/unobtainium",
        color_rgb: 0xD152E3,
        java_color: -3058973,
        recipe_item: "allthemodium:raw_unobtainium",
        vanilla_blocks: &[],
    },
    OreSpec {
        entry_name: "uranium",
        display_name: "Uranium",
        ore_tag: "c:ores/uranium",
        color_rgb: 0x7EE778,
        java_color: -8460424,
        recipe_item: "alltheores:raw_uranium",
        vanilla_blocks: &[],
    },
    OreSpec {
        entry_name: "vibranium",
        display_name: "Vibranium",
        ore_tag: "c:ores/vibranium",
        color_rgb: 0x26DE88,
        java_color: -14229880,
        recipe_item: "allthemodium:raw_vibranium",
        vanilla_blocks: &[],
    },
    OreSpec {
        entry_name: "zinc",
        display_name: "Zinc",
        ore_tag: "c:ores/zinc",
        color_rgb: 0xB5B575,
        java_color: -4868747,
        recipe_item: "alltheores:raw_zinc",
        vanilla_blocks: &[],
    },
];

/// Mapping of edible PotionsMaster cure items to the vanilla status effect they clear.
pub const CURE_ITEMS: &[(&str, &str)] = &[
    ("potionsmaster:bezoar", "minecraft:poison"),
    ("potionsmaster:gallbladder", "minecraft:mining_fatigue"),
    ("potionsmaster:activated_charcoal", "minecraft:wither"),
];

/// Tool items that remain in the crafting grid when used in a recipe.
pub const CRAFTING_REMAINDER_TOOLS: &[&str] = &[
    "potionsmaster:pestle",
    "potionsmaster:tile_mortar",
];

/// A discovered ore block ready for distance sorting and wireframe rendering.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OreHit {
    pub pos: [i32; 3],
    pub color_rgb: u32,
}

/// Validates a namespaced identifier string.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':')
        })
}

/// Looks up an ore entry by bare name (`"diamond"`), namespaced name (`"potionsmaster:diamond"`),
/// effect name (`"potionsmaster:diamond_sight"`), or alias (`"netherite"` -> `"netherite_scrap"`).
pub fn find_ore(query: &str) -> Option<&'static OreSpec> {
    let trimmed = query.trim();
    let stripped = trimmed
        .strip_prefix("potionsmaster:")
        .or_else(|| trimmed.strip_prefix("minecraft:"))
        .unwrap_or(trimmed);
    let normalized = stripped.strip_suffix("_sight").unwrap_or(stripped);
    let canonical = if normalized == "netherite" {
        "netherite_scrap"
    } else {
        normalized
    };
    ORES.iter().find(|spec| spec.entry_name == canonical)
}

/// Looks up an ore entry from a full or bare mob-effect ID (`"potionsmaster:iron_sight"`).
pub fn find_ore_by_effect_id(effect_id: &str) -> Option<&'static OreSpec> {
    let path = effect_id.strip_prefix("potionsmaster:")?;
    let ore_name = path.strip_suffix("_sight")?;
    ORES.iter().find(|spec| spec.entry_name == ore_name)
}

/// Looks up an ore entry from its calcinated powder reagent ID.
pub fn find_ore_by_calcinated_powder(item_id: &str) -> Option<&'static OreSpec> {
    let path = item_id.strip_prefix("potionsmaster:")?;
    let ore_name = path
        .strip_prefix("calcinated_")?
        .strip_suffix("_oresight_powder")?;
    ORES.iter().find(|spec| spec.entry_name == ore_name)
}

/// Returns the vanilla mob effect cured when consuming `item_id`, if any.
pub fn cured_effect(item_id: &str) -> Option<&'static str> {
    CURE_ITEMS
        .iter()
        .find(|(item, _)| *item == item_id)
        .map(|(_, effect)| *effect)
}

/// Returns true if `item_id` stays in the crafting grid after crafting.
pub fn is_crafting_tool(item_id: &str) -> bool {
    CRAFTING_REMAINDER_TOOLS.contains(&item_id)
}

/// Brewing conversion tier for an OreSight potion.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BrewTier {
    /// `minecraft:potion` (`minecraft:mundane`) + calcinated powder -> OreSight potion.
    Base,
    /// `minecraft:potion` (OreSight) + `minecraft:gunpowder` -> Splash OreSight potion.
    Splash,
    /// `minecraft:splash_potion` (OreSight) + `minecraft:dragon_breath` -> Lingering OreSight potion.
    Lingering,
}

/// All three brewing tiers emitted for every OreSight potion.
pub const BREW_TIERS: &[BrewTier] = &[BrewTier::Base, BrewTier::Splash, BrewTier::Lingering];

/// Returns the owning namespace (mod id) of a namespaced item ID.
pub fn item_namespace(item_id: &str) -> Option<&str> {
    item_id.split_once(':').map(|(ns, _)| ns)
}

/// Returns true when the ore's crafting reagent is a vanilla `minecraft:*` item.
pub fn is_vanilla_ore_recipe(spec: &OreSpec) -> bool {
    item_namespace(spec.recipe_item) == Some("minecraft")
}

/// Returns all 22 calcinated OreSight powder reagent item IDs.
pub fn all_calcinated_powder_ids() -> Vec<String> {
    ORES.iter().map(|spec| spec.calcinated_powder_id()).collect()
}

/// Builds the Horizon `data_pack_files` key (`recipe/minecraft:brewing/...`) for a brewing recipe.
/// Horizon's `Brewing::load` reads brewing recipes from `minecraft:brewing/*` overlay entries.
pub fn brewing_recipe_key(spec: &OreSpec, tier: BrewTier) -> String {
    let suffix = match tier {
        BrewTier::Base => "base",
        BrewTier::Splash => "splash",
        BrewTier::Lingering => "lingering",
    };
    format!("recipe/minecraft:brewing/{MOD_ID}_{}_sight_{suffix}", spec.entry_name)
}

/// Formats a MC 26.4.1 `minecraft:brewing` JSON document matching Horizon's `Brewing::load` schema.
pub fn brewing_recipe_json(spec: &OreSpec, tier: BrewTier) -> String {
    let potion_id = spec.potion_id();
    let (input_item, input_potion, reagent_item, output_item) = match tier {
        BrewTier::Base => (
            "minecraft:potion".to_string(),
            "minecraft:mundane".to_string(),
            spec.calcinated_powder_id(),
            "minecraft:potion",
        ),
        BrewTier::Splash => (
            "minecraft:potion".to_string(),
            potion_id.clone(),
            "minecraft:gunpowder".to_string(),
            "minecraft:splash_potion",
        ),
        BrewTier::Lingering => (
            "minecraft:splash_potion".to_string(),
            potion_id.clone(),
            "minecraft:dragon_breath".to_string(),
            "minecraft:lingering_potion",
        ),
    };
    format!(
        "{{\"type\":\"minecraft:brewing\",\"input\":{{\"item\":\"{input_item}\",\"potion_contents\":{{\"potions\":\"{input_potion}\"}}}},\"reagent\":{{\"item\":\"{reagent_item}\"}},\"output\":{{\"id\":\"{output_item}\",\"components\":{{\"minecraft:potion_contents\":{{\"potion\":\"{potion_id}\"}}}}}}}}"
    )
}

/// Builds the `data_pack_files` key for a cross-mod ore powder crafting recipe.
pub fn optional_powder_recipe_key(spec: &OreSpec) -> String {
    format!("recipe/{MOD_ID}:{}_oresight_powder", spec.entry_name)
}

/// Formats a MC 26.4.1 flat-ingredient shapeless recipe JSON for a cross-mod ore powder.
pub fn optional_powder_recipe_json(spec: &OreSpec) -> String {
    let base_id = spec.base_powder_id();
    let reagent = spec.recipe_item;
    format!(
        "{{\"type\":\"minecraft:crafting_shapeless\",\"category\":\"misc\",\"group\":\"{MOD_ID}:ore_powder\",\"ingredients\":[\"{MOD_ID}:pestle\",\"{MOD_ID}:tile_mortar\",\"minecraft:glowstone\",\"{MOD_ID}:ender_powder\",\"{reagent}\"],\"result\":{{\"id\":\"{base_id}\",\"count\":1}}}}"
    )
}

/// Resolves a PotionsMaster brewing output `(output_item, output_potion)` for a bottle + reagent.
pub fn resolve_brewing_step(
    input_item: &str,
    input_potion: &str,
    reagent_item: &str,
) -> Option<(&'static str, String)> {
    if input_item == "minecraft:potion" && input_potion == "minecraft:mundane" {
        let spec = find_ore_by_calcinated_powder(reagent_item)?;
        return Some(("minecraft:potion", spec.potion_id()));
    }
    if input_item == "minecraft:potion" && reagent_item == "minecraft:gunpowder" {
        let spec = find_ore_by_potion_id(input_potion)?;
        return Some(("minecraft:splash_potion", spec.potion_id()));
    }
    if input_item == "minecraft:splash_potion" && reagent_item == "minecraft:dragon_breath" {
        let spec = find_ore_by_potion_id(input_potion)?;
        return Some(("minecraft:lingering_potion", spec.potion_id()));
    }
    None
}

/// Looks up an ore entry from a full potion ID (`"potionsmaster:diamond_sight_potion"`).
pub fn find_ore_by_potion_id(potion_id: &str) -> Option<&'static OreSpec> {
    let path = potion_id.strip_prefix("potionsmaster:")?;
    let ore_name = path.strip_suffix("_sight_potion")?;
    ORES.iter().find(|spec| spec.entry_name == ore_name)
}

/// Resolves a PotionsMaster brewing output for `(input_potion_id, reagent_item_id)`.
pub fn resolve_brewing_output(input_potion: &str, reagent_item: &str) -> Option<String> {
    resolve_brewing_step("minecraft:potion", input_potion, reagent_item).map(|(_, p)| p)
}

/// Returns true if `block_id` matches one of the fallback vanilla ore block IDs for `spec`.
pub fn matches_vanilla_ore(spec: &OreSpec, block_id: &str) -> bool {
    spec.vanilla_blocks.contains(&block_id)
}

/// Computes the inclusive `[min, max]` block coordinates to scan around `player_pos`,
/// clamped to `[min_y, max_y - 1]`.
pub fn build_scan_bounds(
    player_pos: [f64; 3],
    radius: i32,
    min_y: i32,
    max_y: i32,
) -> ([i32; 3], [i32; 3]) {
    let px = player_pos[0].floor() as i32;
    let py = player_pos[1].floor() as i32;
    let pz = player_pos[2].floor() as i32;
    let r = radius.max(0);
    let y_hi_limit = max_y.saturating_sub(1);
    let y_min = py.saturating_sub(r).max(min_y);
    let y_max = py.saturating_add(r).min(y_hi_limit);
    (
        [px.saturating_sub(r), y_min, pz.saturating_sub(r)],
        [px.saturating_add(r), y_max, pz.saturating_add(r)],
    )
}

/// Decides whether the client should rerun the OreSight block scan this tick.
pub fn should_rescan(
    last_pos: Option<[f64; 3]>,
    last_ores: &[&'static str],
    current_pos: [f64; 3],
    current_ores: &[&'static str],
    ticks_since_scan: u32,
) -> bool {
    if current_ores.is_empty() {
        return false;
    }
    if last_ores != current_ores {
        return true;
    }
    let Some(prev) = last_pos else {
        return true;
    };
    let dx = current_pos[0] - prev[0];
    let dz = current_pos[2] - prev[2];
    let dy = current_pos[1] - prev[1];
    if dx * dx + dz * dz + dy * dy >= RESCAN_MOVE_DIST_SQ {
        return true;
    }
    ticks_since_scan >= SCAN_INTERVAL_TICKS
}

/// Computes the maximum number of wireframe block boxes that fit in remaining line capacity.
pub fn line_budget_to_max_boxes(used_lines: u32, line_capacity: u32) -> usize {
    (line_capacity.saturating_sub(used_lines) as usize) / EDGES_PER_BOX
}

/// Squared Euclidean distance from `origin` to the center of block `pos`.
pub fn dist_sq_to_block(origin: [f64; 3], pos: [i32; 3]) -> f64 {
    let dx = (pos[0] as f64 + 0.5) - origin[0];
    let dy = (pos[1] as f64 + 0.5) - origin[1];
    let dz = (pos[2] as f64 + 0.5) - origin[2];
    dx * dx + dy * dy + dz * dz
}

/// Sorts ore hits nearest-first (with deterministic `(x, y, z)` tie-breaking) and caps at `max_boxes`.
pub fn sort_and_cap_ores(origin: [f64; 3], hits: &mut Vec<OreHit>, max_boxes: usize) {
    hits.sort_by(|a, b| {
        let da = dist_sq_to_block(origin, a.pos);
        let db = dist_sq_to_block(origin, b.pos);
        da.total_cmp(&db).then_with(|| a.pos.cmp(&b.pos))
    });
    if hits.len() > max_boxes {
        hits.truncate(max_boxes);
    }
}

/// Returns the 12 wireframe edge segments of a unit block at `pos`, slightly expanded to avoid z-fighting.
pub fn cube_wireframe_edges(pos: [i32; 3]) -> [([f64; 3], [f64; 3]); EDGES_PER_BOX] {
    let x0 = pos[0] as f64 - BOX_EXPAND;
    let y0 = pos[1] as f64 - BOX_EXPAND;
    let z0 = pos[2] as f64 - BOX_EXPAND;
    let x1 = pos[0] as f64 + 1.0 + BOX_EXPAND;
    let y1 = pos[1] as f64 + 1.0 + BOX_EXPAND;
    let z1 = pos[2] as f64 + 1.0 + BOX_EXPAND;
    [
        // Bottom face
        ([x0, y0, z0], [x1, y0, z0]),
        ([x1, y0, z0], [x1, y0, z1]),
        ([x1, y0, z1], [x0, y0, z1]),
        ([x0, y0, z1], [x0, y0, z0]),
        // Top face
        ([x0, y1, z0], [x1, y1, z0]),
        ([x1, y1, z0], [x1, y1, z1]),
        ([x1, y1, z1], [x0, y1, z1]),
        ([x0, y1, z1], [x0, y1, z0]),
        // Vertical pillars
        ([x0, y0, z0], [x0, y1, z0]),
        ([x1, y0, z0], [x1, y1, z0]),
        ([x1, y0, z1], [x1, y1, z1]),
        ([x0, y0, z1], [x0, y1, z1]),
    ]
}

/// Formats a concise human-readable summary for `/potionsmaster info <ore>`.
pub fn format_ore_info(spec: &OreSpec) -> String {
    format!(
        "{} ({}) tag=#{} color={} duration={}t ({}s) powder={} calcinated={} potion={}",
        spec.display_name,
        spec.entry_name,
        spec.ore_tag,
        spec.hex_color(),
        ORE_SIGHT_DURATION_TICKS,
        ORE_SIGHT_DURATION_TICKS / 20,
        spec.base_powder_id(),
        spec.calcinated_powder_id(),
        spec.potion_id(),
    )
}
