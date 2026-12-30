//! Pure-Rust state machines for The Aether's Altar, Freezer, and Incubator.
//! Exact fuel burn times and recipes match The Aether 1.5.10 data packs.
//! Zero Horizon types.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MachineKind {
    Altar,
    Freezer,
    Incubator,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProcessingRecipe {
    pub input: &'static str,
    pub output: &'static str,
    pub output_count: u8,
    pub cooking_time: u32,
    pub experience: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RepairRecipe {
    pub item: &'static str,
    pub repair_time: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IncubationRecipe {
    pub egg_item: &'static str,
    pub moa_type: &'static str,
    pub incubation_time: u32,
}

/// Exact Altar fuel burn times (`data/aether/data_maps/item/altar_fuel.json`).
pub fn altar_fuel_time(item_id: &str) -> u32 {
    match item_id {
        "aether:ambrosium_shard" => 250,
        "aether:ambrosium_block" => 2500,
        _ => 0,
    }
}

/// Exact Freezer fuel burn times (`data/aether/data_maps/item/freezer_fuel.json`).
pub fn freezer_fuel_time(item_id: &str) -> u32 {
    match item_id {
        "aether:icestone" | "aether:icestone_stairs" | "aether:icestone_wall" => 400,
        "aether:icestone_slab" => 200,
        _ => 0,
    }
}

/// Exact Incubator fuel burn times (`data/aether/data_maps/item/incubator_fuel.json`).
pub fn incubator_fuel_time(item_id: &str) -> u32 {
    match item_id {
        "aether:ambrosium_torch" => 500,
        _ => 0,
    }
}

pub fn fuel_time(kind: MachineKind, item_id: &str) -> u32 {
    match kind {
        MachineKind::Altar => altar_fuel_time(item_id),
        MachineKind::Freezer => freezer_fuel_time(item_id),
        MachineKind::Incubator => incubator_fuel_time(item_id),
    }
}

/// Exact vanilla music discs in `data/aether/tags/item/accepted_music_discs.json`.
pub const ACCEPTED_MUSIC_DISCS: &[&str] = &[
    "minecraft:music_disc_11",
    "minecraft:music_disc_13",
    "minecraft:music_disc_blocks",
    "minecraft:music_disc_chirp",
    "minecraft:music_disc_far",
    "minecraft:music_disc_mall",
    "minecraft:music_disc_mellohi",
    "minecraft:music_disc_stal",
    "minecraft:music_disc_wait",
    "minecraft:music_disc_ward",
    "minecraft:music_disc_otherside",
];

pub fn is_accepted_music_disc(item_id: &str) -> bool {
    ACCEPTED_MUSIC_DISCS.contains(&item_id)
}

/// Exact Altar enchanting recipes (`aether:enchanting`).
/// Note: `aether_tune_enchanting` accepts the entire `#aether:accepted_music_discs` tag.
pub const ENCHANTING_RECIPES: &[ProcessingRecipe] = &[
    ProcessingRecipe { input: "aether:blue_berry", output: "aether:enchanted_berry", output_count: 1, cooking_time: 250, experience: 0.35 },
    ProcessingRecipe { input: "aether:golden_dart", output: "aether:enchanted_dart", output_count: 1, cooking_time: 50, experience: 0.15 },
    ProcessingRecipe { input: "aether:golden_dart_shooter", output: "aether:enchanted_dart_shooter", output_count: 1, cooking_time: 750, experience: 1.0 },
    ProcessingRecipe { input: "aether:gravitite_ore", output: "aether:enchanted_gravitite", output_count: 1, cooking_time: 750, experience: 1.0 },
    ProcessingRecipe { input: "aether:cold_aercloud", output: "aether:golden_aercloud", output_count: 1, cooking_time: 1000, experience: 0.1 },
    ProcessingRecipe { input: "aether:holystone", output: "aether:healing_stone", output_count: 1, cooking_time: 500, experience: 0.35 },
    ProcessingRecipe { input: "aether:quicksoil", output: "aether:quicksoil_glass", output_count: 1, cooking_time: 250, experience: 0.1 },
    ProcessingRecipe { input: "aether:skyroot_poison_bucket", output: "aether:skyroot_remedy_bucket", output_count: 1, cooking_time: 500, experience: 0.35 },
    ProcessingRecipe { input: "minecraft:music_disc_strad", output: "aether:music_disc_chinchilla", output_count: 1, cooking_time: 500, experience: 1.0 },
    ProcessingRecipe { input: "#aether:accepted_music_discs", output: "aether:music_disc_aether_tune", output_count: 1, cooking_time: 500, experience: 1.0 },
];

/// Exact Freezer recipes (`aether:freezing`).
pub const FREEZING_RECIPES: &[ProcessingRecipe] = &[
    ProcessingRecipe { input: "aether:cold_aercloud", output: "aether:blue_aercloud", output_count: 1, cooking_time: 400, experience: 0.1 },
    ProcessingRecipe { input: "minecraft:packed_ice", output: "minecraft:blue_ice", output_count: 1, cooking_time: 500, experience: 0.1 },
    ProcessingRecipe { input: "aether:skyroot_leaves", output: "aether:crystal_leaves", output_count: 1, cooking_time: 500, experience: 0.1 },
    ProcessingRecipe { input: "aether:music_disc_chinchilla", output: "aether:music_disc_high", output_count: 1, cooking_time: 500, experience: 1.0 },
    ProcessingRecipe { input: "minecraft:water_bucket", output: "minecraft:ice", output_count: 1, cooking_time: 200, experience: 0.1 },
    ProcessingRecipe { input: "aether:skyroot_water_bucket", output: "minecraft:ice", output_count: 1, cooking_time: 200, experience: 0.1 },
    ProcessingRecipe { input: "minecraft:lava_bucket", output: "minecraft:obsidian", output_count: 1, cooking_time: 200, experience: 0.1 },
    ProcessingRecipe { input: "minecraft:ice", output: "minecraft:packed_ice", output_count: 1, cooking_time: 300, experience: 0.1 },
    ProcessingRecipe { input: "aether:golden_pendant", output: "aether:ice_pendant", output_count: 1, cooking_time: 800, experience: 1.0 },
    ProcessingRecipe { input: "aether:iron_pendant", output: "aether:ice_pendant", output_count: 1, cooking_time: 800, experience: 1.0 },
    ProcessingRecipe { input: "aether:golden_ring", output: "aether:ice_ring", output_count: 1, cooking_time: 800, experience: 1.0 },
    ProcessingRecipe { input: "aether:iron_ring", output: "aether:ice_ring", output_count: 1, cooking_time: 800, experience: 1.0 },
];

/// Exact Incubator recipes (`aether:incubation`).
pub const INCUBATION_RECIPES: &[IncubationRecipe] = &[
    IncubationRecipe { egg_item: "aether:blue_moa_egg", moa_type: "aether:blue", incubation_time: 1000 },
    IncubationRecipe { egg_item: "aether:white_moa_egg", moa_type: "aether:white", incubation_time: 1000 },
    IncubationRecipe { egg_item: "aether:black_moa_egg", moa_type: "aether:black", incubation_time: 1000 },
];

/// Repair time lookup (`aether:repairing`).
pub fn find_repair_time(item_id: &str) -> Option<u32> {
    if item_id.starts_with("aether:skyroot_") && is_tool_suffix(item_id) {
        return Some(200);
    }
    if item_id.starts_with("aether:holystone_") && is_tool_suffix(item_id) {
        return Some(400);
    }
    if item_id.starts_with("aether:zanite_") && (is_tool_suffix(item_id) || is_armor_suffix(item_id)) {
        return Some(750);
    }
    if item_id.starts_with("aether:gravitite_") && (is_tool_suffix(item_id) || is_armor_suffix(item_id)) {
        return Some(1500);
    }
    if item_id.starts_with("aether:valkyrie_") && (is_tool_suffix(item_id) || is_armor_suffix(item_id) || item_id == "aether:valkyrie_lance") {
        return Some(1500);
    }
    if item_id.starts_with("minecraft:wooden_") || item_id.starts_with("minecraft:leather_") {
        return Some(200);
    }
    if item_id.starts_with("minecraft:stone_") || item_id.starts_with("minecraft:golden_") {
        return Some(400);
    }
    if item_id.starts_with("minecraft:iron_") {
        return Some(750);
    }
    if item_id.starts_with("minecraft:chainmail_") || item_id.starts_with("aether:chainmail_") {
        return Some(700);
    }
    if item_id.starts_with("minecraft:diamond_") || item_id == "aether:diamond_gloves" {
        return Some(1500);
    }
    if item_id.starts_with("minecraft:netherite_") || item_id == "aether:netherite_gloves" {
        return Some(2000);
    }
    match item_id {
        "minecraft:bow" | "minecraft:crossbow" | "aether:phoenix_bow" => Some(600),
        "minecraft:fishing_rod" | "minecraft:shield" | "aether:shield_of_repulsion" => Some(500),
        "aether:flaming_sword" | "aether:lightning_sword" | "aether:holy_sword" => Some(1200),
        "aether:vampire_blade" | "aether:pig_slayer" | "aether:hammer_of_kingbdogz" => Some(1200),
        "aether:candy_cane_sword" => Some(300),
        "aether:leather_gloves" => Some(200),
        "aether:golden_gloves" => Some(400),
        "aether:iron_gloves" => Some(750),
        _ => None,
    }
}

fn is_tool_suffix(id: &str) -> bool {
    id.ends_with("_sword")
        || id.ends_with("_pickaxe")
        || id.ends_with("_axe")
        || id.ends_with("_shovel")
        || id.ends_with("_hoe")
}

fn is_armor_suffix(id: &str) -> bool {
    id.ends_with("_helmet")
        || id.ends_with("_chestplate")
        || id.ends_with("_leggings")
        || id.ends_with("_boots")
        || id.ends_with("_gloves")
}

pub fn find_enchanting(input: &str) -> Option<&'static ProcessingRecipe> {
    if is_accepted_music_disc(input) {
        return ENCHANTING_RECIPES
            .iter()
            .find(|r| r.input == "#aether:accepted_music_discs");
    }
    ENCHANTING_RECIPES.iter().find(|r| r.input == input)
}

pub fn find_freezing(input: &str) -> Option<&'static ProcessingRecipe> {
    FREEZING_RECIPES.iter().find(|r| r.input == input)
}

