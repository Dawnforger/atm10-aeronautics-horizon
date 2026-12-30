#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;
    use std::collections::BTreeSet;

    struct MockProbe {
        mods: BTreeSet<String>,
        blocks: BTreeSet<String>,
        farmlands: BTreeSet<String>,
        items: BTreeSet<String>,
    }

    impl MockProbe {
        fn new() -> Self {
            Self {
                mods: BTreeSet::new(),
                blocks: BTreeSet::new(),
                farmlands: BTreeSet::new(),
                items: BTreeSet::new(),
            }
        }
    }

    impl RegistryProbe for MockProbe {
        fn has_mod(&self, mod_id: &str) -> bool {
            self.mods.contains(mod_id)
        }
        fn block_exists(&self, id: &ResourceId) -> bool {
            self.blocks.contains(&id.as_string())
        }
        fn is_farmland(&self, id: &ResourceId) -> bool {
            self.farmlands.contains(&id.as_string())
        }
        fn item_exists(&self, id: &ResourceId) -> bool {
            self.items.contains(&id.as_string())
        }
    }

    #[test]
    fn mod_id_and_resource_id_validation() {
        assert!(is_valid_id(MOD_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("MysticalCustomization"));

        assert_eq!(
            ResourceId::parse("stone").unwrap().as_string(),
            "minecraft:stone"
        );
        assert_eq!(
            ResourceId::parse("mysticalagriculture:1").unwrap().as_string(),
            "mysticalagriculture:1"
        );
        assert_eq!(
            ResourceId::mod_resource("allthemodium").unwrap().as_string(),
            "mysticalcustomization:allthemodium"
        );
        assert!(ResourceId::parse("BAD:path").is_err());
        assert!(ResourceId::parse("a:b:c").is_err());
        assert!(ResourceId::parse("ns:Bad Path").is_err());
    }

    #[test]
    fn parse_hex_and_argb_color() {
        assert_eq!(parse_hex("FCFC3D", "color").unwrap(), 0xFCFC3D);
        assert_eq!(parse_hex("#bf991d", "color").unwrap(), 0xBF991D);
        assert_eq!(parse_hex("ffffff", "color").unwrap(), 0xFFFFFF);
        assert!(parse_hex("", "color").is_err());
        assert!(parse_hex("#1234567", "color").is_err());
        assert!(parse_hex("zzzzzz", "color").is_err());

        assert_eq!(argb_color(204, 0x00FF00) as u32, 0xCC00_FF00);
    }

    #[test]
    fn garbage_seed_names_match_upstream() {
        for name in [
            "prudentium",
            "tertium",
            "imperium",
            "supremium",
            "awakened_supremium",
            "insanium",
            "fertilized",
        ] {
            assert!(is_garbage_seed(name), "{name}");
        }
        assert!(!is_garbage_seed("iron"));
        assert!(!is_garbage_seed("allthemodium"));
    }

    #[test]
    fn json_parser_handles_escapes_unicode_numbers_and_errors() {
        let parsed = parse_json(
            r#"{"text":"line\n\"ok\" \u00a7b\uD83D\uDE00","num":-1.5e2,"ok":true,"nil":null,"arr":[1,2]}"#,
        )
        .unwrap();
        let obj = parsed.as_object().unwrap();
        assert_eq!(obj["text"].as_str().unwrap(), "line\n\"ok\" §b😀");
        assert_eq!(obj["num"].gson_as_double("num").unwrap(), -150.0);
        assert!(obj["ok"].gson_as_bool("ok").unwrap());
        assert_eq!(obj["nil"], JsonValue::Null);
        assert!(parse_json(r#"{"a":1} trailing"#).is_err());
        assert!(parse_json(r#"{"a":}"#).is_err());
        assert!(parse_json(r#"["unterminated""#).is_err());
    }

    #[test]
    fn gson_boolean_coercion_accepts_strings_like_atm10a() {
        let val = parse_json(r#"{"enabled":"true","disabled":"false"}"#).unwrap();
        let obj = val.as_object().unwrap();
        assert!(obj["enabled"].gson_as_bool("enabled").unwrap());
        assert!(!obj["disabled"].gson_as_bool("disabled").unwrap());
    }

    #[test]
    fn crop_filename_stripping() {
        assert_eq!(
            crop_id_from_filename("allthemodium.json"),
            Some("allthemodium".to_owned())
        );
        assert_eq!(
            crop_id_from_filename("Upper.JSON"),
            Some("Upper".to_owned())
        );
        assert_eq!(crop_id_from_filename("notes.txt"), None);
        assert_eq!(crop_id_from_filename(".json"), None);
        assert_eq!(crop_id_from_filename(".JSON"), None);
    }

    #[test]
    fn atm10a_tier_and_crops_load_cleanly_with_deferred_resolution() {
        let mut probe = MockProbe::new();
        probe.farmlands.insert("mysticalagradditions:insanium_farmland".into());
        probe.blocks.insert("mysticalagradditions:insanium_farmland".into());
        probe.blocks.insert("kubejs:magical_soil".into());
        probe.items.insert("mysticalagradditions:insanium_block".into());

        let bundle = ConfigBundle {
            tier_files: vec![(
                "magical.json".into(),
                r#"{
                    "name": "§bMagical",
                    "value": 7,
                    "farmland": "mysticalagradditions:insanium_farmland",
                    "essence": "mysticalagradditions:insanium_block",
                    "fertilizable": false,
                    "secondarySeedDrop": false
                }"#
                .into(),
            )],
            crop_files: vec![
                (
                    "allthemodium.json".into(),
                    r#"{
                        "name": "Allthemodium",
                        "type": "mysticalagriculture:resource",
                        "tier": "mysticalcustomization:magical",
                        "ingredient": { "tag": "c:storage_blocks/allthemodium" },
                        "color": "FCFC3D",
                        "textures": {
                            "flower": "mysticalagriculture:block/flower_ingot",
                            "essence": "mysticalagriculture:item/essence_ingot"
                        },
                        "crux": "kubejs:magical_soil"
                    }"#
                    .into(),
                ),
                (
                    "unexplored_wood.json".into(),
                    r##"{
                        "name": "Unexplored Wood",
                        "type": "mysticalagriculture:resource",
                        "tier": "mysticalagriculture:2",
                        "ingredient": { "tag": "regions_unexplored:logs" },
                        "color": "#bf991d",
                        "textures": {
                            "flower": "mysticalagriculture:block/flower_dust",
                            "essence": "mysticalagriculture:item/essence_dust"
                        }
                    }"##
                    .into(),
                ),
            ],
            ..Default::default()
        };

        let mut engine = CustomizationEngine::with_ma_defaults();
        engine.load_from_bundle(&bundle, &probe);
        assert!(engine.errors.is_empty(), "errors: {:?}", engine.errors);

        let magical = engine
            .tiers
            .get(&ResourceId::parse("mysticalcustomization:magical").unwrap())
            .unwrap();
        assert_eq!(magical.display_name.as_deref(), Some("§bMagical"));
        assert_eq!(magical.value, 7);
        assert_eq!(magical.color, 0xFFFFFF);
        assert!(!magical.fertilizable);
        assert!(!magical.secondary_seed_drop);
        assert_eq!(magical.base_secondary_chance, 0.1);
        assert_eq!(
            magical.farmland.as_ref().unwrap().as_string(),
            "mysticalagradditions:insanium_farmland"
        );
        assert_eq!(
            magical.essence.as_ref().unwrap().as_string(),
            "mysticalagradditions:insanium_block"
        );

        let atm = engine
            .crops
            .get(&ResourceId::parse("mysticalcustomization:allthemodium").unwrap())
            .unwrap();
        assert_eq!(atm.tier.as_string(), "mysticalcustomization:magical");
        assert_eq!(atm.crop_type.as_string(), "mysticalagriculture:resource");
        assert_eq!(atm.flower_color, 0xFCFC3D);
        assert_eq!(atm.essence_color, 0xFCFC3D);
        assert_eq!(atm.seed_color, 0xFCFC3D);
        assert_eq!(atm.base_secondary_chance, -1.0);
        assert_eq!(
            atm.crux.as_ref().unwrap().as_string(),
            "kubejs:magical_soil"
        );
        assert_eq!(
            atm.crafting_material,
            LazyIngredient::Tag("c:storage_blocks/allthemodium".into())
        );

        let wood = engine
            .crops
            .get(&ResourceId::parse("mysticalcustomization:unexplored_wood").unwrap())
            .unwrap();
        assert_eq!(wood.flower_color, 0xBF991D);
        assert_eq!(wood.textures.seeds.as_string(), SEED_BLANK);
    }

    #[test]
    fn crop_colors_components_recipes_biomes_and_garbage_seeds() {
        let mut probe = MockProbe::new();
        let crop_json = r#"{
            "tier": "mysticalagriculture:3",
            "type": "mysticalagriculture:resource",
            "ingredient": { "item": "minecraft:potion", "components": { "potion": "minecraft:water" } },
            "colors": { "flower": "112233", "essence": "445566", "seeds": "778899" },
            "baseSecondaryChance": 0.25,
            "respectsEffectiveFarmland": false,
            "enabled": "false",
            "glint": true,
            "biomes": ["minecraft:plains", "minecraft:desert"],
            "recipes": { "crafting": false, "reprocessor": false }
        }"#;

        let mut engine = CustomizationEngine::with_ma_defaults();
        engine.on_register_crops(&[("insanium.json".into(), crop_json.into())], &probe);
        let insanium = engine
            .crops
            .get(&ResourceId::parse("mysticalcustomization:insanium").unwrap())
            .unwrap();
        assert_eq!(insanium.flower_color, 0x112233);
        assert_eq!(insanium.essence_color, 0x445566);
        assert_eq!(insanium.seed_color, 0x778899);
        assert_eq!(insanium.base_secondary_chance, 0.25);
        assert!(!insanium.respects_effective_farmland);
        assert!(!insanium.enabled);
        assert!(insanium.has_effect);
        assert_eq!(insanium.required_biomes.len(), 2);
        assert!(!insanium.recipes.seed_crafting);
        assert!(insanium.recipes.seed_infusion);
        assert!(!insanium.recipes.seed_reprocessor);
        // Without mysticalagradditions loaded, insanium essence stays None.
        assert!(insanium.essence_item.is_none());

        // With mysticalagradditions loaded, insanium gets mysticalagradditions:insanium_essence.
        probe.mods.insert("mysticalagradditions".into());
        let mut engine2 = CustomizationEngine::with_ma_defaults();
        engine2.on_register_crops(&[("insanium.json".into(), crop_json.into())], &probe);
        assert_eq!(
            engine2
                .crops
                .get(&ResourceId::parse("mysticalcustomization:insanium").unwrap())
                .unwrap()
                .essence_item
                .as_ref()
                .unwrap()
                .as_string(),
            "mysticalagradditions:insanium_essence"
        );
        // Other garbage seeds point to mysticalagriculture:<name>_essence.
        engine2.on_register_crops(&[("prudentium.json".into(), crop_json.into())], &probe);
        assert_eq!(
            engine2
                .crops
                .get(&ResourceId::parse("mysticalcustomization:prudentium").unwrap())
                .unwrap()
                .essence_item
                .as_ref()
                .unwrap()
                .as_string(),
            "mysticalagriculture:prudentium_essence"
        );
    }

    #[test]
    fn crop_modifier_clears_crux_with_null_and_checks_tier_type() {
        let mut probe = MockProbe::new();
        probe.blocks.insert("minecraft:gold_block".into());
        let bundle = ConfigBundle {
            crop_files: vec![(
                "ruby.json".into(),
                r#"{"tier":"mysticalagriculture:1","type":"mysticalagriculture:resource","crux":"minecraft:gold_block"}"#.into(),
            )],
            configure_crops: Some(
                r#"{
                    "mysticalcustomization:ruby": {
                        "name": "Custom Ruby",
                        "tier": "mysticalagriculture:4",
                        "crux": null,
                        "glint": true,
                        "enabled": "true",
                        "recipes": { "infusion": false }
                    }
                }"#
                .into(),
            ),
            ..Default::default()
        };
        let mut engine = CustomizationEngine::with_ma_defaults();
        engine.load_from_bundle(&bundle, &probe);
        assert!(engine.errors.is_empty(), "errors: {:?}", engine.errors);
        let ruby = engine
            .crops
            .get(&ResourceId::parse("mysticalcustomization:ruby").unwrap())
            .unwrap();
        assert_eq!(ruby.display_name.as_deref(), Some("Custom Ruby"));
        assert_eq!(ruby.tier.as_string(), "mysticalagriculture:4");
        assert!(ruby.crux.is_none());
        assert!(ruby.has_effect);
        assert!(ruby.enabled);
        assert!(ruby.recipes.seed_crafting);
        assert!(!ruby.recipes.seed_infusion);
    }

    #[test]
    fn crop_type_creator_modifier_and_crafting_seed_resolution() {
        let mut probe = MockProbe::new();
        probe.items.insert("minecraft:wheat_seeds".into());
        let bundle = ConfigBundle {
            type_files: vec![(
                "alloy.json".into(),
                r#"{"textures":{"stem":"mysticalcustomization:block/alloy_crop"}}"#.into(),
            )],
            configure_types: Some(
                r#"{"alloy":{"craftingSeed":"minecraft:wheat_seeds"}}"#.into(),
            ),
            ..Default::default()
        };
        let mut engine = CustomizationEngine::with_ma_defaults();
        engine.load_from_bundle(&bundle, &probe);
        assert!(engine.errors.is_empty(), "errors: {:?}", engine.errors);
        let alloy = engine
            .types
            .get(&ResourceId::parse("alloy").unwrap())
            .unwrap();
        assert_eq!(
            alloy.stem_texture.as_string(),
            "mysticalcustomization:block/alloy_crop"
        );
        assert_eq!(
            alloy.crafting_seed.as_ref().unwrap().as_string(),
            "minecraft:wheat_seeds"
        );
    }

    #[test]
    fn mob_soul_type_uniqueness_remove_add_and_errors() {
        let probe = MockProbe::new();
        let bundle = ConfigBundle {
            mob_soul_type_files: vec![
                (
                    "fish_a.json".into(),
                    r#"{"souls":10,"entity":"minecraft:cod","color":"00aaff","name":"Cod"}"#.into(),
                ),
                (
                    "fish_b.json".into(),
                    r#"{"souls":5,"entities":["minecraft:salmon","minecraft:cod"]}"#.into(),
                ),
                (
                    "bad.json".into(),
                    r#"{"souls":3}"#.into(),
                ),
            ],
            configure_mob_soul_types: Some(
                r#"{
                    "mysticalcustomization:fish_a": {
                        "souls": 12.5,
                        "enabled": false,
                        "entities": {
                            "remove": ["minecraft:pufferfish"],
                            "add": ["minecraft:tropical_fish"]
                        }
                    }
                }"#
                .into(),
            ),
            ..Default::default()
        };
        let mut engine = CustomizationEngine::with_ma_defaults();
        engine.load_from_bundle(&bundle, &probe);

        let fish_a = engine
            .mob_soul_types
            .get(&ResourceId::parse("mysticalcustomization:fish_a").unwrap())
            .unwrap();
        assert_eq!(fish_a.soul_requirement, 12.5);
        assert!(!fish_a.enabled);
        assert_eq!(fish_a.display_name.as_deref(), Some("Cod"));
        assert_eq!(fish_a.color, argb_color(204, 0x00AAFF));
        assert!(fish_a.entities.contains(&ResourceId::parse("minecraft:cod").unwrap()));
        assert!(fish_a.entities.contains(&ResourceId::parse("minecraft:tropical_fish").unwrap()));

        // Expected 3 errors: bad.json missing entity/entities, remove missing pufferfish, duplicate cod on fish_b.
        assert_eq!(engine.errors.count(), 3, "errors: {:?}", engine.errors);
        let lines = engine.errors.format_login_messages();
        assert_eq!(lines[0], "Mystical Customization errors have occurred:");
        assert_eq!(lines[1], " Mob Soul Type:");
    }

    #[test]
    fn augment_modifier_and_invalid_setup_references_report_errors() {
        let mut probe = MockProbe::new();
        probe.blocks.insert("minecraft:stone".into()); // Not farmland!

        let mut engine = CustomizationEngine::with_ma_defaults();
        let aug_id = ResourceId::parse("mysticalagriculture:speed_i").unwrap();
        engine.augments.insert(aug_id.clone(), Augment::new(aug_id.clone()));

        let bundle = ConfigBundle {
            tier_files: vec![(
                "broken.json".into(),
                r#"{"value":9,"farmland":"minecraft:stone","essence":"minecraft:nonexistent"}"#
                    .into(),
            )],
            crop_files: vec![(
                "bad_crop.json".into(),
                r#"{"tier":"mysticalcustomization:missing_tier","type":"mysticalcustomization:missing_type","crux":"minecraft:air"}"#.into(),
            )],
            configure_augments: Some(
                r#"{"mysticalagriculture:speed_i":{"enabled":false},"mysticalagriculture:unknown":{"enabled":true}}"#.into(),
            ),
            configure_tiers: Some("{ invalid json".into()),
            ..Default::default()
        };
        engine.load_from_bundle(&bundle, &probe);
        assert!(!engine.augments.get(&aug_id).unwrap().enabled);

        let error_text = engine.format_errors();
        assert!(error_text.contains("Invalid farmland block: minecraft:stone"));
        assert!(error_text.contains("Invalid essence item: minecraft:nonexistent"));
        assert!(error_text.contains("Invalid crop tier: mysticalcustomization:missing_tier"));
        assert!(error_text.contains("Invalid crop type: mysticalcustomization:missing_type"));
        assert!(error_text.contains("Invalid crux block: minecraft:air"));
        assert!(error_text.contains("Unknown augment id: mysticalagriculture:unknown"));
        assert!(error_text.contains("See log for more details."));
    }

    #[test]
    fn command_formatters_output_sorted_ids_and_status() {
        let engine = CustomizationEngine::with_ma_defaults();
        let tiers = engine.format_tiers();
        assert_eq!(
            tiers,
            [
                "mysticalagriculture:1",
                "mysticalagriculture:2",
                "mysticalagriculture:3",
                "mysticalagriculture:4",
                "mysticalagriculture:5",
                "mysticalagriculture:elemental",
            ]
            .join("\n")
        );
        assert_eq!(
            engine.format_types(),
            "mysticalagriculture:mob\nmysticalagriculture:resource"
        );
        assert_eq!(engine.format_crops(), "(none)");
        assert_eq!(engine.format_mob_soul_types(), "(none)");
        assert_eq!(
            engine.format_status(),
            "Mystical Customization: 6 tiers, 2 types, 0 crops, 0 mob soul types, 0 errors"
        );
        assert_eq!(engine.format_errors(), "Mystical Customization: 0 errors");
    }

    #[test]
    fn config_paths_match_upstream_layout() {
        assert_eq!(DIR_TIERS, "tiers");
        assert_eq!(DIR_TYPES, "types");
        assert_eq!(DIR_CROPS, "crops");
        assert_eq!(DIR_MOB_SOUL_TYPES, "mobsoultypes");
        assert_eq!(
            CONFIGURE_FILES,
            [
                FILE_CONFIGURE_TIERS,
                FILE_CONFIGURE_TYPES,
                FILE_CONFIGURE_CROPS,
                FILE_CONFIGURE_MOB_SOUL_TYPES,
                FILE_CONFIGURE_AUGMENTS,
            ]
        );
        assert_eq!(FILE_CONFIGURE_TIERS, "configure-tiers.json");
        assert_eq!(FILE_CONFIGURE_TYPES, "configure-types.json");
        assert_eq!(FILE_CONFIGURE_CROPS, "configure-crops.json");
        assert_eq!(FILE_CONFIGURE_MOB_SOUL_TYPES, "configure-mobsoultypes.json");
        assert_eq!(FILE_CONFIGURE_AUGMENTS, "configure-augments.json");
    }

    #[test]
    fn ingredient_components_validate_object_and_resource_keys() {
        let probe = MockProbe::new();
        let mut engine = CustomizationEngine::with_ma_defaults();
        let files = vec![
            (
                "valid_comp.json".into(),
                r#"{"tier":"mysticalagriculture:1","type":"mysticalagriculture:resource","ingredient":{"item":"minecraft:potion","components":{"minecraft:potion_contents":"water","!minecraft:damage":{}}}}"#.into(),
            ),
            (
                "bad_comp_type.json".into(),
                r#"{"tier":"mysticalagriculture:1","type":"mysticalagriculture:resource","ingredient":{"item":"minecraft:potion","components":"not-an-object"}}"#.into(),
            ),
            (
                "bad_comp_key.json".into(),
                r#"{"tier":"mysticalagriculture:1","type":"mysticalagriculture:resource","ingredient":{"item":"minecraft:potion","components":{"BAD KEY":1}}}"#.into(),
            ),
        ];
        engine.on_register_crops(&files, &probe);
        assert!(engine.crops.contains_key(&ResourceId::mod_resource("valid_comp").unwrap()));
        assert!(!engine.crops.contains_key(&ResourceId::mod_resource("bad_comp_type").unwrap()));
        assert!(!engine.crops.contains_key(&ResourceId::mod_resource("bad_comp_key").unwrap()));
        assert_eq!(engine.errors.count(), 2, "errors: {:?}", engine.errors);
    }

    #[test]
    fn failed_creators_do_not_leak_dangling_deferred_entries() {
        let probe = MockProbe::new();
        let bundle = ConfigBundle {
            tier_files: vec![(
                "bad_tier.json".into(),
                r#"{"value":9,"farmland":"minecraft:farmland","essence":"BAD::ESSENCE"}"#.into(),
            )],
            crop_files: vec![(
                "bad_crop.json".into(),
                r#"{"tier":"mysticalcustomization:missing_tier","type":"mysticalcustomization:missing_type","crux":"minecraft:missing_crux","color":"zzzzzz"}"#.into(),
            )],
            mob_soul_type_files: vec![(
                "bad_soul.json".into(),
                r#"{"souls":5,"entity":"minecraft:zombie","color":"nope"}"#.into(),
            )],
            ..Default::default()
        };
        let mut engine = CustomizationEngine::with_ma_defaults();
        engine.load_from_bundle(&bundle, &probe);

        // Exactly 3 errors (one per failed creator) — zero phantom secondary errors!
        assert_eq!(engine.errors.count(), 3, "errors: {:?}", engine.errors);
        assert!(engine.farmland_map.is_empty());
        assert!(engine.essence_map.is_empty());
        assert!(engine.crop_tier_map.is_empty());
        assert!(engine.crop_type_map.is_empty());
        assert!(engine.crux_map.is_empty());
        assert!(engine.entity_additions_map.is_empty());
    }

    #[test]
    fn crop_modifier_is_atomic_and_biomes_deduplicate() {
        let probe = MockProbe::new();
        let mut engine = CustomizationEngine::with_ma_defaults();
        engine.on_register_crops(
            &[(
                "dup_biome.json".into(),
                r#"{"tier":"mysticalagriculture:1","type":"mysticalagriculture:resource","biomes":["minecraft:plains","minecraft:plains","minecraft:desert"]}"#.into(),
            )],
            &probe,
        );
        let id = ResourceId::mod_resource("dup_biome").unwrap();
        assert_eq!(engine.crops[&id].required_biomes.len(), 2);

        // Failing modify_crop on invalid crux must not mutate tier/name/recipes/biomes.
        let bad_patch = parse_json(
            r#"{"name":"Should Not Stick","tier":"mysticalagriculture:5","recipes":{"crafting":false},"biomes":["minecraft:taiga"],"crux":"BAD::BLOCK"}"#,
        )
        .unwrap();
        assert!(engine.modify_crop(&id, bad_patch.as_object().unwrap()).is_err());
        let crop = &engine.crops[&id];
        assert_eq!(crop.display_name, None);
        assert_eq!(crop.tier.as_string(), "mysticalagriculture:1");
        assert!(crop.recipes.seed_crafting);
        assert_eq!(crop.required_biomes.len(), 2);
        assert!(engine.crux_map.is_empty());
    }

    #[test]
    fn mob_soul_type_entity_can_move_across_types_in_configure_file() {
        let probe = MockProbe::new();
        let bundle = ConfigBundle {
            mob_soul_type_files: vec![
                ("alpha.json".into(), r#"{"souls":4,"entity":"minecraft:slime"}"#.into()),
                ("beta.json".into(), r#"{"souls":6,"entity":"minecraft:magma_cube"}"#.into()),
            ],
            // Intentionally put `beta` (add) before `alpha` (remove) in key order.
            configure_mob_soul_types: Some(
                r#"{
                    "mysticalcustomization:beta": { "entities": { "add": ["minecraft:slime"] } },
                    "mysticalcustomization:alpha": { "entities": { "remove": ["minecraft:slime"] } }
                }"#
                .into(),
            ),
            ..Default::default()
        };
        let mut engine = CustomizationEngine::with_ma_defaults();
        // Seed initial ownership before post-register phase by running through normal load_from_bundle.
        // Note: initial registration is deferred until onPostRegister, so remove-then-add works on pre-existing entries too.
        engine.on_register_mob_soul_types(&bundle.mob_soul_type_files);
        engine.on_post_register_mob_soul_types(None);
        assert!(engine.errors.is_empty(), "errors: {:?}", engine.errors);

        // Now move slime from alpha -> beta (alphabetically beta comes first).
        engine.on_post_register_mob_soul_types(bundle.configure_mob_soul_types.as_deref());
        assert!(engine.errors.is_empty(), "errors: {:?}", engine.errors);
        let slime = ResourceId::parse("minecraft:slime").unwrap();
        assert!(!engine.mob_soul_types[&ResourceId::mod_resource("alpha").unwrap()].entities.contains(&slime));
        assert!(engine.mob_soul_types[&ResourceId::mod_resource("beta").unwrap()].entities.contains(&slime));
        let _ = probe;
    }

    #[test]
    fn all_atm10a_config_files_parse_cleanly() {
        let mut probe = MockProbe::new();
        probe.farmlands.insert("mysticalagradditions:insanium_farmland".into());
        probe.blocks.insert("mysticalagradditions:insanium_farmland".into());
        probe.blocks.insert("kubejs:magical_soil".into());
        probe.items.insert("mysticalagradditions:insanium_block".into());

        let bundle = ConfigBundle {
            tier_files: vec![(
                "magical.json".into(),
                r#"{"name":"§bMagical","value":7,"farmland":"mysticalagradditions:insanium_farmland","essence":"mysticalagradditions:insanium_block","fertilizable":false,"secondarySeedDrop":false}"#.into(),
            )],
            crop_files: vec![
                ("allthemodium.json".into(), r#"{"name":"Allthemodium","type":"mysticalagriculture:resource","tier":"mysticalcustomization:magical","ingredient":{"tag":"c:storage_blocks/allthemodium"},"color":"FCFC3D","textures":{"flower":"mysticalagriculture:block/flower_ingot","essence":"mysticalagriculture:item/essence_ingot"},"crux":"kubejs:magical_soil"}"#.into()),
                ("azure_silver.json".into(), r#"{"name":"Azure Silver","type":"mysticalagriculture:resource","tier":"mysticalagriculture:3","ingredient":{"tag":"c:ingots/azure_silver"},"color":"FABEFC","textures":{"flower":"mysticalagriculture:block/flower_ingot","essence":"mysticalagriculture:item/essence_ingot"}}"#.into()),
                ("black_quartz.json".into(), r#"{"name":"Black Quartz","type":"mysticalagriculture:resource","tier":"mysticalagriculture:3","ingredient":{"tag":"c:gems/black_quartz"},"color":"1C1C1C","textures":{"flower":"mysticalagriculture:block/flower_rock","essence":"mysticalagriculture:item/essence_quartz"}}"#.into()),
                ("crimson_iron.json".into(), r#"{"name":"Crimson Iron","type":"mysticalagriculture:resource","tier":"mysticalagriculture:3","ingredient":{"tag":"c:ingots/crimson_iron"},"color":"FC6087","textures":{"flower":"mysticalagriculture:block/flower_ingot","essence":"mysticalagriculture:item/essence_ingot"}}"#.into()),
                ("darkstone.json".into(), r##"{"name":"Darkstone","type":"mysticalagriculture:resource","tier":"mysticalagriculture:3","ingredient":{"item":"forbidden_arcanus:darkstone"},"color":"#1E1D29","textures":{"flower":"mysticalagriculture:block/flower_ingot","essence":"mysticalagriculture:item/essence_ingot"}}"##.into()),
                ("entro.json".into(), r#"{"name":"Entro","type":"mysticalagriculture:resource","tier":"mysticalagriculture:5","ingredient":{"item":"allthecompressed:entro_block_1x"},"textures":{"flower":"mysticalagriculture:block/entro_flower","essence":"mysticalagriculture:item/entro_essence","seeds":"mysticalagriculture:item/entro_seeds"}}"#.into()),
                ("kivi.json".into(), r##"{"name":"Kivi","type":"mysticalagriculture:resource","tier":"mysticalagriculture:2","ingredient":{"item":"xycraft_world:kivi"},"color":"#5C5B59","textures":{"flower":"mysticalagriculture:block/flower_ingot","essence":"mysticalagriculture:item/essence_ingot"}}"##.into()),
                ("sky_steel.json".into(), r#"{"name":"Sky Steel","type":"mysticalagriculture:resource","tier":"mysticalagriculture:5","ingredient":{"item":"allthecompressed:sky_steel_block_1x"},"color":"2C2E2C","textures":{"flower":"mysticalagriculture:block/flower_ingot","essence":"mysticalagriculture:item/essence_ingot"}}"#.into()),
                ("unexplored_wood.json".into(), r##"{"name":"Unexplored Wood","type":"mysticalagriculture:resource","tier":"mysticalagriculture:2","ingredient":{"tag":"regions_unexplored:logs"},"color":"#bf991d","textures":{"flower":"mysticalagriculture:block/flower_dust","essence":"mysticalagriculture:item/essence_dust"}}"##.into()),
                ("unobtainium.json".into(), r#"{"name":"Unobtainium","type":"mysticalagriculture:resource","tier":"mysticalcustomization:magical","ingredient":{"tag":"c:storage_blocks/unobtainium"},"color":"CE51E0","textures":{"flower":"mysticalagriculture:block/flower_ingot","essence":"mysticalagriculture:item/essence_ingot"},"crux":"kubejs:magical_soil"}"#.into()),
                ("vibranium.json".into(), r#"{"name":"Vibranium","type":"mysticalagriculture:resource","tier":"mysticalcustomization:magical","ingredient":{"tag":"c:storage_blocks/vibranium"},"color":"26DB86","textures":{"flower":"mysticalagriculture:block/flower_ingot","essence":"mysticalagriculture:item/essence_ingot"},"crux":"kubejs:magical_soil"}"#.into()),
                ("xychorium_gem.json".into(), r#"{"name":"Xychorium Gem","type":"mysticalagriculture:resource","tier":"mysticalagriculture:3","ingredient":{"tag":"c:gems/xychorium"},"textures":{"flower":"mysticalagriculture:block/xychorium_gem_flower","essence":"mysticalagriculture:item/xychorium_gem_essence","seeds":"mysticalagriculture:item/xychorium_gem_seeds"}}"#.into()),
            ],
            configure_crops: Some(r#"{"mysticalagriculture:enderium":{"ingredient":{"tag":"c:ingots/enderium"},"enabled":"true"}}"#.into()),
            configure_mob_soul_types: Some(r#"{"mysticalagriculture:fish":{"entities":{"add":["aquaculture:atlantic_cod","aquaculture:blackfish","aquaculture:pacific_halibut","aquaculture:atlantic_halibut","aquaculture:atlantic_herring","aquaculture:pink_salmon","aquaculture:pollock","aquaculture:rainbow_trout","aquaculture:bayad","aquaculture:boulti","aquaculture:capitaine","aquaculture:synodontis","aquaculture:smallmouth_bass","aquaculture:bluegill","aquaculture:brown_trout","aquaculture:carp","aquaculture:catfish","aquaculture:gar","aquaculture:minnow","aquaculture:muskellunge","aquaculture:perch","aquaculture:arapaima","aquaculture:piranha","aquaculture:tambaqui","aquaculture:brown_shrooma","aquaculture:red_shrooma","aquaculture:red_grouper","aquaculture:tuna"]}}}"#.into()),
            ..Default::default()
        };

        let mut engine = CustomizationEngine::with_ma_defaults();
        // Seed the 2 MA built-in entries referenced by ATM10A's configure-*.json overrides.
        let enderium = ResourceId::parse("mysticalagriculture:enderium").unwrap();
        let mut enderium_crop = Crop::new(enderium.clone(), LazyIngredient::Empty);
        enderium_crop.enabled = false;
        engine.crops.insert(enderium.clone(), enderium_crop);
        let fish = ResourceId::parse("mysticalagriculture:fish").unwrap();
        engine.mob_soul_types.insert(fish.clone(), MobSoulType::new(fish.clone(), 6.0, -1));

        engine.load_from_bundle(&bundle, &probe);
        assert!(engine.errors.is_empty(), "errors: {:?}", engine.errors);
        assert_eq!(engine.tiers.len(), 7);
        assert_eq!(engine.crops.len(), 13); // 12 custom + seeded enderium
        assert!(engine.crops[&enderium].enabled);
        assert_eq!(engine.crops[&enderium].crafting_material, LazyIngredient::Tag("c:ingots/enderium".into()));
        assert_eq!(engine.mob_soul_types[&fish].entities.len(), 28);
        for name in ["allthemodium", "vibranium", "unobtainium"] {
            let c = &engine.crops[&ResourceId::mod_resource(name).unwrap()];
            assert_eq!(c.tier.as_string(), "mysticalcustomization:magical");
            assert_eq!(c.crux.as_ref().unwrap().as_string(), "kubejs:magical_soil");
        }
    }

    #[test]
    fn configure_tiers_and_types_report_non_object_and_unknown_id_errors() {
        let probe = MockProbe::new();
        let bundle = ConfigBundle {
            configure_tiers: Some(r#"{"mysticalagriculture:1":"bad","mysticalagriculture:99":{}}"#.into()),
            configure_types: Some(r#"{"mysticalagriculture:resource":123,"mysticalagriculture:bogus":{}}"#.into()),
            ..Default::default()
        };
        let mut engine = CustomizationEngine::with_ma_defaults();
        engine.load_from_bundle(&bundle, &probe);
        let text = engine.format_errors();
        assert!(text.contains("Modifying mysticalagriculture:1: Expected JsonObject"));
        assert!(text.contains("Unknown crop tier id: mysticalagriculture:99"));
        assert!(text.contains("Modifying mysticalagriculture:resource: Expected JsonObject"));
        assert!(text.contains("Unknown crop type id: mysticalagriculture:bogus"));
        assert_eq!(engine.errors.count(), 4);
    }
}
