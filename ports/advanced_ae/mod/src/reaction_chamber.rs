//! Pure-Rust Reaction Chamber simulation state machine and recipe table.
//!
//! Matches `ReactionChamberEntity` constants (`MAX_POWER_STORAGE = 500_000` AE,
//! `MAX_TANK_CAPACITY = 16_000` mB, `MAX_PROCESSING_TIME = 200` ticks) and all
//! 19 `advanced_ae:reaction` recipes extracted from AdvancedAE-1.6.12-1.21.1.jar.

/// Internal energy buffer capacity of the Reaction Chamber (AE).
pub const MAX_POWER_STORAGE: u64 = 500_000;
/// Input/output fluid tank capacity of the Reaction Chamber (mB).
pub const MAX_TANK_CAPACITY: u32 = 16_000;
/// Processing cycle duration (ticks) when powered continuously.
pub const MAX_PROCESSING_TIME: u32 = 200;

/// Output kind produced by a Reaction Chamber recipe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReactionOutputKind {
    Item,
    Fluid,
}

/// A single item/tag ingredient requirement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItemIngredient {
    pub id_or_tag: &'static str,
    pub amount: u32,
}

/// Static definition of an `advanced_ae:reaction` recipe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReactionRecipe {
    pub id: &'static str,
    pub energy: u64,
    pub output_kind: ReactionOutputKind,
    pub output_id: &'static str,
    pub output_amount: u32,
    pub fluid_id: &'static str,
    pub fluid_amount: u32,
    pub inputs: &'static [ItemIngredient],
}

