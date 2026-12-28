//! Pure-Rust Quantum Armor rules, upgrade definitions, energy buffers, and damage absorption.
//!
//! Matches `UpgradeType`, `QuantumArmorBase`, `QuantumHelmet`, `QuantumChestplate`,
//! `QuantumLeggings`, `QuantumBoots`, and `AAELivingEntityEvents` from Advanced AE 1.6.12.

use crate::rules::AaeConfig;

/// Default purple ARGB tint color used by `QuantumArmorBase.DEFAULT_TINT_COLOR`.
pub const DEFAULT_TINT_COLOR: u32 = 0xFF8E_5AF7;

/// Armor equipment slots for the Quantum Armor set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ArmorSlot {
    Helmet,
    Chestplate,
    Leggings,
    Boots,
}

impl ArmorSlot {
    /// Item ID under `advanced_ae:`.
    pub fn item_id(self) -> &'static str {
        match self {
            ArmorSlot::Helmet => "advanced_ae:quantum_helmet",
            ArmorSlot::Chestplate => "advanced_ae:quantum_chestplate",
            ArmorSlot::Leggings => "advanced_ae:quantum_leggings",
            ArmorSlot::Boots => "advanced_ae:quantum_boots",
        }
    }

    /// Maximum AE energy buffer for this armor piece (from `Quantum*.java`).
    pub fn max_energy(self) -> u64 {
        match self {
            ArmorSlot::Helmet => 200_000_000,
            ArmorSlot::Chestplate => 300_000_000,
            ArmorSlot::Leggings => 250_000_000,
            ArmorSlot::Boots => 200_000_000,
        }
    }

    /// All four slots in canonical head-to-feet order.
    pub const ALL: [ArmorSlot; 4] = [
        ArmorSlot::Helmet,
        ArmorSlot::Chestplate,
        ArmorSlot::Leggings,
        ArmorSlot::Boots,
    ];

    /// Identify a Quantum Armor slot from an item ID.
    pub fn from_item_id(id: &str) -> Option<Self> {
        match id {
            "advanced_ae:quantum_helmet" => Some(ArmorSlot::Helmet),
            "advanced_ae:quantum_chestplate" => Some(ArmorSlot::Chestplate),
            "advanced_ae:quantum_leggings" => Some(ArmorSlot::Leggings),
            "advanced_ae:quantum_boots" => Some(ArmorSlot::Boots),
            _ => None,
        }
    }
}

/// Configuration setting style of an upgrade card.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingType {
    None,
    NumInput,
    Filter,
    NumAndFilter,
}

/// When an upgrade card consumes energy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApplicationType {
    Passive,
    PassiveUse,
    Buff,
}

/// All 24 Quantum Armor upgrade cards from `UpgradeType.java`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UpgradeType {
    WalkSpeed,
    SprintSpeed,
    StepAssist,
    JumpHeight,
    LavaImmunity,
    Flight,
    WaterBreathing,
    AutoFeed,
    AutoStock,
    Magnet,
    HpBuffer,
    Evasion,
    Regeneration,
    Strength,
    AttackSpeed,
    Luck,
    Reach,
    SwimSpeed,
    NightVision,
    FlightDrift,
    Charging,
    Workbench,
    PickCraft,
    Camo,
}

impl UpgradeType {
    pub const ALL: [UpgradeType; 24] = [
        UpgradeType::WalkSpeed,
        UpgradeType::SprintSpeed,
        UpgradeType::StepAssist,
        UpgradeType::JumpHeight,
        UpgradeType::LavaImmunity,
        UpgradeType::Flight,
        UpgradeType::WaterBreathing,
        UpgradeType::AutoFeed,
        UpgradeType::AutoStock,
        UpgradeType::Magnet,
        UpgradeType::HpBuffer,
        UpgradeType::Evasion,
        UpgradeType::Regeneration,
        UpgradeType::Strength,
        UpgradeType::AttackSpeed,
        UpgradeType::Luck,
        UpgradeType::Reach,
        UpgradeType::SwimSpeed,
        UpgradeType::NightVision,
        UpgradeType::FlightDrift,
        UpgradeType::Charging,
        UpgradeType::Workbench,
        UpgradeType::PickCraft,
        UpgradeType::Camo,
    ];

