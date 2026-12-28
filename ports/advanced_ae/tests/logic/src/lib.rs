// Pure-Rust modules are shared with the main crate; helpers used only by host glue appear unused here.
#![allow(dead_code)]

#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
#[path = "../../../mod/src/quantum_computer.rs"]
mod quantum_computer;

#[cfg(test)]
#[path = "../../../mod/src/reaction_chamber.rs"]
mod reaction_chamber;

#[cfg(test)]
#[path = "../../../mod/src/quantum_armor.rs"]
mod quantum_armor;

#[cfg(test)]
#[path = "../../../mod/src/quantum_crafter.rs"]
mod quantum_crafter;

#[cfg(test)]
#[path = "../../../mod/src/patterns.rs"]
mod patterns;

#[cfg(test)]
mod tests {
    use super::*;
    use patterns::PushDirection;
    use quantum_armor::{ArmorLoadout, ArmorSlot, UpgradeType, check_evasion, is_lava_or_fire_damage};
    use quantum_computer::{Bounds, MultiblockError, ONE_MIB, UnitKind, evaluate_summary, format_storage, validate_multiblock};
    use quantum_crafter::QuantumCrafterState;
    use reaction_chamber::{ChamberState, ChamberTickOutcome, MAX_POWER_STORAGE, MAX_TANK_CAPACITY, REACTION_RECIPES, ReactionOutputKind, find_recipe};
    use rules::{AaeConfig, BLOCK_IDS, STANDALONE_ITEM_IDS, ThroughputCache};

    #[test]
    fn catalogs_and_ids_are_valid() {
        assert_eq!(BLOCK_IDS.len(), 17);
        assert_eq!(STANDALONE_ITEM_IDS.len(), 51);
        assert!(rules::is_valid_id(rules::MOD_ID));
        assert!(!rules::is_valid_id(""));
        assert!(!rules::is_valid_id("Bad/ID"));
        for id in BLOCK_IDS.iter().chain(STANDALONE_ITEM_IDS.iter()) {
            assert!(id.starts_with("advanced_ae:"), "expected advanced_ae namespace: {id}");
            assert!(rules::is_valid_id(id), "invalid id: {id}");
        }
    }

    #[test]
    fn config_defaults_match_jar() {
        let cfg = AaeConfig::default();
        assert_eq!(cfg.quantum_computer_max_size, 7);
        assert_eq!(cfg.quantum_computer_accelerator_threads, 8);
        assert_eq!(cfg.quantum_computer_max_multi_threaders, 1);
        assert_eq!(cfg.quantum_computer_max_data_entanglers, 1);
        assert_eq!(cfg.quantum_computer_multi_threader_multiplication, 4);
        assert_eq!(cfg.quantum_computer_data_entangler_multiplication, 4);
        assert_eq!(cfg.evasion_chance, 30);
        assert_eq!(cfg.percentage_damage_absorption, 30);
        assert_eq!(cfg.throughput_monitor_cache_size, 80);
        assert_eq!(cfg.hp_buffer_hearts, 20);
        assert_eq!(cfg.max_magnet_range, 12);
    }

    #[test]
    fn throughput_cache_computes_rolling_rates() {
        let mut cache = ThroughputCache::new(40);
        assert_eq!(cache.per_second(), 0.0);
        for _ in 0..50 {
            cache.push_delta(5);
        }
        assert_eq!(cache.len(), 40);
        assert!((cache.avg_per_tick() - 5.0).abs() < 1e-6);
        assert!((cache.per_second() - 100.0).abs() < 1e-6);
        assert!((cache.per_minute() - 6000.0).abs() < 1e-6);
        assert!((cache.per_ten_minutes() - 60_000.0).abs() < 1e-6);
    }

    #[test]
    fn qc_standalone_core_is_valid_256m() {
        let cfg = AaeConfig::default();
        let bounds = Bounds::new([0, 0, 0], [0, 0, 0]);
        let cells = vec![([0, 0, 0], UnitKind::QuantumCore)];
        let stats = validate_multiblock(bounds, &cells, &cfg).expect("standalone core should form");
        assert_eq!(stats.total_storage_bytes, 256 * ONE_MIB);
        assert_eq!(stats.total_threads, 0);
        assert_eq!(stats.core_count, 1);
        assert_eq!(format_storage(stats.total_storage_bytes), "256 MiB");
    }

