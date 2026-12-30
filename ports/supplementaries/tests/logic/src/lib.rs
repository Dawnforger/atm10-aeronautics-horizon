//! Standalone pure-Rust unit tests for Supplementaries domain rules (zero Horizon deps).

#[path = "../../../mod/src/rules.rs"]
pub mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn valid_id_checks() {
        assert!(is_valid_id("supplementaries"));
        assert!(is_valid_id("supplementaries:hourglass"));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("Supplementaries"));
        assert!(!is_valid_id("a b"));
    }

    #[test]
    fn hourglass_dust_lookup_exact_durations() {
        assert_eq!(lookup_hourglass_dust("minecraft:sugar").unwrap().duration_ticks, 40);
        assert_eq!(lookup_hourglass_dust("minecraft:sand").unwrap().duration_ticks, 70);
        assert_eq!(lookup_hourglass_dust("supplementaries:ash").unwrap().duration_ticks, 95);
        assert_eq!(lookup_hourglass_dust("minecraft:red_concrete_powder").unwrap().duration_ticks, 105);
        assert_eq!(lookup_hourglass_dust("minecraft:gunpowder").unwrap().duration_ticks, 150);
        let glow = lookup_hourglass_dust("minecraft:glowstone_dust").unwrap();
        assert_eq!((glow.duration_ticks, glow.light_level), (190, 10));
        assert_eq!(lookup_hourglass_dust("minecraft:soul_sand").unwrap().duration_ticks, 211);
        let blaze = lookup_hourglass_dust("minecraft:blaze_powder").unwrap();
        assert_eq!((blaze.duration_ticks, blaze.light_level), (277, 6));
        let redstone = lookup_hourglass_dust("minecraft:redstone").unwrap();
        assert_eq!((redstone.duration_ticks, redstone.light_level), (400, 4));
        assert_eq!(lookup_hourglass_dust("minecraft:slime_ball").unwrap().duration_ticks, 1750);
        assert_eq!(lookup_hourglass_dust("minecraft:honey_block").unwrap().duration_ticks, 2000);
        assert!(lookup_hourglass_dust("minecraft:diamond").is_none());
    }

    #[test]
    fn hourglass_fill_tick_flip_comparator_clear() {
        let mut h = HourglassState::default();
        assert_eq!(h.comparator_output(), 0);
        assert!(!h.fill("minecraft:cobblestone"));
        assert!(h.fill("minecraft:sugar"));
        assert_eq!(h.total_ticks, 40);
        assert_eq!(h.comparator_output(), 15);
        for _ in 0..10 {
            assert!(!h.tick());
        }
        assert_eq!(h.remaining_ticks, 30);
        assert!((h.progress() - 0.25).abs() < 1e-4);
        h.flip();
        assert!(h.inverted);
        assert_eq!(h.remaining_ticks, 10);
        for _ in 0..9 {
            assert!(!h.tick());
        }
        assert!(h.tick());
        assert_eq!(h.comparator_output(), 0);
        assert_eq!(h.clear(), Some("minecraft:sugar"));
        assert!(h.dust_id.is_none());
    }

    #[test]
    fn bellows_period_wave_and_velocity() {
        assert_eq!(bellows_period(0), None);
        assert_eq!(bellows_period(1), Some(78));
        assert_eq!(bellows_period(15), Some(36));
        assert!(!bellows_is_pushing_air(0, 0));
        // Quarter cycle has sin(pi/2)=1 (not pushing), 3/4 cycle has sin(3pi/2)=-1 (pushing)
        assert!(!bellows_is_pushing_air(19, 1));
        assert!(bellows_is_pushing_air(58, 1));
        let v_near = bellows_push_velocity(0.0, 15);
        let v_mid = bellows_push_velocity(2.5, 15);
        let v_far = bellows_push_velocity(5.0, 15);
        assert!(v_near > v_mid && v_mid > 0.0);
        assert_eq!(v_far, 0.0);
        assert!(v_near <= BELLOWS_MAX_VEL);
        assert!(bellows_furnace_speed_bonus(15) > bellows_furnace_speed_bonus(1));
        assert_eq!(bellows_furnace_speed_bonus(0), 0);
    }

    #[test]
    fn spring_launcher_rules() {
        assert_eq!(spring_launcher_velocity(Facing::Up), [0.0, 1.5, 0.0]);
        assert_eq!(spring_launcher_velocity(Facing::North), [0.0, 0.35, -1.5]);
        assert!(!spring_should_auto_launch(4.9));
        assert!(spring_should_auto_launch(5.0));
    }

    #[test]
    fn bamboo_spikes_charges_cooldown_and_damage() {
        let mut s = BambooSpikesState::default();
        assert!(!s.is_tipped());
        assert!(s.apply_potion("minecraft:poison"));
        assert_eq!(s.charges, SPIKES_MAX_CHARGES);
        assert!(s.consume_charge(100));
        assert_eq!(s.charges, 15);
        assert!(!s.consume_charge(110)); // cooldown 20 ticks
        assert!(s.consume_charge(120));
        assert_eq!(s.charges, 14);
        assert_eq!(BambooSpikesState::damage_amount(false, false), 1.0);
        assert_eq!(BambooSpikesState::damage_amount(true, false), 3.0);
        assert_eq!(BambooSpikesState::damage_amount(false, true), 0.0);
        assert_eq!(BambooSpikesState::scaled_effect_duration(900), 90);
    }

    #[test]
    fn clock_reading_and_formatting() {
        let dawn = read_clock(0);
        assert_eq!((dawn.hour, dawn.minute, dawn.is_chime_tick), (6, 0, true));
        assert_eq!(format_clock(dawn), "06:00");
        let noon = read_clock(6000);
        assert_eq!(format_clock(noon), "12:00");
        let mid = read_clock(18500);
        assert_eq!(format_clock(mid), "00:30");
        assert!(!mid.is_chime_tick);
        assert_eq!(read_clock(24000), dawn);
        // Exact ClockBlockTile.java comparator: clamp(day_ticks / 1500, 0, 15)
        assert_eq!(read_clock(0).comparator, 0);
        assert_eq!(read_clock(1499).comparator, 0);
        assert_eq!(read_clock(1500).comparator, 1);
        assert_eq!(read_clock(22500).comparator, 15);
        assert_eq!(read_clock(23999).comparator, 15);
    }

    #[test]
    fn flute_catalog_redstone_and_tool_metrics() {
        assert_eq!(FLUTE_SONGS.len(), FLUTE_SONG_COUNT);
        assert!(FLUTE_SONGS.contains(&"megalovania"));
        assert!(FLUTE_SONGS.contains(&"aria_math"));
        assert!(FLUTE_SONGS.contains(&"wet_hands"));
        assert!(FLUTE_SONGS.iter().all(|s| is_valid_id(s)));

        assert_eq!(wind_vane_power(false, false), 0);
        assert_eq!(wind_vane_power(true, false), 1);
        assert_eq!(wind_vane_power(true, true), 2);
        assert_eq!(wind_vane_power(false, true), 2);

        assert_eq!(illuminator_light(0), 15);
        assert_eq!(illuminator_light(7), 8);
        assert_eq!(illuminator_light(15), 0);

        assert_eq!(crank_next_power(0, false), 1);
        assert_eq!(crank_next_power(15, false), 0);
        assert_eq!(crank_next_power(0, true), 15);
        assert_eq!(sconce_lever_power(false), 0);
        assert_eq!(sconce_lever_power(true), 15);

        let (bps, kmh, frame) = speedometer_from_delta([0.0, 64.0, 0.0], [3.0, 64.0, 4.0], 20);
        assert!((bps - 5.0).abs() < 1e-6);
        assert!((kmh - 18.0).abs() < 1e-6);
        assert_eq!(frame, 2);
        assert_eq!(speedometer_from_delta([0.0; 3], [5.0; 3], 0), (0.0, 0.0, 0));

        assert_eq!(altimeter_reading(-64.0), (-64, 0));
        assert_eq!(altimeter_reading(320.0), (320, 15));
        assert_eq!(altimeter_reading(64.0).0, 64);
    }

    #[test]
    fn speaker_sanitize_and_range() {
        assert_eq!(sanitize_speaker_message("   "), "Hello!");
        let long = "a".repeat(80);
        assert_eq!(sanitize_speaker_message(&long).chars().count(), SPEAKER_MAX_TEXT);
        assert!(speaker_in_range([0, 64, 0], [10.0, 64.0, 0.0], SPEAKER_RANGE));
        assert!(!speaker_in_range([0, 64, 0], [65.0, 64.0, 0.0], SPEAKER_RANGE));
    }

    #[test]
    fn facing_rotation_and_state_string() {
        assert_eq!(Facing::North.rotate_cw(), Facing::East);
        assert_eq!(Facing::North.rotate_ccw(), Facing::West);
        assert_eq!(Facing::Up.opposite(), Facing::Down);
        assert_eq!(
            rotate_block_state_facing("minecraft:dispenser[facing=north,triggered=false]", false),
            Some("minecraft:dispenser[facing=east,triggered=false]".to_string())
        );
        assert_eq!(
            rotate_block_state_facing("minecraft:dispenser[facing=north,triggered=false]", true),
            Some("minecraft:dispenser[facing=west,triggered=false]".to_string())
        );
        assert_eq!(rotate_block_state_facing("minecraft:stone", false), None);
    }

    #[test]
    fn soap_clean_and_bombs_and_pulley() {
        assert_eq!(soap_clean_target("minecraft:waxed_copper_block"), Some("minecraft:copper_block"));
        assert_eq!(soap_clean_target("minecraft:oxidized_copper"), Some("minecraft:weathered_copper"));
        assert_eq!(soap_clean_target("supplementaries:ash"), Some("minecraft:air"));
        assert_eq!(soap_clean_target("supplementaries:globe_sepia"), Some("supplementaries:globe"));
        assert_eq!(soap_clean_target("minecraft:stone"), None);

        assert_eq!(BombKind::Normal.radius(), 2.0);
        assert_eq!(BombKind::Blue.radius(), 3.0);
        assert_eq!(BombKind::Blue.split_count(), 5);
        assert_eq!(blue_bomb_scatter_offsets(1.5).len(), 5);

        let mut p = PulleyState::default();
        assert_eq!(p.add_rope(10), 10);
        assert!(p.take_rope());
        assert_eq!(p.rope_count, 9);
        assert_eq!(p.add_rope(100), 55);
        assert_eq!(p.rope_count, PulleyState::MAX_ROPE);
    }

    #[test]
    fn lock_quiver_speedometer_slingshot_enderman_globe() {
        let mut lock = LockState::default();
        assert!(!lock.interact_with_key(""));
        assert!(lock.interact_with_key("alpha"));
        assert!(!lock.unlocked);
        assert!(!lock.interact_with_key("beta"));
        assert!(lock.interact_with_key("alpha"));
        assert!(lock.unlocked);
        assert_eq!(lock.comparator_output(), 15);

        let mut q = SlottedPouch::new_quiver();
        assert_eq!(q.slots.len(), QUIVER_SLOTS);
        assert_eq!(q.insert("minecraft:arrow", 70), 0);
        assert_eq!(q.total_count(), 70);
        q.cycle_next();
        assert_eq!(q.selected, 1);
        q.cycle_prev();
        assert_eq!(q.selected, 0);

        let (bps, kmh, frame) = speedometer_metrics(0.25);
        assert!((bps - 5.0).abs() < 1e-6);
        assert!((kmh - 18.0).abs() < 1e-6);
        assert_eq!(frame, 2);

        let (ratio, speed) = slingshot_launch_speed(20);
        assert_eq!((ratio, speed), (1.0, 2.0));
        assert_eq!(enderman_head_power(0), 0);
        assert_eq!(enderman_head_power(45), 3);
        assert_eq!(enderman_head_power(1000), 15);

        let s1 = next_globe_seed(DEFAULT_GLOBE_SEED);
        let s2 = next_globe_seed(s1);
        assert_ne!(s1, DEFAULT_GLOBE_SEED);
        assert_ne!(s2, s1);
        assert_eq!(next_globe_seed(DEFAULT_GLOBE_SEED), s1);
    }

    #[test]
    fn block_state_property_and_air_helpers() {
        assert_eq!(
            with_state_property("supplementaries:crank[facing=north,power=0]", "power", "12"),
            Some("supplementaries:crank[facing=north,power=12]".to_string())
        );
        assert_eq!(
            with_state_property("supplementaries:sconce_lever[facing=east,lit=true,powered=false]", "powered", "true"),
            Some("supplementaries:sconce_lever[facing=east,lit=true,powered=true]".to_string())
        );
        assert_eq!(
            with_state_property("supplementaries:sconce[lit=true]", "lit", "false"),
            Some("supplementaries:sconce[lit=false]".to_string())
        );
        assert_eq!(with_state_property("minecraft:stone", "power", "1"), None);
        assert_eq!(with_state_property("supplementaries:sconce[lit=true]", "power", "1"), None);

        assert!(is_air_block_id("minecraft:air"));
        assert!(is_air_block_id("minecraft:cave_air"));
        assert!(is_air_block_id("minecraft:void_air"));
        assert!(!is_air_block_id("minecraft:stone"));
    }
}
