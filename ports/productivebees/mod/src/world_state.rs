//! Server-side world state tracking placed Productive Bees hives, machines, and solitary nests.
//!
//! Uses `BTreeMap` for 100% deterministic iteration ordering.

use crate::rules::genetics::BeeGenome;
use crate::rules::machines::{
    BeeOccupant, BreedingChamberState, CentrifugeState, CentrifugeTier, HiveCycleOutput, HiveState,
    HoneyGeneratorState, IncubatorState, UpgradeKind,
};
use crate::rules::{is_advanced_hive, is_expansion_box, is_solitary_nest};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;

/// Canonical world coordinate key `(dimension_id, [x, y, z])`.
pub type WorldPos = (String, [i32; 3]);

/// Aggregated runtime world state for Productive Bees.
#[derive(Default)]
pub struct WorldState {
    inner: Mutex<WorldStateInner>,
}

#[derive(Default)]
struct WorldStateInner {
    hives: BTreeMap<WorldPos, HiveState>,
    expansion_boxes: BTreeSet<WorldPos>,
    centrifuges: BTreeMap<WorldPos, CentrifugeState>,
    breeding_chambers: BTreeMap<WorldPos, BreedingChamberState>,
    incubators: BTreeMap<WorldPos, IncubatorState>,
    generators: BTreeMap<WorldPos, HoneyGeneratorState>,
    nests: BTreeMap<WorldPos, u32>,
    tick_accum: u32,
    total_cycles_completed: u64,
    total_combs_produced: u64,
}

impl WorldState {
    fn lock(&self) -> std::sync::MutexGuard<'_, WorldStateInner> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Track a newly placed Productive Bees block.
    pub fn on_place(&self, dim: &str, pos: [i32; 3], block_id: &str) {
        let mut s = self.lock();
        let key = (dim.to_string(), pos);
        let short = block_id.strip_prefix("productivebees:").unwrap_or(block_id);
        if is_advanced_hive(short) {
            let expanded = s
                .expansion_boxes
                .contains(&(dim.to_string(), [pos[0], pos[1] + 1, pos[2]]));
            s.hives
                .entry(key)
                .or_insert_with(|| HiveState::new(expanded, short == "dragon_egg_hive"));
        } else if is_expansion_box(short) {
            s.expansion_boxes.insert(key);
            let below = (dim.to_string(), [pos[0], pos[1] - 1, pos[2]]);
            if let Some(hive) = s.hives.get_mut(&below) {
                hive.expanded = true;
            }
        } else if short == "centrifuge" {
            s.centrifuges
                .entry(key)
                .or_insert_with(|| CentrifugeState::new(CentrifugeTier::Standard));
        } else if short == "powered_centrifuge" {
            s.centrifuges
                .entry(key)
                .or_insert_with(|| CentrifugeState::new(CentrifugeTier::Powered));
        } else if short == "heated_centrifuge" {
            s.centrifuges
                .entry(key)
                .or_insert_with(|| CentrifugeState::new(CentrifugeTier::Heated));
        } else if short == "breeding_chamber" {
            s.breeding_chambers.entry(key).or_default();
        } else if short == "incubator" {
            s.incubators.entry(key).or_default();
        } else if short == "honey_generator" {
            s.generators.entry(key).or_default();
        } else if is_solitary_nest(short) {
            s.nests.entry(key).or_insert(0);
        }
    }

    /// Clean up state when a block is broken.
    pub fn on_break(&self, dim: &str, pos: [i32; 3], block_id: &str) {
        let mut s = self.lock();
        let key = (dim.to_string(), pos);
        s.hives.remove(&key);
        s.expansion_boxes.remove(&key);
        s.centrifuges.remove(&key);
        s.breeding_chambers.remove(&key);
        s.incubators.remove(&key);
        s.generators.remove(&key);
        s.nests.remove(&key);
        if is_expansion_box(block_id) {
            let below = (dim.to_string(), [pos[0], pos[1] - 1, pos[2]]);
            if let Some(hive) = s.hives.get_mut(&below) {
                hive.expanded = false;
            }
        }
    }

