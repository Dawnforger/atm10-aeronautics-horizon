#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    fn approx(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-9, "expected {a} ≈ {b}");
    }

    #[test]
    fn a_velocity_is_written_as_vanilla_reads_it() {
        // Vec3.LP_STREAM_CODEC's reader.
        fn read(body: &[u8]) -> (u32, [f64; 3]) {
            let (mut at, mut id, mut shift) = (0, 0u32, 0);
            loop {
                id |= u32::from(body[at] & 0x7F) << shift;
                at += 1;
                shift += 7;
                if body[at - 1] & 0x80 == 0 {
                    break;
                }
            }
            if body[at] == 0 {
                return (id, [0.0; 3]);
            }
            let high = u32::from_be_bytes(body[at + 2..at + 6].try_into().unwrap());
            let bits = u64::from(high) << 16 | u64::from(body[at + 1]) << 8 | u64::from(body[at]);
            let mut scale = bits & 3;
            if bits & 4 == 4 {
                scale |= u64::from(body[at + 6]) << 2;
            }
            let axis = |by: u32| ((bits >> by & 32767) as f64 * 2.0 / 32766.0 - 1.0) * scale as f64;
            (id, [axis(3), axis(18), axis(33)])
        }
        let velocities = [[0.0, 0.4, 0.0], [-0.35, 0.3, 0.12], [1.0, -1.0, 0.0], [0.1, 2.5, -4.0], [0.0, 9.75, 1.0]];
        for (id, wanted) in [7, 300, 2_000_000, 5, 1].into_iter().zip(velocities) {
            let (got, velocity) = read(&motion_body(id, wanted));
            assert_eq!(got, id);
            assert!(velocity.iter().zip(wanted).all(|(a, b)| (a - b).abs() < 1e-3), "{wanted:?}: {velocity:?}");
        }
        assert_eq!(motion_body(7, [0.0; 3]), [7, 0]);
    }

    #[test]
    fn smoke_mod_id_and_channel_valid() {
        assert!(is_valid_id(MOD_ID));
        assert!(is_valid_id(JUMP_PAYLOAD_CHANNEL));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("JumpBoat!"));
    }

    #[test]
    fn config_defaults_match_upstream() {
        let cfg = JumpConfig::default();
        approx(cfg.jump_height_in_water, 0.4);
        approx(cfg.jump_height_on_land, 0.3);
    }

    #[test]
    fn config_validation_bounds_and_non_finite() {
        assert!(JumpConfig::validate_height(0.0).is_ok());
        assert!(JumpConfig::validate_height(2_147_483_647.0).is_ok());
        assert_eq!(JumpConfig::validate_height(-0.001), Err(ConfigError::OutOfRange));
        assert_eq!(JumpConfig::validate_height(2_147_483_648.0), Err(ConfigError::OutOfRange));
        assert_eq!(JumpConfig::validate_height(f64::NAN), Err(ConfigError::NonFinite));
        assert_eq!(JumpConfig::validate_height(f64::INFINITY), Err(ConfigError::NonFinite));
        assert_eq!(JumpConfig::validate_height(f64::NEG_INFINITY), Err(ConfigError::NonFinite));
    }

    #[test]
    fn config_toml_roundtrip_and_comments() {
        let cfg = JumpConfig::default().with_water(0.85).unwrap().with_land(0.5).unwrap();
        let text = cfg.to_toml();
        assert!(text.contains("[Common]"));
        assert!(text.contains("jumpHeightInWater = 0.85"));
        assert!(text.contains("jumpHeightOnLand = 0.5"));
        let parsed = JumpConfig::parse_toml(&text).unwrap();
        approx(parsed.jump_height_in_water, 0.85);
        approx(parsed.jump_height_on_land, 0.5);
    }

    #[test]
    fn config_toml_handles_partial_and_errors() {
        let partial = "[Common]\njumpHeightInWater = 1.2 # custom\n";
        let cfg = JumpConfig::parse_toml(partial).unwrap();
        approx(cfg.jump_height_in_water, 1.2);
        approx(cfg.jump_height_on_land, DEFAULT_JUMP_HEIGHT_ON_LAND);

        assert!(JumpConfig::parse_toml("[Common]\njumpHeightInWater = nope\n").is_err());
        assert!(JumpConfig::parse_toml("[Common]\njumpHeightOnLand = -5\n").is_err());
        assert!(JumpConfig::parse_toml("[Common]\nbad line without equals\n").is_err());
    }

    #[test]
    fn boat_entity_and_water_fluid_matching() {
        assert!(is_boat_entity_id("minecraft:oak_boat"));
        assert!(is_boat_entity_id("minecraft:cherry_chest_boat"));
        assert!(is_boat_entity_id("minecraft:bamboo_raft"));
        assert!(is_boat_entity_id("minecraft:bamboo_chest_raft"));
        assert!(is_boat_entity_id("oak_boat"));
        assert!(is_boat_entity_id("modid:sky_boat"));
        assert!(!is_boat_entity_id("minecraft:minecart"));
        assert!(!is_boat_entity_id("minecraft:horse"));
        assert!(!is_boat_entity_id("minecraft:player"));

        assert!(is_water_fluid_id("minecraft:water"));
        assert!(is_water_fluid_id("minecraft:flowing_water"));
        assert!(is_water_fluid_id("water"));
        assert!(!is_water_fluid_id("minecraft:lava"));
        assert!(!is_water_fluid_id("minecraft:empty"));
    }

    #[test]
    fn boat_status_inference_priority() {
        assert_eq!(infer_boat_status(true, true, false), BoatStatus::UnderWater);
        assert_eq!(infer_boat_status(true, true, true), BoatStatus::UnderWater);
        assert_eq!(infer_boat_status(true, false, false), BoatStatus::InWater);
        assert_eq!(infer_boat_status(true, false, true), BoatStatus::InWater);
        assert_eq!(infer_boat_status(false, false, true), BoatStatus::OnLand);
        assert_eq!(infer_boat_status(false, false, false), BoatStatus::InAir);
    }

    #[test]
    fn on_player_jump_water_land_and_air_match_mixin_boat() {
        let cfg = JumpConfig::default();
        let base_vel = [0.25, -0.04, -0.1];

        let mut water_state = BoatJumpState::default();
        assert!(BoatJumpState::can_jump());
        let out_water = water_state.trigger_jump(&cfg, BoatStatus::InWater, base_vel, 100);
        approx(out_water.delta_y, 0.4);
        approx(out_water.new_velocity[0], 0.25);
        approx(out_water.new_velocity[1], 0.36);
        approx(out_water.new_velocity[2], -0.1);
        assert!(out_water.play_splash);
        assert!((out_water.splash_volume - 0.4).abs() < 1e-6);
        assert!((out_water.splash_pitch - 1.0).abs() < 1e-6);
        assert!(!water_state.has_jumped_from_water, "flag must clear after handle_start_jump");

        let mut half_water = BoatJumpState::default();
        let out_half = half_water.trigger_jump(&cfg, BoatStatus::InWater, [0.0; 3], 50);
        approx(out_half.delta_y, 0.2);

        let mut land_state = BoatJumpState::default();
        let out_land = land_state.trigger_jump(&cfg, BoatStatus::OnLand, base_vel, 100);
        approx(out_land.delta_y, 0.3);
        approx(out_land.new_velocity[1], 0.26);
        assert!(!out_land.play_splash);

        let mut air_state = BoatJumpState::default();
        let out_air = air_state.trigger_jump(&cfg, BoatStatus::InAir, base_vel, 100);
        approx(out_air.delta_y, 0.0);
        approx(out_air.new_velocity[1], -0.04);
        assert!(!out_air.play_splash);

        let mut under_state = BoatJumpState::default();
        let out_under = under_state.trigger_jump(&cfg, BoatStatus::UnderWater, base_vel, 100);
        approx(out_under.delta_y, 0.0);
        assert!(!out_under.play_splash);
    }

    #[test]
    fn boost_level_clamps_to_0_100() {
        let cfg = JumpConfig::default();
        let mut s = BoatJumpState::default();
        let lo = s.trigger_jump(&cfg, BoatStatus::InWater, [0.0; 3], -50);
        assert_eq!(lo.boost_level, 0);
        approx(lo.delta_y, 0.0);

        let hi = s.trigger_jump(&cfg, BoatStatus::InWater, [0.0; 3], 999);
        assert_eq!(hi.boost_level, 100);
        approx(hi.delta_y, 0.4);
    }

    #[test]
    fn cooldown_blocks_rapid_spam() {
        let mut s = BoatJumpState::default();
        assert!(s.can_trigger_at_tick(0, DEFAULT_JUMP_COOLDOWN_TICKS));
        s.record_jump_tick(10);
        assert!(!s.can_trigger_at_tick(10, DEFAULT_JUMP_COOLDOWN_TICKS));
        assert!(!s.can_trigger_at_tick(13, DEFAULT_JUMP_COOLDOWN_TICKS));
        assert!(s.can_trigger_at_tick(14, DEFAULT_JUMP_COOLDOWN_TICKS));
    }

    #[test]
    fn vanilla_jump_charge_curve_and_state() {
        assert_eq!(vanilla_jump_scale(0), 0.0);
        assert!((vanilla_jump_scale(5) - 0.5).abs() < 1e-6);
        assert!((vanilla_jump_scale(9) - 0.9).abs() < 1e-6);
        assert!((vanilla_jump_scale(10) - 1.0).abs() < 1e-6);
        assert!((vanilla_jump_scale(11) - 0.9).abs() < 1e-6);
        assert_eq!(boost_level_from_scale(1.0), 100);
        assert_eq!(boost_level_from_scale(0.45), 45);

        let mut charge = JumpChargeState::default();
        assert_eq!(charge.finish(), None);
        charge.begin();
        assert_eq!(charge.finish(), Some(10), "sub-tick tap promotes to 1 tick");

        charge.begin();
        for _ in 0..10 {
            charge.tick();
        }
        assert_eq!(charge.finish(), Some(100));
        assert!(!charge.charging);

        charge.begin();
        charge.tick();
        charge.cancel();
        assert_eq!(charge.finish(), None);
    }

    #[test]
    fn boat_aabb_sampling_is_deterministic_and_covers_footprint() {
        let pts = sample_points_for_boat([0.2, 62.0, 0.2], [1.575, 62.5625, 1.575]);
        assert!(pts.contains(&[0, 62, 0]));
        assert!(pts.contains(&[1, 62, 0]));
        assert!(pts.contains(&[0, 62, 1]));
        assert!(pts.contains(&[1, 62, 1]));
        let above = sample_above_points_for_boat([0.2, 62.0, 0.2], [1.575, 62.5625, 1.575]);
        assert!(above.iter().all(|p| p[1] == 62));
        assert!(!above.is_empty());

        // Right at an integer boundary, both the block containing max_y and the block above are checked.
        let boundary = sample_above_points_for_boat([0.2, 62.437, 0.2], [1.575, 62.9995, 1.575]);
        assert!(boundary.iter().any(|p| p[1] == 62));
        assert!(boundary.iter().any(|p| p[1] == 63));
    }

    #[test]
    fn surface_floating_boat_is_in_water_not_under_water() {
        // Source water in y=62 has surface at 62 + 8/9 = 62.8888...
        approx(fluid_surface_height(0, false), 0.0);
        approx(fluid_surface_height(8, false), 8.0 / 9.0);
        approx(fluid_surface_height(4, false), 4.0 / 9.0);
        approx(fluid_surface_height(8, true), 1.0);

        // Regression test: boat floating at surface with min_y=62.4, max_y=62.9625.
        let min_y = 62.4;
        let max_y = min_y + 0.5625;
        assert!(fluid_overlaps_body(62, 8, false, min_y));
        assert!(!fluid_covers_top(62, 8, false, max_y));
        assert_eq!(
            infer_boat_status_detailed(true, false, false, false),
            BoatStatus::InWater
        );

        // Boat submerged beneath source water surface (max_y=62.6 < 62.8889).
        assert!(fluid_covers_top(62, 8, false, 62.6));
        assert_eq!(
            infer_boat_status_detailed(true, true, false, false),
            BoatStatus::UnderWater
        );

        // Boat submerged beneath falling/flowing water.
        assert!(fluid_covers_top(62, 8, true, 62.95));
        assert_eq!(
            infer_boat_status_detailed(true, true, true, false),
            BoatStatus::UnderFlowingWater
        );
        assert_eq!(
            compute_jump_delta_y(&JumpConfig::default(), BoatStatus::UnderFlowingWater, 100),
            0.0
        );

        // Boat resting in air just above water surface (min_y=62.92 > 62.8889).
        assert!(!fluid_overlaps_body(62, 8, false, 62.92));
    }

    #[test]
    fn key_repeat_does_not_reset_jump_charge_and_scale_matches_curve() {
        let mut charge = JumpChargeState::default();
        assert_eq!(charge.scale(), 0.0);
        charge.begin_if_idle();
        assert!(charge.charging);
        for _ in 0..5 {
            charge.tick();
        }
        // OS key repeat arrives while already charging: ticks must be preserved.
        charge.begin_if_idle();
        assert_eq!(charge.ticks, 5);
        assert!((charge.scale() - 0.5).abs() < 1e-6);
        for _ in 0..5 {
            charge.tick();
        }
        assert_eq!(charge.finish(), Some(100));
        assert_eq!(charge.scale(), 0.0);
    }

    #[test]
    fn zero_boost_in_water_still_plays_splash_like_mixin_boat() {
        let cfg = JumpConfig::default();
        let mut state = BoatJumpState::default();
        let out = state.trigger_jump(&cfg, BoatStatus::InWater, [0.1, 0.0, 0.0], 0);
        approx(out.delta_y, 0.0);
        assert!(out.play_splash);
        assert!(!state.has_jumped_from_water);
    }

    #[test]
    fn all_vanilla_boat_and_raft_variants_match() {
        for kind in [
            "minecraft:boat",
            "minecraft:chest_boat",
            "minecraft:oak_boat",
            "minecraft:spruce_boat",
            "minecraft:birch_boat",
            "minecraft:jungle_boat",
            "minecraft:acacia_boat",
            "minecraft:dark_oak_boat",
            "minecraft:mangrove_boat",
            "minecraft:cherry_boat",
            "minecraft:pale_oak_boat",
            "minecraft:pale_oak_chest_boat",
            "minecraft:bamboo_raft",
            "minecraft:bamboo_chest_raft",
        ] {
            assert!(is_boat_entity_id(kind), "expected boat match for {kind}");
        }
        assert!(!is_boat_entity_id("minecraft:oak_log"));
        assert!(!is_boat_entity_id("minecraft:chest_minecart"));
    }

    #[test]
    fn jump_bar_rects_center_and_clamp() {
        let (border, track, fill_half) = jump_bar_rects(427.0, 240.0, 0.5);
        assert_eq!(track, [122.0, 211.0, 182.0, 5.0]);
        assert_eq!(border, [121.0, 210.0, 184.0, 7.0]);
        assert_eq!(fill_half, [122.0, 211.0, 91.0, 5.0]);

        let (_, _, fill_over) = jump_bar_rects(427.0, 240.0, 5.0);
        assert_eq!(fill_over[2], 182.0);
        let (_, _, fill_neg) = jump_bar_rects(427.0, 240.0, -1.0);
        assert_eq!(fill_neg[2], 0.0);
    }
}
