#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn catalog_ids_are_valid_and_unique() {
        assert_eq!(BLOCKS.len(), 30);
        assert_eq!(ITEMS.len(), 14);
        assert_eq!(THRUSTER_BLOCKS.len(), 7);
        for &b in BLOCKS {
            assert!(is_valid_id(b), "invalid block id: {b}");
        }
        for &i in ITEMS {
            assert!(is_valid_id(i), "invalid item id: {i}");
        }
        assert!(is_valid_id(MOD_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("INVALID"));
    }

    #[test]
    fn fuel_registries_match_jar_data() {
        assert_eq!(LIQUID_FUELS.len(), 24);
        assert_eq!(SOLID_FUELS.len(), 13);

        let turp = lookup_liquid_fuel("createpropulsion:turpentine").unwrap();
        assert_eq!(turp.thrust_multiplier, 1.0);
        assert_eq!(turp.consumption_multiplier, 1.0);
        assert!(turp.required_mod.is_none());

        let lh2 = lookup_liquid_fuel("northstar:liquid_hydrogen").unwrap();
        assert_eq!(lh2.thrust_multiplier, 1.25);
        assert_eq!(lh2.required_mod, Some("northstar"));

        let coal = lookup_solid_fuel("minecraft:coal").unwrap();
        assert_eq!(coal.burn_ticks, Some(4000));
        assert_eq!(coal.consumption_multiplier, 0.4);
        assert!(!coal.is_tag);

        let logs = lookup_solid_fuel("#minecraft:logs").unwrap();
        assert!(logs.is_tag);
        assert_eq!(logs.thrust_multiplier, 0.35);

        assert!(lookup_liquid_fuel("minecraft:water").is_none());
        assert_eq!(CORAL_FE_PER_MB, 16);
    }

    #[test]
    fn atmosphere_pressure_and_thrust_scaling() {
        let mut cfg = PropulsionConfig::default();
        let ow = lookup_atmosphere("minecraft:overworld").unwrap();
        assert!((pressure_at_altitude(ow, 63) - 1.225).abs() < 1e-6);
        assert!((pressure_at_altitude(ow, 263) - 0.0).abs() < 1e-6);
        assert!((pressure_at_altitude(ow, 163) - 0.6125).abs() < 1e-6);

        // Disabled by default in PropulsionConfig
        assert_eq!(atmospheric_thrust_factor("minecraft:overworld", 300, &cfg), 1.0);

        cfg.use_atmospheric_pressure = true;
        let sea = atmospheric_thrust_factor("minecraft:overworld", 63, &cfg);
        let vac = atmospheric_thrust_factor("minecraft:overworld", 300, &cfg);
        assert!(sea > vac);
        assert!((sea - 1.0).abs() < 1e-6);
        assert!((vac - 0.75).abs() < 1e-6);
    }

    #[test]
    fn standard_thruster_consumes_fuel_and_computes_thrust() {
        let cfg = PropulsionConfig::default();
        let mut t = ThrusterState::new(ThrusterKind::Standard, &cfg);
        assert_eq!(t.fill_fuel("minecraft:water", 1000, &cfg), 0);
        assert_eq!(t.fill_fuel("createpropulsion:turpentine", 500, &cfg), 500);
        assert_eq!(t.fill_fuel("createpropulsion:turpentine", 800, &cfg), 500);
        assert_eq!(t.fuel_mb, 1000);

        // Redstone 0 => idle
        let idle = t.tick("minecraft:overworld", 64, &cfg);
        assert!(!idle.active);
        assert_eq!(idle.thrust_units, 0.0);

        // Full throttle, unobstructed => base thrust 533.333...
        t.redstone_power = 15;
        let r = t.tick("minecraft:overworld", 64, &cfg);
        assert!(r.active);
        assert!((r.thrust_units - cfg.base_thrust).abs() < 1e-6);
        assert!((r.thrust_kn - (cfg.base_thrust / 1000.0)).abs() < 1e-6);
        assert_eq!(r.consumed_fuel_mb, 1);
        assert_eq!(t.fuel_mb, 999);
        assert!(r.plume_damage > 0.0);

        // Half obstructed
        t.empty_blocks = 5;
        let r2 = t.tick("minecraft:overworld", 64, &cfg);
        assert!((r2.obstruction_efficiency - 0.5).abs() < 1e-6);
        assert!((r2.thrust_units - cfg.base_thrust * 0.5).abs() < 1e-6);
    }

    #[test]
    fn multiblock_and_oxidizer_efficiency() {
        let cfg = PropulsionConfig::default();
        let mut t = ThrusterState::new(ThrusterKind::Standard, &cfg);
        t.fill_fuel("createpropulsion:turpentine", 1000, &cfg);
        t.redstone_power = 15;
        t.multiblock_size = 3;
        t.has_oxidizer = true;

        // 3x3x3 thrust multiplier = 1.5x; fuel drain = 1.0 * 0.4 * 0.75 = 0.3 mB/t
        let r1 = t.tick("minecraft:overworld", 64, &cfg);
        assert!((r1.thrust_units - cfg.base_thrust * 1.5).abs() < 1e-6);
        assert_eq!(r1.consumed_fuel_mb, 0);
        let _ = t.tick("minecraft:overworld", 64, &cfg);
        let _ = t.tick("minecraft:overworld", 64, &cfg);
        let r4 = t.tick("minecraft:overworld", 64, &cfg);
        assert_eq!(r4.consumed_fuel_mb, 1); // 4 * 0.3 = 1.2 => drains 1 mB
    }

    #[test]
    fn ion_solid_and_creative_thrusters() {
        let cfg = PropulsionConfig::default();

        // Ion thruster
        let mut ion = ThrusterState::new(ThrusterKind::Ion, &cfg);
        assert_eq!(ion.insert_energy(4000, &cfg), 4000);
        assert_eq!(ion.insert_energy(100, &cfg), 0);
        ion.redstone_power = 15;
        ion.multiblock_size = 2;
        let ri = ion.tick("minecraft:overworld", 64, &cfg);
        assert!(ri.active);
        assert_eq!(ri.consumed_fe, 40);
        assert!((ri.thrust_units - 800.0 * 1.3).abs() < 1e-6);

        // Solid fuel thruster
        let mut solid = ThrusterState::new(ThrusterKind::SolidFuel, &cfg);
        assert!(!solid.load_solid_fuel("minecraft:stone"));
        assert!(solid.load_solid_fuel("minecraft:coal"));
        assert_eq!(solid.solid_burn_ticks, 4000);
        solid.redstone_power = 15;
        let rs = solid.tick("minecraft:overworld", 64, &cfg);
        assert!(rs.active);
        assert!((rs.thrust_units - 200.0).abs() < 1e-6);
        assert_eq!(solid.solid_burn_ticks, 3999);

        // Creative thruster respects cap
        let mut creative = ThrusterState::new(ThrusterKind::Creative, &cfg);
        creative.creative_override_thrust = Some(99_999.0);
        creative.redstone_power = 15;
        let rc = creative.tick("minecraft:overworld", 64, &cfg);
        assert!(rc.active);
        assert_eq!(rc.thrust_units, cfg.creative_max_thrust);
    }

    #[test]
    fn coral_generator_converts_10mb_to_160fe() {
        let mut coral_gen = CoralGeneratorState::default();
        assert_eq!(coral_gen.tick(), 0);
        assert_eq!(coral_gen.fill_coral(5000), 5000);
        assert_eq!(coral_gen.fill_coral(5000), 3000);
        assert_eq!(coral_gen.coral_mb, CORAL_GEN_FLUID_CAPACITY_MB);

        let produced = coral_gen.tick();
        assert_eq!(produced, 160);
        assert_eq!(coral_gen.coral_mb, 7990);
        assert_eq!(coral_gen.energy_fe, 160);

        assert_eq!(coral_gen.extract_energy(100), 100);
        assert_eq!(coral_gen.energy_fe, 60);

        // Stops when buffer too full for next 160 FE chunk
        coral_gen.energy_fe = CORAL_GEN_ENERGY_CAPACITY - 100;
        assert_eq!(coral_gen.tick(), 0);
        assert_eq!(coral_gen.coral_mb, 7990);
    }

    #[test]
    fn burners_and_stirling_engine() {
        let cfg = PropulsionConfig::default();
        let mut solid = BurnerState::new(BurnerKind::Solid);
        assert!(solid.add_solid_fuel(200, &cfg));
        for _ in 0..10 {
            solid.tick();
        }
        assert!(solid.is_lit());
        assert!((solid.heat - 15.0).abs() < 1e-4);

        let mut liquid = BurnerState::new(BurnerKind::Liquid);
        assert_eq!(liquid.fill_liquid_fuel(100, 1000), 100);
        liquid.tick();
        assert!(liquid.is_lit());
        assert_eq!(liquid.fluid_mb, 98);
        assert_eq!(liquid.burn_ticks, 19);

        let mut engine = StirlingEngineState::default();
        assert!(!engine.tick(0.0, &cfg));
        assert_eq!(engine.generated_su(&cfg), 0.0);

        assert!(engine.tick(solid.heat, &cfg));
        assert!((engine.generated_su(&cfg) - (16.0 * 64.0)).abs() < 1e-6);
        let disp0 = engine.piston_displacement(&cfg);
        assert!(disp0 > 0.0 && disp0 < 1.0);
    }

    #[test]
    fn redstone_transmission_and_flicker_guard() {
        let mut tx = RedstoneTransmissionState::default();
        assert!(tx.apply_signal(15));
        assert_eq!(tx.shift_level, 256);
        assert!((tx.rotation_speed_modifier() - 1.0).abs() < 1e-6);

        tx.mode = tx.mode.next();
        assert_eq!(tx.mode, TransmissionMode::Digital);
        assert!(tx.apply_signal(0));
        assert_eq!(tx.shift_level, 0);
        assert_eq!(tx.rotation_speed_modifier(), 0.0);

        tx.mode = tx.mode.next();
        assert_eq!(tx.mode, TransmissionMode::Invert);
        assert!(tx.apply_signal(0));
        assert_eq!(tx.shift_level, 256);

        // Exceed flicker threshold
        tx.flicker_score = TRANSMISSION_FLICKER_THRESHOLD + 1;
        assert!(!tx.apply_signal(15));
        tx.decay_flicker();
        assert!(tx.apply_signal(15));
    }

    #[test]
    fn tilt_adapter_and_energy_distribution() {
        let cfg = PropulsionConfig::default();
        let std_tilt = TiltAdapterState::new(false, &cfg);
        assert!((std_tilt.target_angle(15, 0, &cfg) - 45.0).abs() < 1e-6);
        assert!((std_tilt.target_angle(0, 15, &cfg) + 45.0).abs() < 1e-6);
        assert_eq!(std_tilt.target_angle(7, 7, &cfg), 0.0);

        let mut adv_tilt = TiltAdapterState::new(true, &cfg);
        adv_tilt.right_limit_deg = 90;
        adv_tilt.left_limit_deg = 30;
        assert!((adv_tilt.target_angle(15, 0, &cfg) - 90.0).abs() < 1e-6);
        assert!((adv_tilt.target_angle(0, 15, &cfg) + 30.0).abs() < 1e-6);

        let alloc = distribute_energy(1000, 1000, &[200, 600, 600]);
        assert_eq!(alloc, vec![200, 400, 400]);
    }

    #[test]
    fn plume_rays_and_contraption_scan() {
        let ray = plume_ray_positions([0, 64, 0], [0, 0, 1], 4);
        assert_eq!(ray, vec![[0, 64, 1], [0, 64, 2], [0, 64, 3], [0, 64, 4]]);

        // 2x1x2 connected slab
        let shape = [[1, 10, 1], [2, 10, 1], [1, 10, 2], [2, 10, 2]];
        let bounds = scan_connected_structure([1, 10, 1], 64, |p| shape.contains(&p)).unwrap();
        assert_eq!(bounds.block_count, 4);
        assert_eq!(bounds.min, [1, 10, 1]);
        assert_eq!(bounds.max, [2, 10, 2]);
        assert!(!bounds.truncated);

        let trunc = scan_connected_structure([1, 10, 1], 2, |p| shape.contains(&p)).unwrap();
        assert_eq!(trunc.block_count, 2);
        assert!(trunc.truncated);

        assert!(is_blacklisted_block("minecraft:bedrock"));
        assert!(is_blacklisted_block("minecraft:spawner"));
        assert!(is_blacklisted_block("minecraft:barrier"));
        assert!(is_blacklisted_block("minecraft:end_gateway"));
        assert!(!is_blacklisted_block("createpropulsion:thruster"));
        assert!((block_distance([0, 0, 0], [3, 4, 0]) - 5.0).abs() < 1e-6);
    }

    #[test]
    fn debug_vars_round_trip() {
        let mut vars = DebugVars::default();
        assert_eq!(vars.get("thrust_scale"), None);
        vars.set("thrust_scale", 1.5);
        assert_eq!(vars.get("thrust_scale"), Some(1.5));
    }

    #[test]
    fn capabilities_and_thruster_metadata_cover_all_variants() {
        let cfg = PropulsionConfig::default();
        assert_eq!(FLUID_BLOCKS.len(), 6);
        assert_eq!(ENERGY_BLOCKS.len(), 6);
        assert_eq!(CORAL_FLUID_ID, "createpropulsion:coral");

        for &block in FLUID_BLOCKS {
            assert!(BLOCKS.contains(&block), "unknown fluid block: {block}");
        }
        for &block in ENERGY_BLOCKS {
            assert!(BLOCKS.contains(&block), "unknown energy block: {block}");
        }

        // Round-trip every thruster block ID
        for &name in THRUSTER_BLOCKS {
            let fq = format!("createpropulsion:{name}");
            let kind = ThrusterKind::from_block_id(&fq).unwrap();
            assert_eq!(kind.block_name(), name);
            assert!(kind.base_thrust(&cfg) > 0.0);
            assert!(kind.nozzle_offset(&cfg) > 0.0);
        }
        assert!(ThrusterKind::from_block_id("minecraft:stone").is_none());

        // Vector & CreativeVector behavior
        let mut vec_t = ThrusterState::new(ThrusterKind::Vector, &cfg);
        assert!(vec_t.kind.uses_energy());
        assert_eq!(vec_t.insert_energy(2000, &cfg), 2000);
        vec_t.redstone_power = 15;
        let rv = vec_t.tick("minecraft:overworld", 64, &cfg);
        assert!(rv.active);
        assert!((rv.thrust_units - cfg.vector_base_thrust).abs() < 1e-6);

        let mut cv = ThrusterState::new(ThrusterKind::CreativeVector, &cfg);
        cv.creative_override_thrust = Some(50_000.0);
        cv.redstone_power = 15;
        let rcv = cv.tick("minecraft:overworld", 64, &cfg);
        assert!(rcv.active);
        assert_eq!(rcv.thrust_units, cfg.creative_vector_max_thrust);

        // Raw thrust helper
        let half = ThrusterState::compute_raw_thrust(533.33, 15, 5, 10, 1.0);
        assert!((half - 266.665).abs() < 1e-6);
        assert_eq!(ThrusterState::compute_raw_thrust(533.33, 0, 10, 10, 1.0), 0.0);

        // TransmissionMode labels
        assert_eq!(TransmissionMode::Analog.label(), "analog");
        assert_eq!(TransmissionMode::Digital.label(), "digital");
        assert_eq!(TransmissionMode::Invert.label(), "invert");
    }

    #[test]
    fn solid_thruster_exhausts_and_burner_cools() {
        let cfg = PropulsionConfig::default();
        let mut solid = ThrusterState::new(ThrusterKind::SolidFuel, &cfg);
        assert!(solid.load_solid_fuel("minecraft:coal"));
        assert!(!solid.load_solid_fuel("minecraft:charcoal")); // already burning
        solid.solid_burn_ticks = 1;
        solid.redstone_power = 15;
        let r1 = solid.tick("minecraft:overworld", 64, &cfg);
        assert!(r1.active);
        assert_eq!(solid.solid_burn_ticks, 0);
        assert!(solid.solid_fuel_id.is_none());
        let r2 = solid.tick("minecraft:overworld", 64, &cfg);
        assert!(!r2.active);

        let mut burner = BurnerState::new(BurnerKind::Liquid);
        burner.fill_liquid_fuel(2, 1000);
        burner.tick();
        assert!(burner.is_lit());
        for _ in 0..25 {
            burner.tick();
        }
        assert!(!burner.is_lit());
        let cooled = burner.heat;
        burner.tick();
        assert!(burner.heat < cooled);
    }

    #[test]
    fn energy_distribution_and_fluid_rejection() {
        assert_eq!(distribute_energy(0, 1000, &[100, 100]), vec![0, 0]);
        assert_eq!(distribute_energy(500, 1000, &[]), Vec::<i32>::new());
        // Odd remainder distributes 1-by-1 fairly
        assert_eq!(distribute_energy(5, 10, &[10, 10, 10]), vec![2, 2, 1]);
        // Transfer cap limits output even with surplus energy
        assert_eq!(distribute_energy(1000, 100, &[500, 500]), vec![50, 50]);

        let cfg = PropulsionConfig::default();
        let mut t = ThrusterState::new(ThrusterKind::Standard, &cfg);
        assert_eq!(t.fill_fuel("createpropulsion:turpentine", 500, &cfg), 500);
        // Mixing incompatible liquid fuels is rejected
        assert_eq!(t.fill_fuel("createdieselgenerators:diesel", 500, &cfg), 0);
        assert_eq!(t.fuel_mb, 500);
    }
}
