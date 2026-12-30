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

    #[test]
    fn generated_block_decls_items_and_creative_tab_match_catalog() {
        let mod_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../mod");
        let blocks = rules::all_blocks();
        assert_eq!(blocks.len(), 192);

        for b in &blocks {
            let path = b.path();
            let decl_path = mod_dir
                .join("data/luminax/horizon/block")
                .join(format!("{path}.json"));
            let decl = std::fs::read_to_string(&decl_path)
                .unwrap_or_else(|e| panic!("missing {}: {e}", decl_path.display()));
            assert!(
                decl.contains(&format!("\"template\": \"{}\"", b.template())),
                "wrong template in {path}: {decl}"
            );
            assert!(decl.contains("\"item\": true"), "missing item flag in {path}");
            if b.dim {
                assert!(
                    !decl.contains("\"light\":"),
                    "dim block should not emit light: {path}"
                );
            } else {
                assert!(
                    decl.contains("\"light\": 15"),
                    "bright block missing light 15: {path}"
                );
            }

            let item_def = mod_dir
                .join("assets/luminax/items")
                .join(format!("{path}.json"));
            assert!(item_def.exists(), "missing item def {}", item_def.display());

            let bs = mod_dir
                .join("assets/luminax/blockstates")
                .join(format!("{path}.json"));
            assert!(bs.exists(), "missing blockstate {}", bs.display());

            let loot_path = mod_dir
                .join("data/luminax/loot_table/blocks")
                .join(format!("{path}.json"));
            let loot = std::fs::read_to_string(&loot_path)
                .unwrap_or_else(|e| panic!("missing {}: {e}", loot_path.display()));
            assert!(
                loot.contains(&format!("\"name\": \"{}\"", b.full_id())),
                "loot table mismatch for {path}"
            );
            assert!(
                loot.contains("\"type\": \"minecraft:survives_explosion\""),
                "loot table missing 26.4.1 survives_explosion type for {path}"
            );
            assert!(
                loot.contains("\"rolls\": 1") && !loot.contains("\"rolls\": 1.0"),
                "loot table should use integer rolls in 26.4.1 for {path}"
            );
            assert!(
                !loot.contains("\"conditions\":") && !loot.contains("\"bonus_rolls\":"),
                "loot table still in 1.21.1 format for {path}"
            );
            assert!(
                !loot.contains("neoforge:conditions"),
                "neoforge condition leaked in {path}"
            );
        }

        let tab_path = mod_dir.join("data/luminax/horizon/creative_tab/creative_tab.json");
        assert!(tab_path.exists(), "creative_tab.json must match upstream id");
        assert!(
            !mod_dir
                .join("data/luminax/horizon/creative_tab/luminax.json")
                .exists(),
            "stale luminax.json creative tab must not exist"
        );
        let tab = std::fs::read_to_string(&tab_path).unwrap();
        assert!(tab.contains("\"title\": \"itemGroup.luminax\""));
        assert!(tab.contains("\"icon\": \"luminax:white_luminax_block\""));
        let mut last_pos = 0;
        for b in &blocks {
            let needle = format!("\"{}\"", b.full_id());
            let found = tab[last_pos..]
                .find(&needle)
                .unwrap_or_else(|| panic!("creative tab missing or out-of-order: {needle}"));
            last_pos += found + needle.len();
        }
    }

    #[test]
    fn no_shade_models_use_qualified_parents_and_keep_fullbright() {
        let models_dir =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../mod/assets/luminax/models");
        let mut no_shade_count = 0usize;
        for entry in std::fs::read_dir(models_dir.join("block")).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().and_then(|s| s.to_str()) != Some("json") {
                continue;
            }
            let text = std::fs::read_to_string(&path).unwrap();
            let name = path.file_name().unwrap().to_str().unwrap();
            if let Some(line) = text.lines().find(|l| l.contains("\"parent\"")) {
                assert!(
                    line.contains("minecraft:") || line.contains("luminax:"),
                    "unqualified parent in {name}: {line}"
                );
            }
            if name.starts_with("no_shade_") {
                no_shade_count += 1;
                assert!(
                    text.contains("\"shade\": false"),
                    "{name} lost shade: false"
                );
                assert!(
                    text.contains("\"neoforge_data\""),
                    "{name} lost neoforge_data"
                );
                assert!(
                    text.contains("\"block_light\": 15") && text.contains("\"sky_light\": 15"),
                    "{name} lost fullbright light data"
                );
            }
        }
        assert_eq!(no_shade_count, 15, "expected 15 no_shade_*.json models");
    }

    #[test]
    fn recipes_tags_advancements_and_lang_are_normalized() {
        let mod_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../mod");

        let recipe_files: Vec<_> = std::fs::read_dir(mod_dir.join("data/luminax/recipe"))
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.path().extension().and_then(|s| s.to_str()) == Some("json"))
            .collect();
        assert_eq!(recipe_files.len(), 224, "192 base + 32 tint recipes");
        for e in recipe_files {
            let txt = std::fs::read_to_string(e.path()).unwrap();
            assert!(!txt.contains("neoforge:conditions"), "{:?}", e.path());
            assert!(!txt.contains("\"item\":"), "unnormalized ingredient: {:?}", e.path());
            assert!(!txt.contains("\"tag\":"), "unnormalized tag ingredient: {:?}", e.path());
        }

        let adv_files: Vec<_> =
            std::fs::read_dir(mod_dir.join("data/luminax/advancement/recipes/misc"))
                .unwrap()
                .filter_map(|e| e.ok())
                .filter(|e| e.path().extension().and_then(|s| s.to_str()) == Some("json"))
                .collect();
        assert_eq!(adv_files.len(), 224, "192 base + 32 tint advancements");
        for e in adv_files {
            let txt = std::fs::read_to_string(e.path()).unwrap();
            assert!(
                !txt.contains("minecraft:tint_"),
                "unrewritten tint recipe ref in {:?}",
                e.path()
            );
            assert!(
                txt.contains("\"recipes\": \"luminax:") && !txt.contains("\"recipe\":"),
                "advancement not normalized to 26.4.1 recipes key in {:?}",
                e.path()
            );
        }

        assert!(
            !mod_dir.join("data/minecraft/recipe").exists(),
            "must not pollute minecraft:recipe"
        );
        assert!(
            !mod_dir.join("data/minecraft/advancement").exists(),
            "must not pollute minecraft:advancement"
        );

        let pickaxe =
            std::fs::read_to_string(mod_dir.join("data/minecraft/tags/block/mineable/pickaxe.json"))
                .unwrap();
        assert!(pickaxe.contains("#luminax:blocks"));
        assert!(pickaxe.contains("#luminax:dim_pressure_plates"));
        assert!(!pickaxe.contains("buttons"), "buttons must not be in pickaxe tag");

        let lang =
            std::fs::read_to_string(mod_dir.join("assets/luminax/lang/en_us.json")).unwrap();
        assert!(lang.contains("\"itemGroup.luminax\": \"Luminax\""));
        for b in rules::all_blocks() {
            let key = format!("\"block.luminax.{}\"", b.path());
            assert!(lang.contains(&key), "missing lang key {key}");
        }
    }
}
