#[cfg(test)]
#[path = "../../../mod/src/catalog.rs"]
mod catalog;
#[cfg(test)]
#[path = "../../../mod/src/dungeons.rs"]
mod dungeons;
#[cfg(test)]
#[path = "../../../mod/src/machines.rs"]
mod machines;
#[cfg(test)]
#[path = "../../../mod/src/portal.rs"]
mod portal;
#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;
#[cfg(test)]
#[path = "../../../mod/src/world.rs"]
mod world;

#[cfg(test)]
mod tests {
    use super::{catalog, dungeons, machines, portal, rules, world};
    use std::collections::HashSet;

    #[test]
    fn catalog_has_all_unique_blocks_and_valid_sounds() {
        let mut seen = HashSet::new();
        assert_eq!(catalog::BLOCKS.len(), 131, "expected all 131 Aether blocks");
        let bad_sound_groups = ["minecraft:metal", "minecraft:wood", "minecraft:wool", "minecraft:grass"];
        for b in catalog::BLOCKS {
            assert!(rules::is_valid_id(b.name), "invalid block id {}", b.name);
            assert!(seen.insert(b.name), "duplicate block {}", b.name);
            assert!(b.template.starts_with("minecraft:"), "bad template {}", b.template);
            assert!(b.sounds.starts_with("minecraft:"), "bad sound {}", b.sounds);
            assert!(
                !bad_sound_groups.contains(&b.sounds),
                "block {} uses sound-group name {} instead of real block id",
                b.name,
                b.sounds
            );
            if let Some(wall) = b.wall_block {
                assert!(catalog::find_block(wall).is_some(), "missing wall block {}", wall);
            }
        }
    }

    #[test]
    fn catalog_has_unique_valid_items() {
        let mut seen = HashSet::new();
        assert!(catalog::ITEMS.len() >= 150, "expected full Aether item catalog");
        for i in catalog::ITEMS {
            assert!(rules::is_valid_id(i.name), "invalid item id {}", i.name);
            assert!(seen.insert(i.name), "duplicate item {}", i.name);
            assert!(i.template.starts_with("minecraft:"), "bad template {}", i.template);
            assert!((1..=99).contains(&i.max_stack), "bad stack size for {}", i.name);
        }
    }

    #[test]
    fn zanite_buff_matches_upstream_formula() {
        // Full durability: 0.5x
        assert!((rules::calculate_zanite_buff(0, 250, 6.0) - 3.0).abs() < 1e-6);
        // Half durability: 1.5x
        assert!((rules::calculate_zanite_buff(125, 250, 6.0) - 9.0).abs() < 1e-6);
        // Nearly broken: 2.5x
        assert!((rules::calculate_zanite_buff(250, 250, 6.0) - 15.0).abs() < 1e-6);
        // Zero max durability fallback
        assert!((rules::calculate_zanite_buff(0, 0, 6.0) - 6.0).abs() < 1e-6);
    }

    #[test]
    fn tool_tiers_and_armor_materials_match_jar() {
        assert_eq!(rules::TOOL_TIERS.len(), 12);
        let sky = rules::tool_tier("skyroot").unwrap();
        assert_eq!((sky.uses, sky.speed, sky.enchantability), (59, 2.0, 15));
        let grav = rules::tool_tier("gravitite").unwrap();
        assert_eq!((grav.uses, grav.speed, grav.attack_damage_bonus), (1561, 8.0, 3.0));
        let obs = rules::armor_material("obsidian").unwrap();
        assert_eq!(obs.defense, [3, 6, 8, 3]);
        assert!((obs.toughness - 3.0).abs() < 1e-6);
    }

    #[test]
    fn life_shards_cap_at_ten_and_add_two_hp_each() {
        assert_eq!(rules::max_health_for_life_shards(0), 20.0);
        assert_eq!(rules::max_health_for_life_shards(5), 30.0);
        assert_eq!(rules::max_health_for_life_shards(10), 40.0);
        assert_eq!(rules::max_health_for_life_shards(99), 40.0);
        assert_eq!(rules::try_consume_life_shard(9), Some(10));
        assert_eq!(rules::try_consume_life_shard(10), None);
    }

