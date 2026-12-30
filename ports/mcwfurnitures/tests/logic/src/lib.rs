#[cfg(test)]
#[allow(dead_code)] // Shared with the mod crate, which uses the remaining helpers.
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;
    use std::collections::HashSet;

    #[test]
    fn catalog_counts_match_upstream_jar_exactly() {
        let blocks = all_blocks();
        assert_eq!(blocks.len(), 652);
        let ids: HashSet<&str> = blocks.iter().map(|b| b.id.as_str()).collect();
        assert_eq!(ids.len(), 652, "every block ID must be unique");

        let (total_blocks, total_items, storage, sittable, sinks) = catalog_summary();
        assert_eq!(total_blocks, 652);
        assert_eq!(total_items, 654);
        assert_eq!(storage, 360);
        assert_eq!(sittable, 112);
        assert_eq!(sinks, 20);
        assert_eq!(CRAFTING_ITEMS.len(), 2);
    }

    #[test]
    fn every_block_id_is_valid_and_uses_real_sound_block() {
        for b in all_blocks() {
            assert!(is_valid_id(&b.id), "invalid id: {}", b.id);
            assert!(is_valid_id(&b.template), "invalid template: {}", b.template);
            assert!(
                b.sounds == "minecraft:oak_planks" || b.sounds == "minecraft:white_wool",
                "sound must be a real block ID: {}",
                b.sounds
            );
            assert_eq!(kind_for_block_id(&b.id), Some(b.kind), "lookup failed for {}", b.id);
        }
        assert!(kind_for_block_id("mcwfurnitures:does_not_exist").is_none());
        assert!(kind_for_block_id("mcwfurnitures:pink_couch").unwrap().is_wool);
        assert!(kind_for_block_id("mcwfurnitures:stripped_oak_wardrobe").unwrap().storage == Some(StorageSound::Cabinet));
        assert!(kind_for_block_id("mcwfurnitures:oak_drawer").unwrap().storage == Some(StorageSound::Drawer));
    }

    #[test]
    fn storage_sounds_match_storage_tile_entity_classifier() {
        let cabinet_kinds = [
            "wardrobe",
            "modern_wardrobe",
            "double_wardrobe",
            "bookshelf",
            "bookshelf_cupboard",
            "cupboard_counter",
            "kitchen_cabinet",
            "double_kitchen_cabinet",
            "glass_kitchen_cabinet",
        ];
        let drawer_kinds = [
            "drawer",
            "double_drawer",
            "bookshelf_drawer",
            "lower_bookshelf_drawer",
            "large_drawer",
            "lower_triple_drawer",
            "triple_drawer",
            "drawer_counter",
            "double_drawer_counter",
        ];
        for k in cabinet_kinds {
            let kind = kind_for_block_id(&format!("mcwfurnitures:oak_{k}")).unwrap();
            assert_eq!(kind.storage, Some(StorageSound::Cabinet), "{k}");
            assert_eq!(kind.storage.unwrap().open_sound(), SOUND_CABINET_OPEN);
            assert_eq!(kind.storage.unwrap().close_sound(), SOUND_CABINET_CLOSE);
        }
        for k in drawer_kinds {
            let kind = kind_for_block_id(&format!("mcwfurnitures:oak_{k}")).unwrap();
            assert_eq!(kind.storage, Some(StorageSound::Drawer), "{k}");
            assert_eq!(kind.storage.unwrap().open_sound(), SOUND_DRAWER_OPEN);
            assert_eq!(kind.storage.unwrap().close_sound(), SOUND_DRAWER_CLOSE);
        }
    }

    #[test]
    fn seat_heights_match_upstream_classes() {
        assert_eq!(kind_for_block_id("mcwfurnitures:oak_stool_chair").unwrap().seat_height, Some(0.3));
        assert_eq!(kind_for_block_id("mcwfurnitures:oak_chair").unwrap().seat_height, Some(0.4));
        assert_eq!(kind_for_block_id("mcwfurnitures:oak_modern_chair").unwrap().seat_height, Some(0.4));
        assert_eq!(kind_for_block_id("mcwfurnitures:oak_striped_chair").unwrap().seat_height, Some(0.4));
        assert_eq!(kind_for_block_id("mcwfurnitures:white_chaise").unwrap().seat_height, Some(0.3));
        assert_eq!(kind_for_block_id("mcwfurnitures:white_couch").unwrap().seat_height, Some(0.7));
        assert_eq!(seat_entity_y(64, 0.4), 64.4);
    }

    #[test]
    fn placement_facing_rules_match_java_classes() {
        assert_eq!(Dir::from_yaw(0.0), Dir::South);
        assert_eq!(Dir::from_yaw(90.0), Dir::West);
        assert_eq!(Dir::from_yaw(180.0), Dir::North);
        assert_eq!(Dir::from_yaw(-90.0), Dir::East);
        assert_eq!(placement_facing(FacingRule::None, Dir::North), None);
        assert_eq!(placement_facing(FacingRule::Same, Dir::North), Some(Dir::North));
        assert_eq!(placement_facing(FacingRule::Opposite, Dir::North), Some(Dir::South));
        assert_eq!(placement_facing(FacingRule::Clockwise, Dir::North), Some(Dir::East));
        assert_eq!(placement_facing(FacingRule::DeskAxis, Dir::North), Some(Dir::East));
        assert_eq!(placement_facing(FacingRule::DeskAxis, Dir::South), Some(Dir::East));
        assert_eq!(placement_facing(FacingRule::DeskAxis, Dir::East), Some(Dir::North));
        assert_eq!(placement_facing(FacingRule::DeskAxis, Dir::West), Some(Dir::North));
    }

    #[test]
    fn tall_wide_desk_coffee_table_and_couch_connections() {
        assert_eq!(tall_connection(false, false), "base");
        assert_eq!(tall_connection(true, false), "bottom");
        assert_eq!(tall_connection(true, true), "middle");
        assert_eq!(tall_connection(false, true), "top");

        assert_eq!(wide_connection(Dir::North, false, false, false, false), "single");
        assert_eq!(wide_connection(Dir::North, true, false, true, false), "middle");
        assert_eq!(wide_connection(Dir::North, false, false, true, false), "right");
        assert_eq!(wide_connection(Dir::North, true, false, false, false), "left");
        assert_eq!(wide_connection(Dir::South, false, false, true, false), "left");
        assert_eq!(wide_connection(Dir::East, false, true, false, true), "middle");
        assert_eq!(wide_connection(Dir::West, false, true, false, false), "right");

        assert_eq!(desk_connection(Dir::North, true, false, true, false), "middle");
        assert_eq!(desk_connection(Dir::East, false, true, false, false), "left");
        assert_eq!(desk_connection(Dir::East, false, false, false, true), "right");

        assert_eq!(coffee_table_connection(false, false, false, false), "with_leg");
        assert_eq!(coffee_table_connection(true, false, false, false), "with_leg");
        assert_eq!(coffee_table_connection(true, true, false, false), "with_leg");
        assert_eq!(coffee_table_connection(true, false, true, false), "center");
        assert_eq!(coffee_table_connection(false, true, false, true), "center");
        assert_eq!(coffee_table_connection(true, true, true, true), "center");

        assert_eq!(couch_shape(Dir::North, false, false, false, false), "single");
        assert_eq!(couch_shape(Dir::North, true, false, true, false), "middle");
        assert_eq!(couch_shape(Dir::North, false, false, true, false), "left");
        assert_eq!(couch_shape(Dir::North, true, false, false, false), "right");
        assert_eq!(couch_shape(Dir::North, true, true, false, false), "left_corner");
        assert_eq!(couch_shape(Dir::North, false, true, true, false), "right_corner");
    }

    #[test]
    fn hinge_side_matches_tall_furniture_hinge() {
        assert_eq!(hinge_side(Dir::West, 0.5, 0.2), "right");
        assert_eq!(hinge_side(Dir::West, 0.5, 0.8), "left");
        assert_eq!(hinge_side(Dir::East, 0.5, 0.8), "right");
        assert_eq!(hinge_side(Dir::North, 0.8, 0.5), "right");
        assert_eq!(hinge_side(Dir::South, 0.2, 0.5), "right");
    }

    #[test]
    fn sink_interaction_matches_sink_counter() {
        let fill = sink_interaction(false, Some("minecraft:water_bucket"), false);
        assert!(fill.new_water);
        assert!(fill.consume_held);
        assert_eq!(fill.give_item, Some("minecraft:bucket"));
        assert_eq!(fill.sound, "minecraft:item.bucket.empty");

        let empty = sink_interaction(true, Some("minecraft:bucket"), false);
        assert!(!empty.new_water);
        assert!(empty.consume_held);
        assert_eq!(empty.give_item, Some("minecraft:water_bucket"));
        assert_eq!(empty.sound, "minecraft:item.bucket.fill");

        let bottle = sink_interaction(true, Some("minecraft:glass_bottle"), false);
        assert!(!bottle.new_water);
        assert!(bottle.consume_held);
        assert!(bottle.give_water_potion);
        assert_eq!(bottle.sound, "minecraft:item.bottle.fill");

        let creative_fill = sink_interaction(false, Some("minecraft:water_bucket"), true);
        assert!(creative_fill.new_water);
        assert!(!creative_fill.consume_held);
        assert_eq!(creative_fill.give_item, None);

        let toggle_on = sink_interaction(false, None, false);
        assert!(toggle_on.new_water);
        assert!(!toggle_on.consume_held);
        assert!(toggle_on.emit_particles);
        let toggle_off = sink_interaction(true, None, false);
        assert!(!toggle_off.new_water);
        assert!(!toggle_off.emit_particles);
        assert!(!fill.emit_particles);
        assert!(!empty.emit_particles);
        assert!(!bottle.emit_particles);
        assert!(!creative_fill.emit_particles);
    }

    #[test]
    fn sink_spout_pos_matches_cardinal_offsets() {
        assert_eq!(sink_spout_pos([10, 100, 20], Dir::North), [10.5, 101.0, 20.4]);
        assert_eq!(sink_spout_pos([10, 100, 20], Dir::South), [10.5, 101.0, 20.6]);
        assert_eq!(sink_spout_pos([10, 100, 20], Dir::East), [10.6, 101.0, 20.5]);
        assert_eq!(sink_spout_pos([10, 100, 20], Dir::West), [10.4, 101.0, 20.5]);
    }

    #[test]
    fn blocks_partition_into_disjoint_behavior_buckets() {
        let blocks = all_blocks();
        let mut cabinets = 0;
        let mut drawers = 0;
        let mut sinks = 0;
        let mut seats = 0;
        let mut connect = 0;
        for b in &blocks {
            let k = b.kind;
            match (k.storage, k.is_sink, k.seat_height) {
                (Some(StorageSound::Cabinet), false, None) => cabinets += 1,
                (Some(StorageSound::Drawer), false, None) => drawers += 1,
                (None, true, None) => sinks += 1,
                (None, false, Some(_)) => seats += 1,
                (None, false, None) => connect += 1,
                other => panic!("unexpected overlapping behavior for {}: {other:?}", b.id),
            }
        }
        assert_eq!(cabinets, 180);
        assert_eq!(drawers, 180);
        assert_eq!(sinks, 20);
        assert_eq!(seats, 112);
        assert_eq!(connect, 160);
        assert_eq!(cabinets + drawers + sinks + seats + connect, 652);
    }

    #[test]
    fn all_woods_stripped_and_colors_present() {
        let ids: HashSet<String> = all_blocks().into_iter().map(|b| b.id).collect();
        for wood in WOODS {
            for prefix in [wood.to_string(), format!("stripped_{wood}")] {
                for kind in WOOD_KINDS {
                    let expected = format!("mcwfurnitures:{prefix}_{}", kind.suffix);
                    assert!(ids.contains(&expected), "missing {expected}");
                }
            }
        }
        for color in COLORS {
            assert!(ids.contains(&format!("mcwfurnitures:{color}_couch")));
            assert!(ids.contains(&format!("mcwfurnitures:{color}_chaise")));
        }
    }

    #[test]
    fn dir_yaw_wraps_and_handles_boundaries() {
        assert_eq!(Dir::from_yaw(360.0), Dir::South);
        assert_eq!(Dir::from_yaw(-360.0), Dir::South);
        assert_eq!(Dir::from_yaw(-180.0), Dir::North);
        assert_eq!(Dir::from_yaw(450.0), Dir::West);
        assert_eq!(Dir::from_yaw(44.9), Dir::South);
        assert_eq!(Dir::from_yaw(45.0), Dir::West);
        assert_eq!(Dir::from_yaw(135.0), Dir::North);
        assert_eq!(Dir::from_yaw(225.0), Dir::East);
        assert_eq!(Dir::from_yaw(315.0), Dir::South);
    }

    #[test]
    fn couch_shapes_all_four_facings_and_corners() {
        assert_eq!(couch_shape(Dir::East, false, true, false, false), "right");
        assert_eq!(couch_shape(Dir::East, false, false, false, true), "left");
        assert_eq!(couch_shape(Dir::East, false, true, true, false), "left_corner");
        assert_eq!(couch_shape(Dir::East, false, false, true, true), "right_corner");
        assert_eq!(couch_shape(Dir::South, true, false, false, false), "left");
        assert_eq!(couch_shape(Dir::South, false, false, true, true), "left_corner");
        assert_eq!(couch_shape(Dir::South, true, false, false, true), "right_corner");
        assert_eq!(couch_shape(Dir::West, false, false, false, true), "right");
        assert_eq!(couch_shape(Dir::West, true, false, false, true), "left_corner");
        assert_eq!(couch_shape(Dir::West, true, true, false, false), "right_corner");
    }

    #[test]
    fn valid_id_rejects_bad_chars_and_empty() {
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("mcwfurnitures:Oak_Chair"));
        assert!(!is_valid_id("mcwfurnitures:oak chair"));
        assert!(is_valid_id("mcwfurnitures:stripped_dark_oak_lower_bookshelf_drawer"));
    }

    #[test]
    fn storage_slot_grid_layout() {
        assert_eq!(STORAGE_SLOTS, 27);
        assert_eq!(storage_slot_pos(0), [8.0, 18.0]);
        assert_eq!(storage_slot_pos(8), [152.0, 18.0]);
        assert_eq!(storage_slot_pos(9), [8.0, 36.0]);
        assert_eq!(storage_slot_pos(26), [152.0, 54.0]);
    }
}
