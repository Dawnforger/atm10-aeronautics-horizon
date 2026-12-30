#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules;
    use std::collections::BTreeSet;

    #[test]
    fn ids_and_dimension_checks() {
        assert!(rules::is_valid_id(rules::MOD_ID));
        assert!(rules::is_valid_id(rules::STRUCTURE_ID));
        assert!(rules::is_valid_id(rules::STRUCTURE_SET_ID));
        assert!(rules::is_valid_id(rules::PROCESSOR_LIST_ID));
        assert!(!rules::is_valid_id(""));
        assert!(!rules::is_valid_id("Invalid_ID"));
        assert!(rules::is_nether_dimension("minecraft:the_nether"));
        assert!(rules::is_nether_dimension("the_nether"));
        assert!(!rules::is_nether_dimension("minecraft:overworld"));
        assert_eq!(rules::qualify_mc_id("set_name"), "minecraft:set_name");
        assert_eq!(rules::qualify_mc_id("minecraft:item"), "minecraft:item");
        assert!(rules::is_hellish_trials_loot_table("hellish_trials:chests/nether_trial/nether_trial_normal"));
        assert!(!rules::is_hellish_trials_loot_table("minecraft:chests/simple_dungeon"));
    }

    #[test]
    fn structure_and_placement_specs_match_jar() {
        let s = rules::NETHER_TRIAL_STRUCTURE;
        assert_eq!(s.start_pool, "hellish_trials:nether_trial/nether_trial_start");
        assert_eq!(s.size, 6);
        assert_eq!(s.max_distance_from_center, 110);
        assert_eq!(s.start_height_absolute, 10);
        assert!(!s.use_expansion_hack);
        assert_eq!(s.terrain_adaptation, "encapsulate");
        assert_eq!(s.liquid_settings, "ignore_waterlogging");

        let p = rules::NETHER_TRIAL_PLACEMENT;
        assert_eq!(p.salt, 666_888_666);
        assert_eq!(p.spacing, 45);
        assert_eq!(p.separation, 25);
        assert!(p.spacing > p.separation);
        assert_eq!(p.exclusion_other_set, "minecraft:nether_complexes");
        assert_eq!(p.exclusion_chunk_count, 10);
    }

    #[test]
    fn random_spread_is_deterministic_and_within_region_bounds() {
        let p = &rules::NETHER_TRIAL_PLACEMENT;
        let spread = p.spacing - p.separation;
        for rx in -5..=5 {
            for rz in -5..=5 {
                let a = rules::random_spread_chunk(p, 42, rx, rz);
                let b = rules::random_spread_chunk(p, 42, rx, rz);
                assert_eq!(a, b);
                assert!(a.chunk_x >= rx * p.spacing && a.chunk_x < rx * p.spacing + spread);
                assert!(a.chunk_z >= rz * p.spacing && a.chunk_z < rz * p.spacing + spread);
                assert_eq!(a.block_x, a.chunk_x * 16 + 8);
                assert_eq!(a.block_z, a.chunk_z * 16 + 8);
                assert!(rules::is_candidate_start_chunk(p, 42, a.chunk_x, a.chunk_z));
                assert_eq!(rules::region_for_chunk(p, 42, rx * p.spacing, rz * p.spacing), a);
            }
        }
    }

    #[test]
    fn region_coord_uses_euclidean_division_for_negatives() {
        assert_eq!(rules::region_coord(0, 45), 0);
        assert_eq!(rules::region_coord(44, 45), 0);
        assert_eq!(rules::region_coord(45, 45), 1);
        assert_eq!(rules::region_coord(-1, 45), -1);
        assert_eq!(rules::region_coord(-45, 45), -1);
        assert_eq!(rules::region_coord(-46, 45), -2);
    }

    #[test]
    fn exclusion_zone_uses_chebyshev_radius() {
        let fortresses = &[(10, 20), (-50, -50)];
        assert!(rules::is_excluded_by_zone(20, 30, fortresses, 10));
        assert!(rules::is_excluded_by_zone(0, 10, fortresses, 10));
        assert!(!rules::is_excluded_by_zone(21, 20, fortresses, 10));
        assert!(!rules::is_excluded_by_zone(10, 31, fortresses, 10));
        assert!(rules::is_excluded_by_zone(-40, -60, fortresses, 10));
        assert!(!rules::is_excluded_by_zone(0, 0, &[], 10));
    }

    #[test]
    fn template_pools_weights_and_unique_templates() {
        assert_eq!(rules::TEMPLATE_POOLS.len(), 6);
        let expected = [
            ("nether_trial_start", 1usize, 1u32),
            ("nether_trial_chambers", 29, 80),
            ("nether_trial_corridors", 12, 38),
            ("nether_trial_spawners", 8, 8),
            ("nether_trial_terminators", 4, 4),
            ("nether_trial_vaults", 2, 2),
        ];
        let mut unique = BTreeSet::new();
        for (short, count, weight) in expected {
            let pool = rules::TEMPLATE_POOLS
                .iter()
                .find(|p| p.id.ends_with(short))
                .expect("pool exists");
            assert_eq!(pool.entries.len(), count, "entry count for {short}");
            assert_eq!(pool.total_weight(), weight, "weight sum for {short}");
            for roll in 0..weight {
                assert!(pool.pick(roll).is_some());
            }
            for e in pool.entries {
                unique.insert(e.location);
            }
        }
        // Pool entries cover 44 templates + 3 unreferenced NBTs = 47 total.
        assert_eq!(unique.len(), 44);
        assert_eq!(rules::UNREFERENCED_TEMPLATES.len(), 3);
        for unref in rules::UNREFERENCED_TEMPLATES {
            assert!(!unique.contains(unref), "unreferenced template {unref} should not be in a pool");
        }
        assert_eq!(unique.len() + rules::UNREFERENCED_TEMPLATES.len(), rules::TOTAL_STRUCTURE_TEMPLATES);
    }

    #[test]
    fn pool_weighted_selection_respects_entry_weights() {
        let corridors = rules::TEMPLATE_POOLS
            .iter()
            .find(|p| p.id.ends_with("nether_trial_corridors"))
            .unwrap();
        assert_eq!(corridors.pick(0), Some("hellish_trials:nether_trial/nether_trial_corridor_0"));
        assert_eq!(corridors.pick(3), Some("hellish_trials:nether_trial/nether_trial_corridor_0"));
        assert_eq!(corridors.pick(4), Some("hellish_trials:nether_trial/nether_trial_corridor_1"));
        // Wrap around modulo total_weight (38).
        assert_eq!(corridors.pick(38), corridors.pick(0));
    }

    #[test]
    fn spawners_vaults_loot_tables_and_gaps_are_consistent() {
        assert_eq!(rules::SPAWNER_PROFILES.len(), 8);
        assert_eq!(rules::VAULT_PROFILES.len(), 2);
        assert_eq!(rules::LOOT_TABLES.len(), 9);
        assert_eq!(rules::SCHEMA_GAPS.len(), 5);

        for sp in rules::SPAWNER_PROFILES {
            assert!(sp.normal.effective_spawn_range() >= 1);
            assert!(sp.normal.effective_total_mobs() >= 1.0);
            assert!(sp.normal.effective_simultaneous_mobs() >= 1.0);
            assert!(sp.ominous.effective_total_mobs() >= sp.normal.effective_total_mobs());
        }

        // Breeze spawner (#5) has visual fire; ominously adds +2 simultaneous mobs per player.
        let breeze = &rules::SPAWNER_PROFILES[5];
        assert_eq!(breeze.normal.mob_id, "minecraft:breeze");
        assert!(breeze.normal.has_visual_fire);
        assert_eq!(breeze.ominous.simultaneous_mobs_added_per_player, Some(2.0));

        // Magma cube spawner (#6) uses Size=2 and +10 simultaneous mobs per player.
        let magma = &rules::SPAWNER_PROFILES[6];
        assert_eq!(magma.normal.mob_id, "minecraft:magma_cube");
        assert_eq!(magma.normal.entity_size, Some(2));
        assert_eq!(magma.normal.simultaneous_mobs_added_per_player, Some(10.0));
        assert_eq!(magma.ominous.total_mobs, Some(8.0));

        // Cave spider swarm spawner (#7) suppresses drops and scales +10 total mobs per player.
        let swarm = &rules::SPAWNER_PROFILES[7];
        assert_eq!(swarm.normal.mob_id, "minecraft:cave_spider");
        assert_eq!(swarm.normal.ticks_between_spawn, 2);
        assert_eq!(swarm.normal.total_mobs_added_per_player, Some(10.0));
        assert_eq!(swarm.normal.simultaneous_mobs_added_per_player, Some(0.0));
        assert!(swarm.normal.death_loot_empty);
        assert!(swarm.ominous.has_visual_fire);
        assert_eq!(swarm.ominous.total_mobs, Some(50.0));

        // Vault loot tables must exist in LOOT_TABLES and resolve back via helper.
        for v in rules::VAULT_PROFILES {
            assert!(rules::LOOT_TABLES.contains(&v.loot_table));
            assert!(v.fire_resistant);
            assert_eq!(rules::vault_profile_for_loot_table(v.loot_table), Some(v));
        }
        assert!(rules::vault_profile_for_loot_table("minecraft:chests/trial_chambers/reward").is_none());

        // All 5 schema gaps are now runtime-bridged.
        assert_eq!(rules::SCHEMA_GAPS.iter().filter(|g| g.runtime_bridged).count(), 5);
    }

    #[test]
    fn legacy_attribute_mapping_covers_all_jar_attributes() {
        let pairs = [
            ("minecraft:generic.max_health", "minecraft:max_health"),
            ("minecraft:generic.attack_damage", "minecraft:attack_damage"),
            ("minecraft:generic.knockback_resistance", "minecraft:knockback_resistance"),
            ("minecraft:generic.movement_speed", "minecraft:movement_speed"),
            ("minecraft:generic.follow_range", "minecraft:follow_range"),
            ("minecraft:generic.scale", "minecraft:scale"),
            ("generic.max_health", "minecraft:max_health"),
        ];
        for (old, new) in pairs {
            assert_eq!(rules::legacy_attribute_to_modern(old), Some(new));
        }
        assert_eq!(rules::legacy_attribute_to_modern("minecraft:max_health"), None);
        assert_eq!(rules::legacy_attribute_to_modern("minecraft:unknown"), None);
    }
}
