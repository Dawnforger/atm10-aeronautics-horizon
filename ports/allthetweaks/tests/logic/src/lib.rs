#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::{
        self, CommandAction, HorizontalFacing, PackMode, PackOverrides,
    };

    #[test]
    fn mod_id_and_all_catalog_ids_are_valid() {
        assert!(rules::is_valid_id(rules::MOD_ID));
        assert!(!rules::is_valid_id(""));
        assert!(!rules::is_valid_id("AllTheTweaks"));
        assert!(!rules::is_valid_id("all the tweaks"));

        for block in rules::BLOCKS {
            assert!(rules::is_valid_id(block.id), "invalid block id {}", block.id);
            assert!(block.id.starts_with("allthetweaks:"));
            assert!(
                rules::is_valid_id(block.sound_block_id),
                "invalid sound block id {}",
                block.sound_block_id
            );
            // Verify sounds are real block ids, never sound-group names.
            assert!(!matches!(
                block.sound_block_id,
                "minecraft:metal" | "minecraft:wood" | "minecraft:wool" | "minecraft:grass"
            ));
        }

        for item in rules::ITEMS {
            assert!(rules::is_valid_id(item.id), "invalid item id {}", item.id);
            assert!(item.id.starts_with("allthetweaks:"));
        }
    }

    #[test]
    fn block_catalog_matches_tweak_blocks_exact_properties() {
        assert_eq!(rules::BLOCKS.len(), 8);

        let ep = rules::find_block("allthetweaks:ender_pearl_block").unwrap();
        assert_eq!((ep.hardness, ep.explosion_resistance), (0.85, 1.0));
        assert_eq!(ep.sound_block_id, "minecraft:glass");
        assert!(ep.occludes);
        assert!(!ep.has_horizontal_facing);

        let ns = rules::find_block("allthetweaks:nether_star_block").unwrap();
        assert_eq!(ns.sound_block_id, "minecraft:glass");
        assert!(ns.occludes);

        let atm = rules::find_block("allthetweaks:atm_star_block").unwrap();
        assert_eq!((atm.hardness, atm.explosion_resistance), (0.85, 1.0));
        assert_eq!(atm.sound_block_id, "minecraft:iron_block");
        assert!(atm.occludes);

        let greg = rules::find_block("allthetweaks:greg_star_block").unwrap();
        assert_eq!(greg.sound_block_id, "minecraft:iron_block");
        assert!(greg.occludes);

        for mini in ["allthetweaks:mini_end", "allthetweaks:mini_exit"] {
            let b = rules::find_block(mini).unwrap();
            assert_eq!((b.hardness, b.explosion_resistance), (0.75, 0.75));
            assert_eq!(b.sound_block_id, "minecraft:stone");
            assert!(!b.occludes);
        }

        let mn = rules::find_block(rules::MINI_NETHER_ID).unwrap();
        assert_eq!((mn.hardness, mn.explosion_resistance), (0.75, 0.75));
        assert_eq!(mn.sound_block_id, "minecraft:netherrack");
        assert!(!mn.occludes);
        assert!(mn.has_horizontal_facing);

        let trophy = rules::find_block("allthetweaks:trophy_atm").unwrap();
        assert_eq!((trophy.hardness, trophy.explosion_resistance), (0.75, 0.75));
        assert_eq!(trophy.sound_block_id, "minecraft:netherrack");
        assert!(!trophy.occludes);
    }

    #[test]
    fn item_catalog_matches_shiny_and_wither_compass() {
        assert_eq!(rules::ITEMS.len(), 13);

        let shiny_ids: Vec<&str> = rules::ITEMS
            .iter()
            .filter(|i| i.shiny)
            .map(|i| i.path)
            .collect();
        assert_eq!(
            shiny_ids,
            vec!["atm_star", "greg_star", "atm_star_shard", "allthecatalystium"]
        );

        let wither_ids: Vec<&str> = rules::ITEMS
            .iter()
            .filter(|i| i.applies_wither_when_held)
            .map(|i| i.id)
            .collect();
        assert_eq!(wither_ids, vec![rules::WITHER_COMPASS_ID]);

        let star = rules::find_item("allthetweaks:atm_star").unwrap();
        assert!(star.shiny);
        assert!(!star.applies_wither_when_held);
        assert!(rules::find_item("allthetweaks:does_not_exist").is_none());
    }

    #[test]
    fn the_config_names_the_pack() {
        let pack = "[discord]\n\tdiscord = true\n[packmode]\n\t# Default: 0\n\tenable = 2\n\
                    [pack]\n\tdisplay_name = \"My # Pack\" # name\n\t[pack.window]\n\ticon_16 = \"\"\n";
        assert_eq!(rules::configured_pack_name(pack), "My # Pack");
        let blank = pack.replace("My # Pack", " ");
        assert_eq!(rules::configured_pack_name(&blank), "ATM10: To The Sky");
        assert_eq!(rules::configured_pack_name(rules::DEFAULT_CONFIG), "All The Mods 10");
        assert_eq!(rules::configured_pack_name(""), "All The Mods 10");
    }

    #[test]
    fn all_nine_packmodes_match_upstream_cfg_classes() {
        let cases = [
            (0, PackMode::Atm, "All The Mods 10", 1_252_859_134_282_432_572, "atm10"),
            (1, PackMode::Slop, "ATM: Slice of Pi", 732_400_119_290_527_855, "atm-slop"),
            (2, PackMode::Sky, "ATM10: To The Sky", 1_369_851_158_025_343_006, "tts10"),
            (3, PackMode::Magic, "All The Magic: Arcana", 824_778_928_862_265_377, "atmar"),
            (4, PackMode::Expert, "All The Mods 6: Expert", 824_778_928_862_265_377, "atm6e"),
            (5, PackMode::Gravitas, "AllTheMods: Gravitas\u{00b2}", 1_167_635_066_638_323_832, "atmg2"),
            (6, PackMode::Lite, "All The Mods 10 Lite", 1_366_174_525_926_150_154, "atm10l"),
            (7, PackMode::AoA, "All The Mods Secret", 824_778_928_862_265_377, "atmaoa"),
            (8, PackMode::Mon, "All The Mons", 1_424_203_501_411_500_064, "allthemons"),
        ];
        for (idx, expected_mode, name, app_id, key) in cases {
            let mode = PackMode::from_int(idx);
            assert_eq!(mode, expected_mode);
            assert_eq!(mode.as_int(), idx);
            let p = mode.profile();
            assert_eq!(p.display_name, name);
            assert_eq!(p.application_id, app_id);
            assert_eq!(p.large_image, key);
        }
        // Out-of-range defaults to Atm
        assert_eq!(PackMode::from_int(-1), PackMode::Atm);
        assert_eq!(PackMode::from_int(99), PackMode::Atm);
    }

    #[test]
    fn resolve_pack_profile_respects_blank_fallbacks_and_overrides() {
        let fallback = rules::resolve_pack_profile(
            PackMode::Sky,
            PackOverrides {
                display_name: "   ",
                application_id: 0,
                curseforge_url: "  ",
                large_image: "",
                small_image: " small ",
                icon_16: "i16.png",
                icon_32: "i32.png",
                idle_messages: None,
            },
        );
        assert_eq!(fallback.display_name, "ATM10: To The Sky");
        assert_eq!(fallback.application_id, 1_369_851_158_025_343_006);
        assert_eq!(fallback.large_image, "tts10");
        assert_eq!(fallback.small_image, "small");
        assert_eq!(fallback.curseforge_url, "");
        assert_eq!(fallback.idle_messages.len(), rules::DEFAULT_IDLE_MESSAGES.len());

        let custom = rules::resolve_pack_profile(
            PackMode::Atm,
            PackOverrides {
                display_name: "  ATM10 Aeronautics  ",
                application_id: 42,
                curseforge_url: "https://example.invalid/pack",
                large_image: "custom_key",
                small_image: "",
                icon_16: "",
                icon_32: "",
                idle_messages: Some(&["", "  Loading  ", "   "]),
            },
        );
        assert_eq!(custom.display_name, "ATM10 Aeronautics");
        assert_eq!(custom.application_id, 42);
        assert_eq!(custom.large_image, "custom_key");
        assert_eq!(custom.idle_messages, vec!["Loading"]);
    }

    #[test]
    fn horizontal_facing_and_opposite_yaw_match_minecraft() {
        assert_eq!(rules::horizontal_from_yaw(0.0), HorizontalFacing::South);
        assert_eq!(rules::horizontal_from_yaw(90.0), HorizontalFacing::West);
        assert_eq!(rules::horizontal_from_yaw(180.0), HorizontalFacing::North);
        assert_eq!(rules::horizontal_from_yaw(-90.0), HorizontalFacing::East);
        assert_eq!(rules::horizontal_from_yaw(270.0), HorizontalFacing::East);
        assert_eq!(rules::horizontal_from_yaw(360.0), HorizontalFacing::South);
        assert_eq!(rules::horizontal_from_yaw(-180.0), HorizontalFacing::North);

        // Opposite for MiniPortalBlock placement
        assert_eq!(rules::facing_opposite_yaw(0.0), HorizontalFacing::North);
        assert_eq!(rules::facing_opposite_yaw(90.0), HorizontalFacing::East);
        assert_eq!(rules::facing_opposite_yaw(180.0), HorizontalFacing::South);
        assert_eq!(rules::facing_opposite_yaw(-90.0), HorizontalFacing::West);
        assert_eq!(rules::facing_opposite_yaw(44.9), HorizontalFacing::North);
        assert_eq!(rules::facing_opposite_yaw(45.0), HorizontalFacing::East);
        assert_eq!(HorizontalFacing::North.as_str(), "north");
        assert_eq!(HorizontalFacing::East.as_str(), "east");
        assert_eq!(HorizontalFacing::South.as_str(), "south");
        assert_eq!(HorizontalFacing::West.as_str(), "west");
    }

    #[test]
    fn wither_compass_rule_exact_match() {
        assert!(rules::should_apply_wither_compass(Some("allthetweaks:withers_compass")));
        assert!(!rules::should_apply_wither_compass(Some("allthetweaks:atm_star")));
        assert!(!rules::should_apply_wither_compass(Some("minecraft:compass")));
        assert!(!rules::should_apply_wither_compass(None));
        assert_eq!(rules::WITHER_EFFECT_ID, "minecraft:wither");
        assert_eq!(rules::WITHER_DURATION_TICKS, 200);
        assert_eq!(rules::WITHER_AMPLIFIER, 0);
    }

    #[test]
    fn compat_mixin_rules_match_upstream() {
        let p = rules::pipez_upgrade_flags();
        assert!(p.can_change_redstone_mode);
        assert!(p.can_change_filter);
        assert!(p.can_change_distribution_mode);

        assert!(!rules::tree_in_witch_village_blocked(true, 0.99, false));
        assert!(rules::tree_in_witch_village_blocked(true, 0.0, true));
        assert!(rules::tree_in_witch_village_blocked(false, 0.51, true));
        assert!(!rules::tree_in_witch_village_blocked(false, 0.50, true));

        assert!(rules::is_id_dispatch_suppressed(-1));
        assert!(!rules::is_id_dispatch_suppressed(0));
        assert!(!rules::is_id_dispatch_suppressed(1));

        assert!(rules::meteorite_crater_disabled());
        assert!(rules::is_stripped_attachment_key("justdirethings:machine_handler"));
        assert!(!rules::is_stripped_attachment_key("minecraft:other"));

        assert_eq!(rules::format_pack_branding("All The Mods 10", Some("2.4")), "All The Mods 10 2.4");
        assert_eq!(rules::format_pack_branding("All The Mods 10", None), "All The Mods 10");
        assert_eq!(rules::format_pack_branding("All The Mods 10", Some("  ")), "All The Mods 10");
    }

    #[test]
    fn command_parser_and_formatter() {
        assert_eq!(
            rules::parse_command(&["allthetweaks", "info"], None),
            Some(CommandAction::Info)
        );
        assert_eq!(
            rules::parse_command(&["allthetweaks", "items"], None),
            Some(CommandAction::ListItems)
        );
        assert_eq!(
            rules::parse_command(&["allthetweaks", "blocks"], None),
            Some(CommandAction::ListBlocks)
        );
        assert_eq!(
            rules::parse_command(&["allthetweaks", "packmode"], Some(5)),
            Some(CommandAction::PackMode(PackMode::Gravitas))
        );
        assert_eq!(rules::parse_command(&["minecraft", "say"], None), None);

        assert!(rules::format_command_response(CommandAction::Info).contains("8 blocks"));
        assert!(rules::format_command_response(CommandAction::ListItems).contains("withers_compass"));
        assert!(rules::format_command_response(CommandAction::ListBlocks).contains("mini_nether"));
        assert!(
            rules::format_command_response(CommandAction::PackMode(PackMode::Sky))
                .contains("ATM10: To The Sky")
        );
    }
}

