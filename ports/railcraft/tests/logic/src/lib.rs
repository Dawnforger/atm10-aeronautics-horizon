#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn mod_id_and_helpers_valid() {
        assert!(is_valid_id(MOD_ID));
        assert!(is_valid_id("railcraft:high_speed_track"));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("Railcraft!"));
        assert_eq!(strip_ns("railcraft:coal_coke"), "coal_coke");
        assert_eq!(strip_ns("coal_coke"), "coal_coke");
    }

    #[test]
    fn track_family_speeds_match_upstream() {
        assert!((TrackFamily::Iron.max_speed() - 0.40).abs() < 1e-6);
        assert!((TrackFamily::StrapIron.max_speed() - 0.12).abs() < 1e-6);
        assert!((TrackFamily::Abandoned.max_speed() - 0.12).abs() < 1e-6);
        assert!((TrackFamily::HighSpeed.max_speed() - 0.60).abs() < 1e-6);
        assert!(!TrackFamily::Iron.is_high_speed_capable());
        assert!(TrackFamily::HighSpeed.is_high_speed_capable());
        assert!(TrackFamily::Reinforced.is_reinforced());
        assert_eq!(TrackFamily::from_name("railcraft:high_speed_track"), Some(TrackFamily::HighSpeed));
        assert_eq!(TrackFamily::from_name("strap_iron"), Some(TrackFamily::StrapIron));
    }

    #[test]
    fn booster_accelerates_when_powered_and_brakes_when_unpowered() {
        let spec = find_track_spec("railcraft:iron_booster_track").unwrap();
        let cfg = TrackConfig { facing: Facing4::East, ..Default::default() };

        let boost = compute_track_pass(spec, cfg, [0.1, 0.0, 0.0], true, false);
        assert!(boost.velocity[0] > 0.1);
        assert!(boost.velocity[0] <= IRON_TRACK_MAX_SPEED + 1e-9);

        let start = compute_track_pass(spec, cfg, [0.0, 0.0, 0.0], true, false);
        assert!((start.velocity[0] - 0.25).abs() < 1e-6);

        let brake = compute_track_pass(spec, cfg, [0.2, 0.0, 0.0], false, false);
        assert!(brake.velocity[0] < 0.2);

        let stop = compute_track_pass(spec, cfg, [0.03, 0.0, 0.0], false, false);
        assert_eq!(stop.velocity[0], 0.0);
    }

    #[test]
    fn launcher_locking_one_way_throttle_buffer_behave_correctly() {
        let cfg = TrackConfig {
            facing: Facing4::East,
            launch_force: 15,
            throttle_percent: 50,
            reversed: false,
        };

        let launcher = find_track_spec("railcraft:iron_launcher_track").unwrap();
        let launched = compute_track_pass(launcher, cfg, [0.0, 0.0, 0.0], true, false);
        assert!(launched.velocity[0] > 0.5);
        assert!(launched.velocity[1] > 0.35);

        let locking = find_track_spec("railcraft:iron_locking_track").unwrap();
        let held = compute_track_pass(locking, cfg, [0.3, 0.0, 0.0], false, false);
        assert_eq!(held.velocity, [0.0, 0.0, 0.0]);
        let released = compute_track_pass(locking, cfg, [0.0, 0.0, 0.0], true, false);
        assert!(released.velocity[0] > 0.0);

        let one_way = find_track_spec("railcraft:iron_one_way_track").unwrap();
        let reversed = compute_track_pass(one_way, cfg, [-0.25, 0.0, 0.0], false, false);
        assert!(reversed.velocity[0] > 0.0);
        let allowed = compute_track_pass(one_way, cfg, [0.25, 0.0, 0.0], false, false);
        assert!((allowed.velocity[0] - 0.25).abs() < 1e-6);

        let throttle = find_track_spec("railcraft:iron_throttle_track").unwrap();
        let capped = compute_track_pass(throttle, cfg, [0.40, 0.0, 0.0], false, false);
        assert!((capped.velocity[0] - 0.20).abs() < 1e-6);

        let buffer = find_track_spec("railcraft:iron_buffer_stop_track").unwrap();
        let bounced = compute_track_pass(buffer, cfg, [0.40, 0.0, 0.0], false, false);
        assert!(bounced.velocity[0] < 0.0);
    }

    #[test]
    fn high_speed_safety_and_slope_cap() {
        let hs = find_track_spec("railcraft:high_speed_track").unwrap();
        let iron = find_track_spec("railcraft:reinforced_track").unwrap();
        let cfg = TrackConfig::default();

        let slope = compute_track_pass(hs, cfg, [0.60, 0.0, 0.0], false, true);
        assert!((slope.velocity[0] - HIGH_SPEED_SLOPE_SPEED).abs() < 1e-6);

        let unsafe_pass = compute_track_pass(iron, cfg, [0.60, 0.0, 0.0], false, false);
        assert!(unsafe_pass.high_speed_unsafe);
        assert!((unsafe_pass.velocity[0] - IRON_TRACK_MAX_SPEED).abs() < 1e-6);

        assert!(is_high_speed_ignored("minecraft:bat"));
        assert!(!is_high_speed_ignored("minecraft:iron_golem"));
    }

    #[test]
    fn detector_and_whistle_flags_and_track_geometry() {
        let cfg = TrackConfig::default();
        let det = find_track_spec("railcraft:iron_detector_track").unwrap();
        let wh = find_track_spec("railcraft:iron_whistle_track").unwrap();
        assert!(compute_track_pass(det, cfg, [0.2, 0.0, 0.0], false, false).trigger_detector);
        assert!(compute_track_pass(wh, cfg, [0.2, 0.0, 0.0], false, false).play_whistle);

        assert!(TrackKind::Plain.is_flexible());
        assert!(!TrackKind::Launcher.is_flexible());
        assert!(!TrackKind::OneWay.can_make_slopes());
        assert!(TrackKind::Booster.can_make_slopes());
    }

    #[test]
    fn signal_aspect_transitions_and_blink_clock() {
        assert_eq!(SignalAspect::Green.next(), SignalAspect::BlinkYellow);
        assert_eq!(SignalAspect::Off.next(), SignalAspect::Green);
        assert_eq!(SignalAspect::Green.previous(), SignalAspect::Off);
        assert_eq!(SignalAspect::Green.block_light(), 12);
        assert_eq!(SignalAspect::Off.block_light(), 0);
        assert_eq!(SignalAspect::Red.redstone_output(), 15);
        assert_eq!(SignalAspect::most_restrictive(SignalAspect::Green, SignalAspect::Yellow), SignalAspect::Yellow);
        assert_eq!(SignalAspect::most_restrictive(SignalAspect::Red, SignalAspect::Off), SignalAspect::Red);
        assert_eq!(SignalAspect::BlinkRed.display_aspect(false), SignalAspect::Off);
        assert_eq!(SignalAspect::BlinkRed.display_aspect(true), SignalAspect::BlinkRed);

        let mut clock = SignalBlinkClock::default();
        for _ in 0..SIGNAL_BLINK_DELAY_TICKS - 1 {
            assert!(!clock.tick());
        }
        assert!(clock.tick());
        assert!(clock.blink_state);
    }

    #[test]
    fn boiler_heating_steam_and_dry_shock() {
        let mut lp = SteamBoilerState::new(BoilerPressure::Low, 1);
        assert!(lp.is_cold());
        lp.add_fuel(10_000);
        for _ in 0..100 {
            assert_eq!(lp.tick(), 0);
        }
        assert!(lp.temperature > BOILER_AMBIENT_TEMP);

        // Superheated empty boiler explodes when water is added.
        lp.temperature = 150.0;
        assert!(lp.is_superheated());
        assert!(lp.add_water(1000));
        // Adding more water when no longer empty does not shock.
        assert!(!lp.add_water(1000));

        let mut steam_total = 0;
        for _ in 0..32 {
            steam_total += lp.tick();
        }
        assert!(steam_total > 0);
        assert!(lp.steam_mb == steam_total);

        let hp = SteamBoilerState::new(BoilerPressure::High, 9);
        assert_eq!(hp.pressure.max_temperature(), 1000.0);
        assert_eq!(hp.pressure.ticks_per_cycle(), 8);
        assert_eq!(hp.pressure.steam_per_cycle(), 32);
    }

    #[test]
    fn steam_turbine_and_crusher_constants() {
        let mut turbine = SteamTurbineState::default();
        assert_eq!(turbine.tick(1), 0);
        turbine.steam_mb = 2000;
        let out = turbine.tick(200);
        assert!(out > 0);
        assert_eq!(turbine.rotor_durability, 999);
        assert_eq!(turbine.steam_mb, 2000 - TURBINE_STEAM_USAGE);

        let mut crusher = CrusherState::new();
        crusher.energy = CRUSHER_COST_PER_STEP;
        let mut completed = 0;
        for _ in 0..16 {
            if crusher.tick(true) {
                completed += 1;
            }
        }
        assert_eq!(completed, 1);
        assert_eq!(crusher.energy, 0);
    }

    #[test]
    fn coke_oven_and_blast_furnace_recipes() {
        let mut coke = CokeOvenState::default();
        coke.current_input = Some("minecraft:coal".into());
        for _ in 0..1799 {
            assert!(coke.tick().is_none());
        }
        let done = coke.tick().expect("coke finished");
        assert_eq!(done.output, "railcraft:coal_coke");
        assert_eq!(coke.creosote_mb, 500);

        assert_eq!(lookup_coke_recipe("minecraft:oak_log").unwrap().creosote_mb, 250);
        assert_eq!(lookup_coke_recipe("minecraft:coal_block").unwrap().creosote_mb, 5000);

        let mut blast = BlastFurnaceState::default();
        blast.current_input = Some("minecraft:iron_ingot".into());
        blast.burn_time = 400 * BLAST_FURNACE_FUEL_PER_TICK;
        for _ in 0..399 {
            assert!(blast.tick().is_none());
        }
        let steel = blast.tick().expect("steel finished");
        assert_eq!(steel.output, "railcraft:steel_ingot");
        assert_eq!(steel.slag_output, 1);
        assert_eq!(blast.total_steel, 1);
    }

    #[test]
    fn water_tank_tanks_fuels_and_bore_heads() {
        let mut wt = WaterTankState::default();
        for _ in 0..WATER_TANK_REFILL_INTERVAL - 1 {
            assert_eq!(wt.tick(true, false), 0);
        }
        assert_eq!(wt.tick(true, false), 108); // 4 * 9 * 3.0

        assert_eq!(multiblock_tank_capacity(3, 4, 3, false), 36 * 16_000);
        assert_eq!(multiblock_tank_capacity(3, 4, 3, true), 36 * 32_000);

        assert_eq!(furnace_burn_time("railcraft:coal_coke"), Some(3200));
        assert_eq!(furnace_burn_time("minecraft:coal_coke"), Some(3200));
        assert_eq!(furnace_burn_time("railcraft:coal_coke_block"), Some(32_000));
        assert_eq!(furnace_burn_time("railcraft:creosote_bucket"), Some(800));
        assert_eq!(furnace_burn_time("minecraft:dirt"), None);

        assert_eq!(tunnel_bore_dig_modifier("railcraft:iron_tunnel_bore_head"), Some(1.0));
        assert_eq!(tunnel_bore_dig_modifier("railcraft:netherite_tunnel_bore_head"), Some(1.875));
    }

    #[test]
    fn detector_pulses_and_crowbar_config_cycling() {
        let mut pulses = DetectorPulses::default();
        assert!(pulses.trigger("minecraft:overworld", [1, 64, 2]));
        assert!(pulses.is_powered("minecraft:overworld", [1, 64, 2]));
        for _ in 0..DETECTOR_PULSE_TICKS - 1 {
            assert!(pulses.tick().is_empty());
        }
        let expired = pulses.tick();
        assert_eq!(expired, vec![("minecraft:overworld".to_string(), [1, 64, 2])]);
        assert!(!pulses.is_powered("minecraft:overworld", [1, 64, 2]));

        let mut cfg = TrackConfig::default();
        cfg.cycle_facing();
        assert_eq!(cfg.facing, Facing4::South);
        cfg.cycle_throttle();
        assert_eq!(cfg.throttle_percent, 75);
        cfg.cycle_launch_force();
        assert_eq!(cfg.launch_force, 10);
    }

    #[test]
    fn steam_oven_and_expanded_tracks_and_recipes() {
        let mut oven = SteamOvenState {
            steam_mb: 1000,
            queued_items: 12,
            ..Default::default()
        };
        for _ in 0..STEAM_OVEN_TOTAL_COOK_TIME - 1 {
            assert_eq!(oven.tick(), 0);
        }
        assert_eq!(oven.tick(), 9);
        assert_eq!(oven.steam_mb, 500);
        assert_eq!(oven.queued_items, 3);
        assert_eq!(oven.total_smelted, 9);
        for _ in 0..STEAM_OVEN_TOTAL_COOK_TIME - 1 {
            assert_eq!(oven.tick(), 0);
        }
        assert_eq!(oven.tick(), 3);
        assert_eq!(oven.steam_mb, 0);
        assert_eq!(oven.total_smelted, 12);

        assert_eq!(TRACK_SPECS.len(), 30);
        assert!(find_track_spec("railcraft:iron_track").is_none());
        let hse = find_track_spec("railcraft:high_speed_electric_track").unwrap();
        assert!(hse.family.is_high_speed_capable());
        assert!(hse.family.is_electric());

        let elev = find_track_spec("railcraft:elevator_track").unwrap();
        let up = compute_track_pass(elev, TrackConfig::default(), [0.2, 0.0, 0.0], true, false);
        assert!(up.velocity[1] > 0.3);

        let gated = find_track_spec("railcraft:iron_gated_track").unwrap();
        let closed = compute_track_pass(gated, TrackConfig::default(), [0.3, 0.0, 0.0], false, false);
        assert_eq!(closed.velocity, [0.0, 0.0, 0.0]);
        let open = compute_track_pass(gated, TrackConfig::default(), [0.3, 0.0, 0.0], true, false);
        assert!((open.velocity[0] - 0.3).abs() < 1e-6);

        assert_eq!(BLAST_RECIPES.len(), 25);
        assert_eq!(lookup_blast_recipe("minecraft:iron_chestplate").unwrap().output_count, 8);
        assert_eq!(CRUSHER_RECIPES.len(), 36);
        let obs = lookup_crusher_recipe("minecraft:obsidian").unwrap();
        assert_eq!(obs.output, "railcraft:crushed_obsidian");
        assert_eq!(obs.count, 1);
        assert_eq!(obs.bonus_output, Some(("railcraft:obsidian_dust", 1, 0.25)));
        let cr_obs = lookup_crusher_recipe("railcraft:crushed_obsidian").unwrap();
        assert_eq!(cr_obs.output, "railcraft:obsidian_dust");
        assert_eq!(lookup_crusher_recipe("minecraft:blaze_rod").unwrap().count, 2);
    }
}