    /// Short canonical key (used in commands and config).
    pub fn key(self) -> &'static str {
        match self {
            UpgradeType::WalkSpeed => "walk_speed",
            UpgradeType::SprintSpeed => "sprint_speed",
            UpgradeType::StepAssist => "step_assist",
            UpgradeType::JumpHeight => "jump_height",
            UpgradeType::LavaImmunity => "lava_immunity",
            UpgradeType::Flight => "flight",
            UpgradeType::WaterBreathing => "water_breathing",
            UpgradeType::AutoFeed => "auto_feed",
            UpgradeType::AutoStock => "auto_stock",
            UpgradeType::Magnet => "magnet",
            UpgradeType::HpBuffer => "hp_buffer",
            UpgradeType::Evasion => "evasion",
            UpgradeType::Regeneration => "regeneration",
            UpgradeType::Strength => "strength",
            UpgradeType::AttackSpeed => "attack_speed",
            UpgradeType::Luck => "luck",
            UpgradeType::Reach => "reach",
            UpgradeType::SwimSpeed => "swim_speed",
            UpgradeType::NightVision => "night_vision",
            UpgradeType::FlightDrift => "flight_drift",
            UpgradeType::Charging => "charging",
            UpgradeType::Workbench => "workbench",
            UpgradeType::PickCraft => "pick_craft",
            UpgradeType::Camo => "camo",
        }
    }

    /// Card item ID under `advanced_ae:`.
    pub fn item_id(self) -> &'static str {
        match self {
            UpgradeType::WalkSpeed => "advanced_ae:walk_speed_card",
            UpgradeType::SprintSpeed => "advanced_ae:sprint_speed_card",
            UpgradeType::StepAssist => "advanced_ae:step_assist_card",
            UpgradeType::JumpHeight => "advanced_ae:jump_height_card",
            UpgradeType::LavaImmunity => "advanced_ae:lava_immunity_card",
            UpgradeType::Flight => "advanced_ae:flight_card",
            UpgradeType::WaterBreathing => "advanced_ae:water_breathing_card",
            UpgradeType::AutoFeed => "advanced_ae:auto_feeding_card",
            UpgradeType::AutoStock => "advanced_ae:auto_stock_card",
            UpgradeType::Magnet => "advanced_ae:magnet_card",
            UpgradeType::HpBuffer => "advanced_ae:hp_buffer_card",
            UpgradeType::Evasion => "advanced_ae:evasion_card",
            UpgradeType::Regeneration => "advanced_ae:regeneration_card",
            UpgradeType::Strength => "advanced_ae:strength_card",
            UpgradeType::AttackSpeed => "advanced_ae:attack_speed_card",
            UpgradeType::Luck => "advanced_ae:luck_card",
            UpgradeType::Reach => "advanced_ae:reach_card",
            UpgradeType::SwimSpeed => "advanced_ae:swim_speed_card",
            UpgradeType::NightVision => "advanced_ae:night_vision_card",
            UpgradeType::FlightDrift => "advanced_ae:flight_drift_card",
            UpgradeType::Charging => "advanced_ae:recharging_card",
            UpgradeType::Workbench => "advanced_ae:portable_workbench_card",
            UpgradeType::PickCraft => "advanced_ae:pick_craft_card",
            UpgradeType::Camo => "advanced_ae:camo_card",
        }
    }

    /// Energy cost per activation/tick (exact values from `UpgradeType.java`).
    pub fn cost(self) -> u64 {
        match self {
            UpgradeType::StepAssist
            | UpgradeType::AutoFeed
            | UpgradeType::AutoStock
            | UpgradeType::Magnet
            | UpgradeType::SwimSpeed => 5,
            UpgradeType::PickCraft => 1000,
            UpgradeType::Charging | UpgradeType::Workbench | UpgradeType::Camo => 0,
            _ => 10,
        }
    }

    pub fn setting_type(self) -> SettingType {
        match self {
            UpgradeType::WalkSpeed
            | UpgradeType::SprintSpeed
            | UpgradeType::StepAssist
            | UpgradeType::JumpHeight
            | UpgradeType::Flight
            | UpgradeType::Reach
            | UpgradeType::SwimSpeed
            | UpgradeType::FlightDrift => SettingType::NumInput,
            UpgradeType::AutoFeed | UpgradeType::AutoStock => SettingType::Filter,
            UpgradeType::Magnet => SettingType::NumAndFilter,
            _ => SettingType::None,
        }
    }

    pub fn application_type(self) -> ApplicationType {
        match self {
            UpgradeType::StepAssist
            | UpgradeType::JumpHeight
            | UpgradeType::LavaImmunity
            | UpgradeType::Flight
            | UpgradeType::WaterBreathing
            | UpgradeType::Workbench
            | UpgradeType::PickCraft => ApplicationType::PassiveUse,
            UpgradeType::HpBuffer
            | UpgradeType::Evasion
            | UpgradeType::Strength
            | UpgradeType::AttackSpeed
            | UpgradeType::Luck
            | UpgradeType::Reach
            | UpgradeType::NightVision
            | UpgradeType::FlightDrift => ApplicationType::Buff,
            _ => ApplicationType::Passive,
        }
    }

    /// Which armor slots accept this upgrade card (exact lists from `Quantum*.java`).
    pub fn allowed_slots(self) -> &'static [ArmorSlot] {
        match self {
            UpgradeType::WaterBreathing
            | UpgradeType::AutoFeed
            | UpgradeType::AutoStock
            | UpgradeType::Magnet
            | UpgradeType::Luck
            | UpgradeType::NightVision
            | UpgradeType::Workbench => &[ArmorSlot::Helmet],
            UpgradeType::Flight
            | UpgradeType::HpBuffer
            | UpgradeType::LavaImmunity
            | UpgradeType::Regeneration
            | UpgradeType::Strength
            | UpgradeType::AttackSpeed
            | UpgradeType::PickCraft => &[ArmorSlot::Chestplate],
            UpgradeType::WalkSpeed
            | UpgradeType::SprintSpeed
            | UpgradeType::SwimSpeed
            | UpgradeType::Reach => &[ArmorSlot::Leggings],
            UpgradeType::StepAssist
            | UpgradeType::JumpHeight
            | UpgradeType::Evasion
            | UpgradeType::FlightDrift => &[ArmorSlot::Boots],
            UpgradeType::Charging | UpgradeType::Camo => &ArmorSlot::ALL,
        }
    }

    pub fn can_install_in(self, slot: ArmorSlot) -> bool {
        self.allowed_slots().contains(&slot)
    }

    pub fn from_key(key: &str) -> Option<Self> {
        let lower = key.trim().to_ascii_lowercase();
        let short = lower.strip_prefix("advanced_ae:").unwrap_or(&lower);
        Self::ALL.iter().copied().find(|u| u.key() == short || u.item_id().ends_with(short))
    }

    pub fn from_item_id(id: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|u| u.item_id() == id)
    }
}

