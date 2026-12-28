//! Pure-Rust rules for Ars Additions' 12 rechargeable charms (zero Horizon types).
//!
//! All charge capacities, charging costs, titles, and descriptions match
//! `CharmRegistry$CharmType` and `data/ars_additions/recipe/imbuement_charging/*.json`
//! from `ars_additions-1.21.1-21.3.0.jar`.

use std::collections::HashMap;

/// All 12 charm types in Ars Additions.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CharmType {
    FireResistance,
    Undying,
    DispelProtection,
    FallPrevention,
    WaterBreathing,
    EnderMask,
    VoidProtection,
    SonicBoomProtection,
    WitherProtection,
    Golden,
    NightVision,
    PowderedSnowWalk,
}

impl CharmType {
    /// All charm variants in upstream enum declaration order.
    pub const ALL: [CharmType; 12] = [
        CharmType::FireResistance,
        CharmType::Undying,
        CharmType::DispelProtection,
        CharmType::FallPrevention,
        CharmType::WaterBreathing,
        CharmType::EnderMask,
        CharmType::VoidProtection,
        CharmType::SonicBoomProtection,
        CharmType::WitherProtection,
        CharmType::Golden,
        CharmType::NightVision,
        CharmType::PowderedSnowWalk,
    ];

    /// Short item path under `ars_additions:`.
    pub const fn path(self) -> &'static str {
        match self {
            CharmType::FireResistance => "fire_resistance_charm",
            CharmType::Undying => "undying_charm",
            CharmType::DispelProtection => "dispel_protection_charm",
            CharmType::FallPrevention => "fall_prevention_charm",
            CharmType::WaterBreathing => "water_breathing_charm",
            CharmType::EnderMask => "ender_mask_charm",
            CharmType::VoidProtection => "void_protection_charm",
            CharmType::SonicBoomProtection => "sonic_boom_protection_charm",
            CharmType::WitherProtection => "wither_protection_charm",
            CharmType::Golden => "golden_charm",
            CharmType::NightVision => "night_vision_charm",
            CharmType::PowderedSnowWalk => "powdered_snow_walk_charm",
        }
    }

    /// Full namespaced item id.
    pub const fn item_id(self) -> &'static str {
        match self {
            CharmType::FireResistance => "ars_additions:fire_resistance_charm",
            CharmType::Undying => "ars_additions:undying_charm",
            CharmType::DispelProtection => "ars_additions:dispel_protection_charm",
            CharmType::FallPrevention => "ars_additions:fall_prevention_charm",
            CharmType::WaterBreathing => "ars_additions:water_breathing_charm",
            CharmType::EnderMask => "ars_additions:ender_mask_charm",
            CharmType::VoidProtection => "ars_additions:void_protection_charm",
            CharmType::SonicBoomProtection => "ars_additions:sonic_boom_protection_charm",
            CharmType::WitherProtection => "ars_additions:wither_protection_charm",
            CharmType::Golden => "ars_additions:golden_charm",
            CharmType::NightVision => "ars_additions:night_vision_charm",
            CharmType::PowderedSnowWalk => "ars_additions:powdered_snow_walk_charm",
        }
    }

    /// Lookup a charm type from its full item id (`ars_additions:<charm>`).
    pub fn from_item_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|c| c.item_id() == id)
    }

    /// Maximum charges (`CharmRegistry$CharmType.maxCharges`).
    pub const fn max_charges(self) -> u32 {
        match self {
            CharmType::FireResistance => 1000,
            CharmType::Undying => 1,
            CharmType::DispelProtection => 3,
            CharmType::FallPrevention => 20,
            CharmType::WaterBreathing => 1000,
            CharmType::EnderMask => 100,
            CharmType::VoidProtection => 1,
            CharmType::SonicBoomProtection => 3,
            CharmType::WitherProtection => 10,
            CharmType::Golden => 1000,
            CharmType::NightVision => 20,
            CharmType::PowderedSnowWalk => 1000,
        }
    }

    /// Source cost per single charge restored (`costPerDamage` in `charm_charging` recipes / enum).
    pub const fn cost_per_charge(self) -> u32 {
        match self {
            CharmType::FireResistance => 5,
            CharmType::Undying => 2000,
            CharmType::DispelProtection => 1000,
            CharmType::FallPrevention => 20,
            CharmType::WaterBreathing => 5,
            CharmType::EnderMask => 10,
            CharmType::VoidProtection => 2000,
            CharmType::SonicBoomProtection => 1000,
            CharmType::WitherProtection => 100,
            CharmType::Golden => 5,
            CharmType::NightVision => 10,
            CharmType::PowderedSnowWalk => 5,
        }
    }

    /// Upstream display title (`page.ars_additions.<charm>.title`).
    pub const fn title(self) -> &'static str {
        match self {
            CharmType::FireResistance => "Emberward",
            CharmType::Undying => "Second Wind",
            CharmType::DispelProtection => "Unyielding Magic",
            CharmType::FallPrevention => "Featherlight",
            CharmType::WaterBreathing => "Ocean's Breath",
            CharmType::EnderMask => "Ender Serenity",
            CharmType::VoidProtection => "Void's Salvation",
            CharmType::SonicBoomProtection => "Resonant Shield",
            CharmType::WitherProtection => "Decay's End",
            CharmType::Golden => "Gilded Friendship",
            CharmType::NightVision => "Darkvision",
            CharmType::PowderedSnowWalk => "Snowstride",
        }
    }

    /// Cooldown in ticks between charge deductions for continuous protections.
    pub const fn cooldown_ticks(self) -> u64 {
        match self {
            CharmType::FireResistance => 20,
            CharmType::WaterBreathing => 20,
            CharmType::EnderMask => 100,
            CharmType::Golden => 100,
            CharmType::NightVision => 200,
            CharmType::PowderedSnowWalk => 20,
            CharmType::FallPrevention => 20,
            CharmType::DispelProtection => 20,
            CharmType::SonicBoomProtection => 10,
            CharmType::WitherProtection => 20,
            CharmType::Undying => 0,
            CharmType::VoidProtection => 20,
        }
    }
}

