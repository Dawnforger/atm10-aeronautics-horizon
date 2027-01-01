#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn water_its_plants_and_waterlogged_blocks_set_the_powder() {
        for block in ["minecraft:water", "minecraft:kelp", "minecraft:seagrass", "minecraft:bubble_column"] {
            assert!(holds_water(block, false), "{block}");
        }
        assert!(holds_water("minecraft:oak_stairs", true));
        for block in ["minecraft:oak_stairs", "minecraft:lava", "minecraft:water_cauldron", "minecraft:air"] {
            assert!(!holds_water(block, false), "{block}");
        }
    }

    #[test]
    fn mod_id_and_color_table_counts() {
        assert!(is_valid_id(MOD_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("UPPER"));
        assert_eq!(VANILLA_DYES.len(), 16);
        assert_eq!(DYENAMIC_COLORS.len(), 18);
        assert_eq!(BLOCK_SUFFIXES.len(), 15);
        assert_eq!(ITEM_SUFFIXES.len(), 14);
        assert_eq!(DYENAMIC_COLORS.len() * BLOCK_SUFFIXES.len(), 270);
        assert_eq!(DYENAMIC_COLORS.len() * ITEM_SUFFIXES.len(), 252);
    }

    #[test]
    fn color_ids_are_contiguous_16_to_33_and_unique() {
        for (idx, c) in DYENAMIC_COLORS.iter().enumerate() {
            assert_eq!(c.id, 16 + idx as u8);
            assert!(is_valid_id(c.name));
            assert_eq!(color_by_id(c.id), Some(c));
            assert_eq!(color_by_name(c.name), Some(c));
            assert_eq!(color_by_name(&format!("dyenamics:{}", c.name)), Some(c));
            assert_eq!(color_by_name(&format!("minecraft:{}", c.name)), Some(c));
            assert_eq!(
                color_from_banner_item(&format!("dyenamics:{}_banner", c.name)),
                Some(c)
            );
            assert_eq!(
                color_from_stained_glass(&format!("dyenamics:{}_stained_glass", c.name)),
                Some(c)
            );
            assert_eq!(
                color_from_stained_glass(&format!("dyenamics:{}_stained_glass_pane", c.name)),
                Some(c)
            );
            assert!(c.analogue_id <= 15);
        }
        assert_eq!(color_from_stained_glass("minecraft:white_stained_glass"), None);
        assert_eq!(color_from_banner_item("minecraft:white_banner"), None);
    }

    #[test]
    fn candle_and_candle_cake_light_rules_match_block_init() {
        // Non-glowing color: vanilla candle logic
        assert_eq!(candle_light_value(0, 1, false), 0);
        assert_eq!(candle_light_value(0, 1, true), 3);
        assert_eq!(candle_light_value(0, 4, true), 12);
        assert_eq!(candle_cake_light_value(0, false), 0);
        assert_eq!(candle_cake_light_value(0, true), 3);
        // Cherenkov (light=8): max(8, lit ? 3*candles : 0)
        assert_eq!(candle_light_value(8, 1, false), 8);
        assert_eq!(candle_light_value(8, 2, true), 8);
        assert_eq!(candle_light_value(8, 3, true), 9);
        assert_eq!(candle_light_value(8, 4, true), 12);
        assert_eq!(candle_cake_light_value(8, false), 8);
        assert_eq!(candle_cake_light_value(8, true), 8);
        // Fluorescent (light=15): always 15
        assert_eq!(candle_light_value(15, 1, false), 15);
        assert_eq!(candle_light_value(15, 4, true), 15);
        assert_eq!(candle_cake_light_value(15, false), 15);
        assert_eq!(candle_cake_light_value(15, true), 15);
    }

    #[test]
    fn glowing_colors_match_upstream() {
        assert_eq!(color_by_name("fluorescent").unwrap().light_value, 15);
        assert_eq!(color_by_name("cherenkov").unwrap().light_value, 8);
        for c in DYENAMIC_COLORS {
            if c.name != "fluorescent" && c.name != "cherenkov" {
                assert_eq!(c.light_value, 0, "{} should not emit light", c.name);
            }
        }
    }

    #[test]
    fn dye_item_lookups_and_rgb() {
        let peach = color_from_dye_item("dyenamics:peach_dye").unwrap();
        assert_eq!(peach.id, 16);
        assert_eq!(dye_rgb_for_item("dyenamics:peach_dye"), Some(12_556_403));
        assert_eq!(firework_rgb_for_dye_item("dyenamics:cherenkov_dye"), Some(104_655));
        assert_eq!(dye_rgb_for_item("minecraft:white_dye"), Some(16_383_998));
        assert_eq!(firework_rgb_for_dye_item("minecraft:red_dye"), Some(11_743_532));
        assert_eq!(dye_rgb_for_item("minecraft:stick"), None);
    }

    #[test]
    fn armor_color_mixing_matches_vanilla_and_dyenamics_formula() {
        assert_eq!(mix_dye_colors(None, &[]), None);
        // Single pure dye preserves exact RGB
        let peach_rgb = 12_556_403;
        assert_eq!(mix_dye_colors(None, &[peach_rgb]), Some(peach_rgb));
        // Mixing pure red + pure blue produces saturated purple (0xFF00FF scaled by avg_max)
        let mixed = mix_dye_colors(None, &[0xFF0000, 0x0000FF]).unwrap();
        assert_eq!((mixed >> 16) & 0xFF, 255);
        assert_eq!((mixed >> 8) & 0xFF, 0);
        assert_eq!(mixed & 0xFF, 255);
        // Mixing with existing color blends both
        let blend = mix_dye_colors(Some(0x808080), &[0xFFFFFF]).unwrap();
        assert_eq!(blend, 0xBFBFBF);
        // All-black avoids divide-by-zero
        assert_eq!(mix_dye_colors(None, &[0x000000]), Some(0x000000));
    }

    #[test]
    fn shulker_box_coloring_matches_valid_and_rejects_invalid() {
        assert!(is_shulker_box_id("minecraft:shulker_box"));
        assert!(is_shulker_box_id("minecraft:red_shulker_box"));
        assert!(is_shulker_box_id("dyenamics:peach_shulker_box"));
        assert!(!is_shulker_box_id("minecraft:chest"));

        let grid = [
            Some("minecraft:shulker_box"),
            Some("dyenamics:aquamarine_dye"),
            None,
            None,
        ];
        let (idx, color) = match_shulker_coloring(&grid).unwrap();
        assert_eq!(idx, 0);
        assert_eq!(color.name, "aquamarine");

        // Recoloring an already dyenamic shulker works
        let grid2 = [
            None,
            Some("dyenamics:wine_shulker_box"),
            Some("dyenamics:rose_dye"),
        ];
        assert_eq!(match_shulker_coloring(&grid2).unwrap().1.name, "rose");

        // Reject two dyes or vanilla dye or extra item
        assert!(match_shulker_coloring(&[
            Some("minecraft:shulker_box"),
            Some("dyenamics:rose_dye"),
            Some("dyenamics:wine_dye"),
        ])
        .is_none());
        assert!(match_shulker_coloring(&[
            Some("minecraft:shulker_box"),
            Some("minecraft:red_dye"),
        ])
        .is_none());
        assert!(match_shulker_coloring(&[
            Some("minecraft:shulker_box"),
            Some("dyenamics:rose_dye"),
            Some("minecraft:stick"),
        ])
        .is_none());
    }

    #[test]
    fn firework_star_matching_covers_all_modifiers() {
        assert_eq!(firework_shape_for_item("minecraft:fire_charge"), Some("large_ball"));
        assert_eq!(firework_shape_for_item("minecraft:feather"), Some("burst"));
        assert_eq!(firework_shape_for_item("minecraft:gold_nugget"), Some("star"));
        assert_eq!(firework_shape_for_item("minecraft:creeper_head"), Some("creeper"));
        assert_eq!(firework_shape_for_item("minecraft:stick"), None);

        let plan = match_firework_star(&[
            Some("minecraft:gunpowder"),
            Some("dyenamics:fluorescent_dye"),
            Some("minecraft:red_dye"),
            Some("minecraft:gold_nugget"),
            Some("minecraft:glowstone_dust"),
            Some("minecraft:diamond"),
        ])
        .unwrap();
        assert_eq!(plan.shape, "star");
        assert!(plan.has_twinkle);
        assert!(plan.has_trail);
        assert_eq!(plan.colors.len(), 2);

        // Vanilla-only dyes should NOT match dyenamics:firework_star
        assert!(match_firework_star(&[
            Some("minecraft:gunpowder"),
            Some("minecraft:red_dye"),
        ])
        .is_none());

        // Duplicate modifiers or missing gunpowder rejected
        assert!(match_firework_star(&[
            Some("dyenamics:amber_dye"),
            Some("minecraft:diamond"),
        ])
        .is_none());
        assert!(match_firework_star(&[
            Some("minecraft:gunpowder"),
            Some("dyenamics:amber_dye"),
            Some("minecraft:gold_nugget"),
            Some("minecraft:feather"),
        ])
        .is_none());
        // diamond_block must NOT match (upstream FireworkStar uses Items.DIAMOND)
        assert!(match_firework_star(&[
            Some("minecraft:gunpowder"),
            Some("dyenamics:amber_dye"),
            Some("minecraft:diamond_block"),
        ])
        .is_none());
    }

    #[test]
    fn concrete_candle_cauldron_and_entity_rules() {
        assert_eq!(
            concrete_solidify_target("dyenamics:navy_concrete_powder").as_deref(),
            Some("dyenamics:navy_concrete")
        );
        assert_eq!(concrete_solidify_target("minecraft:red_concrete_powder"), None);

        assert_eq!(
            candle_cake_target("dyenamics:honey_candle").as_deref(),
            Some("dyenamics:honey_candle_cake[lit=false]")
        );
        assert_eq!(candle_cake_target("minecraft:white_candle"), None);

        assert_eq!(
            lowered_water_cauldron_state(3).as_deref(),
            Some("minecraft:water_cauldron[level=2]")
        );
        assert_eq!(
            lowered_water_cauldron_state(2).as_deref(),
            Some("minecraft:water_cauldron[level=1]")
        );
        assert_eq!(
            lowered_water_cauldron_state(1).as_deref(),
            Some("minecraft:cauldron")
        );
        assert_eq!(lowered_water_cauldron_state(0), None);

        let peach = color_by_name("peach").unwrap();
        assert_eq!(entity_dye_analogue_change(0, peach), Some(1));
        assert_eq!(entity_dye_analogue_change(1, peach), None);
        assert_eq!(breed_color_pick(16, 24, true), 16);
        assert_eq!(breed_color_pick(16, 24, false), 24);
    }

    #[test]
    fn command_formatting_is_accurate() {
        let list = format_color_list();
        assert!(list.starts_with("Dyenamics (18 colors):"));
        for c in DYENAMIC_COLORS {
            assert!(list.contains(c.name));
        }
        let info = format_color_info(color_by_name("cherenkov").unwrap());
        assert!(info.contains("dyenamics:cherenkov"));
        assert!(info.contains("id=24"));
        assert!(info.contains("light=8"));
        assert!(info.contains("analogue=light_blue"));
    }
}