/// An installed upgrade slot entry on a Quantum Armor piece.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InstalledUpgrade {
    pub kind: UpgradeType,
    pub enabled: bool,
    pub setting: u32,
}

/// Pure-Rust state of a single Quantum Armor piece.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArmorPieceState {
    pub slot: ArmorSlot,
    pub energy: u64,
    pub tint_color: u32,
    pub upgrades: Vec<InstalledUpgrade>,
}

impl ArmorPieceState {
    pub fn new(slot: ArmorSlot) -> Self {
        Self {
            slot,
            energy: 0,
            tint_color: DEFAULT_TINT_COLOR,
            upgrades: Vec::new(),
        }
    }

    /// Charge up to `slot.max_energy()`, returning AE accepted.
    pub fn charge(&mut self, amount: u64) -> u64 {
        let space = self.slot.max_energy().saturating_sub(self.energy);
        let accepted = amount.min(space);
        self.energy += accepted;
        accepted
    }

    /// Drain up to `amount` AE if available.
    pub fn consume(&mut self, amount: u64) -> bool {
        if self.energy < amount {
            return false;
        }
        self.energy -= amount;
        true
    }

    /// Install an upgrade card if valid for this slot and not already installed.
    pub fn install(&mut self, kind: UpgradeType) -> bool {
        if !kind.can_install_in(self.slot) || self.upgrades.iter().any(|u| u.kind == kind) {
            return false;
        }
        self.upgrades.push(InstalledUpgrade {
            kind,
            enabled: true,
            setting: 1,
        });
        true
    }

    /// Toggle an installed upgrade on/off; returns the new state if present.
    pub fn toggle(&mut self, kind: UpgradeType) -> Option<bool> {
        let entry = self.upgrades.iter_mut().find(|u| u.kind == kind)?;
        entry.enabled = !entry.enabled;
        Some(entry.enabled)
    }

    /// Check whether `kind` is installed, enabled, and has enough energy for one activation.
    pub fn is_active(&self, kind: UpgradeType) -> bool {
        self.upgrades
            .iter()
            .any(|u| u.kind == kind && u.enabled && self.energy >= kind.cost())
    }
}

/// Complete 4-piece Quantum Armor loadout tracked for a player.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArmorLoadout {
    pub pieces: [ArmorPieceState; 4],
}

