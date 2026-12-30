#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn ids_and_catalogs_are_valid() {
        assert!(is_valid_id(MOD_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("BadId!"));
        assert_eq!(ALL_BLOCKS.len(), 22);
        assert_eq!(ALL_ITEMS.len(), 9);
        assert_eq!(HIVE_BLOCKS.len(), 10);
        assert_eq!(CENTRIFUGE_BLOCKS.len(), 9);
        for id in ALL_BLOCKS.iter().chain(ALL_ITEMS.iter()) {
            assert!(is_valid_id(id), "invalid id: {id}");
        }
    }

    #[test]
    fn config_matches_upstream_defaults() {
        let cfg = MbConfig::default();
        assert_eq!(cfg.overclocker_power_usage, 100);
        assert_eq!(cfg.stacker_multiplier, 3);
        assert_eq!(cfg.honey_produce_base, 300);
        assert_eq!(cfg.dragon_breath_produce_base, 400);
        assert_eq!(cfg.gearbox_wax, 40);
        assert!((cfg.gearbox_boost - 1.5).abs() < 1e-6);
        assert_eq!(cfg.bee_extractor_time, 100);
        assert_eq!(cfg.bee_extractor_power_usage, 500);
        assert_eq!(cfg.hive_waiting_ticks_full(), 5250);
        assert_eq!(cfg.hive_waiting_ticks_half(), 2850);
        assert_eq!(cfg.pb_centrifuge_time, 300);
        assert_eq!(cfg.pb_centrifuge_power_use, 10);
    }

    #[test]
    fn electrodes_match_jar_durabilities_and_boosts() {
        assert_eq!(ElectrodeKind::Copper.max_durability(), 6_000);
        assert_eq!(ElectrodeKind::Iron.max_durability(), 18_000);
        assert_eq!(ElectrodeKind::Gold.max_durability(), 14_400);
        assert_eq!(ElectrodeKind::Netherite.max_durability(), 30_000);
        assert!((ElectrodeKind::Copper.speed_multiplier() - 1.2).abs() < 1e-6);
        assert!((ElectrodeKind::Iron.speed_multiplier() - 1.5).abs() < 1e-6);
        assert!((ElectrodeKind::Gold.speed_multiplier() - 2.8).abs() < 1e-6);
        assert!((ElectrodeKind::Netherite.speed_multiplier() - 5.0).abs() < 1e-6);
        assert_eq!(ElectrodeKind::from_item_id(ITEM_ELECTRODE_GOLD), Some(ElectrodeKind::Gold));
        assert_eq!(ElectrodeKind::from_item_id("minecraft:stick"), None);
        assert_eq!(electrode_tooltip(ITEM_ELECTRODE_NETHERITE).as_deref(), Some("Gives x5.0 speed boost"));
    }

    #[test]
    fn overclocker_damage_and_fe_formulas_match_bytecode() {
        let cfg = MbConfig::default();
        assert_eq!(overclocker_electrode_damage(0), 0);
        // n=1: (1/15 + 1) * 1.03^1 = 1.066666 * 1.03 = 1.09866 -> 1
        assert_eq!(overclocker_electrode_damage(1), 1);
        // n=15: (15/15 + 1) * 1.03^15 = 2.0 * 1.557967 = 3.1159 -> 3
        assert_eq!(overclocker_electrode_damage(15), 3);
        // n=30: (30/15 + 1) * 1.03^30 = 3.0 * 2.427262 = 7.2817 -> 7
        assert_eq!(overclocker_electrode_damage(30), 7);
        assert_eq!(overclocker_fe_cost(5, &cfg), 500);
    }

    #[test]
    fn treater_food_table_and_byproducts() {
        assert_eq!(TREATER_FOODS.len(), 8);
        assert_eq!(lookup_treater_food(ITEM_SOUL_TREAT).unwrap().boost, 4.5);
        assert_eq!(
            lookup_treater_food("minecraft:honey_bottle").unwrap().byproduct,
            Some("minecraft:glass_bottle")
        );
        assert_eq!(
            lookup_treater_food("productivebees:honey_bucket").unwrap().byproduct,
            Some("minecraft:bucket")
        );
        assert_eq!(treat_tooltip(ITEM_ROYAL_TREAT).as_deref(), Some("Productivity +1.00"));
        assert_eq!(treat_tooltip("minecraft:honey_bottle"), None);

        let mut tr = TreaterState::default();
        assert!(!tr.add_food("minecraft:dirt", 1));
        assert!(tr.add_food("minecraft:honey_bottle", 2));
        assert!((tr.peek_boost() - 0.03).abs() < 1e-5);
        assert!((tr.consume_boost() - 0.03).abs() < 1e-5);
        assert_eq!(tr.byproducts.get("minecraft:glass_bottle"), Some(&1));
    }

    #[test]
    fn cube_positions_has_27_unique_blocks_for_every_facing() {
        let core = [10, 64, 20];
        for facing in Facing::ALL {
            let mut pos = cube_positions(core, facing);
            assert_eq!(pos.len(), 27);
            assert!(pos.contains(&core));
            pos.sort();
            pos.dedup();
            assert_eq!(pos.len(), 27);
            // Controller is on an outer horizontal face, so core + facing.step() is outside
            let (sx, sz) = facing.step();
            assert!(!pos.contains(&[core[0] + sx, core[1], core[2] + sz]));
        }
    }

    #[test]
    fn validate_hive_accepts_formed_and_rejects_invalid_block() {
        let core = [0, 64, 0];
        let valid_pos = cube_positions(core, Facing::North);
        let comps = validate_hive_any_facing(core, |p| {
            if p == core {
                BLOCK_BEEHIVE_CORE.into()
            } else if p == [0, 64, 1] {
                BLOCK_BEEHIVE_ALVEARY.into()
            } else if p == [0, 64, 2] {
                BLOCK_BEEHIVE_OVERCLOCKER.into()
            } else if p == [1, 64, 1] {
                BLOCK_BEEHIVE_TREATER.into()
            } else if p == [-1, 64, 1] {
                BLOCK_BEEHIVE_DRAGON.into()
            } else if p == [0, 65, 1] {
                BLOCK_BEEHIVE_STACKER.into()
            } else if valid_pos.contains(&p) {
                BLOCK_BEEHIVE_PART.into()
            } else {
                "minecraft:air".into()
            }
        })
        .expect("hive should form");
        assert_eq!(comps.0, Facing::North);
        assert_eq!(comps.1.alvearies, 1);
        assert_eq!(comps.1.overclockers, 1);
        assert_eq!(comps.1.treaters, 1);
        assert_eq!(comps.1.dragon_hives, 1);
        assert_eq!(comps.1.stackers, 1);
        assert_eq!(comps.1.parts, 21);

        let err = validate_hive(core, Facing::North, |p| {
            if p == core {
                BLOCK_BEEHIVE_CORE.into()
            } else if p == [0, 63, 1] {
                "minecraft:dirt".into()
            } else {
                BLOCK_BEEHIVE_PART.into()
            }
        })
        .unwrap_err();
        assert_eq!(
            err,
            StructureError::InvalidBlock {
                pos: [0, 63, 1],
                found: "minecraft:dirt".into()
            }
        );
    }

    #[test]
    fn validate_centrifuge_enforces_single_heater() {
        let core = [5, 70, 5];
        let cube = cube_positions(core, Facing::East);
        let ok = validate_centrifuge(core, Facing::East, |p| {
            if p == core {
                BLOCK_CENTRIFUGE_CORE.into()
            } else if p == [4, 70, 5] {
                BLOCK_CENTRIFUGE_HEATER.into()
            } else if p == [3, 70, 5] {
                BLOCK_CENTRIFUGE_GEARBOX.into()
            } else if cube.contains(&p) {
                BLOCK_CENTRIFUGE_PART.into()
            } else {
                "minecraft:air".into()
            }
        })
        .expect("single heater valid");
        assert_eq!(ok.heaters, 1);
        assert_eq!(ok.gearboxes, 1);

        let err = validate_centrifuge(core, Facing::East, |p| {
            if p == core {
                BLOCK_CENTRIFUGE_CORE.into()
            } else if p == [4, 70, 5] || p == [3, 70, 5] {
                BLOCK_CENTRIFUGE_HEATER.into()
            } else {
                BLOCK_CENTRIFUGE_PART.into()
            }
        })
        .unwrap_err();
        assert!(matches!(err, StructureError::MultipleHeaters { .. }));
    }

    #[test]
    fn overclocker_consumes_fe_and_damages_electrode() {
        let cfg = MbConfig::default();
        let mut oc = OverclockerState::default();
        oc.insert_electrode(ElectrodeKind::Copper, None);
        // No FE -> no boost
        assert_eq!(oc.get_boost_and_consume(1, &cfg), 0.0);
        assert_eq!(oc.durability, 6_000);
        oc.add_energy(1_000);
        let bonus = oc.get_boost_and_consume(1, &cfg);
        assert!((bonus - 0.2).abs() < 1e-5);
        assert_eq!(oc.energy, 900);
        assert_eq!(oc.durability, 5_999);
        // Breaks cleanly when durability hits 0
        oc.durability = 1;
        let bonus2 = oc.get_boost_and_consume(1, &cfg);
        assert!((bonus2 - 0.2).abs() < 1e-5);
        assert_eq!(oc.electrode, None);
    }

    #[test]
    fn hive_cycle_produces_honey_and_dragon_breath_and_fills_bottles() {
        let cfg = MbConfig::default();
        let comps = HiveComponents {
            alvearies: 1,
            dragon_hives: 1,
            ..Default::default()
        };
        let mut hive = HiveState::new(Facing::North, comps, &cfg);
        hive.bee_count = 2;
        hive.dragon_bee_count = 1;
        assert_eq!(hive.waiting_ticks, 5250);
        // Speed 5.0 finishes in 1050 ticks
        for i in 0..1049 {
            assert!(!hive.tick(5.0, 0.0, &cfg), "too early at {i}");
        }
        assert!(hive.tick(5.0, 1.0, &cfg)); // treat_bonus=1.0 -> 2x production
        assert_eq!(hive.completed_cycles, 1);
        assert_eq!(hive.waiting_ticks, 2850); // drops to HALF after first cycle
        assert_eq!(hive.honey_mb, 300 * 2 * 2); // 1200 mB
        assert_eq!(hive.dragon_breath_mb, 400 * 2); // 800 mB
        assert!(hive.fill_bottle());
        assert_eq!(hive.honey_mb, 950);
        assert!(!hive.fill_bucket());
        assert!(hive.fill_bottle());
        assert_eq!(hive.honey_mb, 700);
    }

    #[test]
    fn centrifuge_heater_and_gearbox_accelerate_and_boost_output() {
        let cfg = MbConfig::default();
        let comps = CentrifugeComponents {
            heaters: 1,
            gearboxes: 1,
            ..Default::default()
        };
        let mut cent = CentrifugeState::new(Facing::South, comps, &cfg);
        cent.combs_queued = 1;
        let mut gb = GearboxState::default();
        gb.add_wax(100);
        let gb_mult = gb.get_boost_and_consume(&cfg);
        assert_eq!(gb.wax, 60);
        assert!((gb_mult - 1.5).abs() < 1e-5);
        // Heater = 3.0x speed -> 300 ticks finishes in 100 ticks
        for _ in 0..99 {
            assert!(!cent.tick(true, 0.0, gb_mult, &cfg));
        }
        assert!(cent.tick(true, 0.0, gb_mult, &cfg));
        assert_eq!(cent.completed_cycles, 1);
        // Gearbox bonus is additive on top of 1.0 -> 1.0 + 1.5 = 2.5x output
        assert_eq!(cent.wax_produced, 3);
        assert_eq!(cent.honey_mb, 125);
    }

    #[test]
    fn centrifuge_heater_stalls_unpowered_and_adds_overclocker_after_3x() {
        let cfg = MbConfig::default();
        let comps = CentrifugeComponents {
            heaters: 1,
            overclockers: 1,
            ..Default::default()
        };
        let mut cent = CentrifugeState::new(Facing::North, comps, &cfg);
        cent.combs_queued = 1;
        // Unpowered heater stalls completely
        assert!(!cent.tick(false, 4.0, 0.0, &cfg));
        assert_eq!(cent.process, 0.0);
        // Powered heater (3.0) + Netherite overclocker bonus (4.0) = 7.0x (NOT 3.0 * 5.0 = 15.0)
        assert!(!cent.tick(true, 4.0, 0.0, &cfg));
        assert!((cent.process - 7.0).abs() < 1e-5);
    }

    #[test]
    fn world_machines_centrifuge_consumes_gearbox_wax_once_per_cycle() {
        let mut wm = WorldMachines::default();
        let dim = "minecraft:overworld".to_string();
        let core = [0, 100, 0];
        let heater_pos = [0, 100, 1];
        let gearbox_pos = [0, 100, 2];
        let oc_pos = [1, 100, 1];

        let mut cent = CentrifugeState::new(
            Facing::North,
            CentrifugeComponents {
                heaters: 1,
                gearboxes: 1,
                overclockers: 1,
                ..Default::default()
            },
            &wm.config,
        );
        cent.combs_queued = 1;
        wm.centrifuges.insert((dim.clone(), core), cent);

        let mut heater = HeaterState::default();
        heater.add_energy(10_000);
        wm.heaters.insert((dim.clone(), heater_pos), heater);

        let mut gb = GearboxState::default();
        gb.add_wax(100);
        wm.gearboxes.insert((dim.clone(), gearbox_pos), gb);

        let mut oc = OverclockerState::default();
        oc.insert_electrode(ElectrodeKind::Gold, None); // +1.8 bonus
        oc.add_energy(100_000);
        wm.overclockers.insert((dim.clone(), oc_pos), oc);

        // Speed = 3.0 (heater) + 1.8 (gold) = 4.8x -> 300 / 4.8 = 62.5 -> finishes on tick 63
        for _ in 0..62 {
            let (_, cd, _) = wm.tick_all();
            assert_eq!(cd, 0);
            // Wax MUST NOT be drained until cycle finishes
            assert_eq!(wm.gearboxes.get(&(dim.clone(), gearbox_pos)).unwrap().wax, 100);
        }
        let (_, cd, _) = wm.tick_all();
        assert_eq!(cd, 1);
        // Exactly 40 wax consumed for the whole cycle
        assert_eq!(wm.gearboxes.get(&(dim.clone(), gearbox_pos)).unwrap().wax, 60);
        // Additive gearbox boost: 1.0 + 1.5 = 2.5x -> wax=3, honey=125
        let cent_after = wm.centrifuges.get(&(dim, core)).unwrap();
        assert_eq!(cent_after.wax_produced, 3);
        assert_eq!(cent_after.honey_mb, 125);
    }

    #[test]
    fn treater_consumes_proportionally_for_multiple_bees_and_caps_slots() {
        let mut tr = TreaterState::default();
        assert!(tr.add_food("minecraft:honey_bottle", 2));
        // 4 bees, only 2 bottles -> half of +0.03 = +0.015, 2 glass bottles returned
        let boost = tr.consume_boost_for_bees(4);
        assert!((boost - 0.015).abs() < 1e-6);
        assert_eq!(tr.byproducts.get("minecraft:glass_bottle"), Some(&2));
        assert!(tr.slots.is_empty());

        // Slot cap at 6 distinct treater foods
        for food in &TREATER_FOODS[..6] {
            assert!(tr.add_food(food.item_id, 1));
        }
        assert!(!tr.add_food(TREATER_FOODS[6].item_id, 1));
        assert!(tr.add_food(TREATER_FOODS[0].item_id, 3)); // stacking into existing slot works
    }

    #[test]
    fn bee_extractor_consumes_fe_and_finishes_in_100_ticks() {
        let cfg = MbConfig::default();
        let mut ext = BeeExtractorState::default();
        ext.queued = 1;
        assert!(!ext.tick(&cfg)); // no energy
        ext.add_energy(50_000);
        for _ in 0..99 {
            assert!(!ext.tick(&cfg));
        }
        assert!(ext.tick(&cfg));
        assert_eq!(ext.energy, 0);
        assert_eq!(ext.extracted, 1);
        assert_eq!(ext.queued, 0);
    }

    #[test]
    fn world_machines_tick_all_coordinates_hive_and_overclocker() {
        let mut wm = WorldMachines::default();
        let dim = "minecraft:overworld".to_string();
        let core = [0, 64, 0];
        let oc_pos = [0, 64, 1];
        wm.hives.insert(
            (dim.clone(), core),
            HiveState::new(
                Facing::North,
                HiveComponents {
                    overclockers: 1,
                    alvearies: 1,
                    ..Default::default()
                },
                &wm.config,
            ),
        );
        let mut oc = OverclockerState::default();
        oc.insert_electrode(ElectrodeKind::Netherite, None);
        oc.add_energy(100_000);
        wm.overclockers.insert((dim.clone(), oc_pos), oc);
        wm.tick_all();
        let hive = wm.hives.get(&(dim.clone(), core)).unwrap();
        // Netherite = 5.0x speed
        assert!((hive.process - 5.0).abs() < 1e-5);
        let oc_after = wm.overclockers.get(&(dim, oc_pos)).unwrap();
        assert_eq!(oc_after.energy, 99_900);
        assert_eq!(oc_after.durability, 29_999);
    }

    #[test]
    fn summaries_helpers_and_constants_covered() {
        assert_eq!(RECIPE_TYPE_ELECTRODE, "modularbees:overclocker_electrode");
        assert_eq!(RECIPE_TYPE_TREATER, "modularbees:treater_food");
        assert_eq!(HIVE_OUTPUT_SLOTS, 18);
        assert_eq!(HIVE_UPGRADE_SLOTS, 4);
        assert_eq!(HEATER_ENERGY_CAPACITY, 2_000_000);

        for e in ElectrodeKind::ALL {
            assert_eq!(ElectrodeKind::from_item_id(e.item_id()), Some(e));
            assert!(!e.display_name().is_empty());
        }
        for f in Facing::ALL {
            assert_eq!(Facing::from_name(f.name()), Some(f));
        }
        assert_eq!(Facing::from_name("up"), None);

        let cfg = MbConfig::default();
        let hc = HiveComponents {
            stackers: 2,
            alvearies: 1,
            ..Default::default()
        };
        assert_eq!(hc.effective_stack_multiplier(&cfg), 6);
        assert_eq!(HiveComponents::default().effective_stack_multiplier(&cfg), 1);

        let hive = HiveState::new(Facing::West, hc, &cfg);
        assert!(hive.summary().contains("Hive [west] formed"));

        let cent = CentrifugeState::new(Facing::South, CentrifugeComponents::default(), &cfg);
        assert!(cent.summary().contains("Centrifuge [south] formed"));

        let err = validate_centrifuge_any_facing([0, 64, 0], |p| {
            if p == [0, 64, 0] {
                BLOCK_CENTRIFUGE_CORE.into()
            } else {
                BLOCK_CENTRIFUGE_HEATER.into()
            }
        })
        .unwrap_err();
        assert!(err.message().contains("multiple heaters"));

        let err2 = StructureError::InvalidBlock {
            pos: [1, 2, 3],
            found: "minecraft:stone".into(),
        };
        assert!(err2.message().contains("X: 1, Y: 2, Z: 3"));

        let mut h = HeaterState::default();
        assert_eq!(h.add_energy(5_000_000), HEATER_ENERGY_CAPACITY);
        assert!(h.try_heat(2, &cfg));
        assert_eq!(h.energy, HEATER_ENERGY_CAPACITY - 20);
    }
}
