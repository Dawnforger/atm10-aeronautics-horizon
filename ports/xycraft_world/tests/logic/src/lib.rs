//! Standalone unit tests for pure-Rust `xycraft_world` domain rules.

#[path = "../../../mod/src/rules.rs"]
pub mod rules;

#[cfg(test)]
mod tests {
    use super::rules;
    use std::collections::HashSet;

    #[test]
    fn exact_block_and_item_counts_match_source_jar() {
        let blocks = rules::all_blocks();
        let items = rules::all_items();
        assert_eq!(blocks.len(), rules::EXPECTED_BLOCK_COUNT);
        assert_eq!(items.len(), rules::EXPECTED_STANDALONE_ITEM_COUNT);
    }

    #[test]
    fn all_block_and_item_ids_are_unique_and_owned() {
        let blocks = rules::all_blocks();
        let mut seen_blocks = HashSet::new();
        for b in &blocks {
            assert!(rules::is_valid_id(&b.id), "invalid block id: {}", b.id);
            assert!(
                b.id.starts_with("xycraft_world:"),
                "foreign block namespace: {}",
                b.id
            );
            assert!(seen_blocks.insert(&b.id), "duplicate block id: {}", b.id);
        }

        let items = rules::all_items();
        let mut seen_items = HashSet::new();
        for i in &items {
            assert!(rules::is_valid_id(&i.id), "invalid item id: {}", i.id);
            assert!(
                i.id.starts_with("xycraft_world:"),
                "foreign item namespace: {}",
                i.id
            );
            assert!(seen_items.insert(&i.id), "duplicate item id: {}", i.id);
        }

        // Every wall_block and pick_item reference must point to an existing block or item.
        for b in &blocks {
            if let Some(wall) = &b.wall_block {
                assert!(
                    seen_blocks.contains(wall),
                    "missing wall_block {} for {}",
                    wall,
                    b.id
                );
            }
            if let Some(pick) = &b.pick_item {
                assert!(
                    seen_blocks.contains(pick) || seen_items.contains(pick),
                    "missing pick_item {} for {}",
                    pick,
                    b.id
                );
            }
        }
    }

    #[test]
    fn sounds_use_real_block_ids_not_sound_groups() {
        let forbidden = [
            "minecraft:metal",
            "minecraft:wood",
            "minecraft:wool",
            "minecraft:grass",
        ];
        for b in rules::all_blocks() {
            assert!(
                b.sounds.starts_with("minecraft:"),
                "sound must be namespaced: {}",
                b.sounds
            );
            assert!(
                !forbidden.contains(&b.sounds),
                "sound group name {} used on {}",
                b.sounds,
                b.id
            );
        }
    }

    #[test]
    fn rgb_lamp_power_and_tint_math() {
        assert_eq!(rules::lamp_light_value(-5, false), 0);
        assert_eq!(rules::lamp_light_value(0, false), 0);
        assert_eq!(rules::lamp_light_value(7, false), 7);
        assert_eq!(rules::lamp_light_value(15, false), 15);
        assert_eq!(rules::lamp_light_value(99, false), 15);

        assert_eq!(rules::lamp_light_value(0, true), 15);
        assert_eq!(rules::lamp_light_value(5, true), 10);
        assert_eq!(rules::lamp_light_value(15, true), 0);
        assert_eq!(rules::lamp_light_value(99, true), 0);

        assert!((rules::lamp_tint_multiplier(0) - 0.2).abs() < 1e-6);
        assert!((rules::lamp_tint_multiplier(3) - 0.2).abs() < 1e-6);
        assert!((rules::lamp_tint_multiplier(15) - 1.0).abs() < 1e-6);

        assert_eq!(rules::multiply_rgb(0xFFFFFF, 0.2), 0x333333);
        assert_eq!(rules::multiply_rgb(0xFF0080, 1.0), 0xFF0080);
        assert_eq!(rules::multiply_rgb(0xFF0080, 0.0), 0x000000);
    }

