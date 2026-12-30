#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn config_defaults_match_upstream_smconfig() {
        let cfg = Config::default();
        assert_eq!(cfg.basic_magnet_range, 5);
        assert_eq!(cfg.advanced_magnet_range, 8);
        assert_eq!(cfg.advanced_magnet_min_range, 3);
        assert_eq!(cfg.advanced_magnet_max_range, 11);
        assert_eq!(cfg.basic_coil_range, 2);
        assert_eq!(cfg.basic_coil_min_range, 1);
        assert_eq!(cfg.basic_coil_max_range, 3);
        assert!(!cfg.basic_coil_filter);
        assert_eq!(cfg.advanced_coil_range, 3);
        assert_eq!(cfg.advanced_coil_min_range, 1);
        assert_eq!(cfg.advanced_coil_max_range, 5);
        assert!(cfg.advanced_coil_filter);
        assert!(cfg.play_toggle_sound);
        assert!(cfg.show_toggle_message);
        assert!(cfg.show_demagnetization_area);
    }

    #[test]
    fn ids_and_kinds_valid() {
        for id in [
            MOD_ID,
            BASIC_MAGNET_ID,
            ADVANCED_MAGNET_ID,
            BASIC_COIL_ID,
            ADVANCED_COIL_ID,
            BASIC_COIL_BE_ID,
            ADVANCED_COIL_BE_ID,
        ] {
            assert!(is_valid_id(id), "invalid id: {id}");
        }
        assert!(!is_valid_id(""));
        assert_eq!(MagnetKind::from_item_id(BASIC_MAGNET_ID), Some(MagnetKind::Basic));
        assert_eq!(MagnetKind::from_item_id(ADVANCED_MAGNET_ID), Some(MagnetKind::Advanced));
        assert_eq!(MagnetKind::from_item_id("minecraft:stick"), None);
        assert!(!MagnetKind::Basic.can_configure());
        assert!(MagnetKind::Advanced.can_configure());
        assert_eq!(CoilTier::from_block_id(BASIC_COIL_ID), Some(CoilTier::Basic));
        assert_eq!(CoilTier::from_block_id(ADVANCED_COIL_ID), Some(CoilTier::Advanced));
    }

    #[test]
    fn magnet_range_clamping_respects_bounds() {
        let cfg = Config::default();
        let mut s = MagnetSettings::with_config(&cfg);
        assert_eq!(s.item_range, 8);
        assert_eq!(s.xp_range, 8);
        assert!(!s.is_whitelist);
        assert!(!s.is_filter_durability);

        assert_eq!(s.set_item_range(100, &cfg), 11);
        assert_eq!(s.set_item_range(0, &cfg), 3);
        assert_eq!(s.set_xp_range(-5, &cfg), 3);
        assert_eq!(s.set_xp_range(20, &cfg), 11);
        assert_eq!(s.effective_item_range(MagnetKind::Basic, &cfg), 5);
        assert_eq!(s.effective_xp_range(MagnetKind::Basic, &cfg), 5);
    }

    #[test]
    fn filter_blacklist_and_whitelist_semantics() {
        let mut s = MagnetSettings::default();
        let diamond = FilterEntry::simple("minecraft:diamond");
        let dirt = FilterEntry::simple("minecraft:dirt");

        // Empty blacklist allows everything.
        assert!(s.can_pickup_stack(&diamond));
        assert!(s.can_pickup_stack(&dirt));

        // Add dirt to blacklist -> blocks dirt, allows diamond.
        assert_eq!(s.add_filter_entry(dirt.clone()), Some(0));
        assert!(!s.can_pickup_stack(&dirt));
        assert!(s.can_pickup_stack(&diamond));

        // Duplicate entry reuses existing slot.
        assert_eq!(s.add_filter_entry(dirt.clone()), Some(0));
        assert_eq!(s.active_filter_count(), 1);

        // Switch to whitelist -> allows ONLY dirt.
        s.is_whitelist = true;
        assert!(s.can_pickup_stack(&dirt));
        assert!(!s.can_pickup_stack(&diamond));
    }

    #[test]
    fn filter_durability_matching() {
        let mut s = MagnetSettings::default();
        s.is_whitelist = true;
        let pick_fresh = FilterEntry::with_components("minecraft:iron_pickaxe", "dmg:0");
        let pick_worn = FilterEntry::with_components("minecraft:iron_pickaxe", "dmg:42");
        s.set_filter_slot(0, Some(pick_fresh.clone()));

        // filter_durability = false (default on Advanced Magnet): matches regardless of damage.
        assert!(s.can_pickup_stack(&pick_fresh));
        assert!(s.can_pickup_stack(&pick_worn));

        // filter_durability = true: requires matching component fingerprint.
        s.is_filter_durability = true;
        assert!(s.can_pickup_stack(&pick_fresh));
        assert!(!s.can_pickup_stack(&pick_worn));
    }

    #[test]
    fn coil_defaults_area_and_filter_match_upstream() {
        let cfg = Config::default();
        let basic = CoilSettings::new(CoilTier::Basic, &cfg);
        assert_eq!((basic.range_x, basic.range_y, basic.range_z), (2, 2, 2));
        // Upstream DemagnetizationCoilBlockEntity defaults filterDurability = true!
        assert!(basic.filter_durability);
        assert!(!basic.filter_whitelist);

        // Basic coil area at (0, 64, 0) with range 2 => inflate(1, 1, 1) => [-1..2, 63..66, -1..2]
        let a = basic.area([0, 64, 0]);
        assert_eq!(a.min, [-1.0, 63.0, -1.0]);
        assert_eq!(a.max, [2.0, 66.0, 2.0]);
        assert!(a.contains([0.5, 64.5, 0.5]));
        assert!(a.contains([-1.0, 63.0, -1.0]));
        assert!(!a.contains([2.5, 64.5, 0.5]));

        // Basic coil ignores filter (basicCoilFilter = false)
        assert!(basic.should_effect_item(Some(&FilterEntry::simple("minecraft:diamond")), &cfg));
        assert!(basic.should_effect_item(None, &cfg));

        let mut adv = CoilSettings::new(CoilTier::Advanced, &cfg);
        assert_eq!((adv.range_x, adv.range_y, adv.range_z), (3, 3, 3));
        assert_eq!(adv.set_range_x(99, &cfg), 5);
        assert_eq!(adv.set_range_y(0, &cfg), 1);
        adv.filter_whitelist = true;
        adv.set_filter_slot(0, Some(FilterEntry::simple("minecraft:gold_ingot")));
        assert!(adv.should_effect_item(Some(&FilterEntry::simple("minecraft:gold_ingot")), &cfg));
        assert!(!adv.should_effect_item(Some(&FilterEntry::simple("minecraft:iron_ingot")), &cfg));
        assert!(!adv.should_effect_item(None, &cfg));
    }

    #[test]
    fn should_pull_item_and_xp_rules() {
        let diamond = FilterEntry::simple("minecraft:diamond");
        let base = PullQuery {
            is_spectator: false,
            magnet_active: true,
            collect_items: true,
            item_empty: false,
            has_prevent_remote_movement: false,
            thrown_by_player: false,
            has_pickup_delay: false,
            candidate: &diamond,
            filter: None,
        };
        assert!(should_pull_item(&base));
        assert!(!should_pull_item(&PullQuery { is_spectator: true, ..base.clone() }));
        assert!(!should_pull_item(&PullQuery { magnet_active: false, ..base.clone() }));
        assert!(!should_pull_item(&PullQuery { collect_items: false, ..base.clone() }));
        assert!(!should_pull_item(&PullQuery { item_empty: true, ..base.clone() }));
        assert!(!should_pull_item(&PullQuery { has_prevent_remote_movement: true, ..base.clone() }));
        assert!(!should_pull_item(&PullQuery { thrown_by_player: true, has_pickup_delay: true, ..base.clone() }));
        // Self-thrown item with delay expired CAN be pulled again.
        assert!(should_pull_item(&PullQuery { thrown_by_player: true, has_pickup_delay: false, ..base.clone() }));
        // Other player's thrown item with delay IS pulled by magnet (matches upstream).
        assert!(should_pull_item(&PullQuery { thrown_by_player: false, has_pickup_delay: true, ..base }));

        assert!(should_collect_xp(false, true, true, 5));
        assert!(!should_collect_xp(true, true, true, 5));
        assert!(!should_collect_xp(false, false, true, 5));
        assert!(!should_collect_xp(false, true, false, 5));
        assert!(!should_collect_xp(false, true, true, 0));
    }

    #[test]
    fn magnet_cube_bounds_and_toggle_feedback() {
        let box5 = Aabb::magnet_cube([10.0, 64.0, -5.0], 5);
        assert_eq!(box5.min, [5.0, 59.0, -10.0]);
        assert_eq!(box5.max, [15.0, 69.0, 0.0]);
        assert!((toggle_pitch(true) - 0.9).abs() < f32::EPSILON);
        assert!((toggle_pitch(false) - 0.01).abs() < f32::EPSILON);
        assert_eq!(toggle_message(true), "Magnet: ON");
        assert_eq!(toggle_message(false), "Magnet: OFF");
    }

    #[test]
    fn coil_facing_and_shape_boxes_valid() {
        assert_eq!(opposite_face("up"), "down");
        assert_eq!(opposite_face("down"), "up");
        assert_eq!(opposite_face("north"), "south");
        assert_eq!(opposite_face("east"), "west");

        for facing in ["down", "up", "north", "south", "west", "east"] {
            let boxes = coil_shape_boxes_normalized(facing);
            assert_eq!(boxes.len(), 12);
            for b in boxes {
                assert!(b[0] >= 0.0 && b[0] <= b[3] && b[3] <= 1.0);
                assert!(b[1] >= 0.0 && b[1] <= b[4] && b[4] <= 1.0);
                assert!(b[2] >= 0.0 && b[2] <= b[5] && b[5] <= 1.0);
            }
        }
    }

    #[test]
    fn filter_entry_encode_decode_round_trip() {
        let a = FilterEntry::simple("minecraft:diamond");
        assert_eq!(FilterEntry::decode(&a.encode()), Some(a));
        let b = FilterEntry::with_components("minecraft:iron_sword", "dmg:17");
        assert_eq!(FilterEntry::decode(&b.encode()), Some(b));
        assert_eq!(FilterEntry::decode(""), None);
        assert_eq!(FilterEntry::decode("|bad"), None);
    }

    #[test]
    fn command_parser_handles_all_subcommands() {
        assert_eq!(parse_command(&[]), Ok(MagnetCommand::Status));
        assert_eq!(parse_command(&["toggle"]), Ok(MagnetCommand::Toggle));
        assert_eq!(parse_command(&["range", "7"]), Ok(MagnetCommand::SetBothRange(7)));
        assert_eq!(parse_command(&["range", "items", "9"]), Ok(MagnetCommand::SetItemRange(9)));
        assert_eq!(parse_command(&["range", "xp", "4"]), Ok(MagnetCommand::SetXpRange(4)));
        assert_eq!(parse_command(&["items", "off"]), Ok(MagnetCommand::SetCollectItems(ToggleArg::Off)));
        assert_eq!(parse_command(&["xp", "on"]), Ok(MagnetCommand::SetCollectXp(ToggleArg::On)));
        assert_eq!(parse_command(&["mode", "whitelist"]), Ok(MagnetCommand::SetWhitelist(ToggleArg::On)));
        assert_eq!(parse_command(&["mode", "blacklist"]), Ok(MagnetCommand::SetWhitelist(ToggleArg::Off)));
        assert_eq!(parse_command(&["durability", "toggle"]), Ok(MagnetCommand::SetDurability(ToggleArg::Toggle)));
        assert_eq!(parse_command(&["filter", "list"]), Ok(MagnetCommand::FilterList));
        assert_eq!(
            parse_command(&["filter", "set", "8", "minecraft:stick"]),
            Ok(MagnetCommand::FilterAdd { item_id: Some("minecraft:stick".into()), slot: Some(8) })
        );
        assert!(parse_command(&["filter", "set", "9", "minecraft:stick"]).is_err());
        assert_eq!(
            parse_command(&["coil", "range", "2", "3", "4"]),
            Ok(MagnetCommand::CoilRange { x: 2, y: 3, z: 4 })
        );
        assert!(parse_command(&["bogus"]).is_err());
    }

    #[test]
    fn coil_registry_dimension_isolation_and_nearest() {
        let cfg = Config::default();
        let mut reg = CoilRegistry::new();
        reg.insert("minecraft:overworld", [0, 64, 0], CoilSettings::new(CoilTier::Basic, &cfg));
        reg.insert("minecraft:the_nether", [0, 64, 0], CoilSettings::new(CoilTier::Basic, &cfg));
        assert_eq!(reg.len(), 2);
        assert!(reg.is_demagnetized("minecraft:overworld", [0.5, 64.5, 0.5], None, &cfg));
        assert!(!reg.is_demagnetized("minecraft:the_end", [0.5, 64.5, 0.5], None, &cfg));
        assert_eq!(reg.nearest("minecraft:overworld", [3.0, 64.0, 0.0], 16.0 * 16.0), Some([0, 64, 0]));
        assert!(reg.remove("minecraft:overworld", [0, 64, 0]).is_some());
        assert_eq!(reg.len(), 1);
    }

    #[test]
    fn coil_registry_honors_advanced_filter_and_durability() {
        let cfg = Config::default();
        let mut reg = CoilRegistry::new();
        let mut adv = CoilSettings::new(CoilTier::Advanced, &cfg);
        adv.filter_whitelist = true;
        // default filter_durability = true on Demagnetization Coil
        adv.set_filter_slot(
            0,
            Some(FilterEntry::with_components("minecraft:iron_pickaxe", "dmg:0")),
        );
        reg.insert("minecraft:overworld", [0, 100, 0], adv);

        let fresh = FilterEntry::with_components("minecraft:iron_pickaxe", "dmg:0");
        let worn = FilterEntry::with_components("minecraft:iron_pickaxe", "dmg:12");
        let gold = FilterEntry::simple("minecraft:gold_ingot");

        assert!(reg.is_demagnetized("minecraft:overworld", [0.5, 100.5, 0.5], Some(&fresh), &cfg));
        assert!(!reg.is_demagnetized("minecraft:overworld", [0.5, 100.5, 0.5], Some(&worn), &cfg));
        assert!(!reg.is_demagnetized("minecraft:overworld", [0.5, 100.5, 0.5], Some(&gold), &cfg));
        // Outside range 3 => inflate(2,2,2) => [-2..3]
        assert!(!reg.is_demagnetized("minecraft:overworld", [3.5, 100.5, 0.5], Some(&fresh), &cfg));
    }

    #[test]
    fn tooltips_and_coil_filter_commands_formatted_cleanly() {
        let cfg = Config::default();
        assert!(format_magnet_tooltip(MagnetKind::Basic, &cfg).contains("5 blocks"));
        assert!(format_magnet_tooltip(MagnetKind::Advanced, &cfg).contains("11 blocks"));
        assert!(format_magnet_tooltip(MagnetKind::Advanced, &cfg).contains("filtered"));
        assert!(format_coil_tooltip(CoilTier::Basic, &cfg).contains("3 blocks"));
        assert!(!format_coil_tooltip(CoilTier::Basic, &cfg).contains("filtered"));
        assert!(format_coil_tooltip(CoilTier::Advanced, &cfg).contains("5 blocks"));
        assert!(format_coil_tooltip(CoilTier::Advanced, &cfg).contains("filtered"));

        let mut slots: [Option<FilterEntry>; FILTER_SLOTS] = std::array::from_fn(|_| None);
        assert_eq!(format_filter_list("Coil filter", &slots, false), "Coil filter (blacklist): empty");
        slots[0] = Some(FilterEntry::simple("minecraft:diamond"));
        slots[8] = Some(FilterEntry::with_components("minecraft:iron_sword", "dmg:5"));
        let out = format_filter_list("Coil filter", &slots, true);
        assert!(out.contains("whitelist"));
        assert!(out.contains("0:minecraft:diamond"));
        assert!(out.contains("8:minecraft:iron_sword|dmg:5"));

        assert_eq!(parse_command(&["coil", "filter"]), Ok(MagnetCommand::CoilFilterList));
        assert_eq!(parse_command(&["coil", "filter", "list"]), Ok(MagnetCommand::CoilFilterList));
        assert_eq!(parse_command(&["coil", "mode", "toggle"]), Ok(MagnetCommand::CoilMode(ToggleArg::Toggle)));
        assert_eq!(parse_command(&["coil", "durability", "off"]), Ok(MagnetCommand::CoilDurability(ToggleArg::Off)));
        assert_eq!(parse_command(&["coil", "show_range", "on"]), Ok(MagnetCommand::CoilShowRange(ToggleArg::On)));
        assert_eq!(parse_command(&["coil", "filter", "clear", "0"]), Ok(MagnetCommand::CoilFilterClear { slot: Some(0) }));
        assert!(parse_command(&["coil", "filter", "set", "9", "minecraft:diamond"]).is_err());
        assert!(parse_command(&["coil", "filter", "clear", "9"]).is_err());
    }

    #[test]
    fn normalize_dimension_canonicalizes_short_and_empty_ids() {
        assert_eq!(normalize_dimension(""), "minecraft:overworld");
        assert_eq!(normalize_dimension("overworld"), "minecraft:overworld");
        assert_eq!(normalize_dimension("minecraft:overworld"), "minecraft:overworld");
        assert_eq!(normalize_dimension("the_nether"), "minecraft:the_nether");
        assert_eq!(normalize_dimension("nether"), "minecraft:the_nether");
        assert_eq!(normalize_dimension("the_end"), "minecraft:the_end");
        assert_eq!(normalize_dimension("end"), "minecraft:the_end");
        assert_eq!(normalize_dimension("custom:arena"), "custom:arena");
    }
}
