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
}