/// Static schema checks over the generated MC 26.4.1 data pack (`mod/data`, `mod/assets`).
#[cfg(test)]
mod data_schema {
    use std::fs;
    use std::path::{Path, PathBuf};

    fn mod_dir() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../mod")
    }

    fn files(dir: &Path, out: &mut Vec<PathBuf>) {
        let Ok(rd) = fs::read_dir(dir) else { return };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                files(&p, out);
            } else if p.extension().is_some_and(|x| x == "json") {
                out.push(p);
            }
        }
    }

    fn all(sub: &str) -> Vec<(PathBuf, String)> {
        let mut v = Vec::new();
        files(&mod_dir().join(sub), &mut v);
        v.into_iter()
            .map(|p| {
                let t = fs::read_to_string(&p).unwrap();
                (p, t)
            })
            .collect()
    }

    #[test]
    fn eight_loot_tables_use_26_schema() {
        let loot = all("data/allthetweaks/loot_table/blocks");
        assert_eq!(loot.len(), 8);
        for (p, t) in loot {
            assert!(!t.contains("bonus_rolls"), "{p:?}");
            assert!(!t.contains("\"conditions\""), "{p:?} plural conditions");
            assert!(t.contains("\"rolls\": 1,"), "{p:?} rolls must be int");
            assert!(t.contains("\"condition\": {"), "{p:?} pool-level singular condition");
            assert!(t.contains("minecraft:survives_explosion"), "{p:?}");
        }
    }

    #[test]
    fn eight_recipes_have_no_unresolved_foreign_tags() {
        let recipes = all("data/allthetweaks/recipe");
        assert_eq!(recipes.len(), 8);
        for (p, t) in recipes {
            assert!(!t.contains("#c:nether_stars") && !t.contains("#c:ender_pearls"), "{p:?} unresolved c: tag");
            assert!(!t.contains("neoforge:"), "{p:?}");
            for tag in t.split('"').filter(|s| s.starts_with('#')) {
                let ok = tag.starts_with("#allthetweaks:")
                    || tag.starts_with("#c:storage_blocks/")
                    ;
                assert!(ok, "{p:?} unexpected tag {tag}");
            }
        }
    }

    #[test]
    fn eight_advancements_reward_plural_recipes() {
        let advs = all("data/allthetweaks/advancement");
        assert_eq!(advs.len(), 8);
        for (p, t) in advs {
            assert!(t.contains("\"recipes\""), "{p:?}");
            assert!(!t.contains("neoforge:"), "{p:?}");
            assert!(!t.contains("\"recipe\":"), "{p:?} singular recipe criterion");
            assert!(t.contains("\"recipes\": ["), "{p:?}");
        }
    }

    #[test]
    fn eleven_tags_have_no_optional_entries() {
        let mut tags = all("data/allthetweaks/tags");
        tags.extend(all("data/c/tags"));
        assert_eq!(tags.len(), 11);
        for (p, t) in tags {
            assert!(!t.contains("\"required\""), "{p:?}");
            assert!(!t.contains("\"replace\""), "{p:?}");
        }
    }

    #[test]
    fn block_atlas_registers_all_jar_block_textures() {
        let atlas = fs::read_to_string(mod_dir().join("assets/minecraft/atlases/blocks.json")).unwrap();
        for t in ["atm_star_block", "ender_pearl_block", "greg_star_block", "nether_star_block", "trophy_atm"] {
            assert!(atlas.contains(&format!("allthetweaks:block/{t}")), "{t}");
        }
    }

    #[test]
    fn no_upstream_binary_assets_in_mod_assets() {
        let mut all_files = Vec::new();
        fn walk(d: &Path, out: &mut Vec<PathBuf>) {
            let Ok(rd) = fs::read_dir(d) else { return };
            for e in rd.flatten() {
                let p = e.path();
                if p.is_dir() { walk(&p, out) } else { out.push(p) }
            }
        }
        walk(&mod_dir().join("assets"), &mut all_files);
        for p in all_files {
            let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("");
            assert!(ext == "json", "ARR_USE_JAR: unexpected asset {p:?}");
            let s = p.to_string_lossy();
            assert!(!s.contains("/models/") && !s.contains("/textures/") && !s.contains("/blockstates/"), "{s}");
        }
    }
}