/// Exact table of all 19 Reaction Chamber recipes from Advanced AE 1.6.12.
pub const REACTION_RECIPES: &[ReactionRecipe] = &[
    ReactionRecipe {
        id: "certuscharger",
        energy: 1_300_000,
        output_kind: ReactionOutputKind::Item,
        output_id: "ae2:charged_certus_quartz_crystal",
        output_amount: 64,
        fluid_id: "minecraft:water",
        fluid_amount: 1000,
        inputs: &[ItemIngredient { id_or_tag: "ae2:certus_quartz_crystal", amount: 64 }],
    },
    ReactionRecipe {
        id: "chargedredstone",
        energy: 1_300_000,
        output_kind: ReactionOutputKind::Item,
        output_id: "appflux:charged_redstone",
        output_amount: 64,
        fluid_id: "minecraft:water",
        fluid_amount: 1000,
        inputs: &[ItemIngredient { id_or_tag: "appflux:redstone_crystal", amount: 64 }],
    },
    ReactionRecipe {
        id: "chippedbudding",
        energy: 200_000,
        output_kind: ReactionOutputKind::Item,
        output_id: "ae2:chipped_budding_quartz",
        output_amount: 8,
        fluid_id: "minecraft:water",
        fluid_amount: 1000,
        inputs: &[
            ItemIngredient { id_or_tag: "ae2:charged_certus_quartz_crystal", amount: 8 },
            ItemIngredient { id_or_tag: "ae2:damaged_budding_quartz", amount: 8 },
        ],
    },
    ReactionRecipe {
        id: "damagedbudding",
        energy: 100_000,
        output_kind: ReactionOutputKind::Item,
        output_id: "ae2:damaged_budding_quartz",
        output_amount: 8,
        fluid_id: "minecraft:water",
        fluid_amount: 1000,
        inputs: &[
            ItemIngredient { id_or_tag: "ae2:charged_certus_quartz_crystal", amount: 8 },
            ItemIngredient { id_or_tag: "ae2:quartz_block", amount: 8 },
        ],
    },
    ReactionRecipe {
        id: "entrocrystal",
        energy: 100_000,
        output_kind: ReactionOutputKind::Item,
        output_id: "extendedae:entro_crystal",
        output_amount: 64,
        fluid_id: "minecraft:water",
        fluid_amount: 500,
        inputs: &[
            ItemIngredient { id_or_tag: "extendedae:entro_dust", amount: 32 },
            ItemIngredient { id_or_tag: "ae2:fluix_crystal", amount: 32 },
        ],
    },
    ReactionRecipe {
        id: "entroingot",
        energy: 500_000,
        output_kind: ReactionOutputKind::Item,
        output_id: "extendedae:entro_ingot",
        output_amount: 64,
        fluid_id: "minecraft:water",
        fluid_amount: 500,
        inputs: &[
            ItemIngredient { id_or_tag: "extendedae:entro_dust", amount: 32 },
            ItemIngredient { id_or_tag: "minecraft:gold_ingot", amount: 32 },
            ItemIngredient { id_or_tag: "minecraft:lapis_lazuli", amount: 32 },
        ],
    },
    ReactionRecipe {
        id: "flawedbudding",
        energy: 300_000,
        output_kind: ReactionOutputKind::Item,
        output_id: "ae2:flawed_budding_quartz",
        output_amount: 8,
        fluid_id: "minecraft:water",
        fluid_amount: 1000,
        inputs: &[
            ItemIngredient { id_or_tag: "ae2:charged_certus_quartz_crystal", amount: 8 },
            ItemIngredient { id_or_tag: "ae2:chipped_budding_quartz", amount: 8 },
        ],
    },
    ReactionRecipe {
        id: "fluixcrystalfromdust",
        energy: 100_000,
        output_kind: ReactionOutputKind::Item,
        output_id: "ae2:fluix_crystal",
        output_amount: 64,
        fluid_id: "minecraft:water",
        fluid_amount: 500,
        inputs: &[
            ItemIngredient { id_or_tag: "ae2:charged_certus_quartz_crystal", amount: 32 },
            ItemIngredient { id_or_tag: "ae2:fluix_dust", amount: 32 },
        ],
    },
    ReactionRecipe {
        id: "fluixcrystals",
        energy: 200_000,
        output_kind: ReactionOutputKind::Item,
        output_id: "ae2:fluix_crystal",
        output_amount: 64,
        fluid_id: "minecraft:water",
        fluid_amount: 500,
        inputs: &[
            ItemIngredient { id_or_tag: "ae2:charged_certus_quartz_crystal", amount: 16 },
            ItemIngredient { id_or_tag: "minecraft:redstone", amount: 16 },
            ItemIngredient { id_or_tag: "minecraft:quartz", amount: 16 },
        ],
    },
    ReactionRecipe {
        id: "quantum_alloy",
        energy: 200_000,
        output_kind: ReactionOutputKind::Item,
        output_id: "advanced_ae:quantum_alloy",
        output_amount: 1,
        fluid_id: "advanced_ae:quantum_infusion_source",
        fluid_amount: 1000,
        inputs: &[
            ItemIngredient { id_or_tag: "minecraft:copper_ingot", amount: 4 },
            ItemIngredient { id_or_tag: "advanced_ae:shattered_singularity", amount: 4 },
            ItemIngredient { id_or_tag: "ae2:singularity", amount: 4 },
        ],
    },
    ReactionRecipe {
        id: "quantum_alloy_plate",
        energy: 1_000_000,
        output_kind: ReactionOutputKind::Item,
        output_id: "advanced_ae:quantum_alloy_plate",
        output_amount: 1,
        fluid_id: "advanced_ae:quantum_infusion_source",
        fluid_amount: 1000,
        inputs: &[
            ItemIngredient { id_or_tag: "advanced_ae:quantum_alloy", amount: 8 },
            ItemIngredient { id_or_tag: "minecraft:netherite_ingot", amount: 2 },
            ItemIngredient { id_or_tag: "minecraft:nether_star", amount: 1 },
        ],
    },
    ReactionRecipe {
        id: "quantum_infusion",
        energy: 20_000,
        output_kind: ReactionOutputKind::Fluid,
        output_id: "advanced_ae:quantum_infusion_source",
        output_amount: 1000,
        fluid_id: "minecraft:water",
        fluid_amount: 4000,
        inputs: &[ItemIngredient { id_or_tag: "advanced_ae:quantum_infused_dust", amount: 1 }],
    },
    ReactionRecipe {
        id: "quartzcrystal",
        energy: 50_000,
        output_kind: ReactionOutputKind::Item,
        output_id: "ae2:certus_quartz_crystal",
        output_amount: 64,
        fluid_id: "minecraft:water",
        fluid_amount: 500,
        inputs: &[
            ItemIngredient { id_or_tag: "ae2:charged_certus_quartz_crystal", amount: 16 },
            ItemIngredient { id_or_tag: "#c:dusts/certus_quartz", amount: 16 },
        ],
    },
    ReactionRecipe {
        id: "redstonecrystal",
        energy: 20_000,
        output_kind: ReactionOutputKind::Item,
        output_id: "appflux:redstone_crystal",
        output_amount: 64,
        fluid_id: "minecraft:water",
        fluid_amount: 500,
        inputs: &[
            ItemIngredient { id_or_tag: "minecraft:redstone_block", amount: 16 },
            ItemIngredient { id_or_tag: "ae2:fluix_crystal", amount: 16 },
            ItemIngredient { id_or_tag: "minecraft:glowstone_dust", amount: 16 },
        ],
    },
    ReactionRecipe {
        id: "shatteredsingularity",
        energy: 200_000,
        output_kind: ReactionOutputKind::Item,
        output_id: "advanced_ae:shattered_singularity",
        output_amount: 2,
        fluid_id: "minecraft:lava",
        fluid_amount: 100,
        inputs: &[
            ItemIngredient { id_or_tag: "ae2:singularity", amount: 1 },
            ItemIngredient { id_or_tag: "#c:dusts/ender_pearl", amount: 2 },
            ItemIngredient { id_or_tag: "ae2:sky_dust", amount: 2 },
        ],
    },
    ReactionRecipe {
        id: "singularity",
        energy: 1_000_000,
        output_kind: ReactionOutputKind::Item,
        output_id: "ae2:singularity",
        output_amount: 1,
        fluid_id: "minecraft:lava",
        fluid_amount: 100,
        inputs: &[ItemIngredient { id_or_tag: "ae2:matter_ball", amount: 64 }],
    },
    ReactionRecipe {
        id: "skybronze",
        energy: 200_000,
        output_kind: ReactionOutputKind::Item,
        output_id: "megacells:sky_bronze_ingot",
        output_amount: 64,
        fluid_id: "minecraft:lava",
        fluid_amount: 500,
        inputs: &[
            ItemIngredient { id_or_tag: "ae2:charged_certus_quartz_crystal", amount: 16 },
            ItemIngredient { id_or_tag: "minecraft:copper_ingot", amount: 16 },
            ItemIngredient { id_or_tag: "ae2:sky_stone_block", amount: 16 },
        ],
    },
    ReactionRecipe {
        id: "skyosmium",
        energy: 200_000,
        output_kind: ReactionOutputKind::Item,
        output_id: "megacells:sky_osmium_ingot",
        output_amount: 64,
        fluid_id: "minecraft:lava",
        fluid_amount: 500,
        inputs: &[
            ItemIngredient { id_or_tag: "ae2:charged_certus_quartz_crystal", amount: 16 },
            ItemIngredient { id_or_tag: "#c:ingots/osmium", amount: 16 },
            ItemIngredient { id_or_tag: "ae2:sky_stone_block", amount: 16 },
        ],
    },
    ReactionRecipe {
        id: "skysteel",
        energy: 200_000,
        output_kind: ReactionOutputKind::Item,
        output_id: "megacells:sky_steel_ingot",
        output_amount: 64,
        fluid_id: "minecraft:lava",
        fluid_amount: 500,
        inputs: &[
            ItemIngredient { id_or_tag: "ae2:charged_certus_quartz_crystal", amount: 16 },
            ItemIngredient { id_or_tag: "minecraft:iron_ingot", amount: 16 },
            ItemIngredient { id_or_tag: "ae2:sky_stone_block", amount: 16 },
        ],
    },
];

