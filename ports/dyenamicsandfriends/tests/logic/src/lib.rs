#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;
    use std::collections::{BTreeMap, BTreeSet};

    #[test]
    fn mod_id_and_all_generated_ids_are_valid_and_unique() {
        assert!(is_valid_id(MOD_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("Bad:ID"));

        let blocks = all_blocks();
        assert_eq!(blocks.len(), 936);
        let mut seen = BTreeSet::new();
        for b in &blocks {
            assert!(is_valid_id(&b.id), "invalid block id: {}", b.id);
            assert!(b.id.starts_with("dyenamicsandfriends:"), "wrong ns: {}", b.id);
            assert!(b.template.starts_with("minecraft:"), "non-vanilla template: {}", b.template);
            assert!(seen.insert(b.id.clone()), "duplicate block id: {}", b.id);
            assert!(b.light <= 15, "light > 15 on {}", b.id);
            assert!(
                !matches!(
                    b.sounds,
                    "minecraft:metal" | "minecraft:wood" | "minecraft:wool" | "minecraft:grass"
                ),
                "sound group instead of block id on {}: {}",
                b.id,
                b.sounds
            );
        }

        let items = all_items();
        assert_eq!(items.len(), 18);
        for item in &items {
            assert!(is_valid_id(&item.id), "invalid item id: {}", item.id);
            assert!(item.id.starts_with("dyenamicsandfriends:"));
            assert!(seen.insert(item.id.clone()), "duplicate id across block/item: {}", item.id);
        }
    }

    #[test]
    fn exact_18_colors_ids_and_light_emission() {
        assert_eq!(DyenamicColor::ALL.len(), 18);
        for (idx, color) in DyenamicColor::ALL.iter().enumerate() {
            assert_eq!(color.id_num(), 16 + idx as u8);
            assert_eq!(DyenamicColor::from_name(color.as_str()), Some(*color));
            assert_eq!(
                DyenamicColor::from_name(&color.as_str().to_ascii_uppercase()),
                Some(*color)
            );
            assert_eq!(
                DyenamicColor::from_dye_item_id(&color.dye_item_id()),
                Some(*color)
            );
        }
        assert_eq!(DyenamicColor::Fluorescent.light_level(), 15);
        assert_eq!(DyenamicColor::Cherenkov.light_level(), 8);
        assert_eq!(DyenamicColor::Amber.light_level(), 0);
        assert_eq!(DyenamicColor::Peach.color_rgb(), 0xbf9873);
        assert_eq!(DyenamicColor::Conifer.color_rgb(), 0xbada55);
        assert_eq!(DyenamicColor::from_name("unknown"), None);
        assert_eq!(DyenamicColor::from_dye_item_id("minecraft:red_dye"), None);
    }

    #[test]
    fn compat_module_block_and_item_counts_match_all_blocks() {
        assert_eq!(CompatModule::ALL.len(), 12);
        let blocks = all_blocks();
        let items = all_items();
        for module in CompatModule::ALL {
            let bcount = blocks.iter().filter(|b| b.module == module).count();
            assert_eq!(
                bcount,
                module.blocks_per_color() * 18,
                "block count mismatch for {}",
                module.mod_id()
            );
            let icount = items.iter().filter(|i| i.module == module).count();
            assert_eq!(
                icount,
                module.items_per_color() * 18,
                "item count mismatch for {}",
                module.mod_id()
            );
        }
    }

    #[test]
    fn luminax_and_color_light_levels_follow_upstream_rules() {
        let blocks = all_blocks();
        for b in &blocks {
            if b.module == CompatModule::Luminax {
                if b.path.starts_with("luminax_dim_") {
                    assert_eq!(b.light, 0, "dim luminax should emit 0: {}", b.id);
                } else {
                    assert_eq!(b.light, 15, "bright luminax should emit 15: {}", b.id);
                }
            } else if b.variant == "tinted_borderless_glass" {
                assert_eq!(b.light, 0);
                assert!(b.occludes);
            } else if b.color == DyenamicColor::Fluorescent
                && !(b.module == CompatModule::ProductiveMetalworks && b.variant != "fire_bricks")
            {
                assert_eq!(b.light, 15, "fluorescent should emit 15: {}", b.id);
            }
        }
    }

    #[test]
    fn elevator_search_up_down_color_matching_and_headroom() {
        let mut column = BTreeMap::new();
        column.insert(10, "dyenamicsandfriends:elevatorid_amber_elevator");
        column.insert(15, "dyenamicsandfriends:elevatorid_rose_elevator"); // wrong color
        column.insert(20, "dyenamicsandfriends:elevatorid_amber_elevator"); // blocked headroom at 21
        column.insert(21, "minecraft:stone");
        column.insert(25, "dyenamicsandfriends:elevatorid_amber_elevator"); // valid!
        column.insert(50, "dyenamicsandfriends:elevatorid_amber_elevator"); // beyond max dist 20
        column.insert(2, "dyenamicsandfriends:elevatorid_amber_elevator"); // valid down

        let get_b = |y: i32| column.get(&y).map(|s| s.to_string());
        let is_free = |y: i32| !matches!(column.get(&y), Some(&"minecraft:stone"));

        assert_eq!(
            parse_elevator_block("dyenamicsandfriends:elevatorid_amber_elevator"),
            Some(DyenamicColor::Amber)
        );
        assert_eq!(parse_elevator_block("minecraft:white_wool"), None);

        // Up skips wrong color (15) and blocked headroom (20) to land on 25
        assert_eq!(
            find_elevator_destination(10, DyenamicColor::Amber, ElevatorDir::Up, 20, get_b, is_free),
            Some(25)
        );
        // Up from 25 cannot reach 50 (distance 25 > 20)
        assert_eq!(
            find_elevator_destination(25, DyenamicColor::Amber, ElevatorDir::Up, 20, get_b, is_free),
            None
        );
        // Down from 10 reaches 2
        assert_eq!(
            find_elevator_destination(10, DyenamicColor::Amber, ElevatorDir::Down, 20, get_b, is_free),
            Some(2)
        );
        // Zero range returns None
        assert_eq!(
            find_elevator_destination(10, DyenamicColor::Amber, ElevatorDir::Up, 0, get_b, is_free),
            None
        );
    }

    #[test]
    fn dye_interactions_cover_create_sails_seats_and_cfb_appliances() {
        // Parent Create sails DO consume dye (CreateCompat.playerRightClick)
        assert_eq!(
            dye_interaction("create:white_sail", "dyenamics:cherenkov_dye"),
            Some(("dyenamicsandfriends:create_cherenkov_sail".to_string(), true))
        );
        assert_eq!(
            dye_interaction("create:sail_frame", "dyenamics:cherenkov_dye"),
            None
        );
        assert_eq!(
            dye_interaction(
                "dyenamicsandfriends:create_amber_sail",
                "dyenamics:amber_dye"
            ),
            None
        );
        // Dyenamics sails do NOT consume dye (DyenamicsSailBlock.useItemOn)
        assert_eq!(
            dye_interaction(
                "dyenamicsandfriends:create_amber_sail",
                "dyenamics:mint_dye"
            ),
            Some(("dyenamicsandfriends:create_mint_sail".to_string(), false))
        );

        // Create seats (do NOT consume dye)
        assert_eq!(
            dye_interaction("create:red_seat", "dyenamics:lavender_dye"),
            Some(("dyenamicsandfriends:create_lavender_seat".to_string(), false))
        );

        // Cooking for Blockheads (DOES consume dye; kitchen_floor is crafting-only)
        assert_eq!(
            dye_interaction("cookingforblockheads:oven", "dyenamics:navy_dye"),
            Some((
                "dyenamicsandfriends:cookingforblockheads_navy_oven".to_string(),
                true
            ))
        );
        assert_eq!(
            dye_interaction("cookingforblockheads:white_fridge", "dyenamics:honey_dye"),
            Some((
                "dyenamicsandfriends:cookingforblockheads_honey_fridge".to_string(),
                true
            ))
        );
        assert_eq!(
            dye_interaction(
                "cookingforblockheads:white_kitchen_floor",
                "dyenamics:honey_dye"
            ),
            None
        );
        assert_eq!(
            dye_interaction(
                "dyenamicsandfriends:cookingforblockheads_honey_kitchen_floor",
                "dyenamics:wine_dye"
            ),
            None
        );
        assert_eq!(
            dye_interaction(
                "dyenamicsandfriends:cookingforblockheads_honey_fridge",
                "dyenamics:honey_dye"
            ),
            None
        );
        assert_eq!(
            dye_interaction(
                "dyenamicsandfriends:cookingforblockheads_honey_fridge",
                "dyenamics:wine_dye"
            ),
            Some((
                "dyenamicsandfriends:cookingforblockheads_wine_fridge".to_string(),
                true
            ))
        );
        assert_eq!(
            dye_interaction("minecraft:stone", "dyenamics:amber_dye"),
            None
        );
    }

    #[test]
    fn connected_glass_ids_match_upstream_registry_order() {
        let blocks = all_blocks();
        let cg: Vec<_> = blocks
            .iter()
            .filter(|b| b.module == CompatModule::ConnectedGlass)
            .collect();
        assert_eq!(cg.len(), 126);
        for color in DyenamicColor::ALL {
            let c = color.as_str();
            for gtype in ["borderless_glass", "clear_glass", "scratched_glass"] {
                assert!(
                    cg.iter()
                        .any(|b| b.path == format!("connectedglass_{gtype}_{c}")),
                    "missing {gtype} for {c}"
                );
                assert!(
                    cg.iter()
                        .any(|b| b.path == format!("connectedglass_{gtype}_{c}_pane")),
                    "missing {gtype} pane for {c}"
                );
            }
            assert!(
                cg.iter()
                    .any(|b| b.path == format!("connectedglass_tinted_borderless_glass_{c}")),
                "missing tinted_borderless_glass for {c}"
            );
        }
    }

    #[test]
    fn backpack_dye_blending_matches_color_helper_algorithm() {
        assert_eq!(blend_backpack_color(None, &[]), None);

        // Single dye returns exact opaque ARGB
        assert_eq!(
            blend_backpack_color(None, &[DyenamicColor::Amber]),
            Some(0xFF00_0000 | DyenamicColor::Amber.color_rgb())
        );

        // Base + same dye preserves exact color
        let maroon = DyenamicColor::Maroon.color_rgb();
        assert_eq!(
            blend_backpack_color(Some(0xFF00_0000 | maroon), &[DyenamicColor::Maroon]),
            Some(0xFF00_0000 | maroon)
        );

        // Blending two distinct dyes produces an opaque intermediate brightness-normalized color
        let blended = blend_backpack_color(None, &[DyenamicColor::Rose, DyenamicColor::IcyBlue])
            .expect("blend should succeed");
        assert_eq!(blended & 0xFF00_0000, 0xFF00_0000);
        assert_ne!(blended & 0x00FF_FFFF, DyenamicColor::Rose.color_rgb());
        assert_ne!(blended & 0x00FF_FFFF, DyenamicColor::IcyBlue.color_rgb());
    }

    #[test]
    fn green_dye_mix_recipe_is_order_independent() {
        assert_eq!(
            green_dye_mix_result("minecraft:blue_dye", "minecraft:yellow_dye"),
            Some(("minecraft:green_dye", 2))
        );
        assert_eq!(
            green_dye_mix_result("minecraft:yellow_dye", "minecraft:blue_dye"),
            Some(("minecraft:green_dye", 2))
        );
        assert_eq!(
            green_dye_mix_result("minecraft:red_dye", "minecraft:blue_dye"),
            None
        );
    }

    #[test]
    fn command_formatter_produces_useful_output() {
        let info = format_command_output(&CommandAction::Info);
        assert!(info.contains("18 colors"));
        assert!(info.contains("12 active ATM10A compat modules"));
        assert!(info.contains("936 blocks"));
        assert!(info.contains("18 items"));

        let colors = format_command_output(&CommandAction::Colors);
        assert!(colors.contains("fluorescent (#EEE9B6, light 15)"));
        assert!(colors.contains("cherenkov (#0198CF, light 8)"));

        let modules = format_command_output(&CommandAction::Modules);
        assert!(modules.contains("luminax [Luminax](216b)"));
        assert!(modules.contains("handcrafted [Handcrafted](18b/18i)"));
        assert!(modules.contains("sophisticatedbackpacks [Sophisticated Backpacks](recipe)"));

        let detail = format_command_output(&CommandAction::ColorDetail("peach".into()));
        assert!(detail.contains("id 16"));
        assert!(detail.contains("BF9873"));
        assert!(detail.contains("orange"));

        let unknown = format_command_output(&CommandAction::ColorDetail("octarine".into()));
        assert!(unknown.contains("Unknown"));

        let blend = format_command_output(&CommandAction::BlendColors("amber".into(), "navy".into()));
        assert!(blend.starts_with("Blend(amber + navy) = #"));
    }
}
