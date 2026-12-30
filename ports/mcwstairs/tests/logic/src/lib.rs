#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::{self, BalconySides, Facing, Family, RailingStyle};
    use std::collections::HashSet;

    fn assert_valid_boxes(boxes: &[[f64; 6]], label: &str) {
        for b in boxes {
            for v in b {
                assert!(v.is_finite(), "{label}: non-finite coordinate in {b:?}");
            }
            assert!(b[0] < b[3], "{label}: min_x >= max_x in {b:?}");
            assert!(b[1] < b[4], "{label}: min_y >= max_y in {b:?}");
            assert!(b[2] < b[5], "{label}: min_z >= max_z in {b:?}");
        }
    }

    #[test]
    fn registry_inventory_matches_upstream() {
        let blocks = rules::all_blocks();
        assert_eq!(blocks.len(), 224);
        assert_eq!(rules::MATERIALS.len(), 28);
        assert_eq!(Family::ALL.len(), 8);

        let ids: HashSet<String> = blocks.iter().map(|b| b.id()).collect();
        assert_eq!(ids.len(), 224);

        let wood = blocks.iter().filter(|b| b.material.is_wood()).count();
        let stone = blocks.iter().filter(|b| !b.material.is_wood()).count();
        assert_eq!(wood, 80);
        assert_eq!(stone, 144);
        assert_eq!(rules::BLOCK_HARDNESS, 2.0);
        assert_eq!(rules::BLOCK_EXPLOSION_RESISTANCE, 2.3);
        assert_eq!(rules::STYLE_TOOL_ITEM, "minecraft:shears");

        for b in &blocks {
            assert!(rules::is_valid_id(&b.id()));
            assert_eq!(b.id(), format!("{}:{}", rules::MOD_ID, b.path()));
            assert_eq!(rules::lookup_block(&b.id()), Some(*b));
        }
    }

    #[test]
    fn wood_and_stone_material_rules_match_block_init() {
        let oak = rules::lookup_block("mcwstairs:oak_terrace_stairs").unwrap().material;
        assert!(oak.is_wood());
        assert_eq!(oak.burn_time(), Some(300));
        assert!(!oak.requires_tool());
        assert_eq!(oak.sound_block(), "minecraft:oak_planks");
        assert_eq!(oak.map_color(), rules::MAP_COLOR_WOOD);

        let crimson = rules::lookup_block("mcwstairs:crimson_platform").unwrap().material;
        assert!(crimson.is_wood());
        assert_eq!(crimson.burn_time(), Some(300));

        let cobble = rules::lookup_block("mcwstairs:cobblestone_balcony").unwrap().material;
        assert!(!cobble.is_wood());
        assert_eq!(cobble.burn_time(), None);
        assert!(cobble.requires_tool());
        assert_eq!(cobble.sound_block(), "minecraft:stone");
        assert_eq!(cobble.map_color(), rules::MAP_COLOR_STONE);
    }

    #[test]
    fn facing_from_yaw_and_roundtrip() {
        assert_eq!(Facing::from_yaw(0.0), Facing::South);
        assert_eq!(Facing::from_yaw(90.0), Facing::West);
        assert_eq!(Facing::from_yaw(180.0), Facing::North);
        assert_eq!(Facing::from_yaw(-180.0), Facing::North);
        assert_eq!(Facing::from_yaw(-90.0), Facing::East);
        assert_eq!(Facing::from_yaw(270.0), Facing::East);

        for f in Facing::ALL {
            assert_eq!(Facing::parse(f.as_str()), Some(f));
            assert_eq!(f.opposite().opposite(), f);
        }
        assert_eq!(Facing::parse("up"), None);
    }

    #[test]
    fn railing_style_cycles_in_order() {
        assert_eq!(RailingStyle::Classic.next(), RailingStyle::Harp);
        assert_eq!(RailingStyle::Harp.next(), RailingStyle::Smooth);
        assert_eq!(RailingStyle::Smooth.next(), RailingStyle::Classic);
        for s in RailingStyle::ALL {
            assert_eq!(RailingStyle::parse(s.as_str()), Some(s));
        }
    }

    #[test]
    fn balcony_placement_addition_and_drop_count() {
        assert_eq!(rules::balcony_placement(true, Facing::North), None);
        let one = rules::balcony_placement(false, Facing::East).unwrap();
        assert!(one.east && !one.west && !one.north && !one.south);
        assert_eq!(one.count(), 1);
        assert_eq!(one.with_added(Facing::East), None);

        let two = one.with_added(Facing::North).unwrap();
        assert_eq!(two.count(), 2);
        let three = two.with_added(Facing::West).unwrap();
        assert_eq!(three.count(), 3);
        let four = three.with_added(Facing::South).unwrap();
        assert_eq!(four.count(), 4);
        assert_eq!(four.with_added(Facing::South), None);
    }

    #[test]
    fn balcony_shapes_valid_for_all_16_bitmasks() {
        for mask in 0..16u8 {
            let sides = BalconySides {
                east: (mask & 1) != 0,
                west: (mask & 2) != 0,
                north: (mask & 4) != 0,
                south: (mask & 8) != 0,
            };
            let outline = rules::balcony_outline_boxes(sides);
            assert_eq!(outline.len(), 1 + sides.count() as usize);
            assert_valid_boxes(&outline, "balcony outline");

            let collision = rules::balcony_collision_boxes(sides);
            assert_eq!(collision.len(), sides.count() as usize);
            assert_valid_boxes(&collision, "balcony collision");
        }
    }

    #[test]
    fn stair_railing_placement_matches_upstream() {
        // Non-railing / no facing neighbor -> player facing opposite, toggle=true
        assert_eq!(
            rules::railing_placement(None, Facing::North, 0.2, 0.2),
            (Facing::South, true)
        );
        // Neighbor facing NORTH -> toggle = frac_x <= 0.5
        assert_eq!(
            rules::railing_placement(Some(Facing::North), Facing::South, 0.4, 0.9),
            (Facing::North, true)
        );
        assert_eq!(
            rules::railing_placement(Some(Facing::North), Facing::South, 0.6, 0.9),
            (Facing::North, false)
        );
        // Neighbor facing SOUTH -> toggle = frac_x > 0.5
        assert_eq!(
            rules::railing_placement(Some(Facing::South), Facing::North, 0.6, 0.1),
            (Facing::South, true)
        );
        assert_eq!(
            rules::railing_placement(Some(Facing::South), Facing::North, 0.4, 0.1),
            (Facing::South, false)
        );
        // Neighbor facing WEST -> toggle = frac_z > 0.5
        assert_eq!(
            rules::railing_placement(Some(Facing::West), Facing::East, 0.1, 0.7),
            (Facing::West, true)
        );
        assert_eq!(
            rules::railing_placement(Some(Facing::West), Facing::East, 0.1, 0.3),
            (Facing::West, false)
        );
        // Neighbor facing EAST -> toggle = frac_z <= 0.5
        assert_eq!(
            rules::railing_placement(Some(Facing::East), Facing::West, 0.9, 0.3),
            (Facing::East, true)
        );
        assert_eq!(
            rules::railing_placement(Some(Facing::East), Facing::West, 0.9, 0.7),
            (Facing::East, false)
        );
    }

    #[test]
    fn railing_shape_mapping_matches_bytecode_switch() {
        assert_eq!(rules::railing_outline_box(Facing::North, true), rules::RAILING_N_BOX);
        assert_eq!(rules::railing_outline_box(Facing::North, false), rules::RAILING_S_BOX);
        assert_eq!(rules::railing_outline_box(Facing::South, true), rules::RAILING_S_BOX);
        assert_eq!(rules::railing_outline_box(Facing::South, false), rules::RAILING_N_BOX);
        assert_eq!(rules::railing_outline_box(Facing::East, true), rules::RAILING_W_BOX);
        assert_eq!(rules::railing_outline_box(Facing::East, false), rules::RAILING_E_BOX);
        assert_eq!(rules::railing_outline_box(Facing::West, true), rules::RAILING_E_BOX);
        assert_eq!(rules::railing_outline_box(Facing::West, false), rules::RAILING_W_BOX);

        for f in Facing::ALL {
            for t in [false, true] {
                assert_valid_boxes(&[rules::railing_outline_box(f, t)], "railing outline");
                assert_valid_boxes(&[rules::railing_collision_box(f, t)], "railing collision");
            }
        }
    }

    #[test]
    fn all_stair_and_platform_boxes_are_valid() {
        assert_valid_boxes(&rules::PLATFORM_BOX, "platform");
        for fam in Family::ALL.into_iter().filter(|f| f.is_stairs()) {
            for facing in Facing::ALL {
                let outline = rules::stair_outline_boxes(fam, facing);
                assert!(!outline.is_empty());
                assert_valid_boxes(outline, "stair outline");
                let collision = rules::stair_collision_boxes(facing);
                assert_eq!(collision.len(), 2);
                assert_valid_boxes(collision, "stair collision");
            }
        }
    }

    #[test]
    fn tooltips_and_id_matchers() {
        assert_eq!(Family::Balcony.tooltip_key(), Some("mcwstairs.balcony.desc"));
        assert_eq!(Family::Railing.tooltip_key(), Some("mcwstairs.railing.desc"));
        assert_eq!(Family::Platform.tooltip_key(), Some("mcwstairs.platform.desc"));
        for f in Family::ALL.into_iter().filter(|f| f.is_stairs()) {
            assert_eq!(f.tooltip_key(), None);
        }
        assert!(rules::is_balcony_id("mcwstairs:oak_balcony"));
        assert!(!rules::is_balcony_id("mcwstairs:oak_railing"));
        assert!(!rules::is_balcony_id("minecraft:oak_balcony"));
        assert!(rules::is_railing_id("mcwstairs:quartz_railing"));
        assert!(!rules::is_railing_id("mcwstairs:quartz_platform"));
    }

    #[test]
    fn facing_from_yaw_handles_sector_boundaries_and_wrapping() {
        assert_eq!(Facing::from_yaw(44.9), Facing::South);
        assert_eq!(Facing::from_yaw(45.0), Facing::West);
        assert_eq!(Facing::from_yaw(134.9), Facing::West);
        assert_eq!(Facing::from_yaw(135.0), Facing::North);
        assert_eq!(Facing::from_yaw(225.0), Facing::East);
        assert_eq!(Facing::from_yaw(315.0), Facing::South);
        assert_eq!(Facing::from_yaw(360.0), Facing::South);
        assert_eq!(Facing::from_yaw(-45.0), Facing::South);
        assert_eq!(Facing::from_yaw(-45.1), Facing::East);
        assert_eq!(Facing::from_yaw(-135.0), Facing::East);
        assert_eq!(Facing::from_yaw(-135.1), Facing::North);
    }

    #[test]
    fn stair_railing_exact_half_boundaries_match_bytecode() {
        // Exact 0.5 boundary follows <= vs > comparisons in StairRailing.getStateForPlacement.
        assert_eq!(
            rules::railing_placement(Some(Facing::North), Facing::South, 0.5, 0.0),
            (Facing::North, true)
        );
        assert_eq!(
            rules::railing_placement(Some(Facing::South), Facing::North, 0.5, 0.0),
            (Facing::South, false)
        );
        assert_eq!(
            rules::railing_placement(Some(Facing::West), Facing::East, 0.0, 0.5),
            (Facing::West, false)
        );
        assert_eq!(
            rules::railing_placement(Some(Facing::East), Facing::West, 0.0, 0.5),
            (Facing::East, true)
        );
    }

    #[test]
    fn balcony_and_platform_boxes_match_bytecode_constants() {
        assert_eq!(rules::PLATFORM_BOX, [[0.0, 13.0 / 16.0, 0.0, 1.0, 1.0, 1.0]]);
        assert_eq!(rules::BALCONY_BASE_BOX, [0.0, 0.0, 0.0, 1.0, 0.01 / 16.0, 1.0]);
        assert_eq!(rules::BALCONY_EAST_BOX, [1.0, 0.0, 0.0, 18.0 / 16.0, 15.0 / 16.0, 1.0]);
        assert_eq!(rules::BALCONY_WEST_BOX, [-2.0 / 16.0, 0.0, 0.0, 0.0, 15.0 / 16.0, 1.0]);
        assert_eq!(rules::BALCONY_NORTH_BOX, [0.0, 0.0, -2.0 / 16.0, 1.0, 15.0 / 16.0, 0.0]);
        assert_eq!(rules::BALCONY_SOUTH_BOX, [0.0, 0.0, 1.0, 1.0, 15.0 / 16.0, 18.0 / 16.0]);
        assert_eq!(rules::BALCONY_EAST_COLLISION, [14.0 / 16.0, 0.0, 0.0, 1.0, 26.0 / 16.0, 1.0]);
        assert_eq!(rules::BALCONY_WEST_COLLISION, [0.0, 0.0, 0.0, 1.0 / 16.0, 26.0 / 16.0, 1.0]);
        assert_eq!(rules::BALCONY_NORTH_COLLISION, [0.0, 0.0, 0.0, 1.0, 26.0 / 16.0, 1.0 / 16.0]);
        assert_eq!(rules::BALCONY_SOUTH_COLLISION, [0.0, 0.0, 14.0 / 16.0, 1.0, 26.0 / 16.0, 1.0]);
    }

    #[test]
    fn lookup_and_id_validation_reject_malformed_inputs() {
        assert_eq!(rules::lookup_block(""), None);
        assert_eq!(rules::lookup_block("minecraft:oak_balcony"), None);
        assert_eq!(rules::lookup_block("mcwstairs:oak_unknown"), None);
        assert_eq!(rules::lookup_block("mcwstairs:cobbled_deepslate_brick_balcony"), None);
        assert_eq!(rules::lookup_block("mcwstairs:OAK_balcony"), None);
        assert_eq!(rules::lookup_block("oak_balcony"), None);
        assert!(rules::lookup_block("mcwstairs:cobbled_deepslate_balcony").is_some());

        assert!(!rules::is_valid_id(""));
        assert!(!rules::is_valid_id("mcwstairs:Oak_Balcony"));
        assert!(!rules::is_valid_id("mcwstairs:oak balcony"));
        assert!(!rules::is_valid_id("mcwstairs:oak/balcony"));
        assert!(rules::is_valid_id("mcwstairs:cobbled_deepslate_terrace_stairs"));
    }
}