/// Look up a Reaction Chamber recipe by its short ID (e.g. `"quantum_alloy"`).
pub fn find_recipe(id: &str) -> Option<&'static ReactionRecipe> {
    let short = id.strip_prefix("advanced_ae:").unwrap_or(id);
    REACTION_RECIPES.iter().find(|r| r.id == short)
}

/// Live simulation state for one placed Reaction Chamber block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChamberState {
    pub energy: u64,
    pub fluid_id: Option<String>,
    pub fluid_amount: u32,
    pub output_fluid_id: Option<String>,
    pub output_fluid_amount: u32,
    pub active_recipe: Option<&'static str>,
    pub energy_spent: u64,
    pub progress: u32,
    pub completed_jobs: u64,
}

impl Default for ChamberState {
    fn default() -> Self {
        Self {
            energy: 0,
            fluid_id: None,
            fluid_amount: 0,
            output_fluid_id: None,
            output_fluid_amount: 0,
            active_recipe: None,
            energy_spent: 0,
            progress: 0,
            completed_jobs: 0,
        }
    }
}

/// Result of stepping a Reaction Chamber by one tick.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChamberTickOutcome {
    Idle,
    Working { progress: u32, max_progress: u32 },
    StalledNoEnergy,
    Completed { recipe_id: &'static str, output_id: &'static str, amount: u32, kind: ReactionOutputKind },
}

