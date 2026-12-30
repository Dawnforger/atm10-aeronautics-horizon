#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn mod_id_and_identifier_validation() {
        assert!(is_valid_id(MOD_ID));
        assert!(is_valid_id("mffs:projector"));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("MFFS:Projector"));
        assert!(!is_valid_id("mffs/projector"));
    }

    #[test]
    fn config_defaults_match_mffs_5_4_44() {
        let cfg = Config::default();
        assert!(cfg.enable_electricity);
        assert!(cfg.use_cache);
        assert_eq!(cfg.max_ff_gen_per_tick, 1_000_000);
        assert!(cfg.allow_op_biometry_override);
        assert!(cfg.interact_creative);
        assert_eq!(cfg.max_custom_mode_scale, 200);
        assert_eq!(cfg.coercion_fe_per_fortron, 400);
        assert_eq!(cfg.coercion_fortron_to_fe_loss, 1);
        assert_eq!(cfg.coercion_fortron_per_tick, 200);
        assert_eq!(cfg.coercion_fortron_per_tick_speed_module, 200);
        assert_eq!(cfg.catalyst_multiplier, 2.0);
        assert_eq!(cfg.catalyst_burn_time, 200);
        assert_eq!(cfg.interdiction_kill_energy, 0);
        assert!(!cfg.disable_ff_effects_for_authorized);
    }

    #[test]
    fn capacity_formulas_match_upstream() {
        assert_eq!(fortron_capacity_mb(COERCION_BASE_CAPACITY, DEFAULT_CAPACITY_BOOST, 0), 30_000);
        assert_eq!(fortron_capacity_mb(COERCION_BASE_CAPACITY, DEFAULT_CAPACITY_BOOST, 2), 40_000);
        assert_eq!(fortron_capacity_mb(CAPACITOR_BASE_CAPACITY, CAPACITOR_CAPACITY_BOOST, 0), 700_000);
        assert_eq!(fortron_capacity_mb(CAPACITOR_BASE_CAPACITY, CAPACITOR_CAPACITY_BOOST, 3), 730_000);
        assert_eq!(fortron_capacity_mb(PROJECTOR_BASE_CAPACITY, DEFAULT_CAPACITY_BOOST, 4), 520_000);
    }

    #[test]
    fn module_fortron_costs_match_modmodules() {
        assert_eq!(ModuleType::Reinforcement.fortron_cost(), 50.0);
        assert_eq!(ModuleType::Disintegration.fortron_cost(), 20.0);
        assert_eq!(ModuleType::Stabilization.fortron_cost(), 20.0);
        assert_eq!(ModuleType::Collection.fortron_cost(), 15.0);
        assert_eq!(ModuleType::Inverter.fortron_cost(), 15.0);
        assert_eq!(ModuleType::BlockAlter.fortron_cost(), 15.0);
        assert_eq!(ModuleType::BlockAccess.fortron_cost(), 10.0);
        assert_eq!(ModuleType::AntiSpawn.fortron_cost(), 10.0);
        assert_eq!(ModuleType::Translation.fortron_cost(), 1.6);
        assert_eq!(ModuleType::Camouflage.fortron_cost(), 1.5);
        assert_eq!(ModuleType::Scale.fortron_cost(), 1.2);
        assert_eq!(ModuleType::Rotation.fortron_cost(), 0.1);
        assert_eq!(ModuleType::from_item_id("mffs:shock_module"), Some(ModuleType::Shock));
        assert_eq!(ModuleType::from_item_id("anti_spawn"), Some(ModuleType::AntiSpawn));
        assert_eq!(ModuleType::from_item_id("unknown"), None);
    }

    #[test]
    fn coercion_deriver_derive_and_integrate() {
        let cfg = Config::default();
        let mut d = CoercionDeriverState::default();
        assert_eq!(d.fortron_capacity(), 30_000);
        assert_eq!(d.max_fe_transfer_rate(), 1_500_000);

        d.modules.add(ModuleType::Speed, 2);
        assert_eq!(d.max_fe_transfer_rate(), 1_875_000);
        d.active = true;
        assert_eq!(d.max_fortron_per_tick(&cfg), 600);

        // Derive with catalyst (2x multiplier) and FE
        d.energy_stored = 1_000_000;
        d.catalyst_count = 1;
        d.tick(&cfg);
        assert_eq!(d.fortron_produced_last_tick, 1200);
        assert_eq!(d.fortron_stored, 1200);
        assert_eq!(d.catalyst_ticks, 199);
        assert_eq!(d.energy_stored, 1_000_000 - 1200 * 400);

        // Integrate mode converts Fortron back to FE with 1 FE/Fortron loss (399 FE per Fortron)
        d.energy_mode = EnergyMode::Integrate;
        d.energy_stored = 0;
        d.catalyst_ticks = 0;
        d.tick(&cfg);
        assert_eq!(d.fortron_stored, 600);
        assert_eq!(d.energy_stored, 600 * 399);
    }

    #[test]
    fn coercion_deriver_catalyst_only_fallback_and_inactive_noop() {
        let cfg = Config::default();
        let mut d = CoercionDeriverState::default();
        d.catalyst_count = 2;
        d.tick(&cfg);
        assert_eq!(d.fortron_stored, 0);

        d.active = true;
        d.tick(&cfg);
        assert_eq!(d.fortron_stored, 400);
        assert_eq!(d.catalyst_count, 1);
        assert_eq!(d.catalyst_ticks, 199);
    }

    #[test]
    fn capacitor_range_rate_and_transfer_modes() {
        let mut cap = FortronCapacitorState::default();
        cap.modules.add(ModuleType::Scale, 5);
        cap.modules.add(ModuleType::Speed, 4);
        assert_eq!(cap.transmission_range(), 20);
        assert_eq!(cap.transmission_rate(), 450);

        // Distribute
        let mut src = FortronNode { pos: [0, 0, 0], stored: 1000, capacity: 2000 };
        let mut peers = vec![
            FortronNode { pos: [1, 0, 0], stored: 0, capacity: 1000 },
            FortronNode { pos: [2, 0, 0], stored: 0, capacity: 1000 },
        ];
        let moved = transfer_fortron(&mut src, &mut peers, TransferMode::Distribute, 300);
        assert_eq!(moved, 600);
        assert_eq!(src.stored, 400);
        assert_eq!(peers[0].stored, 300);
        assert_eq!(peers[1].stored, 300);

        // Drain
        let drained = transfer_fortron(&mut src, &mut peers, TransferMode::Drain, 200);
        assert_eq!(drained, 400);
        assert_eq!(src.stored, 800);
        assert_eq!(peers[0].stored, 100);
        assert_eq!(peers[1].stored, 100);

        // Equalize
        let mut eq_src = FortronNode { pos: [0, 0, 0], stored: 1000, capacity: 1000 };
        let mut eq_peers = vec![FortronNode { pos: [1, 0, 0], stored: 0, capacity: 1000 }];
        let eq_moved = transfer_fortron(&mut eq_src, &mut eq_peers, TransferMode::Equalize, 1000);
        assert_eq!(eq_moved, 500);
        assert_eq!(eq_src.stored, 500);
        assert_eq!(eq_peers[0].stored, 500);
    }

    #[test]
    fn projector_modes_produce_deterministic_shells() {
        let origin = [10, 64, -5];
        let mut p = ProjectorState::default();
        p.scale = 2;

        // Cube of half-size 2 is 5x5x5 = 125 total, minus interior 3x3x3 = 27 -> 98 shell blocks.
        p.mode = ProjectorMode::Cube;
        let cube = p.calculate_field_positions(origin, SAFE_FIELD_POINT_CAP);
        assert_eq!(cube.len(), 98);
        assert!(!cube.contains(&origin));
        assert!(cube.contains(&[12, 66, -3]));
        assert!(!cube.contains(&[10, 64, -4]));

        // Dome cuts everything below origin Y
        p.modules.add(ModuleType::Dome, 1);
        let dome = p.calculate_field_positions(origin, SAFE_FIELD_POINT_CAP);
        assert!(dome.iter().all(|pos| pos[1] >= origin[1]));
        assert!(dome.len() < cube.len());
        p.modules.clear();

        // Sphere, Tube, Pyramid, Cylinder are all non-empty and deterministic
        for mode in [
            ProjectorMode::Sphere,
            ProjectorMode::Tube,
            ProjectorMode::Pyramid,
            ProjectorMode::Cylinder,
        ] {
            p.mode = mode;
            let a = p.calculate_field_positions(origin, SAFE_FIELD_POINT_CAP);
            let b = p.calculate_field_positions(origin, SAFE_FIELD_POINT_CAP);
            assert!(!a.is_empty(), "mode {mode:?} should produce blocks");
            assert_eq!(a, b, "mode {mode:?} must be deterministic");
            assert!(!a.contains(&origin));
        }

        // Custom mode respects saved points
        p.mode = ProjectorMode::Custom;
        p.custom_primary = Some([10, 64, -5]);
        p.custom_secondary = Some([12, 66, -3]);
        let custom = p.calculate_field_positions(origin, SAFE_FIELD_POINT_CAP);
        // 3x3x3 hollow shell = 27 - 1 = 26, minus origin = 25
        assert_eq!(custom.len(), 25);
    }

    #[test]
    fn projector_translation_rotation_speed_and_cost() {
        let mut p = ProjectorState::default();
        p.modules.add(ModuleType::Speed, 3);
        p.modules.add(ModuleType::Shock, 2);
        assert_eq!(p.projection_speed(), 28 + 28 * 3);
        assert_eq!(ProjectorState::amplifier(500), 1.0);
        assert_eq!(ProjectorState::amplifier(3500), 3.0);
        assert_eq!(ProjectorState::amplifier(50_000), 10.0);
        assert!(p.fortron_cost(500) > 0);
        assert_eq!(p.shock_damage(), 2.0);

        p.side_modules.entry(Facing::Up).or_default().add(ModuleType::Translation, 3);
        assert_eq!(p.effective_translation(), [0, 3, 0]);
    }

    #[test]
    fn biometric_and_interdiction_security_rules() {
        let cfg = Config::default();
        let owner = 1u128;
        let friend = 2u128;
        let intruder = 3u128;

        let mut bio = BiometricState {
            active: true,
            frequency: 42,
            fortron_stored: 1000,
            master_uuid: Some(owner),
            rights: Default::default(),
        };
        bio.set_permission(friend, FieldPermission::UseBlocks, true);

        assert!(bio.is_access_granted(owner, FieldPermission::PlaceBlocks, false, &cfg));
        assert!(bio.is_access_granted(friend, FieldPermission::UseBlocks, false, &cfg));
        assert!(!bio.is_access_granted(friend, FieldPermission::PlaceBlocks, false, &cfg));
        assert!(!bio.is_access_granted(intruder, FieldPermission::UseBlocks, false, &cfg));
        assert!(bio.is_access_granted(intruder, FieldPermission::UseBlocks, true, &cfg));

        let mut im = InterdictionState::default();
        im.active = true;
        im.frequency = 42;
        im.modules.add(ModuleType::Scale, 10);
        im.modules.add(ModuleType::Warn, 5);
        im.modules.add(ModuleType::AntiSpawn, 1);
        im.modules.add(ModuleType::AntiPersonnel, 1);
        im.modules.add(ModuleType::BlockAccess, 1);
        im.modules.add(ModuleType::BlockAlter, 1);
        im.modules.add(ModuleType::Confiscation, 1);
        im.banned_items.insert("minecraft:tnt".into());

        assert_eq!(im.action_range(), 10);
        assert_eq!(im.warning_range(), 18);
        assert_eq!(im.amplifier(), 1);
        assert!(im.should_confiscate("minecraft:tnt"));
        assert!(!im.should_confiscate("minecraft:apple"));
        im.confiscation_mode = ConfiscationMode::Whitelist;
        assert!(!im.should_confiscate("minecraft:tnt"));
        assert!(im.should_confiscate("minecraft:apple"));

        assert_eq!(im.evaluate_mob_spawn([0, 0, 0], [5, 0, 0]), InterdictionAction::BlockSpawn);
        assert_eq!(im.evaluate_mob_spawn([0, 0, 0], [15, 0, 0]), InterdictionAction::Allow);
        assert_eq!(
            im.evaluate_player([0, 0, 0], [5, 0, 0], false, false, false, &cfg),
            InterdictionAction::ShockAndKill
        );
        assert_eq!(
            im.evaluate_player([0, 0, 0], [14, 0, 0], false, false, false, &cfg),
            InterdictionAction::Warn
        );
        assert_eq!(
            im.evaluate_player([0, 0, 0], [5, 0, 0], true, false, false, &cfg),
            InterdictionAction::Confiscate
        );

        let mut grid = FrequencyGrid::default();
        grid.biometrics.insert(("minecraft:overworld".into(), [0, 0, 0]), bio);
        grid.interdictions.insert(("minecraft:overworld".into(), [0, 0, 0]), im);
        assert!(grid.is_block_spawn_prevented("minecraft:overworld", [3, 0, 0]));
        assert!(grid.check_permission("minecraft:overworld", [3, 0, 0], owner, FieldPermission::PlaceBlocks, false));
        assert!(grid.check_permission("minecraft:overworld", [3, 0, 0], friend, FieldPermission::UseBlocks, false));
        assert!(!grid.check_permission("minecraft:overworld", [3, 0, 0], intruder, FieldPermission::UseBlocks, false));
        assert!(!grid.check_permission("minecraft:overworld", [3, 0, 0], friend, FieldPermission::PlaceBlocks, false));
        assert!(grid.check_permission("minecraft:overworld", [3, 0, 0], owner, FieldPermission::BypassDefense, false));
        assert!(!grid.check_permission("minecraft:overworld", [3, 0, 0], intruder, FieldPermission::BypassDefense, false));
        assert!(!grid.check_permission("minecraft:overworld", [14, 0, 0], intruder, FieldPermission::BypassDefense, false));
        assert!(grid.check_permission("minecraft:overworld", [3, 0, 0], intruder, FieldPermission::BypassDefense, true));
        assert!(!grid.check_permission("minecraft:overworld", [3, 0, 0], intruder, FieldPermission::BypassConfiscation, false));
        grid.config.allow_op_biometry_override = false;
        assert!(!grid.check_permission("minecraft:overworld", [3, 0, 0], intruder, FieldPermission::BypassDefense, true));
    }

    #[test]
    fn custom_bounds_and_frequency_generation() {
        assert_eq!(validate_custom_bounds([0, 0, 0], [10, 5, 2], 200), Ok([11, 6, 3]));
        assert_eq!(validate_custom_bounds([0, 0, 0], [201, 0, 0], 200), Err(201));

        let f1 = generate_frequency(1);
        let f2 = generate_frequency(2);
        assert!((1..=999_999).contains(&f1));
        assert!((1..=999_999).contains(&f2));
        assert_ne!(f1, f2);
        assert_eq!(f1, generate_frequency(1));
    }

    #[test]
    fn frequency_grid_remove_cleans_projected_fields() {
        let mut grid = FrequencyGrid::default();
        grid.upsert_device(GridDevice {
            kind: MachineKind::Projector,
            dimension: "minecraft:overworld".into(),
            pos: [0, 64, 0],
            frequency: 7,
            active: true,
            range: 4,
            has_anti_spawn: false,
            has_block_access: false,
            has_block_alter: false,
        });
        grid.fields.insert(
            ("minecraft:overworld".into(), [1, 64, 0]),
            ProjectedFieldMeta {
                dimension: "minecraft:overworld".into(),
                projector_pos: [0, 64, 0],
                frequency: 7,
                shock_damage: 1.0,
                glow: false,
                reinforced: true,
            },
        );
        assert!(grid.is_protected_field("minecraft:overworld", [1, 64, 0]));
        assert!(grid.has_overlapping_fusion("minecraft:overworld", [1, 64, 0], 7, [2, 64, 0]));
        assert_eq!(grid.summary(), (1, 1, 1));
        grid.remove_device("minecraft:overworld", [0, 64, 0]);
        assert!(!grid.is_protected_field("minecraft:overworld", [1, 64, 0]));
        assert_eq!(grid.summary(), (0, 0, 0));
    }
}
