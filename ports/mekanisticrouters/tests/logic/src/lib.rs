#[cfg(test)]
#[allow(dead_code)] // Helpers used by mod/src/lib.rs and mod/src/game.rs.
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn mod_id_and_item_ids_valid() {
        assert!(is_valid_id(MOD_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("Bad:ID"));
        for id in ALL_ITEMS {
            assert!(is_valid_id(id), "invalid item id: {id}");
            assert!(id.starts_with("mekanisticrouters:"));
        }
    }

    #[test]
    fn upstream_defaults_and_tints_match_jar() {
        let cfg = MrConfig::default();
        assert_eq!(cfg.base_chemical_rate, 1000);
        assert_eq!(cfg.mb_per_upgrade, 200);
        assert_eq!(cfg.mk1_energy_cost, 0);
        assert_eq!(cfg.mk2_energy_cost, 0);
        assert_eq!(cfg.refill_energy_cost, 0);
        assert_eq!(cfg.mk2_base_range, 12);
        assert_eq!(cfg.mk2_max_range, 24);
        assert!(!cfg.radiation_transfer);
        assert_eq!(UPGRADE_INSTALLED_LIMIT, 35);
        assert_eq!(TINT_MODULE_MK1, [219, 149, 249]);
        assert_eq!(TINT_MODULE_MK2, [237, 204, 251]);
        assert_eq!(TINT_REFILL_MODULE, [175, 114, 249]);
        assert_eq!(TINT_UPGRADE, [229, 182, 249]);
    }

    #[test]
    fn router_max_transfer_scaling_and_cap() {
        let cfg = MrConfig::default();
        assert_eq!(get_router_max_transfer(cfg, 0), 1000);
        assert_eq!(get_router_max_transfer(cfg, 1), 1200);
        assert_eq!(get_router_max_transfer(cfg, 5), 2000);
        assert_eq!(get_router_max_transfer(cfg, 35), 8000);
        // Capped at installed stack limit of 35
        assert_eq!(get_router_max_transfer(cfg, 64), 8000);
    }

    #[test]
    fn config_sanitized_enforces_minimums() {
        let cfg = MrConfig {
            base_chemical_rate: 0,
            mb_per_upgrade: 0,
            mk2_base_range: 0,
            mk2_max_range: 0,
            ..MrConfig::default()
        }
        .sanitized();
        assert_eq!(cfg.base_chemical_rate, 1);
        assert_eq!(cfg.mb_per_upgrade, 1);
        assert_eq!(cfg.mk2_base_range, 1);
        assert_eq!(cfg.mk2_max_range, 1);
    }

    #[test]
    fn chemical_settings_effective_max_and_keys() {
        let mut s = ChemicalSettings::default();
        assert_eq!(s.direction, TransferDirection::ToRouter);
        assert_eq!(s.max_transfer, 0);
        assert!(!s.regulate_absolute);
        assert_eq!(s.effective_max_transfer(1500), 1500);
        assert_eq!(
            s.regulator_translation_key(),
            "modularrouters.guiText.tooltip.regulator.labelFluidPct"
        );

        s.max_transfer = 800;
        assert_eq!(s.effective_max_transfer(1500), 800);
        assert_eq!(s.effective_max_transfer(500), 500);

        s.regulate_absolute = true;
        assert_eq!(
            s.regulator_translation_key(),
            "modularrouters.guiText.tooltip.regulator.labelFluidmB"
        );
    }

    #[test]
    fn direction_and_section_roundtrip_and_cycle() {
        assert_eq!(
            TransferDirection::parse("to_router"),
            Some(TransferDirection::ToRouter)
        );
        assert_eq!(
            TransferDirection::parse("FROM_ROUTER"),
            Some(TransferDirection::FromRouter)
        );
        assert_eq!(TransferDirection::parse("invalid"), None);
        assert_eq!(
            TransferDirection::ToRouter.toggle(),
            TransferDirection::FromRouter
        );
        assert_eq!(
            TransferDirection::FromRouter.toggle(),
            TransferDirection::ToRouter
        );

        assert_eq!(RefillSection::default(), RefillSection::Armor);
        // Matches upstream ChemicalRefillModule.Section enum ordinal cycle.
        let mut sec = RefillSection::Main;
        sec = sec.cycle();
        assert_eq!(sec, RefillSection::MainNoHotbar);
        sec = sec.cycle();
        assert_eq!(sec, RefillSection::Armor);
        sec = sec.cycle();
        assert_eq!(sec, RefillSection::Offhand);
        sec = sec.cycle();
        assert_eq!(sec, RefillSection::Main);

        for s in [
            RefillSection::Main,
            RefillSection::MainNoHotbar,
            RefillSection::Armor,
            RefillSection::Offhand,
        ] {
            assert_eq!(RefillSection::parse(s.as_str()), Some(s));
        }
        assert_eq!(RefillSection::Main.slot_range(), (0, 36));
        assert_eq!(RefillSection::MainNoHotbar.slot_range(), (9, 36));
        assert_eq!(RefillSection::Armor.slot_range(), (0, 4));
        assert_eq!(RefillSection::Offhand.slot_range(), (0, 1));
    }

    #[test]
    fn check_chemical_in_tank_absolute_and_percent() {
        let empty = ChemicalHandler::single_empty(0);
        assert_eq!(check_chemical_in_tank(&empty, false), 0);
        assert_eq!(check_chemical_in_tank(&empty, true), 0);

        let multi = ChemicalHandler {
            tanks: vec![
                ChemicalTank::with_stack(1000, ChemicalStack::new("mekanism:hydrogen", 250)),
                ChemicalTank::with_stack(1000, ChemicalStack::new("mekanism:oxygen", 750)),
            ],
        };
        assert_eq!(check_chemical_in_tank(&multi, true), 1000);
        assert_eq!(check_chemical_in_tank(&multi, false), 50);
    }

    #[test]
    fn try_chemical_transfer_simulate_and_execute() {
        let mut src = ChemicalHandler::single(2000, ChemicalStack::new("mekanism:hydrogen", 1500));
        let mut dst = ChemicalHandler::single(1000, ChemicalStack::new("mekanism:hydrogen", 400));

        // Simulate does not mutate tanks.
        let sim = try_chemical_transfer(&mut src, &mut dst, 1000, false);
        assert_eq!(sim.amount, 600);
        assert_eq!(src.total_amount(), 1500);
        assert_eq!(dst.total_amount(), 400);

        // Execute moves exact accepted amount.
        let moved = try_chemical_transfer(&mut src, &mut dst, 1000, true);
        assert_eq!(moved.amount, 600);
        assert_eq!(src.total_amount(), 900);
        assert_eq!(dst.total_amount(), 1000);

        // Further transfer into full tank yields empty.
        let none = try_chemical_transfer(&mut src, &mut dst, 1000, true);
        assert!(none.is_empty());
    }

    #[test]
    fn try_chemical_transfer_rejects_mismatched_chemical() {
        let mut src = ChemicalHandler::single(1000, ChemicalStack::new("mekanism:hydrogen", 500));
        let mut dst = ChemicalHandler::single(1000, ChemicalStack::new("mekanism:oxygen", 100));
        let res = try_chemical_transfer(&mut src, &mut dst, 500, true);
        assert!(res.is_empty());
        assert_eq!(src.total_amount(), 500);
        assert_eq!(dst.total_amount(), 100);
    }

    #[test]
    fn chemical_filter_exact_tags_whitelist_and_blacklist() {
        let h2 = ChemicalStack::new("mekanism:hydrogen", 100).with_tags(["c:fuel", "c:gases"]);
        let ch4 = ChemicalStack::new("mekanism:ethene", 100).with_tags(["c:fuel"]);
        let o2 = ChemicalStack::new("mekanism:oxygen", 100).with_tags(["c:oxidizer"]);

        let matchers = vec![ChemicalFilter::from_stack(&h2)];

        // Empty blacklist allows everything.
        assert!(test_chemical_filter(&[], &h2, FilterFlags { whitelist: false, match_tags: false }));
        // Empty whitelist denies everything.
        assert!(!test_chemical_filter(&[], &h2, FilterFlags { whitelist: true, match_tags: false }));

        // Exact whitelist
        let wl = FilterFlags { whitelist: true, match_tags: false };
        assert!(test_chemical_filter(&matchers, &h2, wl));
        assert!(!test_chemical_filter(&matchers, &ch4, wl));

        // Tag whitelist
        let wl_tags = FilterFlags { whitelist: true, match_tags: true };
        assert!(test_chemical_filter(&matchers, &h2, wl_tags));
        assert!(test_chemical_filter(&matchers, &ch4, wl_tags));
        assert!(!test_chemical_filter(&matchers, &o2, wl_tags));

        // Tag blacklist
        let bl_tags = FilterFlags { whitelist: false, match_tags: true };
        assert!(!test_chemical_filter(&matchers, &ch4, bl_tags));
        assert!(test_chemical_filter(&matchers, &o2, bl_tags));
    }

    #[test]
    fn execute_chemical_module_regulation_and_radiation() {
        let cfg = MrConfig::default();

        // TO_ROUTER regulation strictly > threshold
        let mut router = ChemicalHandler::single_empty(4000);
        let mut tank = ChemicalHandler::single(2000, ChemicalStack::new("mekanism:hydrogen", 1000));
        let settings = ChemicalSettings {
            direction: TransferDirection::ToRouter,
            max_transfer: 0,
            regulate_absolute: false,
        };
        let blocked = execute_chemical_module(
            cfg, settings, 50, 0, &[], FilterFlags::default(), &mut router, &mut tank,
        );
        assert_eq!(blocked, TransferOutcome::BlockedByRegulation);

        let ok = execute_chemical_module(
            cfg, settings, 49, 0, &[], FilterFlags::default(), &mut router, &mut tank,
        );
        assert_eq!(ok.transferred_amount(), 1000);

        // FROM_ROUTER regulation strictly < threshold (absolute)
        let mut router = ChemicalHandler::single(4000, ChemicalStack::new("mekanism:hydrogen", 2000));
        let mut tank = ChemicalHandler::single(2000, ChemicalStack::new("mekanism:hydrogen", 1000));
        let push_settings = ChemicalSettings {
            direction: TransferDirection::FromRouter,
            max_transfer: 500,
            regulate_absolute: true,
        };
        let blocked = execute_chemical_module(
            cfg, push_settings, 1000, 0, &[], FilterFlags::default(), &mut router, &mut tank,
        );
        assert_eq!(blocked, TransferOutcome::BlockedByRegulation);

        let ok = execute_chemical_module(
            cfg, push_settings, 1500, 2, &[], FilterFlags::default(), &mut router, &mut tank,
        );
        assert_eq!(ok.transferred_amount(), 500);

        // Radiation blocked by default, allowed when enabled
        let mut router = ChemicalHandler::single_empty(4000);
        let mut waste = ChemicalHandler::single(
            4000,
            ChemicalStack::new("mekanism:nuclear_waste", 1000).with_radioactive(true),
        );
        let rad_blocked = execute_chemical_module(
            cfg,
            ChemicalSettings::default(),
            0,
            0,
            &[],
            FilterFlags::default(),
            &mut router,
            &mut waste,
        );
        assert_eq!(rad_blocked, TransferOutcome::BlockedByRadiation);

        let cfg_rad = MrConfig { radiation_transfer: true, ..cfg };
        let rad_ok = execute_chemical_module(
            cfg_rad,
            ChemicalSettings::default(),
            0,
            0,
            &[],
            FilterFlags::default(),
            &mut router,
            &mut waste,
        );
        assert_eq!(rad_ok.transferred_amount(), 1000);
    }

    #[test]
    fn refill_module_shares_budget_and_respects_section_and_blacklist() {
        let cfg = MrConfig::default();
        let mut router = ChemicalHandler::single(10000, ChemicalStack::new("mekanism:hydrogen", 1500));
        let mut armor = vec![
            RefillSlot {
                item_id: "mekanism:jetpack".into(),
                handler: Some(ChemicalHandler::single_empty(600)),
            },
            RefillSlot {
                item_id: "minecraft:iron_chestplate".into(),
                handler: None,
            },
            RefillSlot {
                item_id: "mekanism:scuba_tank".into(),
                handler: Some(ChemicalHandler::single_empty(2000)),
            },
        ];

        // Dimension blacklist blocks refill
        let bl = execute_refill_module(
            cfg,
            0,
            RefillSection::Armor,
            "minecraft:overworld",
            "minecraft:the_end",
            &["minecraft:the_end"],
            &mut router,
            &mut armor,
            |_| true,
        );
        assert!(bl.blocked_by_dimension);
        assert_eq!(bl.total_transferred, 0);

        // Normal pass with base budget 1000: fills jetpack (600) + partial scuba tank (400)
        let ok = execute_refill_module(
            cfg,
            0,
            RefillSection::Armor,
            "minecraft:overworld",
            "minecraft:overworld",
            &[],
            &mut router,
            &mut armor,
            |id| id.starts_with("mekanism:"),
        );
        assert!(!ok.blocked_by_dimension);
        assert_eq!(ok.slots_refilled, 2);
        assert_eq!(ok.total_transferred, 1000);
        assert_eq!(router.total_amount(), 500);
        assert_eq!(armor[0].handler.as_ref().unwrap().total_amount(), 600);
        assert_eq!(armor[2].handler.as_ref().unwrap().total_amount(), 400);

        // MAIN_NO_HOTBAR skips slots 0..9
        let mut main_slots: Vec<RefillSlot> = (0..12)
            .map(|i| RefillSlot {
                item_id: if i == 0 || i == 9 { "mekanism:jetpack".into() } else { String::new() },
                handler: if i == 0 || i == 9 { Some(ChemicalHandler::single_empty(300)) } else { None },
            })
            .collect();
        let res = execute_refill_module(
            cfg,
            0,
            RefillSection::MainNoHotbar,
            "minecraft:overworld",
            "minecraft:overworld",
            &[],
            &mut router,
            &mut main_slots,
            |_| true,
        );
        assert_eq!(res.slots_refilled, 1);
        assert_eq!(res.total_transferred, 300);
        assert_eq!(main_slots[0].handler.as_ref().unwrap().total_amount(), 0);
        assert_eq!(main_slots[9].handler.as_ref().unwrap().total_amount(), 300);
    }

    #[test]
    fn mk2_range_and_target_distance() {
        let cfg = MrConfig::default();
        assert_eq!(effective_mk2_range(cfg, 0), 12);
        assert_eq!(effective_mk2_range(cfg, 5), 17);
        assert_eq!(effective_mk2_range(cfg, 99), 24);
        assert_eq!(effective_mk2_range(cfg, -20), 1);

        let target = ModuleTarget {
            dimension: "minecraft:overworld".into(),
            pos: [12, 64, 0],
            face: [0, 1, 0],
        };
        assert!(target.is_within_range("minecraft:overworld", [0, 64, 0], 12));
        assert!(!target.is_within_range("minecraft:overworld", [0, 64, 0], 11));
        assert!(!target.is_within_range("minecraft:the_nether", [0, 64, 0], 24));
    }

    #[test]
    fn get_stored_chemical_and_filter_item_validation() {
        let empty_no_tanks = ChemicalHandler { tanks: vec![] };
        assert!(empty_no_tanks.get_stored_chemical().is_none());
        assert!(!is_item_valid_for_filter(1, false, Some(&empty_no_tanks)));

        // Upstream getStoredChemical reads tank 0 only.
        let tank0_empty = ChemicalHandler {
            tanks: vec![
                ChemicalTank::empty(1000),
                ChemicalTank::with_stack(1000, ChemicalStack::new("mekanism:oxygen", 500)),
            ],
        };
        assert!(tank0_empty.get_stored_chemical().unwrap().is_empty());
        assert!(!is_item_valid_for_filter(1, false, Some(&tank0_empty)));

        let tank0_h2 = ChemicalHandler::single(1000, ChemicalStack::new("mekanism:hydrogen", 250));
        assert_eq!(tank0_h2.get_stored_chemical().unwrap().id, "mekanism:hydrogen");
        assert!(is_item_valid_for_filter(1, false, Some(&tank0_h2)));
        assert!(!is_item_valid_for_filter(2, false, Some(&tank0_h2)));
        assert!(is_item_valid_for_filter(0, false, None));
        assert!(is_item_valid_for_filter(4, true, None));

        // Empty filter never matches empty stack.
        let empty_filter = ChemicalFilter::from_handler(None);
        assert!(!empty_filter.match_chemical(
            &ChemicalStack::empty(),
            FilterFlags {
                whitelist: true,
                match_tags: true,
            }
        ));

        let h2_filter = ChemicalFilter::from_handler(Some(&tank0_h2));
        assert!(h2_filter.match_item(Some(&tank0_h2), FilterFlags::default()));
        assert!(!h2_filter.match_item(Some(&tank0_empty), FilterFlags::default()));
        assert!(!h2_filter.match_item(None, FilterFlags::default()));
    }

    #[test]
    fn max_transfer_presets_and_refill_validation() {
        let mut s = ChemicalSettings::default();
        let mut seen = Vec::new();
        for _ in 0..MAX_TRANSFER_PRESETS.len() {
            s.max_transfer = s.next_max_transfer_preset();
            seen.push(s.max_transfer);
        }
        assert_eq!(seen, vec![100, 500, 1000, 2000, 4000, 0]);
        s.max_transfer = 999;
        assert_eq!(s.next_max_transfer_preset(), 0);

        assert_eq!(
            validate_refill_dimension("minecraft:overworld", &["minecraft:the_end"]),
            RefillValidation::Ok
        );
        assert_eq!(
            validate_refill_dimension("minecraft:the_end", &["minecraft:the_end"]),
            RefillValidation::BadDimension
        );
    }

    #[test]
    fn chemical_module_filter_and_nothing_to_transfer_and_multitank() {
        let cfg = MrConfig::default();
        let h2 = ChemicalStack::new("mekanism:hydrogen", 500);
        let o2 = ChemicalStack::new("mekanism:oxygen", 500);

        // Filter blocks disallowed chemical.
        let mut router = ChemicalHandler::single_empty(2000);
        let mut tank = ChemicalHandler::single(2000, o2);
        let allow_only_h2 = [ChemicalFilter::from_stack(&h2)];
        let blocked = execute_chemical_module(
            cfg,
            ChemicalSettings::default(),
            0,
            0,
            &allow_only_h2,
            FilterFlags {
                whitelist: true,
                match_tags: false,
            },
            &mut router,
            &mut tank,
        );
        assert_eq!(blocked, TransferOutcome::BlockedByFilter);
        assert_eq!(router.total_amount(), 0);

        // Empty source yields NothingToTransfer.
        let mut empty_tank = ChemicalHandler::single_empty(2000);
        let none = execute_chemical_module(
            cfg,
            ChemicalSettings::default(),
            0,
            0,
            &[],
            FilterFlags::default(),
            &mut router,
            &mut empty_tank,
        );
        assert_eq!(none, TransferOutcome::NothingToTransfer);

        // Multi-tank spillover insert and matching extract.
        let mut multi_src = ChemicalHandler {
            tanks: vec![
                ChemicalTank::with_stack(500, ChemicalStack::new("mekanism:hydrogen", 400)),
                ChemicalTank::with_stack(500, ChemicalStack::new("mekanism:hydrogen", 400)),
            ],
        };
        let mut multi_dst = ChemicalHandler {
            tanks: vec![
                ChemicalTank::with_stack(500, ChemicalStack::new("mekanism:hydrogen", 200)),
                ChemicalTank::empty(500),
            ],
        };
        let moved = multi_src.extract_matching(&ChemicalStack::new("mekanism:hydrogen", 600), true);
        assert_eq!(moved.amount, 600);
        let rem = multi_dst.insert(&moved, true);
        assert!(rem.is_empty());
        assert_eq!(multi_dst.tanks[0].contents.amount, 500);
        assert_eq!(multi_dst.tanks[1].contents.amount, 300);
    }

    #[test]
    fn refill_module_blocks_radiation_and_router_dimension_blacklist() {
        let cfg = MrConfig::default();
        let mut waste = ChemicalHandler::single(
            4000,
            ChemicalStack::new("mekanism:nuclear_waste", 1000).with_radioactive(true),
        );
        let mut slots = vec![RefillSlot {
            item_id: "mekanism:scuba_tank".into(),
            handler: Some(ChemicalHandler::single_empty(1000)),
        }];

        let dim_bl = execute_refill_module(
            cfg,
            0,
            RefillSection::Armor,
            "minecraft:the_nether",
            "minecraft:overworld",
            &["minecraft:the_nether"],
            &mut waste,
            &mut slots,
            |_| true,
        );
        assert!(dim_bl.blocked_by_dimension);
        assert_eq!(dim_bl.total_transferred, 0);

        let rad_bl = execute_refill_module(
            cfg,
            0,
            RefillSection::Armor,
            "minecraft:overworld",
            "minecraft:overworld",
            &[],
            &mut waste,
            &mut slots,
            |_| true,
        );
        assert!(rad_bl.blocked_by_radiation);
        assert_eq!(rad_bl.total_transferred, 0);
        assert_eq!(rad_bl.slots_refilled, 0);
    }
}