    #[test]
    fn block_conversions_and_ultracold_bans() {
        assert!(rules::is_ultracold_banned_block("minecraft:torch"));
        assert!(rules::is_ultracold_banned_block("minecraft:fire"));
        assert!(!rules::is_ultracold_banned_block("aether:ambrosium_torch"));
        assert!(rules::is_ultracold_banned_item("minecraft:flint_and_steel"));
        assert_eq!(
            rules::ambrosium_enchant_block("aether:aether_grass_block"),
            Some("aether:enchanted_aether_grass_block")
        );
        assert_eq!(
            rules::swet_ball_convert_block("aether:aether_dirt", "aether:skyroot_meadow"),
            Some("aether:aether_grass_block")
        );
        assert_eq!(
            rules::swet_ball_convert_block("minecraft:dirt", "minecraft:mushroom_fields"),
            Some("minecraft:mycelium")
        );
        assert_eq!(rules::icestone_freeze_block("minecraft:water"), Some("minecraft:ice"));
        assert_eq!(rules::icestone_freeze_block("minecraft:lava"), Some("minecraft:obsidian"));
        assert_eq!(rules::ultracold_placement_conversion("minecraft:lava"), Some("aether:aerogel"));
        assert_eq!(rules::ultracold_placement_conversion("minecraft:water"), None);
    }

    #[test]
    fn double_drops_and_music_disc_enchanting_match_upstream() {
        // Exact 21 blocks with aether:double_drops in jar (ores zanite/gravitite excluded)
        assert!(rules::is_double_drop_block("aether:holystone"));
        assert!(rules::is_double_drop_block("aether:ambrosium_ore"));
        assert!(rules::is_double_drop_block("aether:skyroot_leaves"));
        assert!(rules::is_double_drop_block("aether:golden_oak_wood"));
        assert!(rules::is_double_drop_block("aether:berry_bush"));
        assert!(!rules::is_double_drop_block("aether:zanite_ore"));
        assert!(!rules::is_double_drop_block("aether:gravitite_ore"));
        assert!(!rules::is_double_drop_block("aether:icestone"));

        // #aether:accepted_music_discs (11 discs -> music_disc_aether_tune; cat is NOT accepted)
        assert_eq!(machines::ACCEPTED_MUSIC_DISCS.len(), 11);
        for disc in machines::ACCEPTED_MUSIC_DISCS {
            let r = machines::find_enchanting(disc).expect("accepted disc must enchant");
            assert_eq!(r.output, "aether:music_disc_aether_tune");
            assert_eq!(r.cooking_time, 500);
        }
        assert!(machines::find_enchanting("minecraft:music_disc_cat").is_none());
        assert_eq!(
            machines::find_enchanting("minecraft:music_disc_strad").map(|r| r.output),
            Some("aether:music_disc_chinchilla")
        );
    }

    #[test]
    fn machines_and_non_cubes_avoid_furnace_template_and_xray_occlusion() {
        for m in ["altar", "freezer", "incubator"] {
            let b = catalog::find_block(m).unwrap();
            assert_ne!(b.template, "minecraft:furnace", "{m} must not use furnace template");
        }
        for b in catalog::BLOCKS {
            if b.name.ends_with("_slab")
                || b.name.ends_with("_stairs")
                || b.name.ends_with("_wall")
                || b.name.ends_with("_bed")
                || b.name.contains("path")
                || b.name.contains("farmland")
            {
                assert_eq!(b.occludes, Some(false), "non-cube {} must set occludes=false", b.name);
            }
        }
        for i in catalog::ITEMS {
            assert_ne!(i.template, "minecraft:diamond_block", "bad item template on {}", i.name);
            assert_ne!(i.template, "minecraft:emerald_block", "bad item template on {}", i.name);
        }
    }

    #[test]
    fn weapon_effects_compute_correctly() {
        assert_eq!(rules::compute_weapon_effect("aether:flaming_sword", "minecraft:cow", 7.0).burn_seconds, 3);
        assert_eq!(rules::compute_weapon_effect("aether:holy_sword", "minecraft:zombie", 7.0).damage, 22.0);
        assert_eq!(rules::compute_weapon_effect("aether:holy_sword", "minecraft:cow", 7.0).damage, 7.0);
        assert_eq!(rules::compute_weapon_effect("aether:pig_slayer", "aether:phyg", 6.0).damage, 16.0);
        assert_eq!(rules::compute_weapon_effect("aether:vampire_blade", "minecraft:pig", 8.0).lifesteal, 1.0);
        assert!(rules::compute_weapon_effect("aether:lightning_sword", "minecraft:skeleton", 7.0).strike_lightning);
    }