    #[test]
    fn qc_3x3x3_full_multiblock_stats() {
        let cfg = AaeConfig::default();
        let bounds = Bounds::new([0, 0, 0], [2, 2, 2]);
        let mut cells = Vec::new();
        for x in 0..=2 {
            for y in 0..=2 {
                for z in 0..=2 {
                    let pos = [x, y, z];
                    let kind = if x == 1 && y == 1 && z == 1 {
                        UnitKind::QuantumCore
                    } else {
                        UnitKind::Structure
                    };
                    cells.push((pos, kind));
                }
            }
        }
        let stats = validate_multiblock(bounds, &cells, &cfg).expect("3x3x3 should form");
        assert_eq!(stats.structure_count, 26);
        assert_eq!(stats.core_count, 1);
        assert_eq!(stats.total_storage_bytes, 256 * ONE_MIB);
    }

    #[test]
    fn qc_rejects_invalid_structures() {
        let cfg = AaeConfig::default();
        // Exceeds max size 7
        let too_big = Bounds::new([0, 0, 0], [7, 7, 7]);
        assert!(matches!(
            validate_multiblock(too_big, &[], &cfg),
            Err(MultiblockError::ScaleExceeded { max_size: 7, .. })
        ));
        // Core on shell
        let mut cells = Vec::new();
        let bounds = Bounds::new([0, 0, 0], [2, 2, 2]);
        for x in 0..=2 {
            for y in 0..=2 {
                for z in 0..=2 {
                    cells.push(([x, y, z], if x == 0 && y == 0 && z == 0 { UnitKind::QuantumCore } else { UnitKind::Structure }));
                }
            }
        }
        assert!(matches!(validate_multiblock(bounds, &cells, &cfg), Err(MultiblockError::CoreOnShell { .. })));

        // Too many data entanglers
        assert!(matches!(
            evaluate_summary(5, 5, 5, 4, 4, 2, 1, &cfg),
            Err(MultiblockError::TooManyDataEntanglers { max: 1 })
        ));
        // Too many multi-threaders
        assert!(matches!(
            evaluate_summary(5, 5, 5, 4, 4, 1, 2, &cfg),
            Err(MultiblockError::TooManyMultiThreaders { max: 1 })
        ));
    }

    #[test]
    fn qc_multipliers_compute_exact_totals() {
        let cfg = AaeConfig::default();
        // 5x5x5 has 27 interior blocks: 1 core (256M) + 4 storage_256 (1024M) = 1280M * 4 = 5120M (5 GiB)
        // 4 accelerators * 8 = 32 raw threads * 4 = 128 total threads
        let stats = evaluate_summary(5, 5, 5, 4, 4, 1, 1, &cfg).expect("valid 5x5x5");
        assert_eq!(stats.raw_storage_bytes, 5 * 256 * ONE_MIB);
        assert_eq!(stats.total_storage_bytes, 20 * 256 * ONE_MIB);
        assert_eq!(format_storage(stats.total_storage_bytes), "5 GiB");
        assert_eq!(stats.raw_threads, 32);
        assert_eq!(stats.total_threads, 128);
        assert_eq!(stats.structure_count, 98);
    }

    #[test]
    fn reaction_chamber_has_all_19_recipes_and_runs_quantum_infusion() {
        assert_eq!(REACTION_RECIPES.len(), 19);
        let recipe = find_recipe("quantum_infusion").expect("quantum_infusion recipe exists");
        assert_eq!(recipe.energy, 20_000);
        assert_eq!(recipe.fluid_amount, 4000);
        assert_eq!(recipe.output_kind, ReactionOutputKind::Fluid);

        let mut ch = ChamberState::default();
        assert_eq!(ch.insert_fluid("minecraft:water", 20_000), MAX_TANK_CAPACITY);
        assert_eq!(ch.insert_energy(600_000), MAX_POWER_STORAGE);
        assert!(ch.start_recipe(recipe));
        assert!(ch.is_working());
        assert_eq!(ch.fluid_amount, 12_000);

        let mut completed = None;
        for _ in 0..250 {
            match ch.tick(0) {
                ChamberTickOutcome::Completed { recipe_id, output_id, amount, kind } => {
                    completed = Some((recipe_id, output_id, amount, kind));
                    break;
                }
                ChamberTickOutcome::Working { .. } => {}
                other => panic!("unexpected tick outcome: {other:?}"),
            }
        }
        assert_eq!(
            completed,
            Some(("quantum_infusion", "advanced_ae:quantum_infusion_source", 1000, ReactionOutputKind::Fluid))
        );
        assert_eq!(ch.output_fluid_amount, 1000);
        assert_eq!(ch.completed_jobs, 1);
        assert!(!ch.is_working());
    }

