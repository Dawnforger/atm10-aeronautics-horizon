#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::{self, BlockKind, XyColor};
    use std::collections::HashSet;

    #[test]
    fn mod_id_and_all_block_ids_valid() {
        assert!(rules::is_valid_id(rules::MOD_ID));
        assert!(!rules::is_valid_id(""));
        assert!(!rules::is_valid_id("Bad:ID"));

        let blocks = rules::all_blocks();
        assert_eq!(blocks.len(), rules::TOTAL_BLOCKS);
        assert_eq!(rules::FAMILIES.len(), rules::TOTAL_FAMILIES);

        let mut seen = HashSet::new();
        for b in &blocks {
            assert!(rules::is_valid_id(&b.id), "invalid id: {}", b.id);
            assert!(b.id.starts_with("xycraft_override:"));
            assert!(seen.insert(b.id.clone()), "duplicate id: {}", b.id);
            assert_eq!(rules::lookup_block(&b.id), Some(b.clone()));
            assert_eq!(rules::lookup_block(&b.path), Some(b.clone()));
        }
        assert!(rules::lookup_block("minecraft:stone_bricks").is_none());
        assert!(rules::lookup_block("xycraft_override:stone_bricks_yellow").is_none());
    }

    #[test]
    fn block_kind_counts_match_source_jar() {
        assert_eq!(rules::blocks_of_kind(BlockKind::Connected).len(), 2);
        assert_eq!(rules::blocks_of_kind(BlockKind::Magma).len(), 5);
        assert_eq!(rules::blocks_of_kind(BlockKind::CryingObsidian).len(), 5);
        assert_eq!(rules::blocks_of_kind(BlockKind::Pillar).len(), 10);
        assert_eq!(rules::blocks_of_kind(BlockKind::Colored).len(), 110);
        assert_eq!(2 + 5 + 5 + 10 + 110, 132);
    }

    #[test]
    fn tag_memberships_match_source_jar() {
        let blocks = rules::all_blocks();
        let dragon: Vec<_> = blocks.iter().filter(|b| b.family.dragon_immune).collect();
        let diamond: Vec<_> = blocks.iter().filter(|b| b.family.needs_diamond_tool).collect();
        let infini: Vec<_> = blocks.iter().filter(|b| b.family.infiniburn_overworld).collect();
        let bricks: Vec<_> = blocks.iter().filter(|b| b.family.is_stone_brick_tag).collect();
        let purpur: Vec<_> = blocks.iter().filter(|b| b.family.is_purpur_tag).collect();

        assert_eq!(dragon.len(), 5);
        assert_eq!(diamond.len(), 5);
        assert_eq!(infini.len(), 5);
        assert_eq!(bricks.len(), 15);
        assert_eq!(purpur.len(), 10);

        for b in &dragon {
            assert!(rules::is_crying_obsidian_block(&b.id));
        }
        for b in &infini {
            assert!(rules::is_magma_block(&b.id));
        }
    }

    #[test]
    fn color_map_ids_match_closest_palette_entries() {
        assert_eq!(XyColor::Red.map_color_id(), 4); // MapColor.FIRE exact match
        assert_eq!(XyColor::Light.map_color_id(), 8); // MapColor.SNOW
        assert_eq!(XyColor::Dark.map_color_id(), 29); // MapColor.COLOR_BLACK
        assert_eq!(XyColor::Green.map_color_id(), 33); // MapColor.EMERALD
        assert_eq!(XyColor::Blue.map_color_id(), 12); // MapColor.WATER
        assert_eq!(rules::color_dist_sq(0xFF_00_00, 0xFF_00_00), 0);
        for c in XyColor::ALL {
            assert!(c.gem_id().starts_with("xycraft_world:xychorium_gem_"));
        }
    }

    #[test]
    fn magma_damage_bubble_and_extinguish_rules() {
        assert!(rules::should_magma_damage(true, false));
        assert!(!rules::should_magma_damage(true, true));
        assert!(!rules::should_magma_damage(false, false));

        assert!(rules::should_schedule_bubble_tick(true, true));
        assert!(!rules::should_schedule_bubble_tick(false, true));
        assert!(!rules::should_schedule_bubble_tick(true, false));

        assert!((rules::extinguish_sound_pitch(0.5, 0.5) - 2.6).abs() < 1e-6);
        assert!((rules::extinguish_sound_pitch(1.0, 0.0) - 3.4).abs() < 1e-6);
        assert!((rules::extinguish_sound_pitch(0.0, 1.0) - 1.8).abs() < 1e-6);

        let col = [
            ("minecraft:bubble_column", Some("true")),
            ("minecraft:water", None),
            ("minecraft:bubble_column", Some("false")),
            ("minecraft:water", None),
            ("minecraft:stone", None),
            ("minecraft:water", None),
        ];
        assert_eq!(rules::bubble_column_offsets_to_set(&col), vec![2, 3, 4]);
    }

    #[test]
    fn crying_obsidian_tear_rules() {
        assert!(rules::should_emit_obsidian_tear(0, [0, -1, 0], true, false));
        assert!(!rules::should_emit_obsidian_tear(1, [0, -1, 0], true, false));
        assert!(!rules::should_emit_obsidian_tear(0, [0, 1, 0], false, false));
        assert!(!rules::should_emit_obsidian_tear(0, [1, 0, 0], true, true));
        assert!(rules::should_emit_obsidian_tear(0, [1, 0, 0], false, true));

        assert!(rules::obsidian_tear_offset([0, 1, 0], [0.2, 0.3, 0.4]).is_none());
        let off = rules::obsidian_tear_offset([0, -1, 0], [0.25, 0.5, 0.75]).unwrap();
        assert!((off[0] - 0.25).abs() < 1e-9);
        assert!((off[1] - -0.1).abs() < 1e-9);
        assert!((off[2] - 0.75).abs() < 1e-9);

        let east = rules::obsidian_tear_offset([1, 0, 0], [0.1, 0.2, 0.3]).unwrap();
        assert!((east[0] - 1.1).abs() < 1e-9);
        assert!((east[1] - 0.2).abs() < 1e-9);
        assert!((east[2] - 0.3).abs() < 1e-9);
    }

    #[test]
    fn pillar_axis_placement_and_rotation() {
        assert_eq!(rules::axis_from_face_step([1, 0, 0]), "x");
        assert_eq!(rules::axis_from_face_step([-1, 0, 0]), "x");
        assert_eq!(rules::axis_from_face_step([0, 1, 0]), "y");
        assert_eq!(rules::axis_from_face_step([0, -1, 0]), "y");
        assert_eq!(rules::axis_from_face_step([0, 0, 1]), "z");
        assert_eq!(rules::axis_from_face_step([0, 0, -1]), "z");

        assert_eq!(rules::rotate_pillar_axis("x", 0), "x");
        assert_eq!(rules::rotate_pillar_axis("x", 1), "z");
        assert_eq!(rules::rotate_pillar_axis("x", 2), "x");
        assert_eq!(rules::rotate_pillar_axis("x", 3), "z");
        assert_eq!(rules::rotate_pillar_axis("z", 1), "x");
        assert_eq!(rules::rotate_pillar_axis("y", 1), "y");
    }

    #[test]
    fn spawn_proofing_and_connected_tooltips() {
        assert!(rules::blocks_natural_spawn("xycraft_override:stone_bricks_blue", None));
        assert!(rules::blocks_natural_spawn("xycraft_override:purpur_pillar_red", Some("false")));
        assert!(!rules::blocks_natural_spawn("xycraft_override:purpur_pillar_red", Some("true")));
        assert!(!rules::blocks_natural_spawn("xycraft_override:smooth_smooth_stone", None));
        assert!(!rules::blocks_natural_spawn("minecraft:stone", None));

        assert_eq!(
            rules::tooltip_key("xycraft_override:smooth_smooth_stone").as_deref(),
            Some("block.xycraft_override.smooth_smooth_stone.tooltip0")
        );
        assert_eq!(
            rules::tooltip_key("xycraft_override:smooth_polished_tuff").as_deref(),
            Some("block.xycraft_override.smooth_polished_tuff.tooltip0")
        );
        assert!(rules::tooltip_key("xycraft_override:stone_bricks_blue").is_none());
    }

    #[test]
    fn command_helpers_and_block_report() {
        assert_eq!(rules::parse_kind_filter("all"), Some(None));
        assert_eq!(rules::parse_kind_filter("magma"), Some(Some(BlockKind::Magma)));
        assert_eq!(rules::parse_kind_filter("pillars"), Some(Some(BlockKind::Pillar)));
        assert_eq!(rules::parse_kind_filter("invalid"), None);

        assert!(rules::is_pillar_block("xycraft_override:purpur_pillar_blue"));
        assert!(rules::is_connected_block("xycraft_override:smooth_smooth_stone"));
        assert_eq!(rules::MAGMA_HOT_FLOOR_DAMAGE, 1.0);
        assert_eq!(rules::MAGMA_BUBBLE_TICK_DELAY, 20);
        assert_eq!(rules::CRYING_OBSIDIAN_TICK_CHANCE, 5);
        assert_eq!(rules::TOOLTIP_COLOR_GRAY, 0xFFAA_AAAA);
        assert_eq!(rules::DIRECTIONS.len(), 6);

        let report = rules::format_block_report("xycraft_override:magma_blue").unwrap();
        assert!(report.contains("kind=magma"));
        assert!(report.contains("infiniburn_overworld"));
        assert!(report.contains("map_color=12"));
        assert!(rules::format_block_report("minecraft:stone").is_none());
    }
}
