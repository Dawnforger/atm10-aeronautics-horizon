#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;
    use std::collections::BTreeSet;

    #[test]
    fn mod_id_and_identifiers_valid() {
        assert!(is_valid_id(MOD_ID));
        assert!(is_valid_id("ftbultimine:shapeless"));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("Bad Uppercase"));
    }

    #[test]
    fn shape_registry_order_and_wraparound() {
        assert_eq!(ShapeKind::COUNT, 6);
        assert_eq!(ShapeKind::from_index(0), ShapeKind::Shapeless);
        assert!(ShapeKind::Shapeless.is_default());
        assert!(ShapeKind::Shapeless.is_indeterminate());
        assert!(!ShapeKind::Shapeless.is_shaped());
        assert_eq!(ShapeKind::from_index(1), ShapeKind::SmallTunnel);
        assert_eq!(ShapeKind::from_index(2), ShapeKind::SmallSquare);
        assert_eq!(ShapeKind::from_index(3), ShapeKind::LargeTunnel);
        assert_eq!(ShapeKind::from_index(4), ShapeKind::MiningTunnel);
        assert_eq!(ShapeKind::from_index(5), ShapeKind::EscapeTunnel);
        // Wraparound forward & backward
        assert_eq!(ShapeKind::from_index(6), ShapeKind::Shapeless);
        assert_eq!(ShapeKind::from_index(-1), ShapeKind::EscapeTunnel);
        assert_eq!(ShapeKind::Shapeless.cycle(-1), ShapeKind::EscapeTunnel);
        assert_eq!(ShapeKind::EscapeTunnel.cycle(1), ShapeKind::Shapeless);
        // Parse with and without namespace
        assert_eq!(ShapeKind::from_id("mining_tunnel"), Some(ShapeKind::MiningTunnel));
        assert_eq!(
            ShapeKind::from_id("ftbultimine:escape_tunnel"),
            Some(ShapeKind::EscapeTunnel)
        );
        assert_eq!(ShapeKind::from_id("nonexistent"), None);
    }

    #[test]
    fn neighbor_tables_have_26_unique_nonzero_offsets() {
        let d3 = neighbor_offsets_3d();
        assert_eq!(d3.len(), 26);
        assert!(!d3.contains(&[0, 0, 0]));
        assert_eq!(d3.iter().collect::<BTreeSet<_>>().len(), 26);

        let plant = neighbor_offsets_plant();
        assert_eq!(plant.len(), 26);
        assert!(!plant.contains(&[0, 0, 0]));
        assert!(plant.contains(&[2, 0, -2]));
        assert!(plant.contains(&[0, 1, 0]));
        assert!(plant.contains(&[0, -1, 0]));
        assert_eq!(plant.iter().collect::<BTreeSet<_>>().len(), 26);
    }

    #[test]
    fn shapeless_bfs_connects_diagonals_and_sorts_by_distance() {
        let vein: BTreeSet<Pos3> = [
            [0, 0, 0],
            [1, 1, 0],
            [2, 2, 0],
            [0, 0, 1],
            [10, 10, 10], // disconnected
        ]
        .into_iter()
        .collect();
        let got = compute_shape(
            ShapeKind::Shapeless,
            [0, 0, 0],
            Face::North,
            Face::South,
            64,
            false,
            |p| vein.contains(&p),
        );
        assert_eq!(got.len(), 4);
        assert_eq!(got[0], [0, 0, 0]);
        assert_eq!(got[1], [0, 0, 1]); // dist^2 = 1
        assert_eq!(got[2], [1, 1, 0]); // dist^2 = 2
        assert_eq!(got[3], [2, 2, 0]); // dist^2 = 8
        assert!(!got.contains(&[10, 10, 10]));
    }

    #[test]
    fn shapeless_respects_max_blocks() {
        let got = compute_shape(
            ShapeKind::Shapeless,
            [0, 0, 0],
            Face::Up,
            Face::North,
            5,
            false,
            |_| true,
        );
        assert_eq!(got.len(), 5);
        assert_eq!(got[0], [0, 0, 0]);
    }

    #[test]
    fn small_tunnel_steps_away_from_hit_face_and_stops_on_gap() {
        let blocks: BTreeSet<Pos3> = [[0, 0, 0], [0, 0, 1], [0, 0, 2], [0, 0, 4]]
            .into_iter()
            .collect();
        let got = compute_shape(
            ShapeKind::SmallTunnel,
            [0, 0, 0],
            Face::North, // opposite is South (+Z)
            Face::South,
            10,
            false,
            |p| blocks.contains(&p),
        );
        assert_eq!(got, vec![[0, 0, 0], [0, 0, 1], [0, 0, 2]]);
    }

    #[test]
    fn small_square_returns_3x3_perpendicular_plane() {
        let got = compute_shape(
            ShapeKind::SmallSquare,
            [0, 5, 0],
            Face::North,
            Face::South,
            64,
            false,
            |_| true,
        );
        assert_eq!(got.len(), 9);
        assert_eq!(got[0], [0, 5, 0]);
        for p in &got {
            assert_eq!(p[2], 0);
            assert!((p[0] - 0).abs() <= 1);
            assert!((p[1] - 5).abs() <= 1);
        }
    }

    #[test]
    fn large_tunnel_advances_3x3_layers_until_empty_or_limit() {
        let got = compute_shape(
            ShapeKind::LargeTunnel,
            [0, 0, 0],
            Face::East, // opposite is West (-X)
            Face::West,
            27,
            false,
            |p| p[0] <= 0 && p[0] >= -2,
        );
        assert_eq!(got.len(), 27);
        assert!(got.iter().all(|p| p[0] <= 0 && p[0] >= -2));
        // Stops cleanly when layer has no matches
        let stopped = compute_shape(
            ShapeKind::LargeTunnel,
            [0, 0, 0],
            Face::East,
            Face::West,
            64,
            false,
            |p| p[0] == 0 || p[0] == -1,
        );
        assert_eq!(stopped.len(), 18);
    }

    #[test]
    fn mining_and_escape_tunnels_step_diagonally() {
        let down = compute_shape(
            ShapeKind::MiningTunnel,
            [0, 10, 0],
            Face::North, // opposite +Z
            Face::South,
            4,
            false,
            |_| true,
        );
        assert_eq!(down, vec![[0, 10, 0], [0, 9, 1], [0, 8, 2], [0, 7, 3]]);

        let up = compute_shape(
            ShapeKind::EscapeTunnel,
            [0, 10, 0],
            Face::Up, // vertical -> uses player_facing.opposite() -> step forward along player_facing
            Face::East,
            4,
            false,
            |_| true,
        );
        assert_eq!(up, vec![[0, 10, 0], [1, 11, 0], [2, 12, 0], [3, 13, 0]]);
    }

    #[test]
    fn merge_shape_edges_strips_internal_flat_seams() {
        // Single cube has 12 unit outer edges
        assert_eq!(merge_shape_edges(&[[0, 0, 0]]).len(), 12);
        // Two adjacent cubes share a flat face: 4 flat seams removed (20 - 4 = 16 unit outer edges)
        assert_eq!(merge_shape_edges(&[[0, 0, 0], [1, 0, 0]]).len(), 16);
        // 2x2x2 cube has 12 outer edges of length 2 = 24 unit outer edges (no interior or flat seams)
        let mut cube = Vec::new();
        for x in 0..2 {
            for y in 0..2 {
                for z in 0..2 {
                    cube.push([x, y, z]);
                }
            }
        }
        assert_eq!(merge_shape_edges(&cube).len(), 24);
        assert!(merge_shape_edges(&[]).is_empty());
    }

    #[test]
    fn server_config_defaults_and_toml_roundtrip() {
        let def = ServerConfig::default();
        assert_eq!(def.max_blocks, 64);
        assert_eq!(def.exhaustion_per_block, 20.0);
        assert_eq!(def.experience_per_block, 0.0);
        assert_eq!(def.ultimine_cooldown, 0);
        assert_eq!(def.prevent_tool_break, 0);
        assert!(def.right_click_axe && def.right_click_shovel && def.right_click_hoe);
        assert!(def.right_click_harvesting && def.single_crop_harvesting);

        let parsed = ServerConfig::from_toml(&def.to_toml());
        assert_eq!(parsed, def);

        let custom = ServerConfig::from_toml(
            "max_blocks = 999999\n\
             exhaustion_per_block = 12.5\n\
             experience_per_block = 1.5\n\
             ultimine_cooldown = 30\n\
             prevent_tool_break = 250\n\
             right_click_axe = false\n\
             merge_tags = [\"c:ores/*\"]\n",
        );
        assert_eq!(custom.max_blocks, MAX_BLOCKS_HARD_LIMIT);
        assert_eq!(custom.exhaustion_per_block, 12.5);
        assert_eq!(custom.experience_per_block, 1.5);
        assert_eq!(custom.ultimine_cooldown, 30);
        assert_eq!(custom.prevent_tool_break, 100);
        assert!(!custom.right_click_axe);
        assert_eq!(custom.merge_tags_shapeless, vec!["c:ores/*"]);
    }

    #[test]
    fn exhaustion_durability_cooldown_xp_and_hardness_rules() {
        assert!((exhaustion_cost_per_block(20.0) - 0.1).abs() < 1e-6);
        assert!(!is_too_exhausted(true, 0, 0.0, 999.0));
        assert!(!is_too_exhausted(false, 10, 5.0, 4.0));
        assert!(is_too_exhausted(false, 0, 0.0, 0.1));

        assert!(!should_prevent_tool_break(0, 100, 100));
        assert!(!should_prevent_tool_break(5, 94, 100));
        assert!(should_prevent_tool_break(5, 95, 100));

        assert!(!is_on_cooldown(10, Some(0), 0));
        assert!(!is_on_cooldown(10, None, 20));
        assert!(is_on_cooldown(10, Some(5), 20));
        assert!(!is_on_cooldown(25, Some(5), 20));
        assert!((cooldown_ready_fraction(15, Some(5), 20) - 0.5).abs() < 1e-6);
        assert_eq!(cooldown_ready_fraction(30, Some(5), 20), 1.0);

        let mut rem = 0.0;
        assert_eq!(consume_pending_xp_cost(1, 0.5, &mut rem), 0);
        assert_eq!(consume_pending_xp_cost(1, 0.5, &mut rem), 1);
        assert_eq!(rem, 0.0);

        assert!(can_break_neighbor(true, 1.0, -1.0));
        assert!(!can_break_neighbor(false, 1.5, -1.0)); // bedrock
        assert!(!can_break_neighbor(false, 1.5, 50.0)); // obsidian harder than stone
        assert!(can_break_neighbor(false, 1.5, 1.5));
    }

    #[test]
    fn block_transformations_crops_and_merge_matching() {
        assert_eq!(
            axe_transform_target("minecraft:oak_log"),
            Some("minecraft:stripped_oak_log")
        );
        assert_eq!(
            axe_transform_target("minecraft:waxed_weathered_copper"),
            Some("minecraft:weathered_copper")
        );
        assert_eq!(
            axe_transform_target("minecraft:weathered_copper"),
            Some("minecraft:exposed_copper")
        );
        assert_eq!(axe_transform_target("minecraft:stone"), None);

        assert_eq!(
            shovel_flatten_target("minecraft:grass_block"),
            Some("minecraft:dirt_path")
        );
        assert_eq!(
            hoe_till_target("minecraft:grass_block"),
            Some("minecraft:farmland")
        );
        assert_eq!(
            hoe_till_target("minecraft:coarse_dirt"),
            Some("minecraft:dirt")
        );

        assert_eq!(crop_max_age("minecraft:wheat"), Some(7));
        assert_eq!(crop_max_age("minecraft:beetroots"), Some(3));
        assert_eq!(crop_replant_age("minecraft:sweet_berry_bush"), 1);
        assert_eq!(crop_replant_age("minecraft:wheat"), 0);

        let cfg = ServerConfig::default();
        assert!(blocks_match_for_shape(
            "minecraft:iron_ore",
            "minecraft:deepslate_iron_ore",
            ShapeKind::Shapeless,
            false,
            &cfg
        ));
        assert!(blocks_match_for_shape(
            "minecraft:stone",
            "minecraft:granite",
            ShapeKind::Shapeless,
            false,
            &cfg
        ));
        assert!(!blocks_match_for_shape(
            "minecraft:iron_ore",
            "minecraft:gold_ore",
            ShapeKind::Shapeless,
            false,
            &cfg
        ));
        assert!(blocks_match_for_shape(
            "minecraft:stone",
            "minecraft:dirt",
            ShapeKind::SmallTunnel,
            false,
            &cfg
        ));

        // Merge counts respects stack cap
        assert_eq!(
            merge_counts(vec![("a", 40), ("b", 10), ("a", 40)], 64),
            vec![("a", 64), ("b", 10), ("a", 16)]
        );
    }

    #[test]
    fn shape_id_accepts_brigadier_minecraft_prefix() {
        assert_eq!(
            ShapeKind::from_id("minecraft:small_tunnel"),
            Some(ShapeKind::SmallTunnel)
        );
        assert_eq!(
            ShapeKind::from_id("ftbultimine:large_tunnel"),
            Some(ShapeKind::LargeTunnel)
        );
        assert_eq!(
            ShapeKind::from_id("minecraft:escape_tunnel"),
            Some(ShapeKind::EscapeTunnel)
        );
        assert_eq!(ShapeKind::from_id("other:small_tunnel"), None);
    }

    #[test]
    fn food_gate_tool_break_and_tag_pattern_matching() {
        assert!(can_start_with_food(true, 0, 0.0, 999.0));
        assert!(!can_start_with_food(false, 0, 0.0, 0.0));
        assert!(!can_start_with_food(false, 0, 5.0, 0.0));
        assert!(!can_start_with_food(false, 1, 0.0, 4.1));
        assert!(can_start_with_food(false, 1, 0.0, 0.0));

        // Mid-loop tool break stops immediately even when prevent_tool_break == 0
        assert!(should_stop_on_tool_change(true, false, true, 0, 0, 0));
        // Unbreakable tool with max_damage component does not stop
        assert!(!should_stop_on_tool_change(true, true, false, 5, 99, 100));
        // Damageable tool stops at threshold
        assert!(should_stop_on_tool_change(true, true, true, 5, 95, 100));
        assert!(!should_stop_on_tool_change(true, true, true, 5, 94, 100));
        // Bare hand never triggers tool-break stop
        assert!(!should_stop_on_tool_change(false, false, false, 5, 0, 0));

        // Tag glob matcher
        assert!(tag_pattern_matches("*", "minecraft:stone"));
        assert!(tag_pattern_matches("c:*_ores", "c:iron_ores"));
        assert!(!tag_pattern_matches("c:*_ores", "c:ores/iron"));
        assert!(tag_pattern_matches("c:ores/*", "c:ores/iron"));
        assert!(!tag_pattern_matches("c:ores/*", "minecraft:stone"));
        assert!(tag_pattern_matches(
            "minecraft:base_stone_overworld",
            "minecraft:base_stone_overworld"
        ));
        assert!(!tag_pattern_matches(
            "minecraft:base_stone_overworld",
            "minecraft:base_stone_nether"
        ));
    }

    #[test]
    fn extended_copper_transforms_and_shape_edge_cases() {
        assert_eq!(
            axe_transform_target("minecraft:waxed_cut_copper_stairs"),
            Some("minecraft:cut_copper_stairs")
        );
        assert_eq!(
            axe_transform_target("minecraft:oxidized_copper_bulb"),
            Some("minecraft:weathered_copper_bulb")
        );
        assert_eq!(
            axe_transform_target("minecraft:weathered_copper_grate"),
            Some("minecraft:exposed_copper_grate")
        );
        assert_eq!(
            axe_transform_target("minecraft:exposed_copper_door"),
            Some("minecraft:copper_door")
        );
        assert_eq!(
            axe_transform_target("minecraft:waxed_oxidized_copper_trapdoor"),
            Some("minecraft:oxidized_copper_trapdoor")
        );
        assert!(PRESERVED_TRANSFORM_PROPERTIES.contains(&"axis"));
        assert!(PRESERVED_TRANSFORM_PROPERTIES.contains(&"facing"));
        assert!(PRESERVED_TRANSFORM_PROPERTIES.contains(&"half"));

        // max_blocks == 0 always returns empty
        for shape in ShapeKind::ALL {
            assert!(compute_shape(shape, [0, 0, 0], Face::North, Face::South, 0, false, |_| true)
                .is_empty());
        }
        // Shapeless returns empty when origin fails matcher
        assert!(compute_shape(
            ShapeKind::Shapeless,
            [0, 0, 0],
            Face::Up,
            Face::North,
            10,
            false,
            |p| p != [0, 0, 0]
        )
        .is_empty());
        // Plant neighbor offsets bridge 2-block gap horizontally
        let crops: BTreeSet<Pos3> = [[0, 0, 0], [2, 0, 0], [4, 0, 2]].into_iter().collect();
        let got = compute_shape(
            ShapeKind::Shapeless,
            [0, 0, 0],
            Face::Up,
            Face::North,
            16,
            true,
            |p| crops.contains(&p),
        );
        assert_eq!(got.len(), 3);
    }

    #[test]
    fn a_list_may_span_lines() {
        let cfg = ServerConfig::from_toml(
            "[misc]\nmerge_tags = [\n  \"c:ores/*\", # ores\n  \"a:logs\"\n]\nmax_blocks = 7\n",
        );
        assert_eq!(cfg.merge_tags_shapeless, ["c:ores/*", "a:logs"]);
        assert_eq!(cfg.max_blocks, 7);
    }

    #[test]
    fn experience_points_go_over_levels() {
        assert_eq!(xp_points(0, 0.0), 0);
        assert_eq!(xp_points(30, 0.0), 1395);
        for points in [0, 6, 7, 300, 1395, 2000] {
            let (level, rest) = xp_split(points);
            assert_eq!(xp_points(level, 0.0) + rest, points);
        }
        assert_eq!(xp_split(1394).0, 29);
    }
}
