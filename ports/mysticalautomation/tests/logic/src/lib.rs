#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn machine_constants_match_upstream_jar() {
        assert_eq!(MachineKind::ALL.len(), 7);
        assert_eq!(FUEL_TICK_MULTIPLIER, 20);
        assert_eq!(BASE_FUEL_CAPACITY, 80_000);

        assert_eq!(MachineKind::Infuser.base_operation_time(), 100);
        assert_eq!(MachineKind::Infuser.base_fuel_usage(), 20);
        assert_eq!(MachineKind::Infuser.fuel_slot(), 7);
        assert_eq!(MachineKind::Infuser.output_slots(), &[8]);
        assert_eq!(MachineKind::Infuser.upgrade_slot(), 9);
        assert_eq!(MachineKind::Infuser.crystal_slot(), Some(0));

        assert_eq!(MachineKind::Farmer.base_operation_time(), 800);
        assert_eq!(MachineKind::Farmer.base_fuel_usage(), 20);
        assert_eq!(MachineKind::Farmer.fuel_slot(), 3);
        assert_eq!(MachineKind::Farmer.output_slots(), &[4, 5, 6, 7, 8, 9, 10, 11, 12]);
        assert_eq!(MachineKind::Farmer.upgrade_slot(), 13);

        assert_eq!(MachineKind::Fertilizer.base_operation_time(), 200);
        assert_eq!(MachineKind::Fertilizer.base_fuel_usage(), 40);
        assert_eq!(FERTILIZER_SCAN_FUEL_USAGE, 10);
        assert_eq!(FERTILIZER_BASE_RANGE, 1);
        assert_eq!(MachineKind::Fertilizer.fuel_slot(), 8);
        assert_eq!(MachineKind::Fertilizer.output_slots(), &[]);

        for kind in [
            MachineKind::Crafter,
            MachineKind::InfusionAltarnator,
            MachineKind::AwakeningAltarnator,
        ] {
            assert_eq!(kind.base_operation_time(), 200);
            assert_eq!(kind.base_fuel_usage(), 20);
            assert_eq!(kind.fuel_slot(), 9);
            assert_eq!(kind.output_slots(), &[10]);
            assert_eq!(kind.upgrade_slot(), 11);
        }

        assert_eq!(MachineKind::Enchanternator.base_operation_time(), 200);
        assert_eq!(MachineKind::Enchanternator.fuel_slot(), 3);
        assert_eq!(MachineKind::Enchanternator.output_slots(), &[4]);
        assert_eq!(MachineKind::Enchanternator.upgrade_slot(), 5);
    }

    #[test]
    fn upgrade_tiers_match_mystical_agriculture() {
        assert_eq!(UpgradeTier::None.operation_time(200), 200);
        assert_eq!(UpgradeTier::Inferium.operation_time(200), 166);
        assert_eq!(UpgradeTier::Prudentium.operation_time(200), 125);
        assert_eq!(UpgradeTier::Tertium.operation_time(200), 80);
        assert_eq!(UpgradeTier::Imperium.operation_time(200), 25);
        assert_eq!(UpgradeTier::Supremium.operation_time(200), 5);
        assert_eq!(UpgradeTier::AwakenedSupremium.operation_time(200), 1);

        assert_eq!(UpgradeTier::Inferium.fuel_usage(20), 40);
        assert_eq!(UpgradeTier::Prudentium.fuel_usage(20), 80);
        assert_eq!(UpgradeTier::Tertium.fuel_usage(20), 120);
        assert_eq!(UpgradeTier::Imperium.fuel_usage(20), 320);
        assert_eq!(UpgradeTier::Supremium.fuel_usage(20), 960);
        assert_eq!(UpgradeTier::AwakenedSupremium.fuel_usage(20), 1920);

        assert_eq!(UpgradeTier::None.fuel_capacity(BASE_FUEL_CAPACITY), 80_000);
        assert_eq!(UpgradeTier::Inferium.fuel_capacity(BASE_FUEL_CAPACITY), 160_000);
        assert_eq!(UpgradeTier::AwakenedSupremium.fuel_capacity(BASE_FUEL_CAPACITY), 560_000);

        assert_eq!(UpgradeTier::None.fertilizer_range(), 1);
        assert_eq!(fertilizer_area_side(UpgradeTier::None), 3);
        assert_eq!(UpgradeTier::Inferium.fertilizer_range(), 2);
        assert_eq!(fertilizer_area_side(UpgradeTier::Inferium), 5);
        assert_eq!(UpgradeTier::AwakenedSupremium.fertilizer_range(), 7);
        assert_eq!(fertilizer_area_side(UpgradeTier::AwakenedSupremium), 15);

        assert_eq!(
            UpgradeTier::from_item_id("mysticalagriculture:imperium_machine_upgrade"),
            Some(UpgradeTier::Imperium)
        );
        assert_eq!(
            UpgradeTier::from_item_id("mysticalagriculture:awakened_supremium_upgrade"),
            Some(UpgradeTier::AwakenedSupremium)
        );
        assert_eq!(UpgradeTier::from_item_id("minecraft:diamond"), None);
    }

    #[test]
    fn energy_buffer_charges_from_solid_fuel_and_respects_capacity() {
        let mut buf = EnergyBuffer::new(BASE_FUEL_CAPACITY);
        // Coal burn time = 1600 ticks -> 32,000 FE
        let consumed = buf.charge_from_fuel(1600, 20);
        assert!(consumed);
        assert_eq!(buf.fuel_item_value, 32_000);
        // Transfers min(fuel_left, usage*2=40, room)
        assert_eq!(buf.energy, 40);
        assert_eq!(buf.fuel_left, 31_960);

        // Next tick does NOT consume another fuel item
        let consumed2 = buf.charge_from_fuel(1600, 20);
        assert!(!consumed2);
        assert_eq!(buf.energy, 80);

        // Drain full buffer
        for _ in 0..800 {
            buf.charge_from_fuel(0, 20);
        }
        assert_eq!(buf.energy, 32_000);
        assert_eq!(buf.fuel_left, 0);
        assert_eq!(buf.fuel_item_value, 0);

        // Consumption & capacity clamping
        assert!(buf.consume(20));
        assert_eq!(buf.energy, 31_980);
        assert!(!buf.consume(50_000));
        buf.set_capacity(10_000);
        assert_eq!(buf.energy, 10_000);
    }

    #[test]
    fn solid_fuel_burn_times_cover_common_fuels() {
        assert_eq!(solid_fuel_burn_time("minecraft:coal"), 1600);
        assert_eq!(solid_fuel_burn_time("minecraft:charcoal"), 1600);
        assert_eq!(solid_fuel_burn_time("minecraft:coal_block"), 16000);
        assert_eq!(solid_fuel_burn_time("minecraft:oak_planks"), 300);
        assert_eq!(solid_fuel_burn_time("minecraft:stick"), 100);
        assert_eq!(solid_fuel_burn_time("minecraft:oak_slab"), 150);
        assert_eq!(solid_fuel_burn_time("mysticalagriculture:supremium_coal"), 38400);
        assert_eq!(solid_fuel_burn_time("minecraft:stone"), 0);
    }

    #[test]
    fn infuser_tier_selection_matches_java() {
        // Progress active and slot still has >=4 -> keep progressing
        assert_eq!(infuser_next_index(5, Some(1), 50, [8, 4, 0, 0, 0, 0]), (Some(1), false));
        // Progress active and slot dropped <4 -> reset and pick highest below selected_index
        assert_eq!(infuser_next_index(5, Some(1), 50, [8, 3, 4, 0, 0, 0]), (Some(2), true));
        // Ignore slots >= selected_index
        assert_eq!(infuser_next_index(2, None, 0, [4, 4, 16, 16, 0, 0]), (Some(1), false));
        // Selected index 0 -> cannot infuse anything
        assert_eq!(infuser_next_index(0, None, 0, [64, 64, 64, 64, 64, 64]), (None, false));
        // All counts < 4 -> None
        assert_eq!(infuser_next_index(5, None, 0, [3, 3, 3, 3, 3, 3]), (None, false));

        assert_eq!(EssenceTier::Inferium.next(), Some(EssenceTier::Prudentium));
        assert_eq!(EssenceTier::Insanium.next(), None);
        assert!(is_reusable_crystal("mysticalagriculture:master_infusion_crystal"));
        assert!(!is_reusable_crystal("mysticalagriculture:infusion_crystal"));
    }

    #[test]
    fn fertilizer_scanner_covers_full_area_in_front_for_all_facings() {
        let origin = [10, 64, 20];
        for facing in [Facing::North, Facing::South, Facing::East, Facing::West] {
            let mut idx = -1;
            let mut visited = std::collections::BTreeSet::new();
            for _ in 0..9 {
                let (next, pos) = fertilizer_next_position(origin, facing, UpgradeTier::None, idx);
                idx = next;
                assert_eq!(pos[1], origin[1]);
                visited.insert(pos);
            }
            assert_eq!(visited.len(), 9, "facing {facing:?} must visit 9 unique cells");
            let (fx, fz) = facing.step();
            let center = [origin[0] + fx * 2, origin[1], origin[2] + fz * 2];
            assert!(visited.contains(&center), "center must be scanned for {facing:?}");
            for p in &visited {
                assert!((p[0] - center[0]).abs() <= 1);
                assert!((p[2] - center[2]).abs() <= 1);
            }
            // Wraps around cleanly
            let (wrapped, _) = fertilizer_next_position(origin, facing, UpgradeTier::None, idx);
            assert_eq!(wrapped, 0);
        }
    }

    #[test]
    fn farmer_recipe_matching_and_deterministic_rolls() {
        let sugarcane = FarmerRecipeData {
            seeds: vec!["minecraft:sugar_cane".into()],
            soil: vec!["minecraft:dirt".into(), "minecraft:sand".into()],
            crux: vec![],
            stages: 7,
            results: vec![
                FarmerResult { item_id: "minecraft:sugar_cane".into(), count: 1, chance: 1.0 },
                FarmerResult { item_id: "minecraft:sugar_cane".into(), count: 1, chance: 0.5 },
            ],
        };
        assert!(sugarcane.matches("minecraft:sugar_cane", "minecraft:dirt", None));
        assert!(sugarcane.matches("minecraft:sugar_cane", "minecraft:sand", None));
        assert!(!sugarcane.matches("minecraft:sugar_cane", "minecraft:stone", None));
        assert_eq!(sugarcane.total_operation_time(UpgradeTier::None), 5600);
        assert_eq!(sugarcane.total_operation_time(UpgradeTier::Imperium), 700);

        // Deterministic roll check
        let mut rng_a = 42u64;
        let mut rng_b = 42u64;
        let mut bonus_hits = 0;
        for _ in 0..100 {
            let ra = sugarcane.roll_results(&mut rng_a);
            let rb = sugarcane.roll_results(&mut rng_b);
            assert_eq!(ra, rb);
            assert_eq!(ra[0], ("minecraft:sugar_cane".into(), 1));
            if ra.len() == 2 {
                bonus_hits += 1;
            }
        }
        assert!(bonus_hits > 20 && bonus_hits < 80, "50% chance should hit roughly half, got {bonus_hits}");

        // Crux requirement
        let crux_recipe = FarmerRecipeData {
            seeds: vec!["mysticalagriculture:nether_star_seeds".into()],
            soil: vec!["mysticalagriculture:supremium_farmland".into()],
            crux: vec!["mysticalagradditions:nether_star_crux".into()],
            stages: 7,
            results: vec![],
        };
        assert!(!crux_recipe.matches("mysticalagriculture:nether_star_seeds", "mysticalagriculture:supremium_farmland", None));
        assert!(crux_recipe.matches(
            "mysticalagriculture:nether_star_seeds",
            "mysticalagriculture:supremium_farmland",
            Some("mysticalagradditions:nether_star_crux")
        ));
    }

    #[test]
    fn farmer_progress_tracks_stages_and_completes() {
        let mut prog = FarmerProgress::default();
        let op = 10;
        let stages = 3;
        for tick in 1..30 {
            assert!(!prog.tick(op, stages));
            assert_eq!(prog.current_stage(op), ((tick / op) + 1).clamp(1, stages));
        }
        assert!(prog.tick(op, stages));
        assert_eq!(prog.progress, 0);
        assert_eq!(prog.stage_progress, 0);
    }

    #[test]
    fn helper_validations() {
        assert!(is_valid_id(MOD_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("Invalid ID"));
        assert_eq!(Facing::for_placement("north"), Facing::South);
        assert_eq!(Facing::for_placement("east"), Facing::West);
        assert_eq!(clamp_enchanternator_level(0), 1);
        assert_eq!(clamp_enchanternator_level(99), 5);
        assert_eq!(clamp_infuser_index(-2), 0);
        assert_eq!(clamp_infuser_index(9), 5);
        assert_eq!(vanilla_crop_max_age("minecraft:wheat"), Some(7));
        assert_eq!(vanilla_crop_max_age("minecraft:beetroots"), Some(3));
        assert_eq!(vanilla_crop_max_age("minecraft:stone"), None);
        assert!(is_known_fertilizer("minecraft:bone_meal"));
        assert!(!is_known_fertilizer("minecraft:dirt"));
        assert_eq!(MachineKind::parse("mysticalautomation:farmer"), Some(MachineKind::Farmer));
        assert_eq!(MachineKind::parse("infuser"), Some(MachineKind::Infuser));
    }

    #[test]
    fn infuser_output_slot_chains_intermediate_tiers() {
        // Target = Insanium (5): Inf->Pru(2), Pru->Ter(3), Ter->Imp(4), Imp->Sup(5), Sup->Out(8)
        assert_eq!(infuser_output_slot(0, 5), 2);
        assert_eq!(infuser_output_slot(1, 5), 3);
        assert_eq!(infuser_output_slot(2, 5), 4);
        assert_eq!(infuser_output_slot(3, 5), 5);
        assert_eq!(infuser_output_slot(4, 5), 8);
        // Target = Tertium (2): Inf->Pru(2), Pru->Out(8)
        assert_eq!(infuser_output_slot(0, 2), 2);
        assert_eq!(infuser_output_slot(1, 2), 8);
        // Target = Prudentium (1): Inf->Out(8)
        assert_eq!(infuser_output_slot(0, 1), 8);
        // Progressing index >= selected_index resets progress
        assert_eq!(infuser_next_index(2, Some(2), 50, [4, 4, 4, 0, 0, 0]), (Some(1), true));
        assert_eq!(infuser_next_index(0, Some(0), 50, [4, 0, 0, 0, 0, 0]), (None, true));
    }

    #[test]
    fn button_hit_regions_cover_all_controls_without_overlap() {
        for i in 0..6 {
            let x = 28.0 + (i as f32) * 18.0 + 6.0;
            assert_eq!(infuser_button_hit(x, 46.0), Some(i));
        }
        assert_eq!(infuser_button_hit(10.0, 46.0), None);
        assert_eq!(infuser_button_hit(34.0, 20.0), None);

        assert_eq!(enchanternator_button_hit(94.0, 56.0), Some(ENCHANTERNATOR_BTN_DEC));
        assert_eq!(enchanternator_button_hit(110.0, 56.0), Some(ENCHANTERNATOR_BTN_INC));
        assert_eq!(enchanternator_button_hit(102.0, 56.0), None);
        assert_eq!(clamp_enchanternator_level_with_off(-3), 0);
        assert_eq!(clamp_enchanternator_level_with_off(0), 0);
        assert_eq!(clamp_enchanternator_level_with_off(9), 5);
    }

    #[test]
    fn machine_config_roundtrips_toml_and_defaults_enabled() {
        let def = MachineConfig::default();
        for kind in MachineKind::ALL {
            assert!(def.is_enabled(kind));
        }
        assert!(def.farmer_dynamic_mystical_agriculture_recipes);

        let mut custom = MachineConfig::default();
        custom.set_enabled(MachineKind::Crafter, false);
        custom.set_enabled(MachineKind::Enchanternator, false);
        custom.farmer_dynamic_mystical_agriculture_recipes = false;
        let toml = custom.to_toml();
        let parsed = MachineConfig::parse_toml(&toml);
        assert_eq!(parsed, custom);
        assert!(parsed.summary().contains("crafter=off"));
        assert!(parsed.summary().contains("dynamicMA=false"));
    }

    #[test]
    fn optional_recipe_gating_matches_dependencies() {
        assert!(optional_recipe_keys(false, false).is_empty());
        assert!(optional_recipe_keys(false, true).is_empty());
        assert_eq!(optional_recipe_keys(true, false).len(), 13);
        let both = optional_recipe_keys(true, true);
        assert_eq!(both.len(), 14);
        assert!(both.contains(&"recipe/mysticalautomation:farmer"));
        assert!(both.contains(&"recipe/mysticalautomation:farmer/inferium_seeds_tier_6"));
    }

    #[test]
    fn status_codes_roundtrip_including_redstone_and_disabled() {
        for status in [
            MachineStatus::Idle,
            MachineStatus::Running,
            MachineStatus::NoFuel,
            MachineStatus::NoRecipe,
            MachineStatus::NoCrystal,
            MachineStatus::OutputFull,
            MachineStatus::Scanning,
            MachineStatus::RedstonePaused,
            MachineStatus::Disabled,
        ] {
            assert_eq!(MachineStatus::from_code(status as i32), status);
            assert!(status.lang_key().starts_with("gui.mysticalautomation.status."));
        }
    }
}
