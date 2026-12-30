#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::{
        self, CommandAction, ParticleQuality, PrecipitationKind, RainParticleState,
        RainStepOutcome, SnowParticleState, WeatherConfig, Xorshift64,
    };

    #[test]
    fn smoke_mod_id_valid() {
        assert!(rules::is_valid_id(rules::MOD_ID));
        assert!(rules::is_valid_id(rules::RAIN_PARTICLE_ID));
        assert!(rules::is_valid_id(rules::SNOW_PARTICLE_ID));
        assert!(!rules::is_valid_id(""));
    }

    #[test]
    fn config_defaults_match_upstream_jar() {
        let cfg = WeatherConfig::default();
        assert!(cfg.override_weather);
        assert_eq!(cfg.weather_particle_count, 4500);
        assert_eq!(cfg.weather_particle_thunder_count, 7875);
        assert!((cfg.rain_particle_alpha - 0.8).abs() < 1e-9);
        assert!((cfg.rain_particle_scale - 1.65).abs() < 1e-9);
        assert_eq!(cfg.rain_lifetime, 70);
        assert_eq!(cfg.rain_range, 22);
        assert!(cfg.rain_random);
        assert_eq!(cfg.rain_collision_percent, 100);
        assert_eq!(cfg.rain_color_blending_frequency, 4);
        assert!(cfg.use_cached_aabb);
        assert!(cfg.full_biome_lookup);
        assert!((cfg.snow_particle_alpha - 1.0).abs() < 1e-9);
        assert!((cfg.snow_particle_scale - 1.4).abs() < 1e-9);
        assert_eq!(cfg.snow_lifetime, 30);
        assert_eq!(cfg.snow_range, 12);
        assert_eq!(cfg.snow_outer_range, 16);
        assert_eq!(rules::CONFIG_KEYS.len(), 17);
    }

    #[test]
    fn config_validation_bounds_and_errors() {
        let mut cfg = WeatherConfig::default();
        assert!(cfg.set("weather_particle_count", "99").is_err());
        assert!(cfg.set("weather_particle_count", "20001").is_err());
        assert!(cfg.set("weather_particle_count", "100").is_ok());
        assert!(cfg.set("weather_particle_count", "20000").is_ok());

        assert!(cfg.set("rain_particle_alpha", "0.19").is_err());
        assert!(cfg.set("rain_particle_alpha", "1.01").is_err());
        assert!(cfg.set("rain_particle_alpha", "0.55").is_ok());

        assert!(cfg.set("rain_particle_scale", "0.05").is_err());
        assert!(cfg.set("rain_particle_scale", "4.5").is_err());
        assert!(cfg.set("rain_particle_scale", "2.25").is_ok());

        assert!(cfg.set("rain_lifetime", "9").is_err());
        assert!(cfg.set("rain_lifetime", "121").is_err());
        assert!(cfg.set("snow_lifetime", "101").is_err());
        assert!(cfg.set("rain_range", "4").is_err());
        assert!(cfg.set("rain_range", "65").is_err());
        assert!(cfg.set("rain_collision_percent", "-1").is_err());
        assert!(cfg.set("rain_collision_percent", "101").is_err());
        assert!(cfg.set("rain_color_blending_frequency", "21").is_err());
        assert!(cfg.set("override_weather", "maybe").is_err());
        assert!(cfg.set("nonexistent_key", "1").is_err());
        assert!(cfg.set("override_weather", "off").is_ok());
        assert!(!cfg.override_weather);
    }

    #[test]
    fn config_toml_roundtrip() {
        let mut cfg = WeatherConfig::default();
        cfg.override_weather = false;
        cfg.weather_particle_count = 3200;
        cfg.weather_particle_thunder_count = 9500;
        cfg.rain_particle_alpha = 0.65;
        cfg.rain_particle_scale = 2.1;
        cfg.rain_lifetime = 90;
        cfg.rain_range = 30;
        cfg.rain_random = false;
        cfg.rain_collision_percent = 50;
        cfg.rain_color_blending_frequency = 8;
        cfg.use_cached_aabb = false;
        cfg.full_biome_lookup = false;
        cfg.snow_particle_alpha = 0.75;
        cfg.snow_particle_scale = 1.8;
        cfg.snow_lifetime = 55;
        cfg.snow_range = 18;
        cfg.snow_outer_range = 24;

        let toml = cfg.to_toml();
        assert!(toml.contains("[Rain]"));
        assert!(toml.contains("[Snow]"));
        let parsed = WeatherConfig::from_toml(&toml);
        assert_eq!(parsed, cfg);
    }

    #[test]
    fn hsb_and_april_fools_tint_math() {
        assert_eq!(rules::hsb_to_rgb24(0.0, 1.0, 1.0), 0xFFFF_0000);
        assert_eq!(rules::hsb_to_rgb24(1.0 / 3.0, 1.0, 1.0), 0xFF00_FF00);
        assert_eq!(rules::hsb_to_rgb24(2.0 / 3.0, 1.0, 1.0), 0xFF00_00FF);
        assert_eq!(rules::hsb_to_rgb24(0.5, 0.0, 0.5), 0xFF80_8080);

        assert!(rules::is_april_fools(4, 1));
        assert!(!rules::is_april_fools(4, 2));
        assert!(!rules::is_april_fools(3, 1));

        let water = 0x3F76E4;
        let tinted = rules::rain_tint_rgb24(water, false, 0, 0);
        let r = (tinted >> 16) & 0xFF;
        let g = (tinted >> 8) & 0xFF;
        let b = tinted & 0xFF;
        assert_eq!(r, ((0x3F as f32) * 0.8).round() as u32);
        assert_eq!(g, ((0x76 as f32) * 0.8).round() as u32);
        assert_eq!(b, ((0xE4 as f32) * 0.8).round() as u32);

        let fools_rain_a = rules::rain_tint_rgb24(water, true, 0, 0);
        let fools_rain_b = rules::rain_tint_rgb24(water, true, 3_333, 0);
        assert_ne!(fools_rain_a, fools_rain_b);
        assert_eq!(rules::snow_tint_rgb24(false, 0, 0), 0x00CC_CCCC);
        assert_ne!(rules::snow_tint_rgb24(true, 1_500, 200), 0x00CC_CCCC);

        // Lossless RGB24 packing in f32
        for sample in [0x000000u32, 0x3F76E4, 0xCCCCCC, 0xABCDEF, 0xFFFFFF] {
            let packed = rules::pack_rgb24_f32(sample);
            assert_eq!(rules::unpack_rgb24_f64(packed as f64), sample);
        }
    }

    #[test]
    fn spawn_counts_quality_and_lead_center() {
        let cfg = WeatherConfig::default();
        assert_eq!(rules::spawn_count_per_tick(&cfg, 0.0, ParticleQuality::All), 4500);
        assert_eq!(rules::spawn_count_per_tick(&cfg, 0.1, ParticleQuality::All), 4500);
        assert_eq!(rules::spawn_count_per_tick(&cfg, 0.11, ParticleQuality::All), 7875);
        assert_eq!(rules::spawn_count_per_tick(&cfg, 0.0, ParticleQuality::Decreased), 2250);
        assert_eq!(rules::spawn_count_per_tick(&cfg, 0.0, ParticleQuality::Minimal), 1125);

        assert_eq!(ParticleQuality::from_option(0), ParticleQuality::All);
        assert_eq!(ParticleQuality::from_option(1), ParticleQuality::Decreased);
        assert_eq!(ParticleQuality::from_option(2), ParticleQuality::Minimal);

        assert_eq!(rules::spawn_lead_center(100, -50, 0.5, -0.25), (116, -58));
        assert!(rules::should_run_weather_tick(&cfg, false, true, 0.5));
        assert!(!rules::should_run_weather_tick(&cfg, true, true, 0.5));
        assert!(!rules::should_run_weather_tick(&cfg, false, false, 0.5));
        assert!(!rules::should_run_weather_tick(&cfg, false, true, 0.001));
    }

    #[test]
    fn rain_exclusion_height_resolution_and_precip_rules() {
        assert!(rules::is_inside_rain_exclusion(0, 0));
        assert!(rules::is_inside_rain_exclusion(2, -2));
        assert!(!rules::is_inside_rain_exclusion(3, 0));
        assert!(!rules::is_inside_rain_exclusion(0, -3));

        assert_eq!(rules::resolve_rain_spawn_y(64, true, false), Some(88));
        assert_eq!(rules::resolve_rain_spawn_y(64, false, true), Some(88));
        assert_eq!(rules::resolve_rain_spawn_y(64, false, false), None);

        assert!(rules::can_precipitate_at(70, 64, true, false, PrecipitationKind::Rain, PrecipitationKind::Rain));
        assert!(!rules::can_precipitate_at(63, 64, true, false, PrecipitationKind::Rain, PrecipitationKind::Rain));
        assert!(!rules::can_precipitate_at(70, 64, false, false, PrecipitationKind::Rain, PrecipitationKind::Rain));
        assert!(!rules::can_precipitate_at(70, 64, true, true, PrecipitationKind::Rain, PrecipitationKind::Rain));
        assert!(!rules::can_precipitate_at(70, 64, true, false, PrecipitationKind::Snow, PrecipitationKind::Rain));
    }

    #[test]
    fn rain_and_snow_physics_and_turbulence() {
        let mut cfg = WeatherConfig::default();
        cfg.rain_random = false;
        cfg.rain_collision_percent = 100;
        let mut rng = Xorshift64::new(12345);

        let v_det = rules::rain_init_velocity(&mut rng, [1.0, 0.0, 1.0], false);
        assert_eq!(v_det[0], 0.0);
        assert_eq!(v_det[2], 0.0);
        assert!(v_det[1] < -0.6);

        let v_rand = rules::rain_init_velocity(&mut rng, [0.0, 0.0, 0.0], true);
        assert!(v_rand[0] != 0.0 || v_rand[2] != 0.0);

        let mut rain = RainParticleState {
            pos: [0.0, 80.0, 0.0],
            vel: [0.0, -0.7, 0.0],
            age: 8,
            lifetime: 10,
            size: 0.165,
            surface_y: 64.0,
            removed: false,
        };
        let out = rules::step_rain_particle(&mut rain, &cfg, &mut rng);
        assert_eq!(out, RainStepOutcome::Alive);
        assert!(rain.size < 0.165, "rain shrinks past 70% lifetime");

        // Next tick exceeds lifetime -> expired
        rain.age = 10;
        assert_eq!(rules::step_rain_particle(&mut rain, &cfg, &mut rng), RainStepOutcome::Expired);
        assert!(rain.removed);

        // Collision with splash enabled
        let mut rain_hit = RainParticleState {
            pos: [0.0, 64.5, 0.0],
            vel: [0.0, -1.0, 0.0],
            age: 1,
            lifetime: 70,
            size: 0.165,
            surface_y: 64.0,
            removed: false,
        };
        assert_eq!(
            rules::step_rain_particle(&mut rain_hit, &cfg, &mut rng),
            RainStepOutcome::Collided { spawn_splash: true }
        );
        assert_eq!(rain_hit.pos[1], 64.0);

        // Collision with splash disabled (0%)
        cfg.rain_collision_percent = 0;
        let mut rain_no_splash = RainParticleState {
            pos: [0.0, 64.5, 0.0],
            vel: [0.0, -1.0, 0.0],
            age: 1,
            lifetime: 70,
            size: 0.165,
            surface_y: 64.0,
            removed: false,
        };
        assert_eq!(
            rules::step_rain_particle(&mut rain_no_splash, &cfg, &mut rng),
            RainStepOutcome::Collided { spawn_splash: false }
        );

        // Snow drag & shrink
        let mut snow = SnowParticleState {
            pos: [0.0, 70.0, 0.0],
            vel: [1.0, -0.1, 0.0],
            age: 22,
            lifetime: 30,
            size: 0.14,
            surface_y: 64.0,
            removed: false,
        };
        assert!(rules::step_snow_particle(&mut snow));
        assert!((snow.vel[0] - 0.96).abs() < 1e-6);
        assert!(snow.size < 0.14);
        snow.pos[1] = 64.02;
        assert!(!rules::step_snow_particle(&mut snow));
        assert!(snow.removed);
    }

    #[test]
    fn command_parser_and_formatting() {
        assert_eq!(rules::parse_command_action(None, None, None), CommandAction::Status);
        assert_eq!(rules::parse_command_action(Some("list"), None, None), CommandAction::List);
        assert_eq!(rules::parse_command_action(Some("toggle"), None, None), CommandAction::Toggle);
        assert_eq!(rules::parse_command_action(Some("reset"), None, None), CommandAction::Reset);
        assert_eq!(
            rules::parse_command_action(Some("get"), Some("Rain_Range"), None),
            CommandAction::Get("rain_range".into())
        );
        assert_eq!(
            rules::parse_command_action(Some("set"), Some("rain_range"), Some("32")),
            CommandAction::Set("rain_range".into(), "32".into())
        );
        assert!(matches!(rules::parse_command_action(Some("bogus"), None, None), CommandAction::Error(_)));

        let cfg = WeatherConfig::default();
        assert!(rules::format_status(&cfg, false).contains("fools=false"));
        assert!(rules::format_list(&cfg).contains("snow_outer_range=16"));
        assert!(!rules::is_opaque_alpha(0.8));
        assert!(rules::is_opaque_alpha(1.0));
        assert_eq!(rules::blend_rain_color([0.0, 0.0, 0.0, 1.0], [1.0, 1.0, 1.0, 1.0], 1.0)[0], 0.01);
    }

    #[test]
    fn deterministic_spawn_rate_matches_chance() {
        let mut rng = Xorshift64::new(0xCAFE_BABE);
        let trials = 160_000;
        let mut hits = 0usize;
        for _ in 0..trials {
            if rules::should_spawn_attempt(&mut rng) {
                hits += 1;
            }
        }
        // Expected hits = 160_000 * 0.00625 = 1000
        assert!((850..=1150).contains(&hits), "unexpected spawn hits: {hits}");
    }

    #[test]
    fn full_unit_collision_box_detection() {
        let pos = [10, 64, -5];
        assert!(rules::is_full_unit_collision_box(
            pos,
            &[[10.0, 64.0, -5.0, 11.0, 65.0, -4.0]]
        ));
        // Slab (half height) is not a full unit cube.
        assert!(!rules::is_full_unit_collision_box(
            pos,
            &[[10.0, 64.0, -5.0, 11.0, 64.5, -4.0]]
        ));
        // Fence post / empty boxes are not full unit cubes.
        assert!(!rules::is_full_unit_collision_box(pos, &[]));
        assert!(!rules::is_full_unit_collision_box(
            pos,
            &[[10.375, 64.0, -4.625, 10.625, 65.0, -4.375]]
        ));
    }

    #[test]
    fn rain_turbulence_matches_exact_upstream_constants() {
        let mut cfg = WeatherConfig::default();
        cfg.rain_random = true;
        // Find a seed where next_f32() < 0.1 so turbulence fires on tick 1.
        let mut triggered = false;
        for seed in 1..200u64 {
            let mut rng = Xorshift64::new(seed);
            let mut probe = rng.clone();
            if probe.next_f32() < rules::RAIN_TURBULENCE_CHANCE {
                let mut rain = RainParticleState {
                    pos: [0.0, 100.0, 0.0],
                    vel: [1.0, -1.0, 1.0],
                    age: 0,
                    lifetime: 70,
                    size: 0.165,
                    surface_y: 64.0,
                    removed: false,
                };
                let expected_y = (-1.0 - rules::GRAVITY_ACCEL_BASE * rules::PARTICLE_GRAVITY as f64)
                    * rules::RAIN_TURBULENCE_Y;
                let out = rules::step_rain_particle(&mut rain, &cfg, &mut rng);
                assert_eq!(out, RainStepOutcome::Alive);
                assert!((rain.vel[0] - rules::RAIN_TURBULENCE_X).abs() < 1e-15);
                assert!((rain.vel[2] - rules::RAIN_TURBULENCE_Z).abs() < 1e-15);
                assert!((rain.vel[1] - expected_y).abs() < 1e-15);
                assert_ne!(rules::RAIN_TURBULENCE_X, rules::RAIN_TURBULENCE_Z);
                triggered = true;
                break;
            }
        }
        assert!(triggered, "expected to find a seed triggering turbulence");
    }

    #[test]
    fn ambient_rain_sound_timer_and_event_selection() {
        let mut timer = rules::RainSoundTimer::default();
        let mut rng = Xorshift64::new(98765);

        // Dry weather resets timer and never plays.
        timer.elapsed = 2;
        assert!(!timer.should_play(0.0, &mut rng));
        assert_eq!(timer.elapsed, 0);

        // In rain, plays multiple times over 40 ticks with threshold in 0..3.
        let mut plays = 0;
        for _ in 0..40 {
            if timer.should_play(0.8, &mut rng) {
                plays += 1;
            }
        }
        assert!(plays >= 10 && plays <= 40, "unexpected rain sound count: {plays}");

        // Exposed rain sound vs muffled roof sound.
        let open = rules::select_rain_sound(70, 5, 70, -3, 0.5, true).unwrap();
        assert_eq!(open.event, rules::RAIN_SOUND_EVENT);
        assert!((open.volume - 0.1).abs() < 1e-6);
        assert_eq!(open.pitch, 1.0);
        assert_eq!(open.position, [5.5, 70.5, -2.5]);

        let muffled = rules::select_rain_sound(60, 5, 70, -3, 1.0, false).unwrap();
        assert_eq!(muffled.event, rules::RAIN_ABOVE_SOUND_EVENT);
        assert!((muffled.volume - 0.1).abs() < 1e-6);
        assert_eq!(muffled.pitch, 0.5);

        assert!(rules::select_rain_sound(70, 5, 70, -3, 0.001, true).is_none());
    }

    #[test]
    fn all_17_config_keys_bound_and_parse_aliases() {
        let mut cfg = WeatherConfig::default();
        assert!(cfg.set("weather_particle_thunder_count", "99").is_err());
        assert!(cfg.set("weather_particle_thunder_count", "20001").is_err());
        assert!(cfg.set("snow_particle_alpha", "0.19").is_err());
        assert!(cfg.set("snow_particle_alpha", "1.01").is_err());
        assert!(cfg.set("snow_particle_scale", "0.09").is_err());
        assert!(cfg.set("snow_particle_scale", "4.01").is_err());
        assert!(cfg.set("snow_lifetime", "9").is_err());
        assert!(cfg.set("snow_range", "4").is_err());
        assert!(cfg.set("snow_range", "65").is_err());
        assert!(cfg.set("snow_outer_range", "4").is_err());
        assert!(cfg.set("snow_outer_range", "65").is_err());
        assert!(cfg.set("rain_particle_alpha", "NaN").is_err());
        assert!(cfg.set("rain_particle_alpha", "inf").is_err());
        assert!(cfg.set("use_cached_aabb", "0").is_ok());
        assert!(!cfg.use_cached_aabb);
        assert!(cfg.set("full_biome_lookup", "false").is_ok());
        assert!(!cfg.full_biome_lookup);
        assert!(cfg.set("use_cached_aabb", "1").is_ok());
        assert!(cfg.use_cached_aabb);
        // Every key in CONFIG_KEYS is readable via get() and formatted in format_list().
        let listed = rules::format_list(&cfg);
        for key in rules::CONFIG_KEYS {
            let val = cfg.get(key).expect("key must exist");
            assert!(listed.contains(&format!("{key}={val}")));
        }
    }
}
