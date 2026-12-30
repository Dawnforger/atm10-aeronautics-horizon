#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::{
        self, CropDescriptor, CropTier, GeneralConfig, SoilIngredient, TierConfig, TierConfigStore,
        FERTILIZED_ESSENCE_ID, TAG_DIRT_SOIL,
    };

    fn expand_tag(tag: &str) -> Vec<String> {
        rules::expand_soil_tier_tag(tag, true)
            .into_iter()
            .map(str::to_owned)
            .collect()
    }

    #[test]
    fn validates_ids_and_resource_locations() {
        assert!(rules::is_valid_id(rules::MOD_ID));
        assert!(!rules::is_valid_id(""));
        assert!(!rules::is_valid_id("BadCase"));

        assert!(rules::is_valid_resource_location("mysticalagriculture:inferium"));
        assert!(rules::is_valid_resource_location("botanypotsmystical:soil/inferium"));
        assert!(!rules::is_valid_resource_location("no_colon"));
        assert!(!rules::is_valid_resource_location(":missing_ns"));
        assert!(!rules::is_valid_resource_location("missing_path:"));
        assert!(!rules::is_valid_resource_location("a:b:c"));
        assert!(!rules::is_valid_resource_location("Upper:path"));
    }

    #[test]
    fn tier_tick_rate_matches_upstream_formula_exactly() {
        // Matches TierConfig.java: 1200 + floor(max(0, tier - 1) * 0.25 * 1200)
        assert_eq!(TierConfig::default_tick_rate(0), 1200);
        assert_eq!(TierConfig::default_tick_rate(1), 1200);
        assert_eq!(TierConfig::default_tick_rate(2), 1500);
        assert_eq!(TierConfig::default_tick_rate(3), 1800);
        assert_eq!(TierConfig::default_tick_rate(4), 2100);
        assert_eq!(TierConfig::default_tick_rate(5), 2400);
        assert_eq!(TierConfig::default_tick_rate(6), 2700);
        assert_eq!(TierConfig::default_tick_rate(-3), 1200);
    }

    #[test]
    fn soil_tier_tag_hierarchy_matches_datapack_tags() {
        assert_eq!(
            rules::expand_soil_tier_tag("botanypotsmystical:soil/elemental", true),
            vec![
                "mysticalagriculture:inferium_farmland",
                "mysticalagriculture:prudentium_farmland",
                "mysticalagriculture:tertium_farmland",
                "mysticalagriculture:imperium_farmland",
                "mysticalagriculture:supremium_farmland",
                "mysticalagradditions:insanium_farmland",
            ]
        );
        assert_eq!(
            rules::expand_soil_tier_tag("botanypotsmystical:soil/tertium", false),
            vec![
                "mysticalagriculture:tertium_farmland",
                "mysticalagriculture:imperium_farmland",
                "mysticalagriculture:supremium_farmland",
            ]
        );
        assert_eq!(
            rules::expand_soil_tier_tag("#botanypotsmystical:soil/insanium", true),
            vec!["mysticalagradditions:insanium_farmland"]
        );
        assert!(rules::expand_soil_tier_tag("botanypotsmystical:soil/insanium", false).is_empty());
        assert!(rules::expand_soil_tier_tag("botanypotsmystical:soil/unknown", true).is_empty());
    }

    #[test]
    fn soil_tag_for_tier_respects_mystical_agradditions_flag() {
        assert_eq!(
            rules::soil_tag_for_tier("mysticalagriculture:elemental", false),
            Some("botanypotsmystical:soil/elemental")
        );
        assert_eq!(
            rules::soil_tag_for_tier("mysticalagriculture:5", false),
            Some("botanypotsmystical:soil/supremium")
        );
        assert_eq!(
            rules::soil_tag_for_tier("mysticalagradditions:6", false),
            None
        );
        assert_eq!(
            rules::soil_tag_for_tier("mysticalagradditions:6", true),
            Some("botanypotsmystical:soil/insanium")
        );
    }

    #[test]
    fn secondary_chance_matches_ma_crop_on_inferium_farmland() {
        // Tier 1 effective farmland is inferium_farmland -> 0.1 base + 0.1 effective = 0.2
        let inferium = CropDescriptor::from_crop_id(
            "mysticalagriculture:inferium",
            CropTier::builtin("mysticalagriculture:1").unwrap(),
        );
        assert!((inferium.secondary_chance_on_inferium_farmland() - 0.2).abs() < 1e-6);

        // Tier 5 effective farmland is supremium_farmland -> 0.1 base only on inferium_farmland
        let diamond = CropDescriptor::from_crop_id(
            "mysticalagriculture:diamond",
            CropTier::builtin("mysticalagriculture:5").unwrap(),
        );
        assert!((diamond.secondary_chance_on_inferium_farmland() - 0.1).abs() < 1e-6);

        // Custom override above 1.0 clamps to 1.0
        let mut high = inferium.clone();
        high.base_secondary_chance = Some(0.95);
        assert!((high.secondary_chance_on_inferium_farmland() - 1.0).abs() < 1e-6);

        // respect_effective_farmland = false omits +0.1 bonus
        let mut no_bonus = inferium.clone();
        no_bonus.respects_effective_farmland = false;
        assert!((no_bonus.secondary_chance_on_inferium_farmland() - 0.1).abs() < 1e-6);

        // Disabled secondary seed drop on tier -> 0.0
        let mut disabled = inferium;
        disabled.tier.has_secondary_seed_drop = false;
        assert_eq!(disabled.secondary_chance_on_inferium_farmland(), 0.0);
    }

    #[test]
    fn resolve_mystical_crop_default_drops_and_soil() {
        let cfg = GeneralConfig::default();
        let tiers = TierConfigStore::default();
        let crop = CropDescriptor::from_crop_id(
            "mysticalagriculture:iron",
            CropTier::builtin("mysticalagriculture:3").unwrap(),
        );
        let resolved = rules::resolve_mystical_crop(&crop, &cfg, &tiers, true);

        assert_eq!(resolved.growth_ticks, 1800);
        assert_eq!(resolved.light_level, 0);
        assert_eq!(resolved.growth_modifier, 1.0);
        assert_eq!(resolved.yield_modifier, 1.0);
        assert_eq!(
            resolved.soil,
            SoilIngredient::Tag("botanypotsmystical:soil/tertium".into())
        );
        assert!(resolved
            .soil
            .matches_item("mysticalagriculture:tertium_farmland", &expand_tag));
        assert!(resolved
            .soil
            .matches_item("mysticalagriculture:supremium_farmland", &expand_tag));
        assert!(!resolved
            .soil
            .matches_item("mysticalagriculture:inferium_farmland", &expand_tag));

        // 5 drops: guaranteed seed, secondary seed (10%), guaranteed essence, secondary essence (10%), fertilized essence (10%)
        assert_eq!(resolved.drops.len(), 5);
        assert_eq!(resolved.drops[0].item_id, "mysticalagriculture:iron_seeds");
        assert_eq!(resolved.drops[0].chance, 1.0);
        assert_eq!(resolved.drops[1].item_id, "mysticalagriculture:iron_seeds");
        assert!((resolved.drops[1].chance - 0.1).abs() < 1e-6);
        assert_eq!(resolved.drops[2].item_id, "mysticalagriculture:iron_essence");
        assert_eq!(resolved.drops[2].chance, 1.0);
        assert_eq!(resolved.drops[3].item_id, "mysticalagriculture:iron_essence");
        assert!((resolved.drops[3].chance - 0.1).abs() < 1e-6);
        assert_eq!(resolved.drops[4].item_id, FERTILIZED_ESSENCE_ID);
        assert!((resolved.drops[4].chance - 0.1).abs() < 1e-6);
    }

    #[test]
    fn resolve_mystical_crop_crux_and_config_toggles() {
        let mut cfg = GeneralConfig::default();
        cfg.require_soil_tier = false;
        cfg.allow_seed_drops = false;
        cfg.allow_fertilized_essence_drops = false;

        let mut tiers = TierConfigStore::default();
        tiers.set("mysticalagradditions:6", 3000);

        let mut crop = CropDescriptor::from_crop_id(
            "mysticalagradditions:nether_star",
            CropTier::builtin("mysticalagradditions:6").unwrap(),
        );
        crop.crux_block_id = Some("mysticalagradditions:nether_star_crux".into());

        let resolved = rules::resolve_mystical_crop(&crop, &cfg, &tiers, false);
        assert_eq!(resolved.growth_ticks, 3000);
        assert_eq!(
            resolved.soil,
            SoilIngredient::Compound(vec![
                SoilIngredient::Tag(TAG_DIRT_SOIL.into()),
                SoilIngredient::Item("mysticalagradditions:nether_star_crux".into()),
            ])
        );
        assert!(resolved
            .soil
            .matches_item("mysticalagradditions:nether_star_crux", &expand_tag));
        // Only primary + secondary essence remain when seed & fertilized essence drops are disabled.
        assert_eq!(resolved.drops.len(), 2);
        assert_eq!(
            resolved.drops[0].item_id,
            "mysticalagriculture:nether_star_essence"
        );
    }

    #[test]
    fn tier_6_without_mystical_agradditions_falls_back_to_farmland_item() {
        let cfg = GeneralConfig::default();
        let tiers = TierConfigStore::default();
        let crop = CropDescriptor::from_crop_id(
            "mysticalagradditions:dragon_egg",
            CropTier::builtin("mysticalagradditions:6").unwrap(),
        );

        let without = rules::resolve_mystical_crop(&crop, &cfg, &tiers, false);
        assert_eq!(
            without.soil,
            SoilIngredient::Item("mysticalagradditions:insanium_farmland".into())
        );

        let with = rules::resolve_mystical_crop(&crop, &cfg, &tiers, true);
        assert_eq!(
            with.soil,
            SoilIngredient::Tag("botanypotsmystical:soil/insanium".into())
        );
    }

    #[test]
    fn secondary_seed_drop_flag_suppresses_only_bonus_seed() {
        let mut cfg = GeneralConfig::default();
        cfg.secondary_seed_drops = false;
        let tiers = TierConfigStore::default();
        let crop = CropDescriptor::from_crop_id(
            "mysticalagriculture:coal",
            CropTier::builtin("mysticalagriculture:2").unwrap(),
        );
        let resolved = rules::resolve_mystical_crop(&crop, &cfg, &tiers, true);
        assert_eq!(resolved.drops.len(), 4);
        assert_eq!(
            resolved
                .drops
                .iter()
                .filter(|d| d.item_id == "mysticalagriculture:coal_seeds")
                .count(),
            1
        );
    }

    #[test]
    fn config_toml_roundtrip_and_set_key_validation() {
        let mut cfg = GeneralConfig {
            require_soil_tier: false,
            allow_fertilized_essence_drops: false,
            allow_seed_drops: true,
            secondary_seed_drops: false,
            fertilized_essence_drop_chance: 0.35,
        };
        let toml = cfg.to_toml();
        let mut parsed = GeneralConfig::default();
        parsed.merge_toml(&toml);
        assert_eq!(parsed, cfg);

        // Clamping & error cases
        cfg.set_key("fertilized_essence_drop_chance", "1.5").unwrap();
        assert_eq!(cfg.fertilized_essence_drop_chance, 1.0);
        cfg.set_key("fertilized_essence_drop_chance", "-0.5").unwrap();
        assert_eq!(cfg.fertilized_essence_drop_chance, 0.0);
        assert!(cfg.set_key("nonexistent", "true").is_err());
        assert!(cfg.set_key("require_soil_tier", "maybe").is_err());
        assert!(cfg.set_key("fertilized_essence_drop_chance", "NaN").is_err());

        let mut tiers = TierConfigStore::default();
        tiers.set("mysticalagriculture:1", 600);
        let tiers_toml = tiers.to_toml();
        let mut parsed_tiers = TierConfigStore::default();
        parsed_tiers.merge_toml(&tiers_toml);
        assert_eq!(
            parsed_tiers
                .get(&CropTier::builtin("mysticalagriculture:1").unwrap())
                .tier_tick_rate,
            600
        );
    }

    #[test]
    fn recipe_generation_and_parsing_roundtrip() {
        let upstream = rules::generate_upstream_crop_json(
            "mysticalagriculture:inferium_crop",
            "mysticalagriculture:inferium_seeds",
            "mysticalagriculture:inferium",
        );
        assert!(upstream.contains("\"bookshelf:load_conditions\""));
        assert!(upstream.contains("\"bookshelf:block_exists\""));
        assert!(upstream.contains("\"bookshelf:item_exists\""));
        assert_eq!(
            rules::parse_mystical_crop_recipe(&upstream).unwrap(),
            "mysticalagriculture:inferium"
        );

        let horizon = rules::generate_horizon_crop_json("mysticalcustomization:allthemodium");
        assert!(!horizon.contains("bookshelf:load_conditions"));
        assert_eq!(
            rules::parse_mystical_crop_recipe(&horizon).unwrap(),
            "mysticalcustomization:allthemodium"
        );

        assert!(rules::parse_mystical_crop_recipe("[]").is_err());
        assert!(rules::parse_mystical_crop_recipe("{\"type\":\"x\"}").is_err());
        assert!(rules::parse_mystical_crop_recipe("{\"crop_id\":\"BAD\"}").is_err());

        let soil = rules::generate_soil_recipe_json("mysticalagriculture:inferium_farmland", 0.15);
        assert_eq!(
            soil,
            "{\"type\":\"botanypots:block_derived_soil\",\"block\":\"mysticalagriculture:inferium_farmland\",\"growth_modifier\":0.15}"
        );

        let dirt_tag = rules::build_dirt_tag_json(&[
            ("mysticalagriculture:inferium_farmland", true),
            ("mysticalagradditions:insanium_farmland", false),
        ]);
        assert_eq!(
            dirt_tag,
            "{\"values\":[\"mysticalagriculture:inferium_farmland\",{\"id\":\"mysticalagradditions:insanium_farmland\",\"required\":false}]}"
        );
    }

    #[test]
    fn crux_block_mapping_covers_all_six_agradditions_crops() {
        let expected = [
            (
                "mysticalagradditions:awakened_draconium",
                "mysticalagradditions:awakened_draconium_crux",
            ),
            (
                "mysticalagradditions:dragon_egg",
                "mysticalagradditions:dragon_egg_crux",
            ),
            (
                "mysticalagradditions:gaia_spirit",
                "mysticalagradditions:gaia_spirit_crux",
            ),
            (
                "mysticalagradditions:nether_star",
                "mysticalagradditions:nether_star_crux",
            ),
            (
                "mysticalagradditions:neutronium",
                "mysticalagradditions:neutronium_crux",
            ),
            (
                "mysticalagradditions:nitro_crystal",
                "mysticalagradditions:nitro_crystal_crux",
            ),
        ];
        for (crop_id, crux_id) in expected {
            assert_eq!(rules::crux_block_for_crop(crop_id), Some(crux_id));
        }
        assert_eq!(rules::crux_block_for_crop("mysticalagriculture:inferium"), None);
        assert_eq!(
            rules::crux_block_for_crop("mysticalcustomization:allthemodium"),
            None
        );
    }

    #[test]
    fn zero_fertilized_essence_chance_omits_drop() {
        let mut cfg = GeneralConfig::default();
        cfg.fertilized_essence_drop_chance = 0.0;
        let tiers = TierConfigStore::default();
        let crop = CropDescriptor::from_crop_id(
            "mysticalagriculture:redstone",
            CropTier::builtin("mysticalagriculture:3").unwrap(),
        );
        let resolved = rules::resolve_mystical_crop(&crop, &cfg, &tiers, true);
        assert_eq!(resolved.drops.len(), 4);
        assert!(resolved
            .drops
            .iter()
            .all(|d| d.item_id != FERTILIZED_ESSENCE_ID));
    }

    #[test]
    fn set_key_covers_all_five_general_config_keys() {
        let mut cfg = GeneralConfig::default();
        assert_eq!(
            cfg.set_key("require_soil_tier", "false").unwrap(),
            "require_soil_tier = false"
        );
        assert_eq!(
            cfg.set_key("allow_fertilized_essence_drops", "false").unwrap(),
            "allow_fertilized_essence_drops = false"
        );
        assert_eq!(
            cfg.set_key("allow_seed_drops", "false").unwrap(),
            "allow_seed_drops = false"
        );
        assert_eq!(
            cfg.set_key("secondary_seed_drops", "false").unwrap(),
            "secondary_seed_drops = false"
        );
        assert_eq!(
            cfg.set_key("fertilized_essence_drop_chance", "0.25").unwrap(),
            "fertilized_essence_drop_chance = 0.25"
        );
        assert!(!cfg.require_soil_tier);
        assert!(!cfg.allow_fertilized_essence_drops);
        assert!(!cfg.allow_seed_drops);
        assert!(!cfg.secondary_seed_drops);
        assert!((cfg.fertilized_essence_drop_chance - 0.25).abs() < 1e-9);
    }

    #[test]
    fn tier_config_merge_toml_rejects_invalid_ids_and_non_positive_ticks() {
        let mut tiers = TierConfigStore::default();
        tiers.merge_toml(
            "# comment\n\
             \"invalid_no_colon\" = 100\n\
             \"mysticalagriculture:1\" = 0\n\
             \"mysticalagriculture:2\" = -50\n\
             \"mysticalagriculture:3\" = 900\n\
             \"custom:9\" = 3333\n",
        );
        assert_eq!(
            tiers
                .get(&CropTier::builtin("mysticalagriculture:1").unwrap())
                .tier_tick_rate,
            1200
        );
        assert_eq!(
            tiers
                .get(&CropTier::builtin("mysticalagriculture:2").unwrap())
                .tier_tick_rate,
            1500
        );
        assert_eq!(
            tiers
                .get(&CropTier::builtin("mysticalagriculture:3").unwrap())
                .tier_tick_rate,
            900
        );
        assert_eq!(tiers.get(&CropTier::by_value(9)).tier_tick_rate, 1200 + (8.0 * 0.25 * 1200.0) as i32);
        assert_eq!(
            tiers
                .get(&CropTier {
                    id: "custom:9".into(),
                    value: 9,
                    farmland_id: "custom:farmland".into(),
                    has_secondary_seed_drop: true,
                    base_secondary_chance: 0.1,
                })
                .tier_tick_rate,
            3333
        );
    }

    #[test]
    fn parse_recipe_handles_whitespace_nested_objects_and_all_optional_dirt_tag() {
        let nested = "{\n  \"nested\": { \"crop_id\": \"wrong:nested\" },\n  \"crop_id\" : \"mysticalagriculture:gold\"\n}";
        assert_eq!(
            rules::parse_mystical_crop_recipe(nested).unwrap(),
            "mysticalagriculture:gold"
        );
        let optional_tag = rules::build_dirt_tag_json(&[
            ("mysticalagriculture:inferium_farmland", false),
            ("mysticalagradditions:insanium_farmland", false),
        ]);
        assert_eq!(
            optional_tag,
            "{\"values\":[{\"id\":\"mysticalagriculture:inferium_farmland\",\"required\":false},{\"id\":\"mysticalagradditions:insanium_farmland\",\"required\":false}]}"
        );
    }
}
