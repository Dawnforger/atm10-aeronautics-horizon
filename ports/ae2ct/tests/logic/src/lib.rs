#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::{
        self, AmountHelper, Config, CraftingPlan, CraftingTreeBuilder, GenericStack, NavDir,
        PatternRecipe, PlanSummaryEntry, Point, RecipeHelper, StackKey, StackKind, Viewport,
        WireError, format_number, get_draw_amount, layout, node_tooltip_lines, render_tree_png,
        sample_plan,
    };

    #[test]
    fn mod_id_and_identifier_validation() {
        assert!(rules::is_valid_id(rules::MOD_ID));
        assert!(rules::is_valid_id("minecraft:iron_pickaxe"));
        assert!(rules::is_valid_id("ae2:crafting/unit"));
        assert!(!rules::is_valid_id(""));
        assert!(!rules::is_valid_id("BadCase"));
        assert!(!rules::is_valid_id("has space"));
    }

    #[test]
    fn config_defaults_and_toml_roundtrip() {
        let cfg = Config::default();
        assert!(!cfg.use_compact_tree);
        assert!(!cfg.screenshot_show_count);
        assert!(!cfg.show_missing_only_by_default);

        let custom = Config {
            use_compact_tree: true,
            screenshot_show_count: false,
            show_missing_only_by_default: true,
        };
        let toml = custom.to_toml();
        assert!(toml.contains("use_compact_tree = true"));
        assert!(toml.contains("screenshot_show_count = false"));
        assert!(toml.contains("show_missing_only_by_default = true"));
        assert_eq!(Config::from_toml(&toml), custom);
    }

    #[test]
    fn config_ignores_comments_and_unknown_keys() {
        let raw = "
            # header comment
            unknown_key = true
            use_compact_tree = true # inline comment
            screenshot_show_count = invalid
        ";
        let cfg = Config::from_toml(raw);
        assert!(cfg.use_compact_tree);
        assert!(!cfg.screenshot_show_count);
        assert!(!cfg.show_missing_only_by_default);
        assert_eq!(cfg.get_key("use_compact_tree"), Some(true));
        assert_eq!(cfg.get_key("does_not_exist"), None);
    }

    #[test]
    fn amount_helper_clamps_negative_to_zero() {
        assert_eq!(AmountHelper::check(-50), 0);
        assert_eq!(AmountHelper::check(0), 0);
        assert_eq!(AmountHelper::check(42), 42);
    }

    #[test]
    fn stack_key_badge_and_short_name() {
        let item = StackKey::item("minecraft:iron_pickaxe");
        assert_eq!(item.short_name(), "iron_pickaxe");
        assert_eq!(item.badge(), "IP");
        let single = StackKey::item("minecraft:stick");
        assert_eq!(single.badge(), "ST");
        let fluid = StackKey::fluid("minecraft:water");
        assert_eq!(fluid.kind, StackKind::Fluid);
        assert_eq!(fluid.badge(), "WA");
    }

    #[test]
    fn format_number_and_get_draw_amount_match_upstream() {
        assert_eq!(format_number(3.0), "3");
        assert_eq!(format_number(2.5), "2.5");
        assert_eq!(format_number(1.26), "1.3");

        let item = StackKey::item("minecraft:iron_ingot");
        assert_eq!(get_draw_amount(&item, 0), "0");
        assert_eq!(get_draw_amount(&item, 999), "999");
        assert_eq!(get_draw_amount(&item, 1_000), "1K");
        assert_eq!(get_draw_amount(&item, 1_500), "1.5K");
        assert_eq!(get_draw_amount(&item, 1_000_000), "1M");
        assert_eq!(get_draw_amount(&item, 2_500_000), "2.5M");
        assert_eq!(get_draw_amount(&item, 1_000_000_000), "1G");
        assert_eq!(get_draw_amount(&item, 1_200_000_000), "1.2G");

        let fluid = StackKey::fluid("minecraft:water");
        assert_eq!(get_draw_amount(&fluid, 250), "250");
        assert_eq!(get_draw_amount(&fluid, 1_000), "1B");
        assert_eq!(get_draw_amount(&fluid, 1_500), "1.5B");
        assert_eq!(get_draw_amount(&fluid, 1_000_000), "1000B");
    }

    #[test]
    fn recipe_helper_binary_wire_roundtrip() {
        let plan = sample_plan();
        let encoded = plan.recipes.encode();
        let decoded = RecipeHelper::decode(&encoded).expect("valid wire payload");
        assert_eq!(decoded, plan.recipes);

        // Large amounts test VarLong multi-byte encoding
        let big = RecipeHelper {
            output: GenericStack::item("ae2:singularity", 9_000_000_000),
            recipes: vec![PatternRecipe {
                inputs: vec![GenericStack::fluid("minecraft:water", 123_456_789)],
                outputs: vec![GenericStack::item("ae2:singularity", 1)],
                times: 9_000_000_000,
            }],
        };
        assert_eq!(RecipeHelper::decode(&big.encode()).unwrap(), big);

        // Truncated payload must error cleanly
        assert_eq!(RecipeHelper::decode(&encoded[..3]), Err(WireError::UnexpectedEof));
        // Invalid stack kind byte must error cleanly
        assert_eq!(RecipeHelper::decode(&[9]), Err(WireError::InvalidStackKind(9)));
    }

    #[test]
    fn build_tree_loose_layout_and_amounts() {
        let plan = sample_plan();
        let mgr = CraftingTreeBuilder::build(&plan, false, false).expect("tree builds");
        assert!(!mgr.now_mode);
        assert_eq!(mgr.total_nodes(), 7);
        assert_eq!(mgr.missing_nodes(), 1);

        let root_id = mgr.root.unwrap();
        let root = &mgr.nodes[root_id];
        assert_eq!(root.stack.what.id, "minecraft:iron_pickaxe");
        assert_eq!(root.amount, 2);
        assert_eq!(root.amount_helper.craft_amount, 2);
        assert_eq!(root.point, Point::new(1, 1));

        // Ensure raw_iron is missing 3 (need 4, stored 1)
        let raw_iron = mgr.nodes.iter().find(|n| n.stack.what.id == "minecraft:raw_iron").unwrap();
        assert_eq!(raw_iron.amount, 4);
        assert_eq!(raw_iron.amount_helper.stored_amount, 1);
        assert_eq!(raw_iron.amount_helper.missing_amount, 3);
        assert!(mgr.max_x >= 3);
        assert!(mgr.max_y >= 4);
    }

    #[test]
    fn build_tree_compact_vs_loose_and_relayout() {
        let plan = sample_plan();
        let mut mgr = CraftingTreeBuilder::build(&plan, false, false).unwrap();
        let loose_max_x = mgr.max_x;
        let loose_root_pt = mgr.nodes[mgr.root.unwrap()].point;

        mgr.relayout(true);
        assert!(mgr.now_mode);
        let compact_root_pt = mgr.nodes[mgr.root.unwrap()].point;
        assert_eq!(compact_root_pt, Point::new(0, 0));
        assert!(mgr.max_x <= loose_max_x);
        assert_ne!(compact_root_pt, loose_root_pt);

        // No two real nodes may occupy the same grid point
        let mut seen = std::collections::BTreeSet::new();
        for (&pt, val) in &mgr.map {
            if let Some(id) = val {
                assert!(seen.insert(id), "duplicate node id at {pt:?}");
                assert_eq!(mgr.nodes[*id].point, pt);
            }
        }
        assert_eq!(seen.len(), 7);
    }

    #[test]
    fn missing_only_prunes_satisfied_branches() {
        let plan = sample_plan();
        let mgr = CraftingTreeBuilder::build(&plan, true, false).unwrap();
        assert_eq!(mgr.total_nodes(), 3); // pickaxe -> iron_ingot -> raw_iron
        assert_eq!(mgr.missing_nodes(), 1);
        let ids: Vec<&str> = mgr
            .nodes
            .iter()
            .filter(|n| mgr.map.values().any(|v| *v == Some(n.id)))
            .map(|n| n.stack.what.id.as_str())
            .collect();
        assert!(ids.contains(&"minecraft:iron_pickaxe"));
        assert!(ids.contains(&"minecraft:iron_ingot"));
        assert!(ids.contains(&"minecraft:raw_iron"));
        assert!(!ids.contains(&"minecraft:stick"));
        assert!(!ids.contains(&"minecraft:oak_log"));
    }

    #[test]
    fn missing_only_on_fully_satisfied_plan_returns_empty_root() {
        let mut plan = sample_plan();
        for e in &mut plan.entries {
            e.missing_amount = 0;
        }
        let mgr = CraftingTreeBuilder::build(&plan, true, false).unwrap();
        assert_eq!(mgr.root, None);
        assert_eq!(mgr.total_nodes(), 0);
        assert_eq!(mgr.render_text_tree(), "(empty crafting tree)");
    }

    #[test]
    fn cyclic_plan_terminates_safely_at_max_depth() {
        let plan = CraftingPlan {
            recipes: RecipeHelper {
                output: GenericStack::item("mod:loop_a", 1),
                recipes: vec![
                    PatternRecipe {
                        inputs: vec![GenericStack::item("mod:loop_b", 1)],
                        outputs: vec![GenericStack::item("mod:loop_a", 1)],
                        times: 1,
                    },
                    PatternRecipe {
                        inputs: vec![GenericStack::item("mod:loop_a", 1)],
                        outputs: vec![GenericStack::item("mod:loop_b", 1)],
                        times: 1,
                    },
                ],
            },
            entries: vec![
                PlanSummaryEntry {
                    what: StackKey::item("mod:loop_a"),
                    missing_amount: 0,
                    stored_amount: 0,
                    craft_amount: 1,
                },
                PlanSummaryEntry {
                    what: StackKey::item("mod:loop_b"),
                    missing_amount: 0,
                    stored_amount: 0,
                    craft_amount: 1,
                },
            ],
        };
        let mgr = CraftingTreeBuilder::build(&plan, false, true).expect("terminates");
        assert!(mgr.total_nodes() <= rules::MAX_TREE_DEPTH + 1);
    }

    #[test]
    fn ceiling_division_for_partial_pattern_outputs() {
        // Need 5 sticks, recipe outputs 4 -> must craft 2 times (producing 8, 4 planks needed)
        let plan = CraftingPlan {
            recipes: RecipeHelper {
                output: GenericStack::item("minecraft:stick", 5),
                recipes: vec![PatternRecipe {
                    inputs: vec![GenericStack::item("minecraft:oak_planks", 2)],
                    outputs: vec![GenericStack::item("minecraft:stick", 4)],
                    times: 2,
                }],
            },
            entries: vec![
                PlanSummaryEntry {
                    what: StackKey::item("minecraft:stick"),
                    missing_amount: 0,
                    stored_amount: 0,
                    craft_amount: 8,
                },
                PlanSummaryEntry {
                    what: StackKey::item("minecraft:oak_planks"),
                    missing_amount: 1,
                    stored_amount: 3,
                    craft_amount: 0,
                },
            ],
        };
        let mgr = CraftingTreeBuilder::build(&plan, false, false).unwrap();
        let root = &mgr.nodes[mgr.root.unwrap()];
        assert_eq!(root.amount_helper.craft_amount, 8);
        let planks = mgr.nodes.iter().find(|n| n.stack.what.id == "minecraft:oak_planks").unwrap();
        assert_eq!(planks.amount, 4);
        assert_eq!(planks.amount_helper.stored_amount, 3);
        assert_eq!(planks.amount_helper.missing_amount, 1);
    }

    #[test]
    fn tooltip_branching_for_root_intermediate_and_leaf() {
        let plan = sample_plan();
        let mgr = CraftingTreeBuilder::build(&plan, false, false).unwrap();
        let root_key = &plan.recipes.output.what;

        let root_tip = node_tooltip_lines(&mgr, mgr.root.unwrap(), root_key);
        assert_eq!(root_tip, vec!["minecraft:iron_pickaxe", "Output: 2"]);

        let mid = mgr.nodes.iter().find(|n| n.stack.what.id == "minecraft:iron_ingot").unwrap();
        let mid_tip = node_tooltip_lines(&mgr, mid.id, root_key);
        assert!(mid_tip.contains(&"Use: 6".to_owned()));
        assert!(mid_tip.contains(&"Info:".to_owned()));
        assert!(mid_tip.contains(&"Crafting: 4".to_owned()));

        let leaf = mgr.nodes.iter().find(|n| n.stack.what.id == "minecraft:raw_iron").unwrap();
        let leaf_tip = node_tooltip_lines(&mgr, leaf.id, root_key);
        assert!(leaf_tip.contains(&"Need: 4".to_owned()));
        assert!(leaf_tip.contains(&"Stored: 1".to_owned()));
        assert!(leaf_tip.contains(&"Missing: 3".to_owned()));
    }

    #[test]
    fn viewport_zoom_pan_reset_hit_test_and_navigation() {
        let plan = sample_plan();
        let mgr = CraftingTreeBuilder::build(&plan, false, false).unwrap();
        let mut vp = Viewport::default();

        // Outside area ignored
        assert!(!vp.on_scroll(0.0, 0.0, 5.0));
        assert!(!vp.on_drag(0.0, 0.0, 0, 10.0, 10.0));

        // Zoom clamping
        assert!(vp.on_scroll(50.0, 50.0, -50.0));
        assert!((vp.scroll - layout::MIN_SCROLL).abs() < 1e-5);
        // Low scroll accelerates drag by 2.5x
        let ox0 = vp.output_x;
        assert!(vp.on_drag(50.0, 50.0, 0, 10.0, 0.0));
        assert_eq!(vp.output_x, ox0 + 25);

        assert!(vp.on_scroll(50.0, 50.0, 200.0));
        assert!((vp.scroll - layout::MAX_SCROLL).abs() < 1e-5);
        vp.reset();
        assert_eq!(vp.scroll, 1.0);
        assert_eq!(vp.output_x, layout::OUTPUT_X);
        assert_eq!(vp.output_y, layout::OUTPUT_Y);

        // Verify layout constants and lookup helpers match upstream screen JSONs
        let root_id = mgr.root.unwrap();
        assert_eq!(rules::CONFIG_FILE, "ae2ct-client.toml");
        assert_eq!((layout::SCREEN_W, layout::SCREEN_H), (350.0, 230.0));
        assert_eq!((layout::SETTING_W, layout::SETTING_H), (200.0, 216.0));
        assert_eq!(mgr.node_id_at(Point::new(1, 1)), Some(root_id));
        assert_eq!(mgr.node_at(Point::new(1, 1)).unwrap().stack.what.id, "minecraft:iron_pickaxe");

        // Hit test root node at (1, 1): x = 20 + 30 = 50, y = 30 + 30 = 60
        assert_eq!(vp.hit_test_grid(58.0, 68.0), Some(Point::new(1, 1)));
        assert_eq!(vp.hit_test_grid(49.0, 68.0), None);

        // Arrow navigation: Down -> Right -> Left -> Up
        let first_child = vp.navigate(&mgr, NavDir::Down).unwrap();
        assert_eq!(first_child, mgr.nodes[root_id].sub_nodes[0]);
        let second_child = vp.navigate(&mgr, NavDir::Right).unwrap();
        assert_eq!(second_child, mgr.nodes[root_id].sub_nodes[1]);
        let back_first = vp.navigate(&mgr, NavDir::Left).unwrap();
        assert_eq!(back_first, first_child);
        let back_root = vp.navigate(&mgr, NavDir::Up).unwrap();
        assert_eq!(back_root, root_id);
    }

    #[test]
    fn render_tree_png_produces_valid_rgba_png_structure() {
        let plan = sample_plan();
        let mgr = CraftingTreeBuilder::build(&plan, false, true).unwrap();
        let png_no_count = render_tree_png(&mgr, false);
        let png_with_count = render_tree_png(&mgr, true);

        // Standard PNG signature
        assert_eq!(&png_no_count[..8], &[137, 80, 78, 71, 13, 10, 26, 10]);
        assert_eq!(&png_no_count[12..16], b"IHDR");
        assert_eq!(png_no_count[25], 6); // RGBA
        assert_eq!(&png_no_count[png_no_count.len() - 8..png_no_count.len() - 4], b"IEND");

        // Verify IHDR dimensions match cell spacing
        let w = u32::from_be_bytes(png_no_count[16..20].try_into().unwrap());
        let h = u32::from_be_bytes(png_no_count[20..24].try_into().unwrap());
        assert_eq!(w, (mgr.max_x.max(1) * 110 + 20) as u32);
        assert_eq!(h, (mgr.max_y.max(1) * 110 + 20) as u32);

        // Different pixels when count labels are enabled
        assert_ne!(png_no_count, png_with_count);

        // Verify CRC32 of every PNG chunk
        let mut pos = 8usize;
        let mut saw_iend = false;
        while pos < png_no_count.len() {
            let len = u32::from_be_bytes(png_no_count[pos..pos + 4].try_into().unwrap()) as usize;
            let ctype = &png_no_count[pos + 4..pos + 8];
            let data = &png_no_count[pos + 8..pos + 8 + len];
            let stored_crc = u32::from_be_bytes(
                png_no_count[pos + 8 + len..pos + 12 + len].try_into().unwrap(),
            );
            let mut crc = 0xFFFF_FFFFu32;
            for &b in ctype.iter().chain(data.iter()) {
                crc ^= u32::from(b);
                for _ in 0..8 {
                    let mask = (crc & 1).wrapping_neg();
                    crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
                }
            }
            assert_eq!(!crc, stored_crc, "CRC mismatch on chunk {:?}", std::str::from_utf8(ctype));
            if ctype == b"IEND" {
                saw_iend = true;
            }
            pos += 12 + len;
        }
        assert!(saw_iend);
    }

    #[test]
    fn wire_codec_rejects_overlong_varint_and_varlong_without_panicking() {
        // 6-byte continuation VarInt in string length field must return VarIntTooLong (not panic)
        let mut bad_varint = vec![0u8]; // StackKind::Item
        bad_varint.extend_from_slice(&[0x80, 0x80, 0x80, 0x80, 0x80, 0x01]);
        assert_eq!(RecipeHelper::decode(&bad_varint), Err(WireError::VarIntTooLong));

        // 11-byte continuation VarLong in stack amount field must return VarIntTooLong (not panic)
        let mut bad_varlong = vec![0u8, 1u8, b'a']; // Item, id len=1, "a"
        bad_varlong.extend_from_slice(&[0x80; 10]);
        bad_varlong.push(0x01);
        assert_eq!(RecipeHelper::decode(&bad_varlong), Err(WireError::VarIntTooLong));

        // Negative string length
        let mut neg_len = vec![0u8];
        neg_len.extend_from_slice(&[0xFF, 0xFF, 0xFF, 0xFF, 0x0F]); // -1 as VarInt
        assert_eq!(RecipeHelper::decode(&neg_len), Err(WireError::NegativeLength(-1)));

        // Invalid UTF-8 in stack id
        let bad_utf8 = vec![0u8, 2u8, 0xFF, 0xFE, 1u8];
        assert_eq!(RecipeHelper::decode(&bad_utf8), Err(WireError::InvalidUtf8));
    }

    #[test]
    fn cyclic_plan_root_tooltip_does_not_misclassify_child_as_root() {
        let plan = CraftingPlan {
            recipes: RecipeHelper {
                output: GenericStack::item("mod:loop_a", 1),
                recipes: vec![
                    PatternRecipe {
                        inputs: vec![GenericStack::item("mod:loop_b", 1)],
                        outputs: vec![GenericStack::item("mod:loop_a", 1)],
                        times: 1,
                    },
                    PatternRecipe {
                        inputs: vec![GenericStack::item("mod:loop_a", 1)],
                        outputs: vec![GenericStack::item("mod:loop_b", 1)],
                        times: 1,
                    },
                ],
            },
            entries: vec![
                PlanSummaryEntry {
                    what: StackKey::item("mod:loop_a"),
                    missing_amount: 0,
                    stored_amount: 0,
                    craft_amount: 1,
                },
                PlanSummaryEntry {
                    what: StackKey::item("mod:loop_b"),
                    missing_amount: 0,
                    stored_amount: 0,
                    craft_amount: 1,
                },
            ],
        };
        let mgr = CraftingTreeBuilder::build(&plan, false, true).unwrap();
        let root_id = mgr.root.unwrap();
        let root_key = &plan.recipes.output.what;
        let root_tip = node_tooltip_lines(&mgr, root_id, root_key);
        assert_eq!(root_tip, vec!["mod:loop_a", "Output: 1"]);

        // Descendant with the same item id must NOT be formatted as Root
        let child_loop_a = mgr
            .nodes
            .iter()
            .find(|n| n.id != root_id && n.stack.what.id == "mod:loop_a")
            .unwrap();
        let child_tip = node_tooltip_lines(&mgr, child_loop_a.id, root_key);
        assert!(
            child_tip.iter().any(|l| l.starts_with("Use:") || l.starts_with("Need:")),
            "expected non-root tooltip for cyclic descendant, got {child_tip:?}"
        );
    }

    #[test]
    fn compact_and_loose_layouts_never_overlap_on_wide_tree() {
        let plan = CraftingPlan {
            recipes: RecipeHelper {
                output: GenericStack::item("mod:root", 1),
                recipes: vec![
                    PatternRecipe {
                        inputs: vec![
                            GenericStack::item("mod:a", 1),
                            GenericStack::item("mod:b", 1),
                            GenericStack::item("mod:c", 1),
                        ],
                        outputs: vec![GenericStack::item("mod:root", 1)],
                        times: 1,
                    },
                    PatternRecipe {
                        inputs: vec![
                            GenericStack::item("mod:a1", 1),
                            GenericStack::item("mod:a2", 1),
                        ],
                        outputs: vec![GenericStack::item("mod:a", 1)],
                        times: 1,
                    },
                    PatternRecipe {
                        inputs: vec![
                            GenericStack::item("mod:b1", 1),
                            GenericStack::item("mod:b2", 1),
                        ],
                        outputs: vec![GenericStack::item("mod:b", 1)],
                        times: 1,
                    },
                ],
            },
            entries: vec![PlanSummaryEntry {
                what: StackKey::item("mod:root"),
                missing_amount: 0,
                stored_amount: 0,
                craft_amount: 1,
            }],
        };

        for compact in [false, true] {
            let mgr = CraftingTreeBuilder::build(&plan, false, compact).unwrap();
            assert_eq!(mgr.total_nodes(), 8);
            let mut seen = std::collections::BTreeSet::new();
            for (&pt, val) in &mgr.map {
                if let Some(id) = val {
                    assert!(seen.insert(id), "duplicate node {id} at {pt:?} (compact={compact})");
                    assert_eq!(mgr.nodes[*id].point, pt);
                }
            }
            assert_eq!(seen.len(), 8);
        }
    }

    #[test]
    fn shared_leaf_missing_amount_is_split_across_branches() {
        // Two sibling crafts both consume 3 raw_iron (6 total), plan reports 4 missing
        let plan = CraftingPlan {
            recipes: RecipeHelper {
                output: GenericStack::item("mod:bundle", 1),
                recipes: vec![
                    PatternRecipe {
                        inputs: vec![
                            GenericStack::item("mod:part_a", 1),
                            GenericStack::item("mod:part_b", 1),
                        ],
                        outputs: vec![GenericStack::item("mod:bundle", 1)],
                        times: 1,
                    },
                    PatternRecipe {
                        inputs: vec![GenericStack::item("minecraft:raw_iron", 3)],
                        outputs: vec![GenericStack::item("mod:part_a", 1)],
                        times: 1,
                    },
                    PatternRecipe {
                        inputs: vec![GenericStack::item("minecraft:raw_iron", 3)],
                        outputs: vec![GenericStack::item("mod:part_b", 1)],
                        times: 1,
                    },
                ],
            },
            entries: vec![
                PlanSummaryEntry {
                    what: StackKey::item("mod:bundle"),
                    missing_amount: 0,
                    stored_amount: 0,
                    craft_amount: 1,
                },
                PlanSummaryEntry {
                    what: StackKey::item("mod:part_a"),
                    missing_amount: 0,
                    stored_amount: 0,
                    craft_amount: 1,
                },
                PlanSummaryEntry {
                    what: StackKey::item("mod:part_b"),
                    missing_amount: 0,
                    stored_amount: 0,
                    craft_amount: 1,
                },
                PlanSummaryEntry {
                    what: StackKey::item("minecraft:raw_iron"),
                    missing_amount: 4,
                    stored_amount: 2,
                    craft_amount: 0,
                },
            ],
        };
        let mgr = CraftingTreeBuilder::build(&plan, false, true).unwrap();
        let leaves: Vec<_> = mgr
            .nodes
            .iter()
            .filter(|n| n.stack.what.id == "minecraft:raw_iron")
            .collect();
        assert_eq!(leaves.len(), 2);
        assert_eq!(leaves[0].amount_helper.missing_amount, 3);
        assert_eq!(leaves[0].amount_helper.stored_amount, 0);
        assert_eq!(leaves[1].amount_helper.missing_amount, 1);
        assert_eq!(leaves[1].amount_helper.stored_amount, 2);
    }

    #[test]
    fn empty_tree_png_renders_safe_minimum_dimensions() {
        let mut plan = sample_plan();
        for e in &mut plan.entries {
            e.missing_amount = 0;
        }
        let mgr = CraftingTreeBuilder::build(&plan, true, false).unwrap();
        let png = render_tree_png(&mgr, true);
        assert_eq!(&png[..8], &[137, 80, 78, 71, 13, 10, 26, 10]);
        let w = u32::from_be_bytes(png[16..20].try_into().unwrap());
        let h = u32::from_be_bytes(png[20..24].try_into().unwrap());
        assert_eq!((w, h), (130, 130));
    }
}