impl ChamberState {
    /// Insert energy up to `MAX_POWER_STORAGE`, returning the amount actually accepted.
    pub fn insert_energy(&mut self, amount: u64) -> u64 {
        let space = MAX_POWER_STORAGE.saturating_sub(self.energy);
        let accepted = amount.min(space);
        self.energy += accepted;
        accepted
    }

    /// Insert fluid up to `MAX_TANK_CAPACITY`, returning the amount accepted (mB).
    pub fn insert_fluid(&mut self, fluid_id: &str, amount: u32) -> u32 {
        if let Some(existing) = &self.fluid_id
            && existing != fluid_id
        {
            return 0;
        }
        let space = MAX_TANK_CAPACITY.saturating_sub(self.fluid_amount);
        let accepted = amount.min(space);
        if accepted > 0 {
            self.fluid_id = Some(fluid_id.to_string());
            self.fluid_amount += accepted;
        }
        accepted
    }

    /// Start processing `recipe` if sufficient input fluid is present and no job is active.
    pub fn start_recipe(&mut self, recipe: &'static ReactionRecipe) -> bool {
        if self.active_recipe.is_some() {
            return false;
        }
        let has_fluid = self.fluid_id.as_deref() == Some(recipe.fluid_id)
            && self.fluid_amount >= recipe.fluid_amount;
        if !has_fluid {
            return false;
        }
        if recipe.output_kind == ReactionOutputKind::Fluid {
            let compat = self.output_fluid_id.is_none()
                || self.output_fluid_id.as_deref() == Some(recipe.output_id);
            if !compat || self.output_fluid_amount.saturating_add(recipe.output_amount) > MAX_TANK_CAPACITY {
                return false;
            }
        }
        self.fluid_amount -= recipe.fluid_amount;
        if self.fluid_amount == 0 {
            self.fluid_id = None;
        }
        self.active_recipe = Some(recipe.id);
        self.energy_spent = 0;
        self.progress = 0;
        true
    }

    /// Whether the chamber is currently mid-reaction.
    pub fn is_working(&self) -> bool {
        self.active_recipe.is_some()
    }

    /// Advance the active reaction by one tick using up to `energy_per_tick` from the buffer.
    pub fn tick(&mut self, acceleration_cards: u32) -> ChamberTickOutcome {
        let Some(recipe_id) = self.active_recipe else {
            return ChamberTickOutcome::Idle;
        };
        let Some(recipe) = find_recipe(recipe_id) else {
            self.active_recipe = None;
            self.progress = 0;
            self.energy_spent = 0;
            return ChamberTickOutcome::Idle;
        };

        // Acceleration cards speed up the tick rate (1x base + 1x per card, capped at 5x).
        let speed = 1 + acceleration_cards.min(4);
        let remaining_energy = recipe.energy.saturating_sub(self.energy_spent);
        let step_energy = (recipe.energy / u64::from(MAX_PROCESSING_TIME)).max(1).saturating_mul(u64::from(speed));
        let draw = step_energy.min(remaining_energy);

        if draw > 0 && self.energy == 0 {
            return ChamberTickOutcome::StalledNoEnergy;
        }

        let paid = draw.min(self.energy);
        self.energy -= paid;
        self.energy_spent = self.energy_spent.saturating_add(paid);

        // Progress advances proportionally when energy is being supplied; 100% completion requires full energy.
        let energy_pct = ((self.energy_spent as u128) * u128::from(MAX_PROCESSING_TIME) / (recipe.energy.max(1) as u128)) as u32;
        self.progress = self.progress.saturating_add(speed).min(energy_pct.max(self.progress));

        if self.energy_spent >= recipe.energy && self.progress >= MAX_PROCESSING_TIME {
            if recipe.output_kind == ReactionOutputKind::Fluid {
                self.output_fluid_id = Some(recipe.output_id.to_string());
                self.output_fluid_amount = (self.output_fluid_amount + recipe.output_amount).min(MAX_TANK_CAPACITY);
            }
            self.active_recipe = None;
            self.energy_spent = 0;
            self.progress = 0;
            self.completed_jobs += 1;
            return ChamberTickOutcome::Completed {
                recipe_id: recipe.id,
                output_id: recipe.output_id,
                amount: recipe.output_amount,
                kind: recipe.output_kind,
            };
        }

        ChamberTickOutcome::Working {
            progress: self.progress,
            max_progress: MAX_PROCESSING_TIME,
        }
    }
}