    #[test]
    fn portal_frame_validates_standard_4x5_glowstone_frame() {
        // Interior is x in [1,2], y in [1,3], z == 0. Glowstone borders it.
        let frame = portal::find_portal_frame([1, 1, 0], |[x, y, z]| {
            if z == 0 && (0..=3).contains(&x) && (0..=4).contains(&y) {
                if (1..=2).contains(&x) && (1..=3).contains(&y) {
                    "minecraft:air".to_string()
                } else {
                    "minecraft:glowstone".to_string()
                }
            } else {
                "minecraft:air".to_string()
            }
        });
        let frame = frame.expect("4x5 glowstone frame must validate");
        assert_eq!(frame.axis, portal::PortalAxis::X);
        assert_eq!(frame.width, 2);
        assert_eq!(frame.height, 3);
        assert_eq!(frame.interior_positions().len(), 6);
        assert_eq!(frame.border_positions().len(), 10);
    }

    #[test]
    fn portal_rejects_too_narrow_or_non_glowstone_frame() {
        let narrow = portal::find_portal_frame([1, 1, 0], |[x, y, z]| {
            if z == 0 && (0..=2).contains(&x) && (0..=4).contains(&y) {
                if x == 1 && (1..=3).contains(&y) {
                    "minecraft:air".to_string()
                } else {
                    "minecraft:glowstone".to_string()
                }
            } else {
                "minecraft:air".to_string()
            }
        });
        assert!(narrow.is_none());

        let wrong_block = portal::find_portal_frame([1, 1, 0], |[x, y, z]| {
            if z == 0 && (0..=3).contains(&x) && (0..=4).contains(&y) {
                if (1..=2).contains(&x) && (1..=3).contains(&y) {
                    "minecraft:air".to_string()
                } else {
                    "minecraft:obsidian".to_string()
                }
            } else {
                "minecraft:air".to_string()
            }
        });
        assert!(wrong_block.is_none());
    }

    #[test]
    fn portal_and_sky_fall_destinations() {
        let (dim, pos) = portal::portal_destination(portal::OVERWORLD_ID, [12.0, 65.0, -34.0]);
        assert_eq!(dim, portal::DIMENSION_ID);
        assert_eq!(pos, [12.0, portal::AETHER_SAFE_Y, -34.0]);

        let (back, bpos) = portal::portal_destination(portal::DIMENSION_ID, [12.0, 140.0, -34.0]);
        assert_eq!(back, portal::OVERWORLD_ID);
        assert_eq!(bpos, [12.0, 140.0, -34.0]);

        assert!(portal::should_return_from_sky_fall(portal::DIMENSION_ID, -1.0));
        assert!(!portal::should_return_from_sky_fall(portal::OVERWORLD_ID, -1.0));
        let (sd, spos) = portal::sky_fall_destination([5.0, -2.0, 9.0]);
        assert_eq!((sd, spos), (portal::OVERWORLD_ID, [5.0, 256.0, 9.0]));
    }

    #[test]
    fn altar_enchants_blue_berry_and_repairs_zanite_pickaxe() {
        let mut altar = machines::MachineState::new(machines::MachineKind::Altar);
        altar.input = Some(("aether:blue_berry".into(), 1));
        altar.fuel = Some(("aether:ambrosium_shard".into(), 1));
        let mut crafted = None;
        for _ in 0..250 {
            let ev = altar.tick();
            if ev != machines::MachineEvent::None {
                crafted = Some(ev);
            }
        }
        assert_eq!(
            crafted,
            Some(machines::MachineEvent::Crafted {
                item: "aether:enchanted_berry".into(),
                count: 1,
                xp_x100: 35,
            })
        );
        assert_eq!(altar.lit_time, 0);

        let mut repair_altar = machines::MachineState::new(machines::MachineKind::Altar);
        repair_altar.input = Some(("aether:zanite_pickaxe".into(), 1));
        repair_altar.input_damaged = true;
        repair_altar.fuel = Some(("aether:ambrosium_block".into(), 1));
        let mut repaired = None;
        for _ in 0..750 {
            let ev = repair_altar.tick();
            if ev != machines::MachineEvent::None {
                repaired = Some(ev);
            }
        }
        assert_eq!(
            repaired,
            Some(machines::MachineEvent::Repaired {
                item: "aether:zanite_pickaxe".into(),
            })
        );
    }