    /// Ensure a hive entry exists and return a snapshot string (or interact with held item).
    pub fn interact_hive(
        &self,
        dim: &str,
        pos: [i32; 3],
        block_id: &str,
        held_item: Option<&str>,
    ) -> String {
        let mut s = self.lock();
        let short = block_id.strip_prefix("productivebees:").unwrap_or(block_id);
        let key = (dim.to_string(), pos);
        let hive = s
            .hives
            .entry(key)
            .or_insert_with(|| HiveState::new(false, short == "dragon_egg_hive"));

        if let Some(item) = held_item {
            if let Some(upg) = UpgradeKind::from_id(item) {
                if hive.install_upgrade(upg) {
                    return format!(
                        "Installed {} ({}/{})",
                        item,
                        hive.upgrades.len(),
                        crate::rules::machines::MAX_UPGRADE_SLOTS
                    );
                }
                return "Hive upgrade slots full (4/4).".to_string();
            }
            if matches!(
                item,
                "productivebees:bee_cage" | "productivebees:sturdy_bee_cage"
            ) {
                if let Some(bee) = hive.pop_bee() {
                    return format!("Extracted {} from hive ({}/{}).", bee.species, hive.occupants.len(), hive.capacity());
                }
                let ok = hive.add_bee(BeeOccupant::new("iron", BeeGenome::default()));
                return if ok {
                    format!("Inserted bee into hive ({}/{}).", hive.occupants.len(), hive.capacity())
                } else {
                    format!("Hive is full ({}/{}).", hive.occupants.len(), hive.capacity())
                };
            }
            if item == "productivebees:honey_treat" && hive.stored_combs > 0 {
                let take = hive.stored_combs;
                hive.stored_combs = 0;
                return format!("Collected {} stored comb(s) from hive.", take);
            }
        }
        format!(
            "Hive [{}] bees={}/{} expanded={} upgrades={} honey={}/5 stored_combs={}",
            short,
            hive.occupants.len(),
            hive.capacity(),
            hive.expanded,
            hive.upgrades.len(),
            hive.honey_level,
            hive.stored_combs
        )
    }

    /// Inspect or load a centrifuge.
    pub fn interact_centrifuge(
        &self,
        dim: &str,
        pos: [i32; 3],
        block_id: &str,
        held_item: Option<&str>,
    ) -> String {
        let mut s = self.lock();
        let short = block_id.strip_prefix("productivebees:").unwrap_or(block_id);
        let tier = match short {
            "powered_centrifuge" => CentrifugeTier::Powered,
            "heated_centrifuge" => CentrifugeTier::Heated,
            _ => CentrifugeTier::Standard,
        };
        let c = s
            .centrifuges
            .entry((dim.to_string(), pos))
            .or_insert_with(|| CentrifugeState::new(tier));
        if let Some(item) = held_item {
            if let Some(upg) = UpgradeKind::from_id(item) {
                if c.upgrades.len() < crate::rules::machines::MAX_UPGRADE_SLOTS {
                    c.upgrades.push(upg);
                    return format!("Installed {} in centrifuge ({}/4).", item, c.upgrades.len());
                }
                return "Centrifuge upgrade slots full (4/4).".to_string();
            }
            if item.contains("honeycomb_") {
                c.input_count = c.input_count.saturating_add(1);
                return format!("Loaded comb into {} (queued={}).", short, c.input_count);
            }
        }
        format!(
            "{} queued={} progress={} honey={}mB/{}mB energy={}FE/{}FE upgrades={}/4",
            short,
            c.input_count,
            c.progress,
            c.honey_mb,
            c.honey_capacity,
            c.energy_fe,
            c.energy_capacity,
            c.upgrades.len()
        )
    }

