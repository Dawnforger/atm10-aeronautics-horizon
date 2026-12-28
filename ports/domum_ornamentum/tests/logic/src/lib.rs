#[cfg(test)]
#[path = "../../../mod/src/catalog.rs"]
mod catalog;

#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::{self, BlockCategory, CutterGroup, CutterSession, TextureData};

    #[test]
    fn catalog_counts_match_upstream_jar() {
        assert_eq!(rules::BLOCKS.len(), 100);
        assert_eq!(rules::CUTTER_RECIPES.len(), 82);
        assert_eq!(CutterGroup::ALL.len(), 11);
    }

    #[test]
    fn all_ids_are_valid_and_namespaced() {
        for b in &rules::BLOCKS {
            assert!(rules::is_valid_id(b.id), "invalid block id: {}", b.id);
            assert!(b.id.starts_with("domum_ornamentum:"));
        }
        for r in &rules::CUTTER_RECIPES {
            assert!(rules::is_valid_id(r.id), "invalid recipe id: {}", r.id);
            assert!(rules::find_block(r.block_id).is_some(), "missing output block: {}", r.block_id);
            assert!(r.count >= 1);
        }
    }

    #[test]
    fn framed_lights_emit_level_15() {
        let lights: Vec<_> = rules::BLOCKS
            .iter()
            .filter(|b| b.category == BlockCategory::FramedLight)
            .collect();
        assert_eq!(lights.len(), 7);
        for l in lights {
            assert_eq!(l.light_level, rules::FRAMED_LIGHT_LEVEL);
            assert!(rules::is_framed_light(l.id));
            assert_eq!(l.slot_count, 2);
        }
    }

    #[test]
    fn floating_carpets_count_16() {
        let carpets: Vec<_> = rules::BLOCKS
            .iter()
            .filter(|b| rules::is_floating_carpet(b.id))
            .collect();
        assert_eq!(carpets.len(), 16);
    }

    #[test]
    fn cutter_group_counts_sum_to_82() {
        let total: usize = CutterGroup::ALL
            .iter()
            .map(|g| rules::group_recipe_count(*g))
            .sum();
        assert_eq!(total, 82);
        assert_eq!(rules::group_recipe_count(CutterGroup::Panel), 15);
        assert_eq!(rules::group_recipe_count(CutterGroup::Post), 6);
        assert_eq!(rules::group_recipe_count(CutterGroup::Light), 7);
    }

    #[test]
    fn variants_for_multi_type_blocks() {
        assert_eq!(rules::variants_for_block("panel").len(), 15);
        assert_eq!(rules::variants_for_block("vanilla_trapdoors_compat").len(), 15);
        assert_eq!(rules::variants_for_block("post").len(), 6);
        assert_eq!(rules::variants_for_block("vanilla_doors_compat").len(), 4);
        assert_eq!(rules::variants_for_block("fancy_door"), vec!["creeper", "full"]);
        assert_eq!(rules::variants_for_block("fancy_trapdoors"), vec!["creeper", "full"]);
        assert!(rules::variants_for_block("beige_bricks").is_empty());
    }

    #[test]
    fn texture_data_roundtrip_and_summary() {
        let td = TextureData::from_slots(Some("minecraft:spruce_planks"), Some("minecraft:stone"));
        let enc = td.encode();
        let dec = TextureData::decode(&enc);
        assert_eq!(td, dec);
        assert!(td.summary().contains("spruce_planks"));
        assert!(td.summary().contains("stone"));
    }

    #[test]
    fn cutter_session_slot_validation_and_cycling() {
        let mut s = CutterSession::default();
        assert!(s.set_slot(2, "minecraft:stone").is_err());
        assert!(s.set_slot(0, "BAD ID!").is_err());
        assert_eq!(s.set_slot(0, "oak_planks").unwrap(), "minecraft:oak_planks");
        assert_eq!(s.set_slot(1, "minecraft:stone_bricks").unwrap(), "minecraft:stone_bricks");

        s.select_group(CutterGroup::Post);
        let first = s.current_recipe().unwrap().id;
        let next = s.cycle_recipe(true).unwrap().id;
        assert_ne!(first, next);
        let back = s.cycle_recipe(false).unwrap().id;
        assert_eq!(first, back);
    }

    #[test]
    fn cutter_plan_craft_merges_same_material_and_scales_output() {
        let mut s = CutterSession::default();
        s.set_slot(0, "minecraft:oak_planks").unwrap();
        s.set_slot(1, "minecraft:oak_planks").unwrap();
        let plan = s.plan_craft("framed", 3, true).unwrap();
        assert_eq!(plan.output_block_id, "domum_ornamentum:framed");
        assert_eq!(plan.output_count, 12); // 4 per batch * 3
        assert_eq!(plan.materials, vec![("minecraft:oak_planks".to_string(), 6)]);
    }

    #[test]
    fn cutter_plan_craft_enforces_explicit_slots_and_batch_bounds() {
        let s = CutterSession::default();
        assert!(s.plan_craft("framed", 0, false).is_err());
        assert!(s.plan_craft("framed", 65, false).is_err());
        assert!(s.plan_craft("nonexistent", 1, false).is_err());
        assert!(s.plan_craft("framed", 1, true).is_err());
        let def_plan = s.plan_craft("framed", 2, false).unwrap();
        assert_eq!(def_plan.output_count, 8);
        assert_eq!(def_plan.materials.len(), 2);
    }

    #[test]
    fn tooltip_lines_include_variant_materials_light_and_floating() {
        let lines = rules::tooltip_lines_for_block(
            "domum_ornamentum:framed_light",
            Some("slot_0=minecraft:oak_planks;slot_1=minecraft:glowstone"),
            None,
        );
        assert!(lines.iter().any(|l| l.contains("Light level: 15")));
        assert!(lines.iter().any(|l| l.contains("oak_planks")));

        let c_lines = rules::tooltip_lines_for_block("domum_ornamentum:white_floating_carpet", None, None);
        assert!(c_lines.iter().any(|l| l.contains("Floats without support")));

        let d_lines = rules::tooltip_lines_for_block("domum_ornamentum:fancy_door", None, Some("creeper"));
        assert!(d_lines.iter().any(|l| l.contains("creeper")));
    }

    #[test]
    fn find_recipe_by_bare_or_full_id() {
        let a = rules::find_recipe("panel_boss").unwrap();
        let b = rules::find_recipe("domum_ornamentum:panel_boss").unwrap();
        let c = rules::find_recipe("minecraft:panel_boss").unwrap();
        assert_eq!(a, b);
        assert_eq!(a, c);
        assert_eq!(a.variant, Some("boss"));
        assert_eq!(a.count, 4);
        // Ambiguous block id with multiple variants returns None
        assert!(rules::find_recipe("domum_ornamentum:panel").is_none());
        // Unambiguous block id resolves cleanly
        assert!(rules::find_recipe("domum_ornamentum:shingle").is_some());
        assert!(rules::find_block("minecraft:fancy_door").is_some());
    }

    #[test]
    fn cutter_group_parse_and_formatting_helpers() {
        assert_eq!(CutterGroup::parse("post"), Some(CutterGroup::Post));
        assert_eq!(CutterGroup::parse("minecraft:post"), Some(CutterGroup::Post));
        assert_eq!(CutterGroup::parse("domum_ornamentum:panels"), Some(CutterGroup::Panel));
        assert_eq!(CutterGroup::parse("unknown"), None);
        assert_eq!(CutterGroup::Post.slug(), "post");
        assert_eq!(CutterGroup::Post.display_name(), "Posts");

        assert_eq!(rules::ARCHITECTS_CUTTER_ID, "domum_ornamentum:architectscutter");
        assert_eq!(rules::TEXTURE_DATA_KEY, "domum_ornamentum:texture_data");
        assert_eq!(rules::VARIANT_DATA_KEY, "domum_ornamentum:variant");
        assert!(rules::is_materially_textured("domum_ornamentum:framed"));
        assert!(!rules::is_materially_textured("domum_ornamentum:beige_bricks"));

        let mut s = CutterSession::default();
        s.set_slot(0, "oak_planks").unwrap();
        let status = s.format_status();
        assert!(status.contains("minecraft:oak_planks"));
        s.clear_slot(0).unwrap();
        assert!(s.clear_slot(5).is_err());
        assert!(s.slots[0].is_none());

        let r = rules::find_recipe("panel_boss").unwrap();
        let short = rules::format_recipe_short(r);
        assert!(short.contains("panel_boss") && short.contains("(boss) x4"));
    }
}