    #[test]
    fn hsb_to_rgb_matches_primary_colors() {
        assert_eq!(rules::hsb_to_rgb(0.0, 1.0, 1.0), 0xFF0000);
        assert_eq!(rules::hsb_to_rgb(1.0 / 3.0, 1.0, 1.0), 0x00FF00);
        assert_eq!(rules::hsb_to_rgb(2.0 / 3.0, 1.0, 1.0), 0x0000FF);
        assert_eq!(rules::hsb_to_rgb(0.0, 0.0, 1.0), 0xFFFFFF);
        assert_eq!(rules::hsb_to_rgb(0.0, 0.0, 0.0), 0x000000);
    }

    #[test]
    fn dye_and_lamp_and_glass_round_trips() {
        for dye in rules::DyeColor::ALL {
            let item = dye.dye_item_id();
            assert_eq!(rules::DyeColor::from_dye_item_id(&item), Some(dye));

            for inverted in [false, true] {
                let id = rules::rgb_lamp_id(dye, inverted);
                assert_eq!(rules::rgb_lamp_info(&id), Some((dye, inverted)));
            }
            for glowing in [false, true] {
                let id = rules::rgb_glass_id(dye, glowing);
                assert_eq!(rules::rgb_glass_info(&id), Some((dye, glowing)));
            }
        }
        assert_eq!(rules::DyeColor::from_dye_item_id("minecraft:stick"), None);
        assert_eq!(rules::rgb_lamp_info("xycraft_world:kivi"), None);
        assert_eq!(rules::rgb_glass_info("xycraft_world:glass_viewer"), None);

        for dye in rules::DyeColor::ALL {
            for is_fx in [false, true] {
                for glowing in [false, true] {
                    let id = rules::aurey_block_id(dye, is_fx, glowing);
                    assert_eq!(rules::aurey_block_info(&id), Some((dye, is_fx, glowing)));
                }
            }
        }
        assert_eq!(rules::aurey_block_info("xycraft_world:kivi"), None);
    }

    #[test]
    fn aurey_and_sided_lamp_and_glass_properties_match_bytecode() {
        let blocks = rules::all_blocks();
        for b in &blocks {
            match b.kind {
                rules::BlockKind::AureyBlock => {
                    assert_eq!(b.hardness, 0.0, "aurey should instabreak: {}", b.id);
                    assert_eq!(b.explosion_resistance, 0.0, "aurey res: {}", b.id);
                    let expected_pick = if b.glowing {
                        "xycraft_world:aurey_block_matte_glowing_pink"
                    } else {
                        "xycraft_world:aurey_block_matte_pink"
                    };
                    assert_eq!(b.pick_item.as_deref(), Some(expected_pick), "{}", b.id);
                }
                rules::BlockKind::SidedLamp | rules::BlockKind::PillarLamp => {
                    assert_eq!(b.hardness, 2.0, "sided lamp destroyTime: {}", b.id);
                    assert!(
                        b.pick_item
                            .as_deref()
                            .is_some_and(|p| p.ends_with("_white")),
                        "sided lamp should pick white: {}",
                        b.id
                    );
                }
                rules::BlockKind::RgbGlass => {
                    assert!(
                        b.pick_item
                            .as_deref()
                            .is_some_and(|p| p.ends_with("_white")),
                        "rgb glass should pick white: {}",
                        b.id
                    );
                }
                _ => {}
            }
        }
    }