impl Default for ArmorLoadout {
    fn default() -> Self {
        Self {
            pieces: [
                ArmorPieceState::new(ArmorSlot::Helmet),
                ArmorPieceState::new(ArmorSlot::Chestplate),
                ArmorPieceState::new(ArmorSlot::Leggings),
                ArmorPieceState::new(ArmorSlot::Boots),
            ],
        }
    }
}

impl ArmorLoadout {
    pub fn piece(&self, slot: ArmorSlot) -> &ArmorPieceState {
        match slot {
            ArmorSlot::Helmet => &self.pieces[0],
            ArmorSlot::Chestplate => &self.pieces[1],
            ArmorSlot::Leggings => &self.pieces[2],
            ArmorSlot::Boots => &self.pieces[3],
        }
    }

    pub fn piece_mut(&mut self, slot: ArmorSlot) -> &mut ArmorPieceState {
        match slot {
            ArmorSlot::Helmet => &mut self.pieces[0],
            ArmorSlot::Chestplate => &mut self.pieces[1],
            ArmorSlot::Leggings => &mut self.pieces[2],
            ArmorSlot::Boots => &mut self.pieces[3],
        }
    }

    /// Total energy currently stored across all four armor pieces.
    pub fn total_energy(&self) -> u64 {
        self.pieces.iter().map(|p| p.energy).sum()
    }

    /// Charge all four pieces to maximum capacity.
    pub fn charge_all_full(&mut self) {
        for p in &mut self.pieces {
            p.energy = p.slot.max_energy();
        }
    }

    /// Check whether any piece has `kind` installed, enabled, and powered.
    pub fn is_upgrade_active(&self, kind: UpgradeType) -> bool {
        self.pieces.iter().any(|p| p.is_active(kind))
    }

    /// Try to consume energy for `kind` from the first piece carrying it enabled.
    pub fn consume_for(&mut self, kind: UpgradeType) -> bool {
        for p in &mut self.pieces {
            if p.upgrades.iter().any(|u| u.kind == kind && u.enabled) && p.consume(kind.cost()) {
                return true;
            }
        }
        false
    }

    /// Install an upgrade card into its first compatible slot.
    pub fn install_upgrade(&mut self, kind: UpgradeType) -> Option<ArmorSlot> {
        for &slot in kind.allowed_slots() {
            if self.piece_mut(slot).install(kind) {
                return Some(slot);
            }
        }
        None
    }

    /// Toggle an upgrade card across whichever slot currently holds it.
    pub fn toggle_upgrade(&mut self, kind: UpgradeType) -> Option<(ArmorSlot, bool)> {
        for &slot in &ArmorSlot::ALL {
            if let Some(state) = self.piece_mut(slot).toggle(kind) {
                return Some((slot, state));
            }
        }
        None
    }

    /// Compute damage absorbed by Quantum Armor (matches `percentageDamageAbsorption`, default 30%).
    ///
    /// Energy cost is 1000 AE per half-heart absorbed (1.0 damage).
    /// Returns `(remaining_damage, energy_drained)`.
    pub fn absorb_damage(&mut self, incoming: f32, cfg: &AaeConfig) -> (f32, u64) {
        if incoming <= 0.0 {
            return (0.0, 0);
        }
        let max_absorb = incoming * (cfg.percentage_damage_absorption.clamp(0, 100) as f32 / 100.0);
        let ae_per_dmg = 1000.0f64;
        let available = self.total_energy() as f64;
        let affordable = (available / ae_per_dmg) as f32;
        let absorbed = max_absorb.min(affordable);
        if absorbed <= 0.0 {
            return (incoming, 0);
        }
        let mut to_drain = (absorbed as f64 * ae_per_dmg).ceil() as u64;
        let mut drained = 0u64;
        for p in &mut self.pieces {
            if to_drain == 0 {
                break;
            }
            let take = p.energy.min(to_drain);
            p.energy -= take;
            to_drain -= take;
            drained += take;
        }
        ((incoming - absorbed).max(0.0), drained)
    }
}

/// Returns true if a fire/lava damage type should be negated by Lava Immunity.
pub fn is_lava_or_fire_damage(damage_type: &str) -> bool {
    matches!(
        damage_type,
        "minecraft:lava" | "minecraft:in_fire" | "minecraft:on_fire" | "minecraft:hot_floor"
    )
}

/// Check evasion roll (`roll_0_to_100` in `[0.0, 100.0)`) against `cfg.evasion_chance`.
pub fn check_evasion(roll_0_to_100: f64, cfg: &AaeConfig) -> bool {
    roll_0_to_100 < f64::from(cfg.evasion_chance.clamp(0, 100))
}