    /// Inspect or interact with a breeding chamber, incubator, honey generator, utility machine, or solitary nest.
    pub fn interact_block(
        &self,
        dim: &str,
        pos: [i32; 3],
        block_id: &str,
        held_item: Option<&str>,
    ) -> Option<String> {
        let mut s = self.lock();
        let short = block_id.strip_prefix("productivebees:").unwrap_or(block_id);
        let key = (dim.to_string(), pos);
        match short {
            "breeding_chamber" => {
                let b = s.breeding_chambers.entry(key).or_default();
                if let Some(item) = held_item {
                    if let Some(upg) = UpgradeKind::from_id(item) {
                        return if b.upgrades.len() < crate::rules::machines::MAX_UPGRADE_SLOTS {
                            b.upgrades.push(upg);
                            Some(format!("Installed {item} in breeding chamber ({}/4).", b.upgrades.len()))
                        } else {
                            Some("Breeding chamber upgrade slots full (4/4).".to_string())
                        };
                    }
                    if item == "productivebees:honey_treat" {
                        b.treats = b.treats.saturating_add(1);
                        return Some(format!("Loaded honey treat into breeding chamber (treats={}).", b.treats));
                    }
                    if matches!(item, "productivebees:bee_cage" | "productivebees:sturdy_bee_cage") {
                        if b.parent1.is_none() {
                            b.parent1 = Some("ender".to_string());
                            return Some("Loaded parent 1 into breeding chamber.".to_string());
                        }
                        if b.parent2.is_none() {
                            b.parent2 = Some("lapis".to_string());
                            return Some("Loaded parent 2 into breeding chamber.".to_string());
                        }
                        b.empty_cages = b.empty_cages.saturating_add(1);
                        return Some(format!("Loaded empty cage into breeding chamber (cages={}).", b.empty_cages));
                    }
                }
                Some(format!(
                    "Breeding Chamber: p1={:?} p2={:?} treats={} cages={} progress={}/{}t energy={}FE/{}FE upgrades={}/4",
                    b.parent1,
                    b.parent2,
                    b.treats,
                    b.empty_cages,
                    b.progress,
                    b.processing_time(),
                    b.energy_fe,
                    b.energy_capacity,
                    b.upgrades.len()
                ))
            }
            "incubator" => {
                let i = s.incubators.entry(key).or_default();
                if let Some(item) = held_item {
                    if let Some(upg) = UpgradeKind::from_id(item) {
                        return if i.upgrades.len() < crate::rules::machines::MAX_UPGRADE_SLOTS {
                            i.upgrades.push(upg);
                            Some(format!("Installed {item} in incubator ({}/4).", i.upgrades.len()))
                        } else {
                            Some("Incubator upgrade slots full (4/4).".to_string())
                        };
                    }
                    if item == "productivebees:honey_treat" {
                        i.treats = i.treats.saturating_add(1);
                        return Some(format!(
                            "Loaded honey treat into incubator ({}/{}).",
                            i.treats,
                            crate::rules::genetics::config::INCUBATOR_TREAT_USE
                        ));
                    }
                    if matches!(item, "productivebees:bee_cage" | "productivebees:sturdy_bee_cage") {
                        i.has_baby_bee = true;
                        return Some("Placed baby bee into BaBee Incubator.".to_string());
                    }
                }
                Some(format!(
                    "BaBee Incubator: has_baby={} treats={}/{} progress={}/{}t energy={}FE/{}FE upgrades={}/4",
                    i.has_baby_bee,
                    i.treats,
                    crate::rules::genetics::config::INCUBATOR_TREAT_USE,
                    i.progress,
                    i.processing_time(),
                    i.energy_fe,
                    i.energy_capacity,
                    i.upgrades.len()
                ))
            }
            "honey_generator" => {
                let g = s.generators.entry(key).or_default();
                if let Some(item) = held_item {
                    if let Some(upg) = UpgradeKind::from_id(item) {
                        return if g.upgrades.len() < crate::rules::machines::MAX_UPGRADE_SLOTS {
                            g.upgrades.push(upg);
                            Some(format!("Installed {item} in honey generator ({}/4).", g.upgrades.len()))
                        } else {
                            Some("Honey generator upgrade slots full (4/4).".to_string())
                        };
                    }
                    if item == "productivebees:honey_bucket" {
                        g.honey_mb = (g.honey_mb + 1000).min(g.honey_capacity);
                        return Some(format!("Added 1000mB honey ({}mB/{}mB).", g.honey_mb, g.honey_capacity));
                    }
                    if item == "minecraft:honey_bottle" {
                        g.honey_mb = (g.honey_mb + 250).min(g.honey_capacity);
                        return Some(format!("Added 250mB honey ({}mB/{}mB).", g.honey_mb, g.honey_capacity));
                    }
                }
                Some(format!(
                    "Honey Generator: honey={}mB/{}mB energy={}FE/{}FE rate={}FE/t ({}mB/t) upgrades={}/4",
                    g.honey_mb,
                    g.honey_capacity,
                    g.energy_fe,
                    g.energy_capacity,
                    g.fe_per_tick(),
                    g.honey_per_tick(),
                    g.upgrades.len()
                ))
            }
            "bottler" => Some("Bottler: inserts honey fluid into bottles/treats and crushes bees into gene bottles.".to_string()),
            "feeder" => Some("Feeding Slab: holds flower blocks/items for nearby Advanced Beehives.".to_string()),
            "catcher" => Some(format!(
                "Bee Catcher: captures nearby bees inside {}m radius (expandable with Range Upgrades).",
                crate::rules::machines::catcher_radius(&[])
            )),
            "gene_indexer" => Some("Gene Indexer: stores and automatically combines matching gene samples up to 100% purity.".to_string()),
            "cryo_stasis" => Some("Cryo Stasis: preserves caged bees safely without ticking.".to_string()),
            _ if is_solitary_nest(short) => {
                let cd = s.nests.entry(key).or_insert(0);
                Some(format!("Solitary Nest [{}]: repopulate cooldown={}t", short, *cd))
            }
            _ => None,
        }
    }

