#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;
    use serde_json::json;
    use std::collections::{BTreeMap, BTreeSet};

    fn set(items: &[&str]) -> BTreeSet<String> {
        items.iter().map(|s| (*s).to_owned()).collect()
    }

    fn sample_tags() -> BTreeMap<String, BTreeSet<String>> {
        let mut tags = BTreeMap::new();
        tags.insert(
            "c:ingots/copper".to_owned(),
            set(&[
                "mekanism:ingot_copper",
                "create:copper_ingot",
                "minecraft:copper_ingot",
                "thermal:copper_ingot",
            ]),
        );
        tags.insert(
            "c:ingots/tin".to_owned(),
            set(&[
                "mekanism:ingot_tin",
                "thermal:tin_ingot",
                "indrev:tin_ingot",
            ]),
        );
        tags.insert(
            "c:ores/iron".to_owned(),
            set(&[
                "minecraft:iron_ore",
                "mekanism:iron_ore",
                "minecraft:deepslate_iron_ore",
                "mekanism:deepslate_iron_ore",
            ]),
        );
        tags.insert(
            "c:raw_materials/silver".to_owned(),
            set(&[
                "immersiveengineering:raw_silver",
                "mekanism:raw_silver",
            ]),
        );
        tags
    }

    #[test]
    fn id_normalization_and_validation() {
        assert!(is_valid_id(MOD_ID));
        assert!(is_valid_id("c:ingots/iron"));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("UPPER"));
        assert_eq!(normalize_id("iron_ingot"), "minecraft:iron_ingot");
        assert_eq!(normalize_id("#c:ingots/iron"), "c:ingots/iron");
        assert_eq!(id_namespace("iron_ingot"), "minecraft");
        assert_eq!(id_namespace("mekanism:ingot_tin"), "mekanism");
        assert_eq!(id_path("thermal:tin_ingot"), "tin_ingot");
    }

    #[test]
    fn ore_tag_classification_matches_upstream() {
        assert!(is_ore_tag("c:ores/iron"));
        assert!(is_ore_tag("c:ores/copper"));
        assert!(is_ore_tag("minecraft:iron_ores"));
        assert!(is_ore_tag("c:tin_ores"));
        assert!(!is_ore_tag("c:ingots/iron"));
        assert!(!is_ore_tag("c:ores/"));
        assert!(!is_ore_tag("othermod:iron_ores"));
    }

    #[test]
    fn config_roundtrip_and_upstream_defaults() {
        let cfg = AlmostUnifiedConfig::default();
        assert_eq!(cfg.unify.mod_priorities[0], "minecraft");
        assert!(cfg.unify.recipe_viewer_hiding);
        assert!(!cfg.unify.loot_unification);
        assert!(!cfg.startup.world_gen_unification);
        assert!(!cfg.startup.server_only);
        assert!(cfg.debug.cache_recipe_conditions);
        assert!(!cfg.debug.dump_duplicates);
        assert_eq!(cfg.tags.item_tag_inheritance_mode, InheritanceMode::Allow);
        assert_eq!(
            cfg.placeholders.placeholders.get("material").unwrap().len(),
            DEFAULT_MATERIALS.len()
        );

        let j = AlmostUnifiedConfig::to_pretty_json(&cfg.unify).unwrap();
        let back: UnificationConfig = AlmostUnifiedConfig::parse_or_default(&j);
        assert_eq!(back, cfg.unify);

        let broken: UnificationConfig = AlmostUnifiedConfig::parse_or_default("{not json");
        assert_eq!(broken, UnificationConfig::default());
    }

    #[test]
    fn pattern_matcher_supports_regex_subset() {
        assert!(pattern_matches("c:ingots/.*", "c:ingots/tin"));
        assert!(!pattern_matches("c:ingots/.*", "c:dusts/tin"));
        assert!(pattern_matches("(thermal|mekanism):.*_ingot", "thermal:tin_ingot"));
        assert!(!pattern_matches("(thermal|mekanism):.*_ingot", "create:brass_ingot"));
        assert!(pattern_matches("^minecraft:iron_ore$", "minecraft:iron_ore"));
        assert!(pattern_matches("c:[a-z_]+/copper", "c:raw_materials/copper"));
        assert!(!pattern_matches("c:[a-z_]+/copper", "c:123/copper"));
    }

    #[test]
    fn placeholder_expansion_and_stone_variants() {
        let mut ph = BTreeMap::new();
        ph.insert("material".to_owned(), vec!["tin".to_owned(), "lead".to_owned()]);
        let expanded = expand_tag_patterns(
            &["c:ingots/{material}".to_owned(), "c:dusts/{unknown}".to_owned()],
            &ph,
        );
        assert!(expanded.contains("c:ingots/tin"));
        assert!(expanded.contains("c:ingots/lead"));
        assert!(!expanded.contains("c:dusts/{unknown}"));

        let sv = StoneVariants::new(&DEFAULT_STONE_VARIANTS.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>());
        assert_eq!(sv.variant_of("minecraft:iron_ore"), "");
        assert_eq!(sv.variant_of("minecraft:deepslate_iron_ore"), "deepslate");
        assert_eq!(sv.variant_of("mod:end_stone_copper_ore"), "end_stone");
        assert_eq!(sv.variant_of("mod:stone_iron_ore"), "");
        assert_eq!(sv.variant_of("minecraft:iron_ingot"), "");
    }

    #[test]
    fn mod_priorities_and_overrides_win_correctly() {
        let mut cfg = AlmostUnifiedConfig::default();
        cfg.unify
            .priority_overrides
            .insert("c:ingots/tin".to_owned(), "mekanism".to_owned());
        let lookup = UnificationLookup::build(&cfg, &sample_tags());

        // minecraft wins copper
        assert_eq!(lookup.tag_target_item("c:ingots/copper"), Some("minecraft:copper_ingot"));
        assert_eq!(
            lookup.variant_item_target("thermal:copper_ingot"),
            Some("minecraft:copper_ingot")
        );
        assert_eq!(lookup.variant_item_target("minecraft:copper_ingot"), None);

        // priority override forces mekanism for tin
        assert_eq!(lookup.tag_target_item("c:ingots/tin"), Some("mekanism:ingot_tin"));
        assert_eq!(
            lookup.variant_item_target("thermal:tin_ingot"),
            Some("mekanism:ingot_tin")
        );

        // ore unification preserves stone variants!
        assert_eq!(
            lookup.variant_item_target("mekanism:iron_ore"),
            Some("minecraft:iron_ore")
        );
        assert_eq!(
            lookup.variant_item_target("mekanism:deepslate_iron_ore"),
            Some("minecraft:deepslate_iron_ore")
        );
        assert_eq!(lookup.variant_item_target("minecraft:deepslate_iron_ore"), None);

        // immersiveengineering beats mekanism for silver raw materials
        assert_eq!(
            lookup.variant_item_target("mekanism:raw_silver"),
            Some("immersiveengineering:raw_silver")
        );
    }

    #[test]
    fn ignored_tags_and_ignored_items_are_respected() {
        let mut cfg = AlmostUnifiedConfig::default();
        cfg.unify.ignored_tags.push("c:ingots/tin".to_owned());
        cfg.unify.ignored_items.push("create:copper_ingot".to_owned());
        let lookup = UnificationLookup::build(&cfg, &sample_tags());

        assert!(lookup.tag_entries("c:ingots/tin").is_none());
        assert_eq!(lookup.variant_item_target("create:copper_ingot"), None);
        assert_eq!(
            lookup.variant_item_target("thermal:copper_ingot"),
            Some("minecraft:copper_ingot")
        );
    }

    #[test]
    fn tag_substitutions_merge_entries_and_redirect_lookup() {
        let mut cfg = AlmostUnifiedConfig::default();
        cfg.tags.tag_substitutions.insert(
            "c:ingots/copper".to_owned(),
            set(&["forge:ingots/copper"]),
        );
        let mut tags = sample_tags();
        tags.insert("forge:ingots/copper".to_owned(), set(&["other:copper_ingot"]));
        cfg.unify.mod_priorities.push("other".to_owned());
        let lookup = UnificationLookup::build(&cfg, &tags);

        assert_eq!(
            lookup.substitutions().substitute_for("forge:ingots/copper"),
            Some("c:ingots/copper")
        );
        assert_eq!(
            lookup.variant_item_target("other:copper_ingot"),
            Some("minecraft:copper_ingot")
        );
        assert_eq!(
            lookup.tag_target_item("forge:ingots/copper"),
            Some("minecraft:copper_ingot")
        );
    }

    #[test]
    fn tag_inheritance_allow_and_deny_modes() {
        let cfg = AlmostUnifiedConfig::default();
        let mut tags = sample_tags();
        // Put the extra tag on a NON-target member (mekanism:ingot_tin),
        // so the unified target (thermal:tin_ingot) inherits it.
        tags.insert("minecraft:beacon_payment_items".to_owned(), set(&["mekanism:ingot_tin"]));
        let lookup = UnificationLookup::build(&cfg, &tags);

        // Upstream TagInheritance maps other_tag -> [patterns matching unified_tag].
        let mut rules_map = BTreeMap::new();
        rules_map.insert("minecraft:beacon_payment_items".to_owned(), set(&["c:ingots/.*"]));
        let allow_policy = TagInheritancePolicy::new(InheritanceMode::Allow, rules_map.clone());
        let add = allow_policy.compute_additions(&tags, &lookup);
        assert!(add["thermal:tin_ingot"].contains("minecraft:beacon_payment_items"));
        assert!(allow_policy.should_inherit_any(&["c:ingots/tin"], "minecraft:beacon_payment_items"));
        assert!(!allow_policy.should_inherit_any(&["c:dusts/tin"], "minecraft:beacon_payment_items"));

        let deny_policy = TagInheritancePolicy::new(InheritanceMode::Deny, rules_map);
        let deny_add = deny_policy.compute_additions(&tags, &lookup);
        assert!(deny_add.is_empty());
        assert!(deny_policy.should_inherit_any(&["c:dusts/tin"], "minecraft:beacon_payment_items"));
    }

    #[test]
    fn loot_table_unification_walks_nested_composite_entries() {
        let cfg = AlmostUnifiedConfig::default();
        let lookup = UnificationLookup::build(&cfg, &sample_tags());
        let mut table = json!({
            "pools": [{
                "rolls": 1,
                "entries": [
                    { "type": "minecraft:item", "name": "mekanism:ingot_tin" },
                    {
                        "type": "minecraft:alternatives",
                        "children": [
                            { "type": "minecraft:item", "name": "thermal:copper_ingot" },
                            { "type": "minecraft:item", "name": "mekanism:deepslate_iron_ore" }
                        ]
                    }
                ]
            }]
        });
        let (changed, count) = unify_loot_table_json("test:chests/ore", &mut table, &lookup);
        assert!(changed);
        assert_eq!(count, 3);
        assert_eq!(table["pools"][0]["entries"][0]["name"], "thermal:tin_ingot");
        assert_eq!(table["pools"][0]["entries"][1]["children"][0]["name"], "minecraft:copper_ingot");
        assert_eq!(
            table["pools"][0]["entries"][1]["children"][1]["name"],
            "minecraft:deepslate_iron_ore"
        );

        let mut ignored_cfg = cfg.clone();
        ignored_cfg.unify.ignored_loot_tables.push("test:chests/.*".to_owned());
        let ignored_lookup = UnificationLookup::build(&ignored_cfg, &sample_tags());
        let (changed2, count2) = unify_loot_table_json("test:chests/ore", &mut table, &ignored_lookup);
        assert!(!changed2);
        assert_eq!(count2, 0);
    }

    #[test]
    fn duplicate_recipe_detection_respects_rules_and_priority() {
        let cfg = AlmostUnifiedConfig::default();
        let priorities = ModPriorities::new(cfg.unify.mod_priorities.clone(), BTreeMap::new());
        let recipes = vec![
            RecipeRecord {
                id: "mekanism:tin_smelt".to_owned(),
                recipe_type: "minecraft:smelting".to_owned(),
                json: json!({
                    "ingredient": {"item": "mekanism:raw_tin"},
                    "result": {"id": "thermal:tin_ingot"},
                    "cookingtime": 200,
                    "experience": 0.7,
                    "group": "tin"
                }),
            },
            RecipeRecord {
                id: "thermal:tin_smelt".to_owned(),
                recipe_type: "minecraft:smelting".to_owned(),
                json: json!({
                    "ingredient": {"item": "mekanism:raw_tin"},
                    "result": {"id": "thermal:tin_ingot"},
                    "cookingtime": 200,
                    "experience": 1.0,
                    "group": "other_group"
                }),
            },
            RecipeRecord {
                id: "indrev:tin_smelt".to_owned(),
                recipe_type: "minecraft:smelting".to_owned(),
                json: json!({
                    "ingredient": {"item": "mekanism:raw_tin"},
                    "result": {"id": "thermal:tin_ingot"},
                    "cookingtime": 100,
                    "experience": 0.5
                }),
            },
        ];

        let report = detect_duplicates(&recipes, &cfg.duplicates, &priorities);
        assert_eq!(report.total_recipes, 3);
        assert_eq!(report.duplicate_groups.len(), 1);
        assert_eq!(report.total_duplicates, 2);
        // thermal wins due to higher experience (1.0 > 0.7 > 0.5)
        assert_eq!(report.duplicate_groups[0].winner, "thermal:tin_smelt");
    }

    #[test]
    fn crafting_recipe_choice_picks_highest_priority_unified_result() {
        let cfg = AlmostUnifiedConfig::default();
        let lookup = UnificationLookup::build(&cfg, &sample_tags());
        let choice = lookup.choose_crafting_recipe(&[
            "mekanism:ingot_tin",
            "indrev:tin_ingot",
            "thermal:tin_ingot",
        ]);
        assert_eq!(choice, 2); // thermal > mekanism > indrev
    }

    #[test]
    fn world_stripper_bounds_and_removal_predicate() {
        let mut job = StripJob::new("minecraft:overworld".to_owned(), 10, 20, 1, 0, 2);
        assert_eq!(job.total, 3 * 3 * 2);
        let mut positions = Vec::new();
        while let Some(p) = job.next_pos() {
            positions.push(p);
        }
        assert!(job.is_done());
        assert_eq!(positions.len(), 18);
        assert_eq!(positions[0], [9, 0, 19]);
        assert_eq!(positions[17], [11, 1, 21]);
        assert_eq!(job.remaining(), 0);

        // Clamp negative/oversized radii
        let clamped = StripJob::new("minecraft:overworld".to_owned(), 0, 0, 999, 0, 1);
        assert_eq!(clamped.max_x, STRIP_MAX_RADIUS);

        assert!(should_strip_block(false, false, false, false));
        assert!(!should_strip_block(true, false, false, false));
        assert!(!should_strip_block(false, true, false, false));
        assert!(!should_strip_block(false, false, true, false));
        assert!(!should_strip_block(false, false, false, true));
        assert!(is_ore_block_id_heuristic("minecraft:deepslate_iron_ore"));
        assert!(is_ore_block_id_heuristic("minecraft:ancient_debris"));
        assert!(!is_ore_block_id_heuristic("minecraft:stone"));
    }

    #[test]
    fn command_formatting_is_informative() {
        let cfg = AlmostUnifiedConfig::default();
        let lookup = UnificationLookup::build(&cfg, &sample_tags());
        assert!(format_help_lines().iter().any(|l| l.contains("AlmostUnified")));
        let status = format_status(lookup.stats(), 10, false, 1, 2, 3, Some(42));
        assert!(status.contains("tags=4"));
        assert!(status.contains("priorities=10"));
        assert!(status.contains("active(42 left)"));
        assert!(format_lookup("mekanism:ingot_tin", &lookup).contains("thermal:tin_ingot"));
        assert!(format_tag("c:ingots/copper", &lookup).contains("minecraft:copper_ingot"));
        assert_eq!(lookup.priorities().priorities()[0], "minecraft");
        assert!(!lookup.stone_variants().variants().is_empty());
        assert!(lookup.substitutions().is_empty());
        assert!(lookup.substitutions().replaced_by("c:ingots/copper").is_none());
        assert_eq!(STRIP_DEFAULT_RADIUS, 16);
        assert_eq!(STRIP_BLOCKS_PER_TICK, 4096);
    }

    #[test]
    fn shaped_crafting_override_ignores_pattern_and_key() {
        let cfg = AlmostUnifiedConfig::default();
        let priorities = ModPriorities::new(cfg.unify.mod_priorities.clone(), BTreeMap::new());
        let recipes = vec![
            RecipeRecord {
                id: "mekanism:gear".to_owned(),
                recipe_type: "minecraft:crafting_shaped".to_owned(),
                json: json!({
                    "pattern": [" X ", "X X", " X "],
                    "key": {"X": {"item": "minecraft:iron_ingot"}},
                    "result": {"id": "thermal:iron_gear", "count": 1}
                }),
            },
            RecipeRecord {
                id: "thermal:gear".to_owned(),
                recipe_type: "minecraft:crafting_shaped".to_owned(),
                json: json!({
                    "pattern": [" I ", "I I", " I "],
                    "key": {"I": {"item": "minecraft:iron_ingot"}},
                    "result": {"id": "thermal:iron_gear", "count": 1}
                }),
            },
        ];
        let report = detect_duplicates(&recipes, &cfg.duplicates, &priorities);
        assert_eq!(report.total_duplicates, 1);
        assert_eq!(report.duplicate_groups[0].winner, "thermal:gear");
    }

    #[test]
    fn shaped_crafting_compare_rejects_different_ingredients_shapes_and_missing_keys() {
        let cfg = AlmostUnifiedConfig::default();
        let priorities = ModPriorities::new(cfg.unify.mod_priorities.clone(), BTreeMap::new());
        let recipes = vec![
            RecipeRecord {
                id: "thermal:gear_iron".to_owned(),
                recipe_type: "minecraft:crafting_shaped".to_owned(),
                json: json!({
                    "pattern": [" X ", "X X", " X "],
                    "key": {"X": {"item": "minecraft:iron_ingot"}},
                    "result": {"id": "thermal:iron_gear", "count": 1}
                }),
            },
            // Different ingredient with identical pattern and result
            RecipeRecord {
                id: "mekanism:gear_steel".to_owned(),
                recipe_type: "minecraft:crafting_shaped".to_owned(),
                json: json!({
                    "pattern": [" X ", "X X", " X "],
                    "key": {"X": {"item": "mekanism:ingot_steel"}},
                    "result": {"id": "thermal:iron_gear", "count": 1}
                }),
            },
            // Different shape with same ingredient and result
            RecipeRecord {
                id: "indrev:gear_square".to_owned(),
                recipe_type: "minecraft:crafting_shaped".to_owned(),
                json: json!({
                    "pattern": ["XX", "XX"],
                    "key": {"X": {"item": "minecraft:iron_ingot"}},
                    "result": {"id": "thermal:iron_gear", "count": 1}
                }),
            },
            // Invalid missing key symbol
            RecipeRecord {
                id: "create:gear_invalid".to_owned(),
                recipe_type: "minecraft:crafting_shaped".to_owned(),
                json: json!({
                    "pattern": [" Z "],
                    "key": {"X": {"item": "minecraft:iron_ingot"}},
                    "result": {"id": "thermal:iron_gear", "count": 1}
                }),
            },
        ];
        let report = detect_duplicates(&recipes, &cfg.duplicates, &priorities);
        assert_eq!(report.total_duplicates, 0);
        assert!(report.duplicate_groups.is_empty());
    }

    #[test]
    fn compare_settings_uses_upstream_ignored_fields_and_implicit_counts() {
        let raw = r#"{"ignored_fields":["group","category"],"rules":{"energy":"HigherRule"},"handle_implicit_counts":true}"#;
        let parsed: CompareSettings = AlmostUnifiedConfig::parse_or_default(raw);
        assert!(parsed.handle_implicit_counts);
        assert!(parsed.is_ignored("group"));
        assert_eq!(parsed.rules.get("energy"), Some(&CompareRuleKind::Higher));

        // Legacy alias `ignore_fields` still deserializes
        let alias_raw = r#"{"ignore_fields":["group"]}"#;
        let alias_parsed: CompareSettings = AlmostUnifiedConfig::parse_or_default(alias_raw);
        assert!(alias_parsed.is_ignored("group"));

        // Serializes upstream key name `ignored_fields`
        let ser = AlmostUnifiedConfig::to_pretty_json(&parsed).unwrap();
        assert!(ser.contains("\"ignored_fields\""));
        assert!(!ser.contains("\"ignore_fields\""));

        // Direct canonicalize_recipe_json strips ignored fields and implicit count: 1
        let c1 = canonicalize_recipe_json(
            &json!({"group": "a", "result": {"id": "minecraft:iron_ingot", "count": 1}}),
            &parsed,
        );
        let c2 = canonicalize_recipe_json(
            &json!({"group": "b", "result": {"id": "minecraft:iron_ingot"}}),
            &parsed,
        );
        assert_eq!(c1, c2);

        let mut cfg = AlmostUnifiedConfig::default();
        cfg.duplicates.default_duplicate_rules.handle_implicit_counts = true;
        let priorities = ModPriorities::new(cfg.unify.mod_priorities.clone(), BTreeMap::new());
        let recipes = vec![
            RecipeRecord {
                id: "thermal:implicit".to_owned(),
                recipe_type: "minecraft:smelting".to_owned(),
                json: json!({
                    "ingredient": {"item": "minecraft:iron_ore"},
                    "result": {"id": "minecraft:iron_ingot"}
                }),
            },
            RecipeRecord {
                id: "mekanism:explicit_one".to_owned(),
                recipe_type: "minecraft:smelting".to_owned(),
                json: json!({
                    "ingredient": {"item": "minecraft:iron_ore"},
                    "result": {"id": "minecraft:iron_ingot", "count": 1}
                }),
            },
            RecipeRecord {
                id: "indrev:explicit_two".to_owned(),
                recipe_type: "minecraft:smelting".to_owned(),
                json: json!({
                    "ingredient": {"item": "minecraft:iron_ore"},
                    "result": {"id": "minecraft:iron_ingot", "count": 2}
                }),
            },
        ];
        let report = detect_duplicates(&recipes, &cfg.duplicates, &priorities);
        assert_eq!(report.duplicate_groups.len(), 1);
        assert_eq!(report.total_duplicates, 1);
        assert_eq!(report.duplicate_groups[0].winner, "thermal:implicit");
    }

    #[test]
    fn tag_config_emi_nested_schema_and_flat_fallback() {
        let mut cfg = TagConfig::default();
        cfg.emi_strict_hiding = true;
        let text = AlmostUnifiedConfig::to_pretty_json(&cfg).unwrap();
        let val: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(val["emi"]["emi_strict_hiding"], true);
        assert!(val.get("emi_strict_hiding").is_none());

        let back: TagConfig = AlmostUnifiedConfig::parse_or_default(&text);
        assert!(back.emi_strict_hiding);

        let flat: TagConfig = AlmostUnifiedConfig::parse_or_default(r#"{"emi_strict_hiding":true}"#);
        assert!(flat.emi_strict_hiding);
    }

    #[test]
    fn ignored_recipe_helpers_and_block_kind_mapping() {
        let mut cfg = AlmostUnifiedConfig::default();
        cfg.unify.ignored_recipe_ids.push("create:special_.*".to_owned());
        let lookup = UnificationLookup::build(&cfg, &sample_tags());
        assert!(lookup.is_ignored_recipe_type("cucumber:shaped_tag"));
        assert!(!lookup.is_ignored_recipe_type("minecraft:smelting"));
        assert!(lookup.is_ignored_recipe_id("create:special_gear"));
        assert!(!lookup.is_ignored_recipe_id(""));
        assert!(lookup.is_ignored_recipe(Some("minecraft:smelting"), Some("create:special_x")));
        assert!(lookup.is_ignored_recipe(Some("cucumber:shaped_tag"), Some("minecraft:foo")));
        assert!(!lookup.is_ignored_recipe(Some("minecraft:smelting"), Some("minecraft:iron_ingot")));

        assert_eq!(block_kind_to_recipe_type("minecraft:furnace"), Some("minecraft:smelting"));
        assert_eq!(block_kind_to_recipe_type("minecraft:blast_furnace"), Some("minecraft:blasting"));
        assert_eq!(block_kind_to_recipe_type("minecraft:smoker"), Some("minecraft:smoking"));
        assert_eq!(
            block_kind_to_recipe_type("minecraft:soul_campfire"),
            Some("minecraft:campfire_cooking")
        );
        assert_eq!(block_kind_to_recipe_type("minecraft:crafter"), Some("minecraft:crafting_shaped"));
        assert_eq!(block_kind_to_recipe_type("minecraft:chest"), None);

        assert!(is_ore_block_tag_name("c:ores"));
        assert!(is_ore_block_tag_name("c:ores/iron"));
        assert!(is_ore_block_tag_name("c:ores_in_ground/deepslate"));
        assert!(!is_ore_block_tag_name("c:ingots/iron"));
    }

    #[test]
    fn debug_dumps_duplicates_and_tooltip_formatters() {
        let cfg = AlmostUnifiedConfig::default();
        let lookup = UnificationLookup::build(&cfg, &sample_tags());
        let report = DuplicateReport {
            total_recipes: 5,
            duplicate_groups: vec![DuplicateGroup {
                recipe_type: "minecraft:smelting".to_owned(),
                winner: "thermal:tin".to_owned(),
                duplicates: vec!["mekanism:tin".to_owned()],
            }],
            total_duplicates: 1,
        };
        let dup_lines = format_duplicates(&report, 10);
        assert!(dup_lines[0].contains("groups=1 duplicates=1 scanned=5"));
        assert!(dup_lines[1].contains("winner=thermal:tin"));

        let overview = format_debug_overview(
            lookup.stats(),
            lookup.priorities().priorities(),
            &report,
            false,
            3,
            4,
            1,
            2,
        );
        assert!(overview.contains("Crafts Unified: 3"));
        assert!(overview.contains("Block Crafts Unified: 4"));
        assert!(format_debug_tags(&lookup).contains("#c:ingots/copper"));
        assert!(format_debug_duplicates(&report).contains("thermal:tin"));
        assert!(format_debug_unification(&lookup).contains("mekanism:ingot_tin -> thermal:tin_ingot"));

        assert_eq!(
            format_tooltip_line("mekanism:ingot_tin", &lookup),
            Some("AlmostUnified: #c:ingots/tin -> thermal:tin_ingot".to_owned())
        );
        assert_eq!(
            format_tooltip_line("thermal:tin_ingot", &lookup),
            Some("AlmostUnified: Unified (#c:ingots/tin)".to_owned())
        );
        assert_eq!(format_tooltip_line("minecraft:stick", &lookup), None);

        let ext = format_status_extended(lookup.stats(), 10, true, 1, 2, 3, 4, 5, None);
        assert!(ext.contains("crafts=3 block_crafts=4"));
        assert!(ext.contains("duplicates=5 strip=idle"));
    }

    #[test]
    fn stone_variants_respect_ores_in_ground_tags() {
        let mut cfg = AlmostUnifiedConfig::default();
        cfg.unify.mod_priorities = vec!["minecraft".to_owned(), "custommod".to_owned()];
        let mut item_tags = BTreeMap::new();
        item_tags.insert(
            "c:ores/zinc".to_owned(),
            set(&[
                "minecraft:weird_zinc_block",
                "custommod:weird_zinc_block",
                "minecraft:deep_zinc_block",
                "custommod:deep_zinc_block",
            ]),
        );
        let mut block_tags = BTreeMap::new();
        block_tags.insert(
            "c:ores_in_ground/deepslate".to_owned(),
            set(&["minecraft:deep_zinc_block", "custommod:deep_zinc_block"]),
        );
        block_tags.insert(
            "c:ores_in_ground/end_stone".to_owned(),
            set(&["minecraft:weird_zinc_block"]),
        );
        let lookup = UnificationLookup::build_with_block_tags(&cfg, &item_tags, &block_tags);

        // deepslate tag matches both so custommod remaps to minecraft
        assert_eq!(
            lookup.variant_item_target("custommod:deep_zinc_block"),
            Some("minecraft:deep_zinc_block")
        );
        // end_stone tag separates minecraft:weird_zinc_block from default custommod:weird_zinc_block
        assert_eq!(
            lookup.variant_item_target("custommod:weird_zinc_block"),
            None
        );
    }

    #[test]
    fn crafting_recipe_choice_breaks_identical_output_ties_by_recipe_priority() {
        let cfg = AlmostUnifiedConfig::default();
        let lookup = UnificationLookup::build(&cfg, &sample_tags());
        let choice = lookup.choose_crafting_recipe_with_ids(
            &[
                "indrev:tin_ingot_from_block",
                "thermal:tin_ingot_from_block",
                "mekanism:tin_ingot_from_block",
            ],
            &[
                "thermal:tin_ingot",
                "thermal:tin_ingot",
                "thermal:tin_ingot",
            ],
        );
        assert_eq!(choice, 1); // thermal > mekanism > indrev
    }

    #[test]
    fn custom_tag_pack_files_emit_valid_non_replacing_optional_entries() {
        let mut tag_cfg = TagConfig::default();
        tag_cfg.custom_tags.insert(
            "c:ingots/testium".to_owned(),
            set(&["mod_a:testium_ingot", "mod_b:testium_ingot"]),
        );
        tag_cfg.custom_tags.insert(
            "INVALID TAG!".to_owned(),
            set(&["mod_a:bad"]),
        );
        let files = build_custom_tag_pack_files(&tag_cfg);
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].0, "tags/c:item/ingots/testium");
        let parsed: serde_json::Value = serde_json::from_slice(&files[0].1).unwrap();
        assert_eq!(parsed["replace"], false);
        assert_eq!(parsed["values"].as_array().unwrap().len(), 2);
        assert_eq!(parsed["values"][0]["id"], "mod_a:testium_ingot");
        assert_eq!(parsed["values"][0]["required"], false);
    }
}
