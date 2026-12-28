//! Pure-Rust Quantum Crafter simulation matching `QuantumCrafterEntity`.
//!
//! Exact constants from jar bytecode: `PATTERN_SLOTS = 9`, `MAX_POWER_STORAGE = 8_000` AE.

/// Number of pattern slots inside a Quantum Crafter.
pub const PATTERN_SLOTS: usize = 9;
/// Internal AE buffer capacity of a Quantum Crafter.
pub const MAX_POWER_STORAGE: u64 = 8_000;
/// Base AE energy consumed per completed craft operation.
pub const ENERGY_PER_CRAFT: u64 = 100;

/// One pattern slot configuration inside a Quantum Crafter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrafterSlot {
    pub pattern_id: Option<String>,
    pub enabled: bool,
    pub stock_limit: u32,
    pub current_stock: u32,
    pub recursive: bool,
    pub craft_amount: u32,
}

impl Default for CrafterSlot {
    fn default() -> Self {
        Self {
            pattern_id: None,
            enabled: true,
            stock_limit: 64,
            current_stock: 0,
            recursive: false,
            craft_amount: 1,
        }
    }
}

/// Full state of one placed Quantum Crafter block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuantumCrafterState {
    pub energy: u64,
    pub redstone_active: bool,
    pub slots: [CrafterSlot; PATTERN_SLOTS],
    pub total_crafts: u64,
}

impl Default for QuantumCrafterState {
    fn default() -> Self {
        Self {
            energy: 0,
            redstone_active: false,
            slots: std::array::from_fn(|_| CrafterSlot::default()),
            total_crafts: 0,
        }
    }
}

impl QuantumCrafterState {
    /// Insert AE up to `MAX_POWER_STORAGE`.
    pub fn insert_energy(&mut self, amount: u64) -> u64 {
        let space = MAX_POWER_STORAGE.saturating_sub(self.energy);
        let accepted = amount.min(space);
        self.energy += accepted;
        accepted
    }

    /// Number of slots currently holding a configured pattern.
    pub fn configured_slot_count(&self) -> usize {
        self.slots.iter().filter(|s| s.pattern_id.is_some()).count()
    }

    /// Run one autocraft cycle across all enabled slots that are below `stock_limit`.
    /// Returns the number of craft operations executed.
    pub fn tick_craft(&mut self) -> u32 {
        let mut executed = 0u32;
        for slot in &mut self.slots {
            if !slot.enabled || slot.pattern_id.is_none() {
                continue;
            }
            if slot.current_stock >= slot.stock_limit {
                continue;
            }
            if self.energy < ENERGY_PER_CRAFT {
                break;
            }
            self.energy -= ENERGY_PER_CRAFT;
            let added = slot.craft_amount.min(slot.stock_limit - slot.current_stock);
            slot.current_stock += added;
            self.total_crafts += 1;
            executed += 1;
        }
        executed
    }
}