    #[test]
    fn reaction_chamber_stalls_without_energy_and_accelerates() {
        let recipe = find_recipe("quantum_alloy").expect("quantum_alloy recipe");
        let mut ch = ChamberState::default();
        ch.insert_fluid("advanced_ae:quantum_infusion_source", 1000);
        assert!(ch.start_recipe(recipe));
        assert_eq!(ch.tick(0), ChamberTickOutcome::StalledNoEnergy);

        ch.insert_energy(250_000);
        let mut ticks = 0;
        loop {
            ticks += 1;
            if matches!(ch.tick(4), ChamberTickOutcome::Completed { .. }) {
                break;
            }
            assert!(ticks < 200, "acceleration should finish well before 200 ticks");
        }
        assert_eq!(ticks, 40);
    }

    #[test]
    fn quantum_armor_upgrades_slots_energy_and_damage() {
        assert_eq!(UpgradeType::ALL.len(), 24);
        assert_eq!(ArmorSlot::Helmet.max_energy(), 200_000_000);
        assert_eq!(ArmorSlot::Chestplate.max_energy(), 300_000_000);
        assert_eq!(ArmorSlot::Leggings.max_energy(), 250_000_000);
        assert_eq!(ArmorSlot::Boots.max_energy(), 200_000_000);

        let mut loadout = ArmorLoadout::default();
        // Lava immunity only fits chestplate
        assert!(!loadout.piece_mut(ArmorSlot::Helmet).install(UpgradeType::LavaImmunity));
        assert_eq!(loadout.install_upgrade(UpgradeType::LavaImmunity), Some(ArmorSlot::Chestplate));
        assert_eq!(loadout.install_upgrade(UpgradeType::Evasion), Some(ArmorSlot::Boots));
        assert_eq!(loadout.install_upgrade(UpgradeType::NightVision), Some(ArmorSlot::Helmet));
        assert_eq!(loadout.install_upgrade(UpgradeType::WalkSpeed), Some(ArmorSlot::Leggings));
        // Unpowered -> inactive
        assert!(!loadout.is_upgrade_active(UpgradeType::LavaImmunity));
        loadout.charge_all_full();
        assert!(loadout.is_upgrade_active(UpgradeType::LavaImmunity));
        assert!(is_lava_or_fire_damage("minecraft:lava"));
        assert!(!is_lava_or_fire_damage("minecraft:fall"));

        let cfg = AaeConfig::default();
        assert!(check_evasion(15.0, &cfg));
        assert!(!check_evasion(30.0, &cfg));

        let (rem, drained) = loadout.absorb_damage(10.0, &cfg);
        assert!((rem - 7.0).abs() < 1e-4);
        assert_eq!(drained, 3_000);

        // Toggle off
        assert_eq!(loadout.toggle_upgrade(UpgradeType::LavaImmunity), Some((ArmorSlot::Chestplate, false)));
        assert!(!loadout.is_upgrade_active(UpgradeType::LavaImmunity));
    }

    #[test]
    fn quantum_crafter_runs_stock_capped_crafts() {
        let mut cr = QuantumCrafterState::default();
        cr.insert_energy(500);
        cr.slots[0].pattern_id = Some("minecraft:iron_ingot".into());
        cr.slots[0].stock_limit = 3;
        cr.slots[0].craft_amount = 2;
        assert_eq!(cr.configured_slot_count(), 1);
        assert_eq!(cr.tick_craft(), 1);
        assert_eq!(cr.slots[0].current_stock, 2);
        assert_eq!(cr.tick_craft(), 1);
        assert_eq!(cr.slots[0].current_stock, 3);
        assert_eq!(cr.tick_craft(), 0);
        assert_eq!(cr.total_crafts, 2);
        assert_eq!(cr.energy, 300);
    }

    #[test]
    fn push_direction_cycles_and_stock_delta_clamps() {
        let mut d = PushDirection::All;
        for _ in 0..7 {
            d = d.next();
        }
        assert_eq!(d, PushDirection::All);
        assert_eq!(PushDirection::North.offset(), Some([0, 0, -1]));
        assert_eq!(patterns::stock_export_delta(10, 64, 16), 16);
        assert_eq!(patterns::stock_export_delta(60, 64, 16), 4);
        assert_eq!(patterns::stock_export_delta(70, 64, 16), 0);
    }
}