pub fn find_incubation(egg: &str) -> Option<&'static IncubationRecipe> {
    INCUBATION_RECIPES.iter().find(|r| r.egg_item == egg)
}

/// Deterministic Altar/Freezer/Incubator simulation state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MachineState {
    pub kind: MachineKind,
    pub input: Option<(String, u32)>,
    pub fuel: Option<(String, u32)>,
    pub output: Option<(String, u32)>,
    pub lit_time: u32,
    pub lit_duration: u32,
    pub progress: u32,
    pub total_time: u32,
    pub input_damaged: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MachineEvent {
    None,
    Crafted { item: String, count: u32, xp_x100: u32 },
    Repaired { item: String },
    Hatched { moa_type: &'static str },
}

impl MachineState {
    pub fn new(kind: MachineKind) -> Self {
        Self {
            kind,
            input: None,
            fuel: None,
            output: None,
            lit_time: 0,
            lit_duration: 0,
            progress: 0,
            total_time: 0,
            input_damaged: false,
        }
    }

    /// Resolve the active recipe duration for the current input slot.
    pub fn active_total_time(&self) -> Option<u32> {
        let (input_id, _) = self.input.as_ref()?;
        match self.kind {
            MachineKind::Altar => {
                if self.input_damaged {
                    if let Some(t) = find_repair_time(input_id) {
                        return Some(t);
                    }
                }
                find_enchanting(input_id).map(|r| r.cooking_time)
            }
            MachineKind::Freezer => find_freezing(input_id).map(|r| r.cooking_time),
            MachineKind::Incubator => find_incubation(input_id).map(|r| r.incubation_time),
        }
    }

    fn can_accept_output(&self, out_id: &str, out_count: u32) -> bool {
        match &self.output {
            None => true,
            Some((existing, n)) => existing == out_id && n + out_count <= 64,
        }
    }

    /// Advance the machine by one server tick (20 ticks/sec).
    pub fn tick(&mut self) -> MachineEvent {
        let was_lit = self.lit_time > 0;
        if self.lit_time > 0 {
            self.lit_time -= 1;
        }

        let Some(total) = self.active_total_time() else {
            self.progress = 0;
            self.total_time = 0;
            return MachineEvent::None;
        };

        let input_id = self.input.as_ref().unwrap().0.clone();
        let can_run = match self.kind {
            MachineKind::Altar => {
                if self.input_damaged && find_repair_time(&input_id).is_some() {
                    self.can_accept_output(&input_id, 1)
                } else if let Some(r) = find_enchanting(&input_id) {
                    self.can_accept_output(r.output, u32::from(r.output_count))
                } else {
                    false
                }
            }
            MachineKind::Freezer => find_freezing(&input_id)
                .is_some_and(|r| self.can_accept_output(r.output, u32::from(r.output_count))),
            MachineKind::Incubator => find_incubation(&input_id).is_some(),
        };

        if !can_run {
            self.progress = 0;
            self.total_time = total;
            return MachineEvent::None;
        }

        // Consume fuel only when not already lit this tick (exact vanilla furnace timing:
        // a 500-tick fuel item burns for exactly 500 ticks, not 499).
        let mut lit_this_tick = was_lit;
        if !was_lit {
            if let Some((fuel_id, fuel_count)) = self.fuel.clone() {
                let burn = fuel_time(self.kind, &fuel_id);
                if burn > 0 && fuel_count > 0 {
                    self.lit_time = burn - 1;
                    self.lit_duration = burn;
                    lit_this_tick = true;
                    if fuel_count == 1 {
                        self.fuel = None;
                    } else {
                        self.fuel = Some((fuel_id, fuel_count - 1));
                    }
                }
            }
        }

        self.total_time = total;
        if !lit_this_tick {
            if self.progress > 0 {
                self.progress = self.progress.saturating_sub(2);
            }
            return MachineEvent::None;
        }

        self.progress += 1;
        if self.progress < total {
            return MachineEvent::None;
        }

        self.progress = 0;
        self.consume_one_input();

        match self.kind {
            MachineKind::Altar => {
                if self.input_damaged && find_repair_time(&input_id).is_some() {
                    self.input_damaged = false;
                    self.push_output(&input_id, 1);
                    MachineEvent::Repaired { item: input_id }
                } else if let Some(r) = find_enchanting(&input_id) {
                    self.push_output(r.output, u32::from(r.output_count));
                    MachineEvent::Crafted {
                        item: r.output.to_string(),
                        count: u32::from(r.output_count),
                        xp_x100: (r.experience * 100.0).round() as u32,
                    }
                } else {
                    MachineEvent::None
                }
            }
            MachineKind::Freezer => {
                if let Some(r) = find_freezing(&input_id) {
                    self.push_output(r.output, u32::from(r.output_count));
                    MachineEvent::Crafted {
                        item: r.output.to_string(),
                        count: u32::from(r.output_count),
                        xp_x100: (r.experience * 100.0).round() as u32,
                    }
                } else {
                    MachineEvent::None
                }
            }
            MachineKind::Incubator => {
                if let Some(r) = find_incubation(&input_id) {
                    MachineEvent::Hatched { moa_type: r.moa_type }
                } else {
                    MachineEvent::None
                }
            }
        }
    }

    fn consume_one_input(&mut self) {
        if let Some((id, count)) = self.input.take() {
            if count > 1 {
                self.input = Some((id, count - 1));
            }
        }
    }

    fn push_output(&mut self, id: &str, count: u32) {
        match &mut self.output {
            Some((existing, n)) if existing == id => *n += count,
            _ => self.output = Some((id.to_string(), count)),
        }
    }
}
