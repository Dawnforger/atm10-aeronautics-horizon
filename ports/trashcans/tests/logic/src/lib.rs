#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn mod_id_and_block_ids_valid() {
        assert!(is_valid_id(MOD_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("TrashCans"));
        assert!(!is_valid_id("bad id"));
        for id in ALL_BLOCKS {
            assert!(is_valid_id(id), "invalid block id: {id}");
        }
    }

    #[test]
    fn kind_capabilities_matrix_matches_original() {
        assert!(TrashCanKind::Item.handles_items());
        assert!(!TrashCanKind::Item.handles_fluids());
        assert!(!TrashCanKind::Item.handles_energy());
        assert!(!TrashCanKind::Item.ticks_server());

        assert!(!TrashCanKind::Liquid.handles_items());
        assert!(TrashCanKind::Liquid.handles_fluids());
        assert!(!TrashCanKind::Liquid.handles_energy());
        assert!(TrashCanKind::Liquid.ticks_server());

        assert!(!TrashCanKind::Energy.handles_items());
        assert!(!TrashCanKind::Energy.handles_fluids());
        assert!(TrashCanKind::Energy.handles_energy());
        assert!(TrashCanKind::Energy.ticks_server());

        assert!(TrashCanKind::Ultimate.handles_items());
        assert!(TrashCanKind::Ultimate.handles_fluids());
        assert!(TrashCanKind::Ultimate.handles_energy());
        assert!(TrashCanKind::Ultimate.ticks_server());
    }

    #[test]
    fn kind_from_id_round_trips_full_and_short() {
        for kind in TrashCanKind::ALL {
            assert_eq!(TrashCanKind::from_id(kind.id()), Some(kind));
            assert_eq!(TrashCanKind::from_id(kind.short_id()), Some(kind));
        }
        assert_eq!(TrashCanKind::from_id("minecraft:stone"), None);
    }

    #[test]
    fn filter_defaults_to_blacklist_and_accepts_all() {
        let f = FilterList::new();
        assert!(!f.whitelist);
        assert_eq!(f.mode_label(), "Blacklist");
        assert!(f.matches("minecraft:cobblestone"));
        assert!(f.matches("minecraft:diamond"));
        assert!(!f.matches(""));
    }

    #[test]
    fn filter_blacklist_and_whitelist_semantics() {
        let mut f = FilterList::new();
        f.set_slot(0, Some("minecraft:diamond".into())).unwrap();
        f.set_slot(8, Some("minecraft:netherite_ingot".into())).unwrap();
        assert!(f.set_slot(9, Some("minecraft:stone".into())).is_err());

        // Blacklist mode rejects listed items, accepts others.
        assert!(!f.matches("minecraft:diamond"));
        assert!(!f.matches("minecraft:netherite_ingot"));
        assert!(f.matches("minecraft:dirt"));

        // Whitelist mode accepts listed items, rejects others.
        assert!(f.toggle_whitelist());
        assert_eq!(f.mode_label(), "Whitelist");
        assert!(f.matches("minecraft:diamond"));
        assert!(f.matches("minecraft:netherite_ingot"));
        assert!(!f.matches("minecraft:dirt"));

        // Clearing slot removes match.
        f.clear_slot(0).unwrap();
        assert!(!f.matches("minecraft:diamond"));
        assert!(f.matches("minecraft:netherite_ingot"));
    }

    #[test]
    fn filter_encode_decode_round_trip() {
        let mut f = FilterList::new();
        f.set_slot(1, Some("minecraft:water".into())).unwrap();
        f.set_slot(4, Some("minecraft:lava".into())).unwrap();
        f.set_slot(8, Some("trashcans:item_trash_can".into())).unwrap();
        f.whitelist = true;
        let encoded = f.encode();
        let decoded = FilterList::decode(&encoded, true);
        assert_eq!(decoded, f);
    }

    #[test]
    fn filter_rejects_invalid_identifiers() {
        let mut f = FilterList::new();
        assert!(f.set_slot(0, Some("BAD:ID".into())).is_err());
        assert!(f.set_slot(0, Some("".into())).is_err());
    }

    #[test]
    fn deleted_items_merge_head_and_cap_at_six() {
        let mut hist = Vec::new();
        push_deleted_item(&mut hist, DeletedEntry::new("minecraft:stone", 40, 64, ""));
        push_deleted_item(&mut hist, DeletedEntry::new("minecraft:stone", 20, 64, ""));
        assert_eq!(hist.len(), 1);
        assert_eq!(hist[0].count, 60);

        // Overflowing head merges up to max_stack (64) and pushes remainder as new head.
        push_deleted_item(&mut hist, DeletedEntry::new("minecraft:stone", 10, 64, ""));
        assert_eq!(hist.len(), 2);
        assert_eq!(hist[0].count, 6);
        assert_eq!(hist[1].count, 64);

        // Different components key does not merge.
        push_deleted_item(&mut hist, DeletedEntry::new("minecraft:stone", 1, 64, "renamed"));
        assert_eq!(hist.len(), 3);

        // Push 5 more distinct items -> capped at MAX_DELETED_ITEMS (6).
        for i in 0..5 {
            push_deleted_item(&mut hist, DeletedEntry::new(format!("minecraft:item_{i}"), 1, 64, ""));
        }
        assert_eq!(hist.len(), MAX_DELETED_ITEMS);
        assert_eq!(hist[0].item_id, "minecraft:item_4");
    }

    #[test]
    fn deleted_items_encode_decode_preserves_escapes() {
        let hist = vec![
            DeletedEntry::new("minecraft:diamond_sword", 1, 1, "a\tb\nc\\d"),
            DeletedEntry::new("minecraft:cobblestone", 64, 64, ""),
        ];
        let encoded = encode_deleted_items(&hist);
        let decoded = decode_deleted_items(&encoded);
        assert_eq!(decoded, hist);
    }

    #[test]
    fn energy_limit_defaults_clamping_and_step_validation() {
        let mut e = EnergyLimitState::default();
        assert_eq!(e.limit, DEFAULT_ENERGY_LIMIT);
        assert!(!e.limited);
        assert_eq!(e.max_insertion(), UNLIMITED_ENERGY_INSERTION);
        assert_eq!(e.receive_energy(500_000), 500_000);

        // Step validation rejects 0 and > 100_000.
        assert!(e.adjust_limit(0).is_err());
        assert!(e.adjust_limit(100_001).is_err());
        assert!(e.adjust_limit(-100_001).is_err());

        // Valid step adjustments clamp to [1, 10_000_000].
        assert_eq!(e.adjust_limit(50_000).unwrap(), 60_000);
        assert_eq!(e.adjust_limit(-100_000).unwrap(), MIN_ENERGY_LIMIT);
        e.set_limit(99_999_999);
        assert_eq!(e.limit, MAX_ENERGY_LIMIT);
        e.set_limit(-5);
        assert_eq!(e.limit, MIN_ENERGY_LIMIT);

        // When limited, receive_energy caps at limit.
        e.set_limit(250);
        assert!(e.toggle_limited());
        assert_eq!(e.receive_energy(1000), 250);
        assert_eq!(e.receive_energy(100), 100);
    }

    #[test]
    fn radioactive_fluids_respect_config() {
        let mut state = TrashCanState::new(TrashCanKind::Liquid);
        assert!(!state.can_accept_fluid("mekanism:spent_nuclear_waste"));
        assert!(!state.can_accept_fluid("mekanism:nuclear_waste"));
        assert!(state.can_accept_fluid("minecraft:water"));

        state.config.allow_voiding_nuclear_waste = true;
        assert!(state.can_accept_fluid("mekanism:spent_nuclear_waste"));
    }

    #[test]
    fn restore_deleted_respects_config_and_kind() {
        let mut item = TrashCanState::new(TrashCanKind::Item);
        assert_eq!(item.void_item("minecraft:dirt", 32, 64, ""), 32);
        let restored = item.restore_deleted(0).unwrap();
        assert_eq!(restored.item_id, "minecraft:dirt");
        assert_eq!(restored.count, 32);
        assert!(item.restore_deleted(0).is_err());

        item.void_item("minecraft:gravel", 4, 64, "");
        item.config.retrieve_deleted_items = false;
        assert!(item.restore_deleted(0).is_err());

        let mut energy = TrashCanState::new(TrashCanKind::Energy);
        assert!(energy.restore_deleted(0).is_err());
    }

    #[test]
    fn shape_boxes_are_valid_unit_bounds() {
        for [min_x, min_y, min_z, max_x, max_y, max_z] in SHAPE_BOXES {
            assert!(min_x >= 0.0 && max_x <= 1.0 && min_x < max_x);
            assert!(min_y >= 0.0 && max_y <= 1.0 && min_y < max_y);
            assert!(min_z >= 0.0 && max_z <= 1.0 && min_z < max_z);
        }
    }

    #[test]
    fn status_and_deleted_formatting() {
        let mut s = TrashCanState::new(TrashCanKind::Ultimate);
        s.void_item("minecraft:cobblestone", 8, 64, "");
        s.void_fluid("minecraft:water", 1000);
        s.energy.set_limit(500);
        s.energy.limited = true;
        s.void_energy(500);
        let status = s.format_status([1, 64, 2]);
        assert!(status.contains("Ultimate Trash Can"));
        assert!(status.contains("items=8"));
        assert!(status.contains("fluids=1000mB"));
        assert!(status.contains("energy=500FE"));
        assert!(status.contains("max 500 FE/t"));
        assert!(s.format_deleted_list().contains("8x minecraft:cobblestone"));
    }

    #[test]
    fn constants_and_filter_clear_all() {
        assert_eq!(BLOCK_HARDNESS, 1.5);
        assert_eq!(BLOCK_EXPLOSION_RESISTANCE, 6.0);
        assert_eq!(NBT_ITEM_FILTER, "itemFilter");
        assert_eq!(NBT_ITEM_WHITELIST, "itemFilterWhitelist");
        assert_eq!(NBT_DELETED_ITEMS, "deletedItems");
        assert_eq!(NBT_FLUID_FILTER, "liquidFilter");
        assert_eq!(NBT_FLUID_WHITELIST, "liquidFilterWhitelist");
        assert_eq!(NBT_ENERGY_LIMIT, "energyLimit");
        assert_eq!(NBT_USE_ENERGY_LIMIT, "useEnergyLimit");
        assert_eq!(NBT_ITEMS_VOIDED, "itemsVoided");
        assert_eq!(NBT_FLUIDS_VOIDED_MB, "fluidsVoidedMb");
        assert_eq!(NBT_ENERGY_VOIDED_FE, "energyVoidedFe");

        let mut f = FilterList::new();
        f.set_slot(2, Some("minecraft:stone".into())).unwrap();
        assert_eq!(f.get_slot(2), Some("minecraft:stone"));
        f.clear_all();
        assert_eq!(f.get_slot(2), None);
    }

    #[test]
    fn energy_step_at_exact_boundaries() {
        let mut e = EnergyLimitState::default();
        assert_eq!(e.adjust_limit(1).unwrap(), 10_001);
        assert_eq!(e.adjust_limit(-1).unwrap(), 10_000);
        assert_eq!(e.adjust_limit(MAX_ENERGY_STEP_DELTA as i32).unwrap(), 110_000);
        assert_eq!(e.adjust_limit(-(MAX_ENERGY_STEP_DELTA as i32)).unwrap(), 10_000);
        assert!(e.adjust_limit(0).is_err());
        assert!(e.adjust_limit(MAX_ENERGY_STEP_DELTA as i32 + 1).is_err());
        assert!(e.adjust_limit(-(MAX_ENERGY_STEP_DELTA as i32) - 1).is_err());

        // Adjusting near MAX_ENERGY_LIMIT clamps without overflowing.
        e.set_limit(i64::from(MAX_ENERGY_LIMIT) - 10);
        assert_eq!(e.adjust_limit(100).unwrap(), MAX_ENERGY_LIMIT);
    }

    #[test]
    fn filter_decode_handles_empty_partial_and_invalid_lines() {
        assert_eq!(FilterList::decode("", false), FilterList::new());

        let decoded = FilterList::decode("minecraft:stone\nBAD:ID\n  minecraft:dirt  \n\n", true);
        assert!(decoded.whitelist);
        assert_eq!(decoded.get_slot(0), Some("minecraft:stone"));
        assert_eq!(decoded.get_slot(1), None);
        assert_eq!(decoded.get_slot(2), Some("minecraft:dirt"));
        assert_eq!(decoded.filled_entries().len(), 2);

        // Extra lines beyond FILTER_SLOTS are ignored.
        let many = (0..12)
            .map(|i| format!("minecraft:item_{i}"))
            .collect::<Vec<_>>()
            .join("\n");
        let capped = FilterList::decode(&many, false);
        assert_eq!(capped.filled_entries().len(), FILTER_SLOTS);
        assert_eq!(capped.get_slot(8), Some("minecraft:item_8"));
    }

    #[test]
    fn deleted_items_decode_skips_malformed_and_caps_at_six() {
        let raw = [
            "badline",
            "BAD:ID\t1\t64\t",
            "minecraft:stone\t0\t64\t",
            "minecraft:dirt\tnotanum\t64\t",
            "minecraft:cobblestone\t16\t64\t",
            "minecraft:oak_log\t4\t64\t",
            "minecraft:sand\t8\t64\t",
            "minecraft:gravel\t12\t64\t",
            "minecraft:glass\t6\t64\t",
            "minecraft:clay\t3\t64\t",
            "minecraft:flint\t1\t64\t",
        ]
        .join("\n");
        let decoded = decode_deleted_items(&raw);
        assert_eq!(decoded.len(), MAX_DELETED_ITEMS);
        assert_eq!(decoded[0].item_id, "minecraft:cobblestone");
        assert_eq!(decoded[5].item_id, "minecraft:clay");
    }

    #[test]
    fn void_zero_and_rejected_do_not_increment_counters() {
        let mut s = TrashCanState::new(TrashCanKind::Ultimate);
        s.item_filter.set_slot(0, Some("minecraft:diamond".into())).unwrap();
        s.fluid_filter.set_slot(0, Some("minecraft:lava".into())).unwrap();

        assert_eq!(s.void_item("minecraft:diamond", 5, 64, ""), 0);
        assert_eq!(s.void_item("minecraft:dirt", 0, 64, ""), 0);
        assert_eq!(s.items_voided, 0);
        assert!(s.deleted_items.is_empty());

        assert_eq!(s.void_fluid("minecraft:lava", 1000), 0);
        assert_eq!(s.void_fluid("minecraft:water", 0), 0);
        assert_eq!(s.fluids_voided_mb, 0);

        assert_eq!(s.void_energy(0), 0);
        assert_eq!(s.energy_voided_fe, 0);
    }

    #[test]
    fn all_four_radioactive_fluids_blocked_by_default() {
        let mut s = TrashCanState::new(TrashCanKind::Ultimate);
        for id in RADIOACTIVE_FLUID_IDS {
            assert!(is_radioactive_fluid(id), "{id} should be radioactive");
            assert!(!s.can_accept_fluid(id), "{id} should be blocked by default");
            assert_eq!(s.void_fluid(id, 1000), 0);
        }
        assert_eq!(s.fluids_voided_mb, 0);
        s.config.allow_voiding_nuclear_waste = true;
        for id in RADIOACTIVE_FLUID_IDS {
            assert!(s.can_accept_fluid(id));
        }
    }
}