    /// Advance all active hives/machines/nests every 20 server ticks.
    pub fn server_tick(&self, is_night: bool, raining: bool, thundering: bool) -> Vec<(WorldPos, HiveCycleOutput)> {
        let mut s = self.lock();
        s.tick_accum += 1;
        if s.tick_accum < 20 {
            return Vec::new();
        }
        let step = s.tick_accum;
        s.tick_accum = 0;

        let seed = s.total_cycles_completed.wrapping_add(1337);
        let mut produced = Vec::new();

        for (pos, hive) in &mut s.hives {
            for out in hive.tick(step, is_night, raining, thundering, seed) {
                produced.push((pos.clone(), out));
            }
        }
        for c in s.centrifuges.values_mut() {
            let _ = c.tick(step);
        }
        for b in s.breeding_chambers.values_mut() {
            let _ = b.tick(step);
        }
        for i in s.incubators.values_mut() {
            let _ = i.tick(step);
        }
        for g in s.generators.values_mut() {
            let _ = g.tick(step);
        }
        for cd in s.nests.values_mut() {
            *cd = cd.saturating_sub(step);
        }

        s.total_cycles_completed += produced.len() as u64;
        for (_, o) in &produced {
            s.total_combs_produced += u64::from(o.comb_count);
        }
        produced
    }

    /// Format `/productivebees stats`.
    pub fn stats_summary(&self) -> String {
        let s = self.lock();
        format!(
            "Tracked: hives={} centrifuges={} breeding_chambers={} incubators={} generators={} nests={} | completed_cycles={} combs_produced={}",
            s.hives.len(),
            s.centrifuges.len(),
            s.breeding_chambers.len(),
            s.incubators.len(),
            s.generators.len(),
            s.nests.len(),
            s.total_cycles_completed,
            s.total_combs_produced,
        )
    }

    /// Return known tracked nest positions in `dim` within `max_dist` of `origin`.
    pub fn find_tracked_nest(&self, dim: &str, origin: [i32; 3], max_dist: i32) -> Option<([i32; 3], i32)> {
        let s = self.lock();
        let max_sq = i64::from(max_dist) * i64::from(max_dist);
        let mut best: Option<([i32; 3], i64)> = None;
        for (d, pos) in s.nests.keys() {
            if d != dim {
                continue;
            }
            let dx = i64::from(pos[0] - origin[0]);
            let dy = i64::from(pos[1] - origin[1]);
            let dz = i64::from(pos[2] - origin[2]);
            let sq = dx * dx + dy * dy + dz * dz;
            if sq <= max_sq && best.is_none_or(|(_, b)| sq < b) {
                best = Some((*pos, sq));
            }
        }
        best.map(|(p, sq)| (p, (sq as f64).sqrt().round() as i32))
    }
}