    #[test]
    fn freezer_and_incubator_process_exact_timings() {
        let mut freezer = machines::MachineState::new(machines::MachineKind::Freezer);
        freezer.input = Some(("aether:cold_aercloud".into(), 1));
        freezer.fuel = Some(("aether:icestone".into(), 1));
        let mut ev = machines::MachineEvent::None;
        for _ in 0..400 {
            let e = freezer.tick();
            if e != machines::MachineEvent::None {
                ev = e;
            }
        }
        assert_eq!(
            ev,
            machines::MachineEvent::Crafted {
                item: "aether:blue_aercloud".into(),
                count: 1,
                xp_x100: 10,
            }
        );

        let mut inc = machines::MachineState::new(machines::MachineKind::Incubator);
        inc.input = Some(("aether:black_moa_egg".into(), 1));
        inc.fuel = Some(("aether:ambrosium_torch".into(), 2));
        let mut hatched = machines::MachineEvent::None;
        for _ in 0..1000 {
            let e = inc.tick();
            if e != machines::MachineEvent::None {
                hatched = e;
            }
        }
        assert_eq!(hatched, machines::MachineEvent::Hatched { moa_type: "aether:black" });
    }

    #[test]
    fn skylands_worldgen_is_deterministic_and_builds_spawn_island() {
        let seed = 42_i64;
        let col = world::island_column(seed, 0, 0).expect("origin must have a spawn island");
        assert!(col.top_y > col.bottom_y);
        assert!(col.bottom_y >= 16 && col.top_y <= 200);
        assert_eq!(world::island_column(seed, 0, 0), Some(col));
        assert_eq!(
            world::island_block(seed, col, 0, col.top_y, 0),
            "aether:aether_grass_block"
        );
        assert_eq!(
            world::island_block(seed, col, 0, col.top_y - 1, 0),
            "aether:aether_dirt"
        );
        assert!(world::BIOMES.contains(&world::biome_at(seed, 128, -64)));
    }

    #[test]
    fn aether_time_and_sun_altar_whitelist() {
        let mut t = world::AetherTimeState::default();
        assert!(t.eternal_day);
        assert_eq!(t.daytime(), 6000);
        t.tick();
        assert_eq!(t.daytime(), 6000); // frozen while eternal day is true
        assert!(!t.can_use_sun_altar("alice", false));

        t.eternal_day = false;
        t.tick();
        assert_eq!(t.daytime(), 6001);
        t.sun_altar_whitelist_enabled = true;
        assert!(!t.can_use_sun_altar("alice", false));
        assert!(t.can_use_sun_altar("admin", true));
        t.add_whitelist("Alice");
        assert!(t.can_use_sun_altar("alice", false));
        t.remove_whitelist("alice");
        assert!(!t.can_use_sun_altar("alice", false));
    }

    #[test]
    fn dungeon_specs_and_unlock_mappings() {
        assert_eq!(dungeons::tier_for_key("aether:bronze_dungeon_key"), Some(dungeons::DungeonTier::Bronze));
        assert_eq!(dungeons::tier_for_key("aether:gold_dungeon_key"), Some(dungeons::DungeonTier::Gold));
        assert_eq!(dungeons::trapped_spawn_mob("aether:trapped_carved_stone"), Some("aether:sentry"));
        assert_eq!(dungeons::trapped_spawn_mob("aether:trapped_hellfire_stone"), Some("aether:fire_minion"));
        assert!(dungeons::is_locked_dungeon_block("aether:locked_angelic_stone"));
        assert_eq!(
            dungeons::unlocked_variant("aether:locked_angelic_stone"),
            Some("aether:angelic_stone")
        );
        assert_eq!(
            dungeons::unlocked_variant("aether:boss_doorway_carved_stone"),
            Some("minecraft:air")
        );
        assert!(dungeons::GOLD_DUNGEON.unlocks_eternal_day);
        assert!(!dungeons::BRONZE_DUNGEON.unlocks_eternal_day);
    }
}
