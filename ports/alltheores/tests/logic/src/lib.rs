#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;
    use std::collections::BTreeSet;

    #[test]
    fn mod_id_and_counts_match_alltheores_3_2_0() {
        assert!(is_valid_id(MOD_ID));
        assert!(!is_valid_id(""));

        let ores = all_ore_specs();
        assert_eq!(ores.len(), 17);

        let solid = all_solid_blocks();
        assert_eq!(solid.len(), 121, "85 ores + 36 storage/raw blocks");

        let fluids = all_molten_fluids();
        assert_eq!(fluids.len(), 23, "10 ingots + 9 alloys + 4 vanilla");

        let mat_items = all_material_item_ids();
        assert_eq!(mat_items.len(), 209);

        let unique_blocks: BTreeSet<&str> = solid.iter().map(|b| b.id.as_str()).collect();
        assert_eq!(unique_blocks.len(), 121, "no duplicate block ids");

        let unique_items: BTreeSet<&str> = mat_items.iter().map(String::as_str).collect();
        assert_eq!(unique_items.len(), 209, "no duplicate material item ids");

        let unique_fluids: BTreeSet<&str> = fluids.iter().map(|f| f.block_id.as_str()).collect();
        assert_eq!(unique_fluids.len(), 23, "no duplicate fluid ids");

        let modifiers = all_biome_modifiers();
        assert_eq!(modifiers.len(), 51, "17 ores * 3 dimension biome tags");
    }

    #[test]
    fn sound_blocks_are_real_vanilla_block_ids() {
        let forbidden = [
            "minecraft:metal",
            "minecraft:wood",
            "minecraft:wool",
            "minecraft:grass",
        ];
        for b in all_solid_blocks() {
            assert!(
                !forbidden.contains(&b.sound_block),
                "block {} uses invalid sound group {}",
                b.id,
                b.sound_block
            );
            assert!(b.sound_block.starts_with("minecraft:"));
            assert!(is_valid_id(&b.id));
        }
    }

    #[test]
    fn ore_hammer_durabilities_and_breaking() {
        assert_eq!(hammer_max_damage("alltheores:copper_ore_hammer"), Some(64));
        assert_eq!(hammer_max_damage("alltheores:iron_ore_hammer"), Some(96));
        assert_eq!(hammer_max_damage("alltheores:bronze_ore_hammer"), Some(128));
        assert_eq!(hammer_max_damage("alltheores:invar_ore_hammer"), Some(192));
        assert_eq!(hammer_max_damage("alltheores:platinum_ore_hammer"), Some(256));
        assert_eq!(hammer_max_damage("minecraft:iron_pickaxe"), None);

        assert_eq!(
            hammer_crafting_remainder("alltheores:copper_ore_hammer", 0),
            HammerCraftResult::Damaged(1)
        );
        assert_eq!(
            hammer_crafting_remainder("alltheores:copper_ore_hammer", 62),
            HammerCraftResult::Damaged(63)
        );
        assert_eq!(
            hammer_crafting_remainder("alltheores:copper_ore_hammer", 63),
            HammerCraftResult::Broken
        );
        assert_eq!(
            hammer_crafting_remainder("alltheores:platinum_ore_hammer", 255),
            HammerCraftResult::Broken
        );
        assert_eq!(
            hammer_crafting_remainder("minecraft:bucket", 0),
            HammerCraftResult::NotAHammer
        );
    }

    #[test]
    fn fluid_colors_match_at_registry_bytecode() {
        assert_eq!(argb_from_signed(-1842205), 0xFFE3_E3E3); // aluminum
        assert_eq!(argb_from_signed(-8614714), 0xFF7C_8CC6); // lead
        assert_eq!(argb_from_signed(-8460424), 0xFF7E_E778); // uranium
        assert_eq!(argb_from_signed(-15834012), 0xFF0E_6464); // enderium
        assert_eq!(argb_from_signed(-9602), 0xFFFF_DA7E); // lumium
        assert_eq!(argb_from_signed(-14277082), 0xFF26_2626); // netherite

        for f in all_molten_fluids() {
            assert_eq!(f.color & 0xFF00_0000, 0xFF00_0000, "opaque alpha on {}", f.name);
        }
    }

    #[test]
    fn molten_fire_and_fluid_interactions() {
        assert_eq!(molten_fire_ticks("alltheores:molten_copper"), Some(100));
        assert_eq!(molten_fire_ticks("alltheores:molten_enderium"), Some(100));
        assert_eq!(molten_fire_ticks("alltheores:molten_copper_bucket"), None);
        assert_eq!(molten_fire_ticks("alltheores:aluminum_ore"), None);

        // Source molten aluminum + water -> aluminum block
        assert_eq!(
            molten_fluid_interaction("alltheores:molten_aluminum", true, AdjacentLiquid::Water),
            Some("alltheores:aluminum_block".to_string())
        );
        // Flowing molten aluminum + water -> cobblestone
        assert_eq!(
            molten_fluid_interaction("alltheores:molten_aluminum", false, AdjacentLiquid::Water),
            Some("minecraft:cobblestone".to_string())
        );
        // Source molten aluminum + lava -> obsidian
        assert_eq!(
            molten_fluid_interaction("alltheores:molten_aluminum", true, AdjacentLiquid::Lava),
            Some("minecraft:obsidian".to_string())
        );
        // Flowing molten aluminum + lava -> raw aluminum block
        assert_eq!(
            molten_fluid_interaction("alltheores:molten_aluminum", false, AdjacentLiquid::Lava),
            Some("alltheores:raw_aluminum_block".to_string())
        );
        // Vanilla molten copper interactions
        assert_eq!(
            molten_fluid_interaction("alltheores:molten_copper", true, AdjacentLiquid::Water),
            Some("minecraft:copper_block".to_string())
        );
        assert_eq!(
            molten_fluid_interaction("alltheores:molten_copper", false, AdjacentLiquid::Lava),
            Some("minecraft:raw_copper_block".to_string())
        );
        // Alloys and netherite have no raw block interaction in upstream ATOFluidInteractionRegistry
        assert_eq!(
            molten_fluid_interaction("alltheores:molten_steel", true, AdjacentLiquid::Water),
            None
        );
        assert_eq!(
            molten_fluid_interaction("alltheores:molten_netherite", true, AdjacentLiquid::Water),
            None
        );
    }

    #[test]
    fn ore_parsing_and_tooltips() {
        let (spec, variant) = parse_ore_id("alltheores:deepslate_uranium_ore").unwrap();
        assert_eq!(spec.name, "uranium");
        assert_eq!(spec.tier, MiningTier::Iron);
        assert_eq!(spec.min_y, -64);
        assert_eq!(spec.max_y, 16);
        assert_eq!(variant, OreVariant::Deepslate);

        let lines = ore_tooltip_lines("alltheores:end_osmium_ore").unwrap();
        assert_eq!(lines.len(), 3);
        assert!(lines[0].contains("The End"));
        assert!(lines[1].contains("-64 to 56"));
        assert!(lines[2].contains("diamond"));

        assert!(ore_tooltip_lines("alltheores:aluminum_ingot").is_none());
    }

    #[test]
    fn upstream_constants_and_tags_are_exact() {
        assert_eq!(ORE_XP_MIN, 0);
        assert_eq!(ORE_XP_MAX, 7);
        assert_eq!(MOLTEN_LIGHT_LEVEL, 15);
        assert_eq!(MOLTEN_DROP_OFF, 2);
        assert_eq!(MOLTEN_TICK_DELAY, 30);
        assert_eq!(MOLTEN_SLOPE_FIND_DISTANCE, 2);
        assert!((RAW_BLOCK_CHANCE_STONE - 0.005).abs() < f64::EPSILON);
        assert!((RAW_BLOCK_CHANCE_DEEPSLATE - 0.03).abs() < f64::EPSILON);
        assert!((RAW_BLOCK_CHANCE_NETHER - 0.01).abs() < f64::EPSILON);
        assert!((RAW_BLOCK_CHANCE_END - 0.01).abs() < f64::EPSILON);
        assert_eq!(MiningTier::Stone.tag_id(), "minecraft:needs_stone_tool");
        assert_eq!(MiningTier::Iron.tag_id(), "minecraft:needs_iron_tool");
        assert_eq!(MiningTier::Diamond.tag_id(), "minecraft:needs_diamond_tool");
    }

    #[test]
    fn command_responses() {
        assert!(handle_command_text("say hello").is_none());
        let info = handle_command_text("/alltheores info").unwrap();
        assert!(info.contains("144 blocks"));
        assert!(info.contains("358 items"));
        assert!(info.contains("5 ore hammers"));

        let hammers = handle_command_text("alltheores hammers").unwrap();
        assert!(hammers.contains("copper_ore_hammer (64 uses)"));
        assert!(hammers.contains("platinum_ore_hammer (256 uses)"));

        let fluids = handle_command_text("alltheores fluids").unwrap();
        assert!(fluids.contains("(23)"));
        assert!(fluids.contains("enderium"));

        let ore = handle_command_text("alltheores ore iridium").unwrap();
        assert!(ore.contains("tier=diamond"));
        assert!(ore.contains("vein=10"));
        assert!(ore.contains("Y=-64..=32"));

        let unknown = handle_command_text("alltheores ore unobtanium").unwrap();
        assert!(unknown.contains("Unknown AllTheOres ore"));
    }

    #[test]
    fn creative_tab_universe_is_358_unique_ids_with_23_buckets() {
        let mut all: Vec<String> = all_solid_blocks().into_iter().map(|b| b.id).collect();
        all.extend(ORE_HAMMERS.iter().map(|h| h.id.to_string()));
        all.extend(all_material_item_ids());
        all.extend(all_molten_fluids().into_iter().map(|f| format!("{}_bucket", f.block_id)));
        assert_eq!(all.len(), 358);
        let unique: BTreeSet<&str> = all.iter().map(String::as_str).collect();
        assert_eq!(unique.len(), 358, "no duplicate creative tab ids");
        let buckets = all.iter().filter(|i| i.ends_with("_bucket")).count();
        assert_eq!(buckets, 23);
        for id in &all {
            assert!(is_valid_id(id.split_once(':').unwrap().1), "bad id {id}");
            assert!(id.starts_with("alltheores:"));
            assert_eq!(id, &id.to_lowercase());
        }
    }

    #[test]
    fn every_processing_stage_exists_for_each_ingot_material() {
        let items: BTreeSet<String> = all_material_item_ids().into_iter().collect();
        for m in INGOT_MATERIALS {
            for stage in ["clump", "shard", "crystal", "ingot", "nugget", "dust", "gear", "plate", "rod"] {
                let id = format!("alltheores:{}_{stage}", m.name);
                assert!(items.contains(&id), "missing {id}");
            }
            assert!(items.contains(&format!("alltheores:raw_{}", m.name)));
            assert!(items.contains(&format!("alltheores:dirty_{}_dust", m.name)));
        }
        // The Silver Clump the creative tab previously rendered as a missing texture.
        assert!(items.contains("alltheores:silver_clump"));
    }

    #[test]
    fn ore_variants_cover_stone_deepslate_nether_end_other() {
        let blocks: BTreeSet<String> = all_solid_blocks().into_iter().map(|b| b.id).collect();
        for spec in all_ore_specs() {
            for variant in OreVariant::ALL {
                assert!(blocks.contains(&variant.block_id(spec.name)));
            }
        }
        assert!(blocks.contains("alltheores:other_lead_ore"));
        assert!(blocks.contains("alltheores:end_zinc_ore"));
        assert!(blocks.contains("alltheores:raw_iridium_block"));
    }
}
