#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn mod_id_and_catalog_valid() {
        assert!(is_valid_id(MOD_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("UPPER"));
        assert_eq!(CORE_BLOCKS.len(), 19);
        assert_eq!(DYE_COLORS.len(), 16);
        assert_eq!(ITEMS.len(), 6);
        for id in CORE_BLOCKS.iter().chain(ITEMS.iter()) {
            assert!(is_valid_id(id), "invalid id: {id}");
            assert!(id.starts_with("utilitarian:"));
        }
    }

    #[test]
    fn soliciting_carpet_helpers() {
        for color in DYE_COLORS {
            let norm = soliciting_carpet_id(color, false);
            let trapped = soliciting_carpet_id(color, true);
            assert!(is_soliciting_carpet(&norm));
            assert!(!is_trapped_soliciting_carpet(&norm));
            assert!(is_soliciting_carpet(&trapped));
            assert!(is_trapped_soliciting_carpet(&trapped));
        }
        assert!(!is_soliciting_carpet("minecraft:white_carpet"));
        assert!(!is_trapped_soliciting_carpet("utilitarian:neon_trapped_soliciting_carpet"));
    }

    #[test]
    fn config_defaults_and_toggle() {
        let mut cfg = UtilitarianConfig::default();
        assert!(cfg.no_soliciting_enabled);
        assert_eq!(cfg.no_soliciting_banner_chunk_range, 6);
        assert_eq!(cfg.sound_muffler_block_range, 8);
        assert_eq!(cfg.snad_additional_height, 3);
        assert_eq!(cfg.snad_growth_multiplier, 5);
        assert!((cfg.drit_damage - 2.0).abs() < f32::EPSILON);
        assert_eq!(cfg.fluid_hopper_tick_rate, 10);
        assert_eq!(cfg.redstone_clock_min_frequency, 5);
        assert_eq!(cfg.wind_charge_air_amount, 100);
        assert!((cfg.potion_effect_transparency - 0.2).abs() < f64::EPSILON);

        assert_eq!(cfg.toggle_feature("no_trampling"), Some(false));
        assert!(!cfg.no_trampling_enabled);
        assert_eq!(cfg.toggle_feature("no_trampling"), Some(true));
        assert!(cfg.no_trampling_enabled);
        assert_eq!(cfg.toggle_feature("nonexistent"), None);
    }

    #[test]
    fn snad_growth_rules() {
        assert_eq!(snad_max_height(3), 7);
        assert_eq!(snad_max_height(0), 4);
        assert_eq!(snad_max_height(-5), 4);
        assert_eq!(snad_next_age(0, 15, 5), (5, false));
        assert_eq!(snad_next_age(12, 15, 5), (15, false));
        assert_eq!(snad_next_age(15, 15, 5), (0, true));
        assert!(is_snad("utilitarian:snad"));
        assert!(is_snad("utilitarian:red_snad"));
        assert!(!is_snad("utilitarian:soul_snad"));
        assert!(is_sand_growable("minecraft:sugar_cane"));
        assert!(is_soul_sand_growable("minecraft:nether_wart"));
    }

    #[test]
    fn lamp_lighting_rules() {
        // Lapis lamp is ALWAYS 0 on server
        assert_eq!(lapis_lamp_light(false, true, false), 0);
        assert_eq!(lapis_lamp_light(false, false, true), 0);
        // Client-side reflects lit/inverted
        assert_eq!(lapis_lamp_light(true, true, false), 15);
        assert_eq!(lapis_lamp_light(true, false, false), 0);
        assert_eq!(lapis_lamp_light(true, false, true), 15);
        assert_eq!(lapis_lamp_light(true, true, true), 0);
        // Inverted redstone lamp is lit when unpowered
        assert_eq!(inverted_redstone_lamp_light(false), 15);
        assert_eq!(inverted_redstone_lamp_light(true), 0);
    }

    #[test]
    fn angel_block_placement_math() {
        assert_eq!(angel_target_pos([0, 64, 0], 0, 1, -75.0), [0, 67, 0]);
        assert_eq!(angel_target_pos([0, 64, 0], 0, 1, 75.0), [0, 63, 0]);
        assert_eq!(angel_target_pos([10, 64, -5], 1, 0, 0.0), [12, 65, -5]);
        assert_eq!(angel_target_pos([10, 64, -5], 0, -1, 0.0), [10, 65, -7]);
        assert_eq!(yaw_to_facing_xz(0.0), (0, 1));
        assert_eq!(yaw_to_facing_xz(90.0), (-1, 0));
        assert_eq!(yaw_to_facing_xz(180.0), (0, -1));
        assert_eq!(yaw_to_facing_xz(270.0), (1, 0));
        assert_eq!(yaw_to_facing_xz(-90.0), (1, 0));
    }

    #[test]
    fn slime_chunk_deterministic_and_roughly_10pct() {
        // Known vanilla seed 0 chunk (0, 0) is NOT a slime chunk; check determinism & distribution
        let a = is_slime_chunk(12345, 3, -7);
        let b = is_slime_chunk(12345, 3, -7);
        assert_eq!(a, b);
        let mut hits = 0;
        for cx in -50..50 {
            for cz in -50..50 {
                if is_slime_chunk(0, cx, cz) {
                    hits += 1;
                }
            }
        }
        // Out of 10,000 chunks, expect ~1,000 slime chunks (8%..12%)
        assert!((800..=1200).contains(&hits), "unexpected slime chunk hits: {hits}");
    }

    #[test]
    fn redstone_clock_state_machine() {
        let mut clock = RedstoneClockState::default();
        assert_eq!(clock.rate, 10);
        assert_eq!(clock.output_signal(), 0);

        // Cycle normal +1
        assert_eq!(clock.cycle_rate(false, 5), 11);
        // Cycle sneak +10
        assert_eq!(clock.cycle_rate(true, 5), 21);
        // Wrap past 100
        clock.rate = 98;
        assert_eq!(clock.cycle_rate(true, 5), 5);

        // Tick 4 times -> still off, 5th tick -> turns on
        for _ in 0..4 {
            assert_eq!(clock.tick(5), None);
        }
        assert_eq!(clock.tick(5), Some(true));
        assert_eq!(clock.output_signal(), 15);

        // Disabled clock does not tick or emit signal
        clock.enabled = false;
        assert_eq!(clock.output_signal(), 0);
        assert_eq!(clock.tick(5), None);

        // Re-enable and tick 5 times -> turns off
        clock.enabled = true;
        for _ in 0..4 {
            assert_eq!(clock.tick(5), None);
        }
        assert_eq!(clock.tick(5), Some(false));
        assert_eq!(clock.output_signal(), 0);
    }

    #[test]
    fn tps_meter_and_tracker() {
        assert_eq!(tps_to_signal(20.0), 15);
        assert_eq!(tps_to_signal(25.0), 15);
        assert_eq!(tps_to_signal(0.0), 0);
        assert_eq!(tps_to_signal(-1.0), 0);
        assert_eq!(tps_to_signal(10.0), 7);

        let mut meter = TpsMeterState::default();
        assert_eq!(meter.tick_counter, 80);
        // First 19 ticks don't fire
        for _ in 0..19 {
            assert_eq!(meter.tick(10.0), None);
        }
        // 20th tick (counter 100) fires and updates power 15 -> 7
        assert_eq!(meter.tick(10.0), Some(7));
        assert_eq!(meter.power, 7);

        assert_eq!(tps(20.0, 0.0), 20.0);
        assert_eq!(tps(20.0, 12.5), 20.0);
        assert_eq!(tps(20.0, 100.0), 10.0);
        assert_eq!(tps(5.0, 100.0), 5.0);
    }

    #[test]
    fn well_behaved_dropper_state() {
        let mut d = WellBehavedDropperState::default();
        // Fires immediately because has_changed starts true
        assert!(d.should_drop_tick());
        assert_eq!(d.counter, 21);
        for _ in 0..20 {
            assert!(!d.should_drop_tick());
        }
        assert!(d.should_drop_tick());
        d.enabled = false;
        d.has_changed = true;
        assert!(!d.should_drop_tick());
    }

    #[test]
    fn fluid_hopper_state() {
        let mut h = FluidHopperState::default();
        for _ in 0..9 {
            assert!(!h.should_transfer(10));
        }
        assert!(h.should_transfer(10));
        assert_eq!(h.fill("minecraft:water", 600), 600);
        assert_eq!(h.fill("minecraft:lava", 500), 0);
        assert_eq!(h.fill("minecraft:water", 600), 400);
        assert_eq!(h.drain(300), Some(("minecraft:water".into(), 300)));
        assert_eq!(h.drain(1000), Some(("minecraft:water".into(), 700)));
        assert_eq!(h.drain(100), None);
        // Empty tank accepts a new fluid
        assert_eq!(h.fill("minecraft:lava", 250), 250);
    }

    #[test]
    fn trowel_weighted_selection() {
        assert_eq!(pick_trowel_slot(&[], 0), None);
        let c = [(0, 1), (1, 3)];
        assert_eq!(pick_trowel_slot(&c, 0), Some(0));
        assert_eq!(pick_trowel_slot(&c, 1), Some(1));
        assert_eq!(pick_trowel_slot(&c, 2), Some(1));
        assert_eq!(pick_trowel_slot(&c, 3), Some(1));
        assert_eq!(pick_trowel_slot(&c, 4), Some(0));
    }

    #[test]
    fn wind_charge_sleep_despawn_and_lightning() {
        assert_eq!(replenish_air(100, 300, 100), 200);
        assert_eq!(replenish_air(250, 300, 100), 300);
        assert_eq!(replenish_air(300, 300, 100), 300);

        assert!(should_clear_sleep_problem("too_far_away"));
        assert!(should_clear_sleep_problem("not_safe"));
        assert!(!should_clear_sleep_problem("not_possible_now"));
        assert!(!should_clear_sleep_problem("obstructed"));

        assert_eq!(lightning_curse_weight(0), 15);
        assert_eq!(lightning_curse_weight(4), 11);
        assert_eq!(lightning_curse_weight(20), 0);

        assert!(!should_drop_equipment_on_despawn(false, false, false, false));
        assert!(should_drop_equipment_on_despawn(true, false, false, false));
        assert!(!should_drop_equipment_on_despawn(true, true, false, false));
        assert!(should_drop_equipment_on_despawn(true, true, true, false));
        assert!(!should_drop_equipment_on_despawn(true, false, true, true));
    }

    #[test]
    fn world_index_spatial_queries() {
        let mut idx = WorldIndex::default();
        idx.mufflers.insert(("minecraft:overworld".into(), [0, 64, 0]));
        assert!(idx.is_sound_muted("minecraft:overworld", [0.5, 64.5, 8.5], 8));
        assert!(!idx.is_sound_muted("minecraft:overworld", [0.5, 64.5, 9.0], 8));
        assert!(!idx.is_sound_muted("minecraft:the_nether", [0.5, 64.5, 0.5], 8));

        idx.soliciting_carpets.insert(("minecraft:overworld".into(), [50, 64, 0]), true);
        idx.soliciting_carpets.insert(("minecraft:overworld".into(), [10, 64, 0]), false);
        assert_eq!(
            idx.nearest_soliciting_carpet("minecraft:overworld", [0, 64, 0], 6),
            Some(([10, 64, 0], false))
        );
        assert_eq!(
            idx.nearest_soliciting_carpet("minecraft:overworld", [45, 64, 0], 6),
            Some(([50, 64, 0], true))
        );

        idx.no_soliciting_banners.insert(("minecraft:overworld".into(), [0, 64, 0]));
        assert!(idx.blocked_by_banner("minecraft:overworld", [96, 64, 0], 6));
        assert!(!idx.blocked_by_banner("minecraft:overworld", [97, 64, 0], 6));

        idx.no_raider_blocks.insert(("minecraft:overworld".into(), [0, 64, 0]));
        assert!(idx.blocked_by_no_raider("minecraft:overworld", [200, 64, 0], 200));
        assert!(!idx.blocked_by_no_raider("minecraft:overworld", [201, 64, 0], 200));

        idx.remove_at("minecraft:overworld", [0, 64, 0]);
        assert_eq!(idx.muffler_count(), 0);
        assert!(!idx.blocked_by_banner("minecraft:overworld", [0, 64, 0], 6));
        assert!(!idx.blocked_by_no_raider("minecraft:overworld", [0, 64, 0], 200));
    }

    #[test]
    fn command_parser() {
        assert_eq!(parse_command("utilitarian"), Some(UtilCommand::Status));
        assert_eq!(parse_command("/utilitarian status"), Some(UtilCommand::Status));
        assert_eq!(parse_command("/utilitarian config"), Some(UtilCommand::Config));
        assert_eq!(parse_command("utilitarian tps"), Some(UtilCommand::Tps));
        assert_eq!(parse_command("utilitarian mufflers"), Some(UtilCommand::Mufflers));
        assert_eq!(
            parse_command("utilitarian slime"),
            Some(UtilCommand::Slime { world_seed: None })
        );
        assert_eq!(
            parse_command("/utilitarian slime 42"),
            Some(UtilCommand::Slime { world_seed: Some(42) })
        );
        assert_eq!(
            parse_command("/utilitarian toggle no_trampling"),
            Some(UtilCommand::Toggle("no_trampling".into()))
        );
        assert_eq!(parse_command("other status"), None);
        assert_eq!(parse_command("utilitarian bogus"), None);
        assert_eq!(parse_command("utilitarian toggle"), None);
    }

    #[test]
    fn flower_check() {
        assert!(is_small_flower("minecraft:poppy"));
        assert!(is_small_flower("minecraft:dandelion"));
        assert!(!is_small_flower("minecraft:sunflower"));
        assert!(!is_small_flower("minecraft:stone"));
    }

    #[test]
    fn constants_and_entity_predicates() {
        assert_eq!(TINY_FUEL_BURN_TIME, 200);
        assert_eq!(PLAYER_MAX_AIR_SUPPLY, 300);
        assert_eq!(MAGNET_RANGE_BELOW, 10);
        assert_eq!(LIGHTNING_CURSE_RADIUS, 2);
        assert_eq!(DROPPER_SLOTS, 9);
        assert_eq!(SLIME_BUCKET_CHECK_INTERVAL, 21);
        assert!(DEFAULT_TRADER_TYPES.contains(&"minecraft:wandering_trader"));
        assert!(DEFAULT_RAIDER_TYPES.contains(&"minecraft:pillager"));
        assert!(is_trader_entity("minecraft:wandering_trader"));
        assert!(!is_trader_entity("minecraft:villager"));
        assert!(is_raider_entity("minecraft:vindicator"));
        assert!(!is_raider_entity("minecraft:zombie"));
        assert!(is_drit_or_grrass("utilitarian:drit"));
        assert!(is_drit_or_grrass("utilitarian:grrass"));
        assert!(!is_drit_or_grrass("utilitarian:cursed_grrass"));
        assert_eq!(COMPONENT_EXTENDED, "utilitarian:extended");
        assert_eq!(COMPONENT_ACTIVE, "utilitarian:active");
        assert_eq!(COMPONENT_SLIMED, "utilitarian:slimed");
    }

    #[test]
    fn trader_llama_nitwit_blacklist_slime_and_trowel_rules() {
        assert!(is_trader_entity("minecraft:trader_llama"));
        assert!(is_nitwit_convert_item("minecraft:bookshelf"));
        assert!(!is_nitwit_convert_item("minecraft:book"));

        assert_eq!(DEFAULT_EQUIPMENT_DESPAWN_BLACKLIST.len(), 18);
        assert!(is_equipment_despawn_blacklisted("minecraft:leather_helmet"));
        assert!(is_equipment_despawn_blacklisted("minecraft:crossbow"));
        assert!(!is_equipment_despawn_blacklisted("minecraft:netherite_sword"));

        assert!(is_slime_nbt_size_capturable(Some(0))); // getSize() == 1
        assert!(!is_slime_nbt_size_capturable(Some(1))); // getSize() == 2
        assert!(!is_slime_nbt_size_capturable(None));

        assert_eq!(slime_bucket_update_needed(false, true), Some(true));
        assert_eq!(slime_bucket_update_needed(true, true), None);
        assert_eq!(slime_bucket_update_needed(true, false), Some(false));

        assert_eq!(trowel_target_pos([10, 100, -5], [0, 1, 0]), [10, 101, -5]);
        assert_eq!(trowel_target_pos([10, 100, -5], [-1, 0, 0]), [9, 100, -5]);
        assert_eq!(
            trowel_roll(10, [1, 100, 2], 42),
            trowel_roll(10, [1, 100, 2], 42)
        );
        assert_ne!(
            trowel_roll(10, [1, 100, 2], 42),
            trowel_roll(11, [1, 100, 2], 42)
        );
    }

    #[test]
    fn soliciting_carpet_overrides_banner() {
        let mut idx = WorldIndex::default();
        idx.no_soliciting_banners
            .insert(("minecraft:overworld".into(), [0, 100, 0]));
        idx.soliciting_carpets
            .insert(("minecraft:overworld".into(), [5, 100, 0]), false);
        // Normal soliciting carpet within range redirects rather than blocking.
        assert_eq!(
            idx.nearest_soliciting_carpet("minecraft:overworld", [8, 100, 0], 6),
            Some(([5, 100, 0], false))
        );
        // Trapped carpet is returned with trapped=true.
        idx.soliciting_carpets
            .insert(("minecraft:overworld".into(), [12, 100, 0]), true);
        assert_eq!(
            idx.nearest_soliciting_carpet("minecraft:overworld", [13, 100, 0], 6),
            Some(([12, 100, 0], true))
        );
    }

    #[test]
    fn the_index_is_saved_and_read_back() {
        let mut idx = WorldIndex::default();
        for (n, id) in [
            "sound_muffler",
            "no_soliciting_wall_banner",
            "red_soliciting_carpet",
            "blue_trapped_soliciting_carpet",
            "no_raider_block",
            "redstone_clock",
            "tps_meter",
        ]
        .into_iter()
        .enumerate()
        {
            let kind = tracked_kind(&format!("utilitarian:{id}")).expect(id);
            idx.insert("minecraft:overworld", [n as i32, -5, 7], kind);
        }
        assert_eq!(tracked_kind("utilitarian:snad"), None);
        assert_eq!(tracked_kind("minecraft:stone"), None);
        for _ in 0..7 {
            idx.redstone_clocks.values_mut().next().unwrap().cycle_rate(false, 5);
        }

        let saved = idx.to_tsv();
        let back = WorldIndex::from_tsv(&format!("{saved}\nnonsense\nclock\tminecraft:the_end\t1\n"));
        assert_eq!(back.to_tsv(), saved);
        assert_eq!(back.muffler_count(), 1);
        assert_eq!(back.soliciting_carpets.values().copied().collect::<Vec<_>>(), [false, true]);
        assert_eq!(back.redstone_clocks.values().next().unwrap().rate, 17);
    }
}
