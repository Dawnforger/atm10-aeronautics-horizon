#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn ids_and_tiers_match_original_mod() {
        assert!(is_valid_id(MOD_ID));
        assert!(is_valid_id(BLOCK_ENTITY_ID));
        assert!(is_valid_id(RECIPE_TYPE_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("Invalid:ID"));

        assert_eq!(TIERS.len(), 7);
        let expected = [
            ("cobblegengalore:block_gen_stone", 1),
            ("cobblegengalore:block_gen_copper", 2),
            ("cobblegengalore:block_gen_iron", 4),
            ("cobblegengalore:block_gen_gold", 8),
            ("cobblegengalore:block_gen_emerald", 16),
            ("cobblegengalore:block_gen_diamond", 32),
            ("cobblegengalore:block_gen_netherite", 64),
        ];
        for (id, mult) in expected {
            assert_eq!(modifier_for_block(id), mult, "tier multiplier mismatch for {id}");
            assert!(tier_by_id(id).is_some());
        }
        assert_eq!(modifier_for_block("minecraft:stone"), 1);
    }

    #[test]
    fn builtin_recipes_count_and_contents() {
        let recipes = builtin_recipes();
        assert_eq!(recipes.len(), 23);

        let vanilla = recipes.iter().filter(|r| r.result_item.starts_with("minecraft:")).count();
        assert_eq!(vanilla, 14);

        let stone = recipes.iter().find(|r| r.id.ends_with("/stone")).unwrap();
        assert!(stone.consume_left);
        assert!(!stone.consume_right);
        assert_eq!(stone.modifier.as_deref(), Some("minecraft:stone"));
        assert_eq!(stone.speed, 1.0);

        let obsidian = recipes.iter().find(|r| r.id.ends_with("/obsidian")).unwrap();
        assert!(!obsidian.consume_left);
        assert!(obsidian.consume_right);
        assert_eq!(obsidian.modifier.as_deref(), Some("minecraft:obsidian"));

        let cobble = recipes.iter().find(|r| r.id.ends_with("/cobblestone")).unwrap();
        assert_eq!(cobble.speed, 2.0);
        assert!(cobble.modifier.is_none());
    }

    #[test]
    fn bidirectional_matching_and_flowing_fluids() {
        let recipes = builtin_recipes();
        let m1 = match_recipe(&recipes, "minecraft:water", "minecraft:lava", "minecraft:grass_block").unwrap();
        assert_eq!(m1.result_item, "minecraft:cobblestone");

        // Swapped sides must match identically
        let m2 = match_recipe(&recipes, "minecraft:lava", "minecraft:water", "minecraft:grass_block").unwrap();
        assert_eq!(m2.result_item, "minecraft:cobblestone");

        // Flowing fluid variants normalize to source fluid
        let m3 = match_recipe(&recipes, "minecraft:flowing_water", "minecraft:flowing_lava", "minecraft:air").unwrap();
        assert_eq!(m3.result_item, "minecraft:cobblestone");

        // Basalt & cobbled deepslate & mud
        assert_eq!(
            match_recipe(&recipes, "minecraft:blue_ice", "minecraft:lava", "minecraft:air")
                .unwrap()
                .result_item,
            "minecraft:basalt"
        );
        assert_eq!(
            match_recipe(&recipes, "minecraft:lava", "minecraft:packed_ice", "minecraft:air")
                .unwrap()
                .result_item,
            "minecraft:cobbled_deepslate"
        );
        assert_eq!(
            match_recipe(&recipes, "minecraft:dirt", "minecraft:water", "minecraft:air")
                .unwrap()
                .result_item,
            "minecraft:mud"
        );
    }

    #[test]
    fn modifier_specificity_beats_wildcard_recipe() {
        let recipes = builtin_recipes();
        // Water + lava with stone underneath must produce stone, not cobblestone!
        let m_stone = match_recipe(&recipes, "minecraft:water", "minecraft:lava", "minecraft:stone").unwrap();
        assert_eq!(m_stone.result_item, "minecraft:stone");

        let m_obs = match_recipe(&recipes, "minecraft:water", "minecraft:lava", "minecraft:obsidian").unwrap();
        assert_eq!(m_obs.result_item, "minecraft:obsidian");

        let m_andesite = match_recipe(&recipes, "minecraft:lava", "minecraft:water", "minecraft:andesite").unwrap();
        assert_eq!(m_andesite.result_item, "minecraft:andesite");

        let m_end = match_recipe(&recipes, "minecraft:water", "minecraft:lava", "minecraft:end_stone").unwrap();
        assert_eq!(m_end.result_item, "minecraft:end_stone");

        let m_nether = match_recipe(&recipes, "minecraft:lava", "minecraft:lava", "minecraft:netherrack").unwrap();
        assert_eq!(m_nether.result_item, "minecraft:netherrack");

        let m_black = match_recipe(&recipes, "minecraft:lava", "minecraft:lava", "minecraft:blackstone").unwrap();
        assert_eq!(m_black.result_item, "minecraft:blackstone");

        // Cross-mod recipe resolves properly when mod block is present
        let m_kivi = match_recipe(&recipes, "minecraft:water", "minecraft:lava", "xycraft_world:kivi").unwrap();
        assert_eq!(m_kivi.result_item, "xycraft_world:kivi");
    }

    #[test]
    fn neighbor_axis_priority_and_orientation() {
        let recipes = builtin_recipes();
        // North/South takes precedence over East/West
        let ns = select_neighbor_recipe(
            &recipes,
            "minecraft:water",
            "minecraft:lava",
            "minecraft:blue_ice",
            "minecraft:lava",
            "minecraft:stone",
        )
        .unwrap();
        assert_eq!(ns.axis, HorizontalAxis::NorthSouth);
        assert!(ns.first_is_left);
        assert_eq!(ns.recipe.result_item, "minecraft:stone");

        // Swapped orientation on N/S reports first_is_left = false
        let ns_swap = select_neighbor_recipe(
            &recipes,
            "minecraft:lava",
            "minecraft:water",
            "minecraft:air",
            "minecraft:air",
            "minecraft:obsidian",
        )
        .unwrap();
        assert_eq!(ns_swap.axis, HorizontalAxis::NorthSouth);
        assert!(!ns_swap.first_is_left);
        assert_eq!(ns_swap.recipe.result_item, "minecraft:obsidian");

        // Falls back to East/West when N/S has no match
        let ew = select_neighbor_recipe(
            &recipes,
            "minecraft:air",
            "minecraft:air",
            "minecraft:lava",
            "minecraft:packed_ice",
            "minecraft:air",
        )
        .unwrap();
        assert_eq!(ew.axis, HorizontalAxis::EastWest);
        assert!(!ew.first_is_left);
        assert_eq!(ew.recipe.result_item, "minecraft:cobbled_deepslate");

        // No match
        assert!(select_neighbor_recipe(
            &recipes,
            "minecraft:air",
            "minecraft:air",
            "minecraft:stone",
            "minecraft:dirt",
            "minecraft:air"
        )
        .is_none());
    }

    #[test]
    fn output_count_scales_and_clamps_to_max_stack() {
        let recipes = builtin_recipes();
        let cobble = recipes.iter().find(|r| r.id.ends_with("/cobblestone")).unwrap();
        assert_eq!(cobble.output_count(1, 64), 2); // stone tier * speed 2.0
        assert_eq!(cobble.output_count(2, 64), 4);
        assert_eq!(cobble.output_count(4, 64), 8);
        assert_eq!(cobble.output_count(8, 64), 16);
        assert_eq!(cobble.output_count(16, 64), 32);
        assert_eq!(cobble.output_count(32, 64), 64);
        assert_eq!(cobble.output_count(64, 64), 64); // clamped to stack limit

        let obsidian = recipes.iter().find(|r| r.id.ends_with("/obsidian")).unwrap();
        assert_eq!(obsidian.output_count(1, 64), 1);
        assert_eq!(obsidian.output_count(64, 64), 64);
    }

    #[test]
    fn consume_available_respects_consumed_sides() {
        assert_eq!(consume_available(16, false, 0, false, 0), 16);
        assert_eq!(consume_available(16, true, 3, false, 0), 3);
        assert_eq!(consume_available(16, false, 0, true, 1), 1);
        assert_eq!(consume_available(16, true, 5, true, 2), 2);
        assert_eq!(consume_available(16, true, 0, true, 8), 0);
    }

    #[test]
    fn buffer_push_and_hand_extraction_match_original() {
        let mut buf = BufferState::default();
        assert!(buf.is_empty());
        assert!(buf.has_room(64));

        assert!(buf.push("minecraft:cobblestone", 20, 64));
        assert_eq!(buf.count, 20);
        assert!(buf.push("minecraft:cobblestone", 50, 64));
        assert_eq!(buf.count, 64);
        assert!(!buf.has_room(64));

        // Different item replaces buffer (matching original serverTick behavior)
        assert!(buf.push("minecraft:stone", 4, 64));
        assert_eq!(buf.item.as_deref(), Some("minecraft:stone"));
        assert_eq!(buf.count, 4);

        // Hand holds different item -> no transfer
        assert_eq!(
            buf.extract_for_hand(Some("minecraft:dirt"), 1, 64),
            ExtractOutcome::Nothing
        );
        assert_eq!(buf.count, 4);

        // Hand holds matching item with partial room
        let out = buf.extract_for_hand(Some("minecraft:stone"), 62, 64);
        assert_eq!(
            out,
            ExtractOutcome::Moved {
                item: "minecraft:stone".into(),
                moved: 2,
                new_hand_count: 64
            }
        );
        assert_eq!(buf.count, 2);

        // Empty hand takes remainder
        let out2 = buf.extract_for_hand(None, 0, 64);
        assert_eq!(
            out2,
            ExtractOutcome::Moved {
                item: "minecraft:stone".into(),
                moved: 2,
                new_hand_count: 2
            }
        );
        assert!(buf.is_empty());
    }

    #[test]
    fn tick_decision_schedule() {
        assert_eq!(
            decide_tick(1, 20, true),
            TickDecision { produce: false, push_up: false, recheck_idle: false }
        );
        assert_eq!(
            decide_tick(20, 20, true),
            TickDecision { produce: true, push_up: true, recheck_idle: false }
        );
        assert_eq!(
            decide_tick(20, 20, false),
            TickDecision { produce: false, push_up: true, recheck_idle: false }
        );
        assert_eq!(
            decide_tick(113, 20, false),
            TickDecision { produce: false, push_up: false, recheck_idle: true }
        );
        // tickRate == 0 pauses production/push without panicking on modulo
        assert_eq!(
            decide_tick(20, 0, true),
            TickDecision { produce: false, push_up: false, recheck_idle: false }
        );
    }

    #[test]
    fn parse_and_merge_datapack_recipe_json() {
        let json = r#"{
            "type": "cobblegengalore:blockgen",
            "result": { "id": "minecraft:sand", "count": 2 },
            "speed": 1.5,
            "left": { "Name": "minecraft:water" },
            "right": { "Name": "minecraft:gravel" },
            "modifier": { "Name": "minecraft:sandstone" },
            "consumeRight": true
        }"#;
        let parsed = parse_blockgen_recipe_json("pack:sand", json).expect("valid recipe");
        assert_eq!(parsed.result_item, "minecraft:sand");
        assert_eq!(parsed.result_count, 2);
        assert_eq!(parsed.speed, 1.5);
        assert_eq!(parsed.left.as_deref(), Some("minecraft:water"));
        assert_eq!(parsed.right.as_deref(), Some("minecraft:gravel"));
        assert_eq!(parsed.modifier.as_deref(), Some("minecraft:sandstone"));
        assert!(!parsed.consume_left);
        assert!(parsed.consume_right);

        let merged = merge_recipes(builtin_recipes(), vec![parsed]);
        assert_eq!(merged.len(), 24);
    }

    #[test]
    fn tier_ingredients_and_tooltip_match_upstream() {
        let expected_ingredients = [
            ("block_gen_stone", "minecraft:smooth_stone"),
            ("block_gen_copper", "minecraft:copper_ingot"),
            ("block_gen_iron", "minecraft:iron_ingot"),
            ("block_gen_gold", "minecraft:gold_ingot"),
            ("block_gen_emerald", "minecraft:emerald"),
            ("block_gen_diamond", "minecraft:diamond"),
            ("block_gen_netherite", "minecraft:netherite_ingot"),
        ];
        for (tier, (name, ing)) in TIERS.iter().zip(expected_ingredients) {
            assert_eq!(tier.name, name);
            assert_eq!(tier.ingredient, ing, "ingredient mismatch for {name}");
            assert_eq!(format_rate_tooltip(tier.modifier), format!("Speed modifier: {}", tier.modifier));
        }
    }

    #[test]
    fn json_parser_ignores_nested_keys_and_rejects_invalid_inputs() {
        let nested = r#"{
            "type": "cobblegengalore:blockgen",
            "left": { "Name": "minecraft:water", "Properties": { "speed": 999 } },
            "right": { "Name": "minecraft:lava" },
            "result": { "id": "minecraft:cobblestone" },
            "speed": 3
        }"#;
        let parsed = parse_blockgen_recipe_json("pack:nested", nested).expect("valid nested");
        assert_eq!(parsed.speed, 3.0);
        assert_eq!(parsed.result_count, 1);

        assert!(parse_blockgen_recipe_json("pack:bad_speed", r#"{"result":{"id":"minecraft:stone"},"speed":-2}"#).is_none());
        assert!(parse_blockgen_recipe_json("pack:bad_id", r#"{"result":{"id":"BAD ID"}}"#).is_none());
        assert!(parse_blockgen_recipe_json("pack:not_obj", r#"["array"]"#).is_none());
    }

    #[test]
    fn tick_rate_arg_validation_and_buffer_edges() {
        assert_eq!(parse_tick_rate_arg(0), Some(0));
        assert_eq!(parse_tick_rate_arg(20), Some(20));
        assert_eq!(parse_tick_rate_arg(MAX_TICK_RATE as i64), Some(MAX_TICK_RATE));
        assert_eq!(parse_tick_rate_arg(-1), None);
        assert_eq!(parse_tick_rate_arg((MAX_TICK_RATE + 1) as i64), None);

        let mut buf = BufferState::default();
        assert!(!buf.push("minecraft:snowball", 0, 16));
        assert!(buf.push("minecraft:snowball", 20, 16));
        assert_eq!(buf.count, 16);
        assert!(!buf.has_room(16));
        assert_eq!(buf.extract_for_hand(Some("minecraft:snowball"), 16, 16), ExtractOutcome::Nothing);
        assert_eq!(
            buf.extract_for_hand(Some("minecraft:snowball"), 10, 16),
            ExtractOutcome::Moved { item: "minecraft:snowball".into(), moved: 6, new_hand_count: 16 }
        );
        assert_eq!(buf.count, 10);
    }
}
