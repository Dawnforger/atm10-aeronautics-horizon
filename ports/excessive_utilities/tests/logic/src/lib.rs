#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn mod_id_validation() {
        assert!(is_valid_id(MOD_ID));
        assert!(is_valid_id("excessive_utilities:solar_panel"));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("BadId"));
    }

    #[test]
    fn speed_upgrade_gp_cost_matches_bytecode_formula() {
        assert_eq!(speed_upgrade_gp_cost(0), 0.0);
        assert_eq!(speed_upgrade_gp_cost(-5), 0.0);
        assert!((speed_upgrade_gp_cost(1) - 1.0).abs() < 1e-9);
        assert!((speed_upgrade_gp_cost(4) - (4.0 * 138.0 / 126.0)).abs() < 1e-9);
        assert!((speed_upgrade_gp_cost(16) - (16.0 * 186.0 / 126.0)).abs() < 1e-9);
        assert!((speed_upgrade_gp_cost(64) - 192.0).abs() < 1e-9);
    }

    #[test]
    fn wind_mill_gp_requires_open_north_and_south() {
        assert_eq!(wind_mill_gp(0, false, false, false, true), 0.0);
        assert_eq!(wind_mill_gp(0, false, false, true, false), 0.0);
        assert!((wind_mill_gp(0, false, false, true, true) - 0.5).abs() < 1e-6);
        assert!((wind_mill_gp(0, true, false, true, true) - 1.5).abs() < 1e-6);
        assert!((wind_mill_gp(0, false, true, true, true) - 2.5).abs() < 1e-6);
        // In Minecraft, thundering also sets is_raining=true; thunder bonus (+2.0) must win.
        assert!((wind_mill_gp(0, true, true, true, true) - 2.5).abs() < 1e-6);
        // Peak sine at tick 1500 (quarter of 6000)
        assert!((wind_mill_gp(1500, false, false, true, true) - 1.5).abs() < 1e-4);
    }

    #[test]
    fn all_mills_compute_exact_gp_defaults() {
        let env_day = MillEnv {
            day_time: 6000,
            can_see_sky: true,
            is_raining: false,
            north_empty: true,
            south_empty: true,
            adjacent_lava_sides: 1,
            fire_below: true,
            adjacent_water_sides: 4,
            dragon_egg_above: true,
            manual_crank_active: true,
            ..Default::default()
        };
        assert_eq!(MillKind::Manual.compute_gp(&env_day), 15.0);
        assert_eq!(MillKind::Solar.compute_gp(&env_day), 1.0);
        assert_eq!(MillKind::Lunar.compute_gp(&env_day), 0.0);
        assert_eq!(MillKind::Lava.compute_gp(&env_day), 2.0);
        assert_eq!(MillKind::Fire.compute_gp(&env_day), 4.0);
        assert_eq!(MillKind::Water.compute_gp(&env_day), 16.0);
        assert_eq!(MillKind::DragonEgg.compute_gp(&env_day), 500.0);
        assert_eq!(MillKind::Creative.compute_gp(&env_day), 10_000.0);

        let env_night = MillEnv {
            day_time: 18_000,
            can_see_sky: true,
            ..Default::default()
        };
        assert_eq!(MillKind::Solar.compute_gp(&env_night), 0.0);
        assert_eq!(MillKind::Lunar.compute_gp(&env_night), 1.0);
        assert_eq!(MillKind::Manual.compute_gp(&env_night), 0.0);
    }

    #[test]
    fn grid_network_groups_and_overload() {
        let mut net = GridNetwork::default();
        let a = 1u128;
        let b = 2u128;
        let c = 3u128;

        assert_eq!(net.invite(a, a), GridGroupStatus::SelfInvite);
        assert_eq!(net.invite(a, b), GridGroupStatus::Ok);
        assert_eq!(net.accept_invite(c), GridGroupStatus::NoInvite);
        assert_eq!(net.accept_invite(b), GridGroupStatus::Ok);
        assert_eq!(net.invite(a, b), GridGroupStatus::AlreadyMember);
        assert_eq!(net.invite(b, c), GridGroupStatus::NotOwner);
        assert_eq!(net.invite(c, b), GridGroupStatus::TargetGrouped);

        net.set_source("minecraft:overworld", [0, 64, 0], a, 16.0);
        net.set_consumer(b, "ring", 64.0);
        let snap = net.snapshot_for(a);
        assert!(snap.is_overloaded());
        assert!((snap.efficiency() - 0.25).abs() < 1e-9);
        assert_eq!(net.snapshot_for(b), snap);

        net.set_source("minecraft:overworld", [1, 64, 0], b, 48.0);
        let snap2 = net.snapshot_for(a);
        assert!(!snap2.is_overloaded());
        assert_eq!(snap2.efficiency(), 1.0);
        assert_eq!(snap2.net_available(), 0.0);

        assert_eq!(net.leave_group(b), GridGroupStatus::Ok);
        assert_eq!(net.snapshot_for(a).capacity, 16.0);
        assert_eq!(net.snapshot_for(b).capacity, 48.0);
    }

    #[test]
    fn rainbow_generator_requires_all_16_types() {
        let mut net = RainbowNetwork::default();
        let owner = 42u128;
        for (i, kind) in GeneratorType::NON_RAINBOW.iter().enumerate() {
            assert!(!net.is_rainbow_active(owner));
            assert_eq!(net.rainbow_output_fe_per_tick(owner), 0);
            net.set_generator("minecraft:overworld", [i as i32, 64, 0], owner, *kind, true);
        }
        assert!(net.is_rainbow_active(owner));
        assert_eq!(net.rainbow_output_fe_per_tick(owner), 25_000_000);

        // Turn off one generator -> Rainbow shuts down.
        net.set_generator(
            "minecraft:overworld",
            [0, 64, 0],
            owner,
            GeneratorType::Culinary,
            false,
        );
        assert!(!net.is_rainbow_active(owner));
        assert_eq!(net.rainbow_output_fe_per_tick(owner), 0);
    }

    #[test]
    fn spike_tiers_match_bytecode_rules() {
        let wood = SpikeSpec::from_block_id("excessive_utilities:wooden_spike").unwrap();
        assert_eq!(wood.compute_damage(1.5), (0.5, false));
        assert_eq!(wood.compute_damage(1.0), (0.0, false));
        assert!(!wood.can_kill);

        let stone = SpikeSpec::from_block_id("excessive_utilities:stone_spike").unwrap();
        assert_eq!(stone.compute_damage(2.0), (2.0, true));
        assert!(!stone.drops_xp);

        let gold = SpikeSpec::from_block_id("excessive_utilities:golden_spike").unwrap();
        assert!(gold.drops_xp);
        assert!(!gold.kills_as_player);

        let diamond = SpikeSpec::from_block_id("excessive_utilities:diamond_spike").unwrap();
        assert_eq!(diamond.damage, 8.0);
        assert!(diamond.drops_xp);
        assert!(diamond.kills_as_player);

        let netherite = SpikeSpec::from_block_id("excessive_utilities:netherite_spike").unwrap();
        assert_eq!(netherite.damage, 10.0);

        let creative = SpikeSpec::from_block_id("excessive_utilities:creative_spike").unwrap();
        assert!(creative.compute_damage(1000.0).1);
    }

    #[test]
    fn unstable_ingot_countdown_expires_at_200_ticks() {
        let mut timer = UnstableCountdown::default();
        assert_eq!(timer.ticks_left, 200);
        assert!((timer.remaining_seconds() - 10.0).abs() < 1e-6);
        for _ in 0..199 {
            assert!(!timer.tick());
        }
        assert!(timer.tick());
        assert_eq!(timer.ticks_left, 0);
    }

    #[test]
    fn redstone_clock_pulses_every_20_ticks_and_toggles() {
        let mut clock = RedstoneClock::default();
        assert_eq!(clock.tick(false), (15, true));
        assert_eq!(clock.tick(false), (0, true));
        for _ in 0..18 {
            assert_eq!(clock.tick(false), (0, false));
        }
        assert_eq!(clock.tick(false), (15, true));

        // External redstone suppresses pulse
        assert_eq!(clock.tick(true), (0, true));
        assert_eq!(clock.signal(), 0);

        // Toggle disables clock
        assert!(!clock.toggle());
        assert_eq!(clock.tick(false), (0, false));
    }

    #[test]
    fn suppressor_radii_and_hostile_check() {
        let mut reg = SuppressorRegistry::default();
        reg.insert("minecraft:overworld", [0, 64, 0], SuppressorKind::Chandelier);
        assert!(reg.is_spawn_blocked("minecraft:overworld", [16, 64, 0]));
        assert!(!reg.is_spawn_blocked("minecraft:overworld", [17, 64, 0]));
        assert!(!reg.is_spawn_blocked("minecraft:the_nether", [0, 64, 0]));

        reg.insert("minecraft:overworld", [100, 64, 0], SuppressorKind::MagnumTorch);
        assert!(reg.is_spawn_blocked("minecraft:overworld", [164, 64, 0]));
        assert!(!reg.is_spawn_blocked("minecraft:overworld", [165, 64, 0]));

        reg.insert("minecraft:overworld", [0, 0, 0], SuppressorKind::SoundMuffler);
        assert!(reg.is_sound_muffled("minecraft:overworld", [8, 0, 0]));
        assert!(!reg.is_sound_muffled("minecraft:overworld", [9, 0, 0]));

        assert!(is_hostile_mob_id("minecraft:zombie"));
        assert!(!is_hostile_mob_id("minecraft:cow"));
    }

    #[test]
    fn drum_capacities_and_quarry_upgrades() {
        assert_eq!(DrumTier::Stone.capacity_mb(), 16_000);
        assert_eq!(DrumTier::Iron.capacity_mb(), 256_000);
        assert_eq!(DrumTier::ReinforcedLarge.capacity_mb(), 4_096_000);
        assert_eq!(DrumTier::DemonicallyGargantuan.capacity_mb(), 65_536_000);
        assert_eq!(DrumTier::Bedrockium.capacity_mb(), 1_048_576_000);

        let up = EnderQuarryUpgrades {
            speed_tier: 3,
            fortune_tier: 3,
            silk_touch: true,
            world_hole: true,
        };
        assert!((up.blocks_per_tick() - 1.5).abs() < 1e-9);
        assert!((up.fe_per_block() - 10.0 * 2.0 * 80.0 * 1.5).abs() < 1e-9);
    }

    #[test]
    fn rings_soul_registry_machine_job_and_red_coal() {
        assert_eq!(red_coal_burn_ticks(), 12_800);
        assert_eq!(ring_gp_cost("excessive_utilities:angel_ring"), Some(64.0));
        assert_eq!(ring_gp_cost("excessive_utilities:angel_ring_bat"), Some(64.0));
        assert_eq!(ring_gp_cost("excessive_utilities:chicken_wing_ring"), Some(1.0));
        assert_eq!(
            ring_gp_cost("excessive_utilities:ring_of_the_flying_squid"),
            Some(16.0)
        );

        let mut charge = RingCharge::chicken_wing();
        for _ in 0..200 {
            assert!(charge.tick(true));
        }
        assert!(!charge.tick(true));
        for _ in 0..10 {
            assert!(!charge.tick(false));
        }
        assert!(charge.remaining > 0);

        let mut souls = SoulRegistry::default();
        souls.add_fragment(1, -2);
        assert_eq!(souls.health_delta(1), -4.0);
        souls.on_death_remove_negative(1);
        assert_eq!(souls.health_delta(1), 0.0);
        souls.add_fragment(1, 3);
        souls.on_death_remove_negative(1);
        assert_eq!(souls.health_delta(1), 6.0);

        let mut job = MachineJob::new(2.0);
        assert!(!job.tick(0.5));
        assert!(!job.tick(0.5));
        assert!(!job.tick(0.5));
        assert!(job.tick(0.5));
        assert!(!job.tick(0.0));
    }

    #[test]
    fn command_parser() {
        assert_eq!(parse_command(&[]), CommandAction::Info);
        assert_eq!(parse_command(&["grid"]), CommandAction::GridStatus);
        assert_eq!(
            parse_command(&["grid", "invite", "Steve"]),
            CommandAction::GridInvite("Steve".into())
        );
        assert_eq!(parse_command(&["grid", "accept"]), CommandAction::GridAccept);
        assert_eq!(parse_command(&["grid", "leave"]), CommandAction::GridLeave);
        assert_eq!(parse_command(&["set-cursed"]), CommandAction::SetCursed(None));
        assert_eq!(
            parse_command(&["set-cursed", "true"]),
            CommandAction::SetCursed(Some(true))
        );
        assert_eq!(
            parse_command(&["set-cursed", "false"]),
            CommandAction::SetCursed(Some(false))
        );
        assert_eq!(parse_command(&["bogus"]), CommandAction::Unknown);
    }
}