/// Charge state stored on a charm item stack (`CharmData`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CharmState {
    pub charm: CharmType,
    pub charges: u32,
}

impl CharmState {
    /// New charm at full charges.
    pub fn full(charm: CharmType) -> Self {
        Self { charm, charges: charm.max_charges() }
    }

    /// New charm with clamped charge count.
    pub fn with_charges(charm: CharmType, charges: u32) -> Self {
        Self { charm, charges: charges.min(charm.max_charges()) }
    }

    /// Whether the charm still has at least one charge.
    pub fn is_enabled(self) -> bool {
        self.charges > 0
    }

    /// Consume `amount` charges, saturating at zero. Returns `true` if the charm had enough charges.
    pub fn use_charges(&mut self, amount: u32) -> bool {
        if self.charges < amount {
            return false;
        }
        self.charges -= amount;
        true
    }

    /// Calculate how many charges can be restored given `available_source`.
    /// Returns `(charges_restored, source_spent)`.
    pub fn recharge(&mut self, available_source: u32) -> (u32, u32) {
        let missing = self.charm.max_charges().saturating_sub(self.charges);
        let cost = self.charm.cost_per_charge().max(1);
        let affordable = available_source / cost;
        let restored = missing.min(affordable);
        self.charges += restored;
        (restored, restored * cost)
    }

    /// Convert remaining charges into item durability damage (`max - charges`).
    pub fn to_damage(self) -> u32 {
        self.charm.max_charges().saturating_sub(self.charges)
    }

    /// Construct from item durability damage.
    pub fn from_damage(charm: CharmType, damage: u32) -> Self {
        Self { charm, charges: charm.max_charges().saturating_sub(damage) }
    }

    /// Total source needed to recharge from current charges to full.
    pub fn full_recharge_cost(self) -> u32 {
        let missing = self.charm.max_charges().saturating_sub(self.charges);
        missing * self.charm.cost_per_charge()
    }
}

/// Whether `damage_type` is fire-based damage blocked by `FireResistance` charm.
pub fn is_fire_damage(damage_type: &str) -> bool {
    matches!(
        damage_type,
        "minecraft:in_fire"
            | "minecraft:on_fire"
            | "minecraft:lava"
            | "minecraft:hot_floor"
            | "minecraft:fireball"
            | "minecraft:unattributed_fireball"
            | "minecraft:campfire"
    )
}

/// Whether `damage_type` is Warden sonic boom damage blocked by `SonicBoomProtection` charm.
pub fn is_sonic_boom_damage(damage_type: &str) -> bool {
    damage_type == "minecraft:sonic_boom"
}

/// Whether `damage_type` is void damage intercepted by `VoidProtection` charm.
pub fn is_void_damage(damage_type: &str) -> bool {
    matches!(damage_type, "minecraft:out_of_world" | "minecraft:fell_out_of_world")
}

/// Whether `damage_type` is fall damage intercepted by `FallPrevention` charm.
pub fn is_fall_damage(damage_type: &str) -> bool {
    matches!(damage_type, "minecraft:fall" | "minecraft:stalagmite")
}

/// Whether `effect_id` is blocked by `WitherProtection` charm.
pub fn is_wither_effect(effect_id: &str) -> bool {
    effect_id == "minecraft:wither"
}

/// Whether `mob_kind` is pacified by `EnderMask` charm.
pub fn is_enderman(mob_kind: &str) -> bool {
    mob_kind == "minecraft:enderman"
}

/// Whether `mob_kind` is pacified by `Golden` charm.
pub fn is_piglin(mob_kind: &str) -> bool {
    mob_kind == "minecraft:piglin"
}

/// Which charm, if any, blocks a given incoming damage type.
pub fn charm_for_damage(damage_type: &str) -> Option<CharmType> {
    if is_fire_damage(damage_type) {
        Some(CharmType::FireResistance)
    } else if is_sonic_boom_damage(damage_type) {
        Some(CharmType::SonicBoomProtection)
    } else if is_void_damage(damage_type) {
        Some(CharmType::VoidProtection)
    } else {
        None
    }
}

/// Which charm, if any, pacifies a targeting mob.
pub fn charm_for_mob_target(mob_kind: &str) -> Option<CharmType> {
    if is_enderman(mob_kind) {
        Some(CharmType::EnderMask)
    } else if is_piglin(mob_kind) {
        Some(CharmType::Golden)
    } else {
        None
    }
}

/// Per-player, per-charm cooldown manager (`CharmRegistry.cooldowns`).
#[derive(Default, Debug)]
pub struct CooldownTracker {
    ready_at: HashMap<(u128, CharmType), u64>,
}

impl CooldownTracker {
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether the charm can consume a charge on `tick`.
    pub fn is_ready(&self, player: u128, charm: CharmType, tick: u64) -> bool {
        self.ready_at.get(&(player, charm)).copied().unwrap_or(0) <= tick
    }

    /// Record that a charge was just consumed on `tick`.
    pub fn trigger(&mut self, player: u128, charm: CharmType, tick: u64) {
        let cd = charm.cooldown_ticks();
        if cd > 0 {
            self.ready_at.insert((player, charm), tick.saturating_add(cd));
        }
    }

    /// Clear all cooldowns for a disconnected player.
    pub fn clear_player(&mut self, player: u128) {
        self.ready_at.retain(|(p, _), _| *p != player);
    }
}
