#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::{self, BlockKind, LuminaxCommand};
    use std::collections::HashSet;

    #[test]
    fn mod_id_and_identifier_validation() {
        assert_eq!(rules::MOD_ID, "luminax");
        assert!(rules::is_valid_id(rules::MOD_ID));
        assert!(rules::is_valid_id("luminax:dim_light_blue_luminax_pressure_plate"));
        assert!(!rules::is_valid_id(""));
        assert!(!rules::is_valid_id("Luminax"));
        assert!(!rules::is_valid_id("luminax/block"));
    }

    #[test]
    fn catalog_has_192_unique_valid_blocks_in_exact_order() {
        let blocks = rules::all_blocks();
        assert_eq!(blocks.len(), 192);
        assert_eq!(rules::COLORS.len(), 16);
        assert_eq!(BlockKind::ALL.len(), 6);

        let mut seen = HashSet::new();
        for b in &blocks {
            let id = b.full_id();
            assert!(rules::is_valid_id(&id), "invalid id: {id}");
            assert!(seen.insert(id), "duplicate block id");
        }

        // First block is white bright block, then stairs, slab, wall, pressure_plate, button, then dim
        assert_eq!(blocks[0].full_id(), "luminax:white_luminax_block");
        assert_eq!(blocks[1].full_id(), "luminax:white_luminax_stairs");
        assert_eq!(blocks[2].full_id(), "luminax:white_luminax_slab");
        assert_eq!(blocks[3].full_id(), "luminax:white_luminax_wall");
        assert_eq!(blocks[4].full_id(), "luminax:white_luminax_pressure_plate");
        assert_eq!(blocks[5].full_id(), "luminax:white_luminax_button");
        assert_eq!(blocks[6].full_id(), "luminax:dim_white_luminax_block");
        assert_eq!(blocks[11].full_id(), "luminax:dim_white_luminax_button");
        assert_eq!(blocks[191].full_id(), "luminax:dim_pink_luminax_button");
    }

    #[test]
    fn light_levels_and_templates_match_blockset_java() {
        for b in rules::all_blocks() {
            if b.dim {
                assert_eq!(b.light_level(), 0, "{} should emit 0 light", b.full_id());
            } else {
                assert_eq!(b.light_level(), 15, "{} should emit 15 light", b.full_id());
            }
            assert!(b.has_fullbright_model());
            let expected_template = match b.kind {
                BlockKind::Block => "minecraft:stone",
                BlockKind::Stairs => "minecraft:stone_stairs",
                BlockKind::Slab => "minecraft:stone_slab",
                BlockKind::Wall => "minecraft:stone_brick_wall",
                BlockKind::PressurePlate => "minecraft:stone_pressure_plate",
                BlockKind::Button => "minecraft:stone_button",
            };
            assert_eq!(b.template(), expected_template);
            assert_eq!(
                b.button_ticks(),
                if b.kind == BlockKind::Button { Some(20) } else { None }
            );
        }
    }

    #[test]
    fn tags_pickaxe_mineability_and_recipe_counts_match_upstream() {
        assert_eq!(BlockKind::Block.recipe_output_count(), 4);
        assert_eq!(BlockKind::Stairs.recipe_output_count(), 4);
        assert_eq!(BlockKind::Slab.recipe_output_count(), 6);
        assert_eq!(BlockKind::Wall.recipe_output_count(), 6);
        assert_eq!(BlockKind::PressurePlate.recipe_output_count(), 1);
        assert_eq!(BlockKind::Button.recipe_output_count(), 1);

        assert!(BlockKind::Block.is_pickaxe_mineable());
        assert!(BlockKind::Stairs.is_pickaxe_mineable());
        assert!(BlockKind::Slab.is_pickaxe_mineable());
        assert!(BlockKind::Wall.is_pickaxe_mineable());
        assert!(BlockKind::PressurePlate.is_pickaxe_mineable());
        assert!(!BlockKind::Button.is_pickaxe_mineable());

        assert_eq!(BlockKind::Block.vanilla_family_tag(), None);
        assert_eq!(BlockKind::PressurePlate.vanilla_family_tag(), None);
        assert_eq!(BlockKind::Stairs.vanilla_family_tag(), Some("minecraft:stairs"));
        assert_eq!(BlockKind::Slab.vanilla_family_tag(), Some("minecraft:slabs"));
        assert_eq!(BlockKind::Wall.vanilla_family_tag(), Some("minecraft:walls"));
        assert_eq!(BlockKind::Button.vanilla_family_tag(), Some("minecraft:buttons"));

        let mut mod_tags = HashSet::new();
        for dim in [false, true] {
            for k in BlockKind::ALL {
                mod_tags.insert(k.mod_tag_path(dim));
            }
        }
        assert_eq!(mod_tags.len(), 12);
    }

    #[test]
    fn parse_block_id_roundtrips_all_192_entries() {
        for b in rules::all_blocks() {
            assert_eq!(rules::parse_block_id(&b.full_id()), Some(b));
            assert_eq!(rules::parse_block_id(&b.path()), Some(b));
        }
        assert_eq!(rules::parse_block_id("minecraft:stone"), None);
        assert_eq!(rules::parse_block_id("luminax:rainbow_luminax_block"), None);
        assert_eq!(rules::parse_block_id("luminax:white_luminax_fence"), None);
        assert_eq!(rules::parse_block_id("dim_luminax_block"), None);
    }

    #[test]
    fn tint_recipes_preserve_brightness_tier_and_only_match_full_blocks() {
        for color in rules::COLORS {
            let bright = rules::tinted_target("luminax:white_luminax_block", color).unwrap();
            assert_eq!(bright.color, color);
            assert!(!bright.dim);
            assert_eq!(bright.kind, BlockKind::Block);
            assert_eq!(bright.light_level(), 15);

            let dim = rules::tinted_target("luminax:dim_black_luminax_block", color).unwrap();
            assert_eq!(dim.color, color);
            assert!(dim.dim);
            assert_eq!(dim.kind, BlockKind::Block);
            assert_eq!(dim.light_level(), 0);
            assert_eq!(dim.dye_tag(), format!("#c:dyes/{color}"));
        }
        assert_eq!(rules::tinted_target("luminax:white_luminax_slab", "red"), None);
        assert_eq!(rules::tinted_target("luminax:white_luminax_block", "ultraviolet"), None);
    }

    #[test]
    fn list_color_blocks_and_command_parsing() {
        let light_blue = rules::list_color_blocks("LIGHT_BLUE").unwrap();
        assert_eq!(light_blue.len(), 12);
        assert_eq!(light_blue[0], "luminax:light_blue_luminax_block");
        assert_eq!(light_blue[6], "luminax:dim_light_blue_luminax_block");
        assert!(rules::list_color_blocks("nope").is_none());

        assert_eq!(
            rules::parse_command(&["luminax", "info"], None),
            Some(LuminaxCommand::Info)
        );
        assert_eq!(
            rules::parse_command(&["luminax", "list"], None),
            Some(LuminaxCommand::ListAll)
        );
        assert_eq!(
            rules::parse_command(&["luminax", "list"], Some("cyan")),
            Some(LuminaxCommand::ListColor("cyan".into()))
        );
        assert_eq!(
            rules::parse_command(&["luminax", "block"], Some("luminax:red_luminax_wall")),
            Some(LuminaxCommand::Block("luminax:red_luminax_wall".into()))
        );
        assert_eq!(rules::parse_command(&["luminax", "block"], None), None);
        assert_eq!(rules::parse_command(&["other", "info"], None), None);
    }

    #[test]
    fn format_helpers_include_key_fields() {
        let info = rules::info_summary(192);
        assert!(info.contains("192/192"));
        assert!(info.contains("bright_light=15"));
        assert!(info.contains("dim_light=0"));

        let b = rules::parse_block_id("luminax:purple_luminax_stairs").unwrap();
        let line = rules::format_block_info(b, true);
        assert!(line.contains("luminax:purple_luminax_stairs"));
        assert!(line.contains("[registered]"));
        assert!(line.contains("light=15"));
        assert!(line.contains("pickaxe=yes"));
        assert!(line.contains("tag=luminax:stairs"));
    }
}
