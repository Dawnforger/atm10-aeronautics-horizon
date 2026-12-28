#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn ids_and_registry_counts_match_stevescarts2() {
        assert!(is_valid_id(MOD_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("Bad ID!"));
        assert_eq!(HULLS.len(), 7);
        assert_eq!(MODULES.len(), 76);
        assert_eq!(UPGRADES.len(), 20);
        assert_eq!(UPGRADE_BLOCK_IDS.len(), 20);
        for u in UPGRADE_BLOCK_IDS {
            assert!(find_upgrade(u).is_some(), "missing upgrade def for {u}");
        }
    }

    #[test]
    fn hull_limits_enforced_accurately() {
        // Wooden hull: cap 50, max engines 1, max addons 0, complexity_max 15
        let ok = validate_cart("wooden_hull", &["coal_engine".into(), "side_chests".into()]);
        assert!(ok.is_ok());

        // Addon rejected on wooden hull (addon_max = 0)
        let err = validate_cart("wooden_hull", &["seat".into()]).unwrap_err();
        assert!(err.iter().any(|e| matches!(e, ValidationError::TooManyAddons { count: 1, max: 0 })));

        // Too complex module on wooden hull (basic_farmer cost 36 > max 15)
        let err = validate_cart("wooden_hull", &["basic_farmer".into()]).unwrap_err();
        assert!(err.iter().any(|e| matches!(e, ValidationError::ModuleTooComplex { cost: 36, max: 15, .. })));

        // Too many engines on wooden hull
        let err = validate_cart("wooden_hull", &["coal_engine".into(), "tiny_coal_engine".into()]).unwrap_err();
        assert!(err.iter().any(|e| matches!(e, ValidationError::TooManyEngines { count: 2, max: 1 })));

        // Two tools rejected even on galgadorian hull
        let err = validate_cart("galgadorian_hull", &["basic_drill".into(), "basic_farmer".into()]).unwrap_err();
        assert!(err.iter().any(|e| matches!(e, ValidationError::TooManyTools)));

        // Duplicate module rejected
        let err = validate_cart("standard_hull", &["coal_engine".into(), "coal_engine".into()]).unwrap_err();
        assert!(err.iter().any(|e| matches!(e, ValidationError::DuplicateModule(_))));
    }

    #[test]
    fn nemesis_and_requirements_enforced() {
        // top_chest and top_sctank are incompatible
        let err = validate_cart("standard_hull", &["top_chest".into(), "top_sctank".into()]).unwrap_err();
        assert!(err.iter().any(|e| matches!(e, ValidationError::Incompatible { .. })));

        // drill_intelligence requires a drill
        let err = validate_cart("standard_hull", &["drill_intelligence".into()]).unwrap_err();
        assert!(err.iter().any(|e| matches!(e, ValidationError::MissingRequirement { .. })));

        // Valid drill + drill_intelligence passes
        let ok = validate_cart(
            "standard_hull",
            &["coal_engine".into(), "basic_drill".into(), "drill_intelligence".into()],
        );
        assert!(ok.is_ok());

        // Exact bytecode requirements from StevesCartsModules:
        // thermal_engine requires 1 tank; advanced_thermal_engine requires 2 tanks.
        let err = validate_cart("reinforced_hull", &["thermal_engine".into()]).unwrap_err();
        assert!(err.iter().any(|e| matches!(e, ValidationError::MissingRequirement { need: 1, have: 0, .. })));
        assert!(validate_cart("reinforced_hull", &["thermal_engine".into(), "internal_sctank".into()]).is_ok());

        let err = validate_cart(
            "reinforced_hull",
            &["advanced_thermal_engine".into(), "internal_sctank".into()],
        )
        .unwrap_err();
        assert!(err.iter().any(|e| matches!(e, ValidationError::MissingRequirement { need: 2, have: 1, .. })));
        assert!(validate_cart(
            "reinforced_hull",
            &["advanced_thermal_engine".into(), "internal_sctank".into(), "internal_sctank".into()],
        )
        .is_ok());

        // advanced_shooter requires an entity detector (not vice versa).
        let err = validate_cart("standard_hull", &["advanced_shooter".into()]).unwrap_err();
        assert!(err.iter().any(|e| matches!(e, ValidationError::MissingRequirement { .. })));
        assert!(validate_cart(
            "standard_hull",
            &["advanced_shooter".into(), "entity_detector_monster".into()],
        )
        .is_ok());
        assert!(validate_cart("standard_hull", &["entity_detector_monster".into()]).is_ok());

        // hydrator and liquid_cleaner require a tank.
        assert!(validate_cart("standard_hull", &["hydrator".into()]).is_err());
        assert!(validate_cart("standard_hull", &["hydrator".into(), "internal_sctank".into()]).is_ok());
        assert!(validate_cart("standard_hull", &["liquid_cleaner".into()]).is_err());
        assert!(validate_cart("standard_hull", &["liquid_cleaner".into(), "side_tanks".into()]).is_ok());

        // planter_range_extender requires a wood cutter.
        assert!(validate_cart("standard_hull", &["planter_range_extender".into()]).is_err());
        assert!(validate_cart(
            "standard_hull",
            &["planter_range_extender".into(), "basic_wood_cutter".into()],
        )
        .is_ok());

        // power_observer and enchanter require an engine.
        assert!(validate_cart("reinforced_hull", &["power_observer".into()]).is_err());
        assert!(validate_cart("reinforced_hull", &["power_observer".into(), "coal_engine".into()]).is_ok());
        assert!(validate_cart("reinforced_hull", &["enchanter".into()]).is_err());
        assert!(validate_cart("reinforced_hull", &["enchanter".into(), "coal_engine".into()]).is_ok());

        // incinerator and ore_extractor require a drill.
        assert!(validate_cart("reinforced_hull", &["incinerator".into()]).is_err());
        assert!(validate_cart("reinforced_hull", &["incinerator".into(), "basic_drill".into()]).is_ok());
        assert!(validate_cart("reinforced_hull", &["ore_extractor".into()]).is_err());
        assert!(validate_cart("reinforced_hull", &["ore_extractor".into(), "basic_drill".into()]).is_ok());

        // crop_nether_wart requires a farmer.
        assert!(validate_cart("standard_hull", &["crop_nether_wart".into()]).is_err());
        assert!(validate_cart("standard_hull", &["crop_nether_wart".into(), "basic_farmer".into()]).is_ok());
    }

    #[test]
    fn allow_duplicate_matches_bytecode() {
        assert_eq!(ALLOW_DUPLICATE_MODULES.len(), 6);
        for m in [
            "internal_sctank",
            "internal_storage",
            "crafter",
            "smelter",
            "advanced_crafter",
            "advanced_smelter",
        ] {
            assert!(allows_duplicate(m), "{m} should allow duplicates");
            assert!(validate_cart("reinforced_hull", &[m.into(), m.into()]).is_ok());
        }
        assert!(!allows_duplicate("coal_engine"));
        assert!(!allows_duplicate("basic_drill"));
    }

    #[test]
    fn manager_capacities_and_chunk_coords() {
        assert_eq!(CARGO_MANAGER_SLOTS, 60);
        assert_eq!(LIQUID_MANAGER_SLOTS, 12);
        assert_eq!(LIQUID_MANAGER_TANK_COUNT, 4);
        assert_eq!(LIQUID_MANAGER_TANK_CAPACITY_MB, 32_000);
        assert_eq!(block_to_chunk(0, 0), [0, 0]);
        assert_eq!(block_to_chunk(15, 16), [0, 1]);
        assert_eq!(block_to_chunk(-1, -17), [-1, -2]);
    }

    #[test]
    fn over_capacity_rejected() {
        // Pumpkin chariot capacity = 40
        let err = validate_cart(
            "pumpkin_chariot",
            &["coal_engine".into(), "top_chest".into(), "front_chest".into(), "internal_storage".into(), "torch_placer".into()],
        )
        .unwrap_err();
        assert!(err.iter().any(|e| matches!(e, ValidationError::OverCapacity { total: 43, capacity: 40 })));
    }

    #[test]
    fn exact_assembling_time_and_upgrade_formulas() {
        let base = aggregate_upgrades([]);
        assert_eq!(base.max_fuel_level, 4_000);
        assert_eq!(base.efficiency, 1.0);
        assert_eq!(base.fuel_cost, 1.0);

        // module cost 10 => floor(5 * 10^2.2) = floor(5 * 158.4893...) = 792
        assert_eq!(module_assembling_time(10, 0), 792);
        assert_eq!(total_assembling_time(&[10], &[], &base), 892);

        // Batteries (+5000 cap) + Power Crystal (+15000 cap) + CO2 Friendly (-0.15 fuel)
        let up = aggregate_upgrades([
            "upgrade_batteries",
            "upgrade_power_crystal",
            "stevescarts:upgrade_cotwo_friendly",
        ]);
        assert_eq!(up.max_fuel_level, 24_000);
        assert!((up.fuel_cost - 0.85).abs() < 1e-4);

        // Creative mode makes fuel cost 0 and efficiency huge
        let creative = aggregate_upgrades(["upgrade_creative_mode"]);
        assert_eq!(creative.fuel_cost, 0.0);
        assert!(creative.efficiency > 10_000.0);

        // Fuel cap clamps at 200_000
        let many: Vec<&str> = vec!["upgrade_power_crystal"; 20];
        assert_eq!(aggregate_upgrades(many).max_fuel_level, 200_000);

        // Module Knowledge reduces per-module and per-cart time
        let mk = aggregate_upgrades(["upgrade_module_knowledge"]);
        assert_eq!(mk.time_decreased_kept, -750);
        assert_eq!(mk.time_decreased_removed, -750);
        assert_eq!(mk.time_flat_cart, -5_000);
        assert_eq!(total_assembling_time(&[10], &[], &mk), 0);

        // Quick Demolisher reduces removed module time only
        let qd = aggregate_upgrades(["upgrade_quick_demolisher"]);
        assert_eq!(qd.time_decreased_kept, 0);
        assert_eq!(qd.time_decreased_removed, -8_000);
    }

    #[test]
    fn fuel_values_respect_upgrade_flags() {
        assert_eq!(fuel_value("minecraft:coal", false, false), 1_600);
        assert_eq!(fuel_value("minecraft:coal_block", false, false), 16_000);
        assert_eq!(fuel_value("minecraft:lava_bucket", false, false), 0);
        assert_eq!(fuel_value("minecraft:lava_bucket", false, true), 20_000);
        assert_eq!(fuel_value("minecraft:oak_planks", false, false), 0);
        assert_eq!(fuel_value("minecraft:oak_planks", true, false), 300);
        assert_eq!(fuel_value("minecraft:blaze_rod", true, false), 2_400);
    }

    #[test]
    fn assembler_state_machine_runs_to_completion() {
        let up = aggregate_upgrades(["upgrade_module_knowledge", "upgrade_experienced_assembler"]);
        let mut a = AssemblerState::default();
        a.hull = Some("standard_hull".into());
        a.modules = vec!["coal_engine".into(), "side_chests".into()];
        assert_eq!(a.start_assembly(&up), Ok(0));
        assert_eq!(a.add_fuel(1_600, &up), 1_600);
        let done = a.tick(&up, false).expect("0-tick assembly should finish immediately");
        assert_eq!(done.hull, "standard_hull");
        assert_eq!(done.modules.len(), 2);
        assert_eq!(a.progress_pct(), 100.0);

        // Non-zero assembly consumes fuel and advances by efficiency each tick
        let base = aggregate_upgrades([]);
        let mut b = AssemblerState::default();
        b.hull = Some("wooden_hull".into());
        b.modules = vec!["side_chests".into()]; // cost 3 => 5 * 3^2.2 = 56, total 156
        let total = b.start_assembly(&base).unwrap();
        assert_eq!(total, 156);
        assert!(b.tick(&base, false).is_none()); // no fuel
        b.add_fuel(200, &base);
        let mut finished = None;
        for _ in 0..200 {
            if let Some(spec) = b.tick(&base, false) {
                finished = Some(spec);
                break;
            }
        }
        assert!(finished.is_some());
        assert_eq!(b.fuel as i32, 200 - total);
    }

    #[test]
    fn cart_spec_encode_decode_and_toggle() {
        let mut spec = validate_cart(
            "standard_hull",
            &["coal_engine".into(), "basic_solar_engine".into(), "basic_drill".into()],
        )
        .unwrap();
        spec.fuel = 1_234;
        assert_eq!(spec.solar_output(), BASIC_SOLAR_PRODUCTION);
        assert_eq!(spec.engine_fuel_drain_per_tick(), 2);
        assert!(spec.speed_multiplier() > 1.0);

        // Toggle tools off
        assert_eq!(spec.apply_toggle(ModuleType::Tool, ToggleAction::Disable), 1);
        assert!(!spec.is_module_enabled("basic_drill"));
        assert!(spec.is_module_enabled("coal_engine"));

        // Encode -> Decode roundtrip preserves everything
        let encoded = spec.encode();
        let decoded = CartSpec::decode(&encoded).expect("decode must succeed");
        assert_eq!(decoded, spec);

        // Toggle engines off drops speed to 0 and solar output to 0
        let mut d = decoded;
        assert_eq!(d.apply_toggle(ModuleType::Engine, ToggleAction::Disable), 2);
        assert_eq!(d.solar_output(), 0);
        assert_eq!(d.engine_fuel_drain_per_tick(), 0);
        assert_eq!(d.speed_multiplier(), 0.0);
    }

    #[test]
    fn detector_latches_and_junction_routing() {
        let mut latches = DetectorLatches::default();
        let pos = [1, 64, 2];
        assert_eq!(latches.signal(pos), 0);
        assert!(latches.trigger(pos));
        assert_eq!(latches.signal(pos), 15);
        assert!(!latches.trigger(pos)); // already active

        for _ in 0..(DETECTOR_LATCH_TICKS - 1) {
            assert!(latches.tick().is_empty());
        }
        assert_eq!(latches.tick(), vec![pos]);
        assert_eq!(latches.signal(pos), 0);
        assert_eq!(latches.active_count(), 0);

        assert_eq!(junction_axis(0.5, 0.0, RailAxis::NorthSouth), RailAxis::EastWest);
        assert_eq!(junction_axis(0.0, -0.4, RailAxis::EastWest), RailAxis::NorthSouth);
        assert_eq!(junction_axis(0.0, 0.0, RailAxis::EastWest), RailAxis::EastWest);
    }

    #[test]
    fn tool_specs_and_manager_modes() {
        assert_eq!(find_tool_spec("iron_drill").unwrap().max_durability, 50_000);
        assert_eq!(find_tool_spec("stevescarts:module_hardened_drill").unwrap().max_durability, 1_000_000);
        assert_eq!(find_tool_spec("netherite_wood_cutter").unwrap().repair_item, "minecraft:netherite_ingot");
        assert_eq!(ManagerMode::Load.next(), ManagerMode::Unload);
        assert_eq!(ManagerMode::Unload.next(), ManagerMode::Both);
        assert_eq!(ManagerMode::Both.next(), ManagerMode::Load);

        let mut act = ActivatorConfig::default();
        assert_eq!(act.category, ModuleType::Tool);
        assert_eq!(act.action, ToggleAction::Toggle);
        act.cycle_category();
        assert_eq!(act.category, ModuleType::Engine);
        act.cycle_action();
        assert_eq!(act.action, ToggleAction::Enable);
        act.cycle_action();
        assert_eq!(act.action, ToggleAction::Disable);
        act.cycle_action();
        assert_eq!(act.action, ToggleAction::Toggle);
    }
}