    #[test]
    fn immortal_geyser_and_ore_predicates_and_xp_range() {
        assert!(rules::is_immortal_block("xycraft_world:glass_viewer_immortal"));
        assert!(rules::is_immortal_block("xycraft_world:immortal_aluminum_blue"));
        assert!(rules::is_immortal_block("xycraft_world:immortal_stone_red"));
        assert!(!rules::is_immortal_block("xycraft_world:glass_viewer"));

        assert!(rules::is_player_entity_type("minecraft:player"));
        assert!(!rules::is_player_entity_type("minecraft:creeper"));
        assert!(!rules::is_player_entity_type("minecraft:wither"));

        assert!(rules::is_geyser("xycraft_world:geyser"));
        assert!(!rules::is_geyser("xycraft_world:kivi"));

        let ores = rules::all_blocks()
            .into_iter()
            .filter(|b| rules::is_xychorium_ore(&b.id))
            .count();
        assert_eq!(ores, 15);

        for sample in [0.0, 0.19, 0.2, 0.5, 0.8, 0.9999, 1.5, -0.5] {
            let xp = rules::xychorium_ore_xp(sample);
            assert!(
                (rules::XYCHORIUM_ORE_XP_MIN..=rules::XYCHORIUM_ORE_XP_MAX).contains(&xp),
                "xp out of range: {xp}"
            );
        }
        assert_eq!(rules::xychorium_ore_xp(0.0), 1);
        assert_eq!(rules::xychorium_ore_xp(0.99), 5);

        for x in -10..10 {
            let xp = rules::deterministic_ore_xp([x, x * 3, -x]);
            assert!((1..=5).contains(&xp));
        }
    }

    #[test]
    fn atmosphere_volume_cache_add_find_replace_remove_and_isolate_dims() {
        let mut cache = rules::AtmosphereVolumeCache::new();
        let a = rules::CuboidDescriptor::new([10, 20, 30], [0, 10, 20]);
        assert_eq!(a.min, [0, 10, 20]);
        assert_eq!(a.max, [10, 20, 30]);
        assert_eq!(a.block_volume(), 11 * 11 * 11);

        cache.add("minecraft:overworld", [5, 15, 25], a);
        assert_eq!(cache.total_volumes(), 1);
        assert_eq!(cache.find("minecraft:overworld", [5, 15, 25]).len(), 1);
        assert_eq!(cache.find("minecraft:overworld", [11, 15, 25]).len(), 0);
        assert_eq!(cache.find("minecraft:the_nether", [5, 15, 25]).len(), 0);

        // Replacing same origin keeps count at 1.
        let b = rules::CuboidDescriptor::new([0, 0, 0], [4, 4, 4]);
        cache.add("minecraft:overworld", [5, 15, 25], b);
        assert_eq!(cache.total_volumes(), 1);
        assert_eq!(cache.find("minecraft:overworld", [5, 15, 25]).len(), 0);
        assert_eq!(cache.find("minecraft:overworld", [2, 2, 2]).len(), 1);

        // Separate dimension.
        cache.add("minecraft:the_nether", [0, 0, 0], b);
        assert_eq!(cache.total_volumes(), 2);
        cache.clear_dimension("minecraft:overworld");
        assert_eq!(cache.total_volumes(), 1);

        let removed = cache.remove("minecraft:the_nether", [0, 0, 0]);
        assert!(removed.is_some());
        assert_eq!(cache.total_volumes(), 0);
    }

    #[test]
    fn ore_features_and_catalog_summaries_are_complete() {
        assert_eq!(rules::ORE_FEATURES.len(), 7);
        for f in rules::ORE_FEATURES {
            assert!(f.min_y < f.max_y);
            assert!(f.vein_size > 0);
            assert!(f.count.is_some() || f.rarity_chance.is_some());
        }

        let info = rules::info_summary(2);
        assert!(info.contains("332 blocks"));
        assert!(info.contains("12 standalone items"));
        assert!(info.contains("7 ore features"));
        assert!(info.contains("2 atmosphere volumes"));

        for cat in [
            "ores",
            "lamps",
            "glass",
            "kivi",
            "aluminum",
            "xychorium",
            "aurey",
            "immortal",
            "torches",
        ] {
            let s = rules::catalog_summary(cat).unwrap();
            assert!(s.contains(cat));
        }
        assert!(rules::catalog_summary("nonexistent").is_err());
    }
}
