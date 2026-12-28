#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules;

    #[test]
    fn mod_and_resource_ids_are_valid() {
        for id in [
            rules::MOD_ID,
            rules::STRUCTURE_ID,
            rules::STRUCTURE_SET_ID,
            rules::TEMPLATE_POOL_ID,
            rules::TEMPLATE_ID,
            rules::LEGACY_TEMPLATE_ID,
            rules::SPAWNER_ENTITY,
        ] {
            assert!(rules::is_valid_id(id), "expected valid id: {id}");
        }
        assert!(!rules::is_valid_id(""));
        assert!(!rules::is_valid_id("IllagerWarship"));
        assert!(!rules::is_valid_id("illager warship"));
    }

    #[test]
    fn biome_matching_accepts_qualified_and_bare_ocean_biomes() {
        assert_eq!(rules::OCEAN_BIOMES.len(), 9);
        for biome in rules::OCEAN_BIOMES {
            assert!(rules::is_warship_biome(biome));
            let bare = biome.strip_prefix("minecraft:").unwrap();
            assert_eq!(rules::normalize_biome_id(bare), biome);
            assert!(rules::is_warship_biome(bare));
        }
        for non_ocean in ["plains", "minecraft:desert", "minecraft:river", "minecraft:nether_wastes"] {
            assert!(!rules::is_warship_biome(non_ocean));
        }
    }

    #[test]
    fn placement_math_matches_upstream_structure_set() {
        assert_eq!(rules::JIGSAW_SIZE, 1);
        assert_eq!(rules::MAX_DISTANCE_FROM_CENTER, 64);
        assert_eq!(rules::PLACEMENT_SPACING, 45);
        assert_eq!(rules::PLACEMENT_SEPARATION, 35);
        assert_eq!(rules::PLACEMENT_SALT, 1_421_089_960);
        assert_eq!(rules::placement_spread_range(), 10);

        assert!(rules::is_valid_placement_offset(0, 0));
        assert!(rules::is_valid_placement_offset(9, 9));
        assert!(!rules::is_valid_placement_offset(-1, 0));
        assert!(!rules::is_valid_placement_offset(10, 0));
        assert!(!rules::is_valid_placement_offset(0, 10));

        assert_eq!(rules::region_coords(0, 0), [0, 0]);
        assert_eq!(rules::region_coords(44, 45), [0, 1]);
        assert_eq!(rules::region_coords(-1, -46), [-1, -2]);
    }

    #[test]
    fn template_and_crew_constants_match_warshipfix_nbt() {
        assert_eq!(rules::TEMPLATE_SIZE, [25, 48, 48]);
        assert_eq!(rules::TEMPLATE_NON_AIR_BLOCKS, 2_823);
        assert_eq!(
            rules::CREW_PILLAGERS + rules::CREW_VINDICATORS + rules::CREW_ILLUSIONERS,
            21
        );
        let summary = rules::structure_summary();
        assert!(summary.contains("illagerwarship:warship"));
        assert!(summary.contains("illagerwarship:warshipfix"));
        assert!(summary.contains("25x48x48"));
        assert!(summary.contains("spacing=45"));
        assert!(summary.contains("separation=35"));
    }

    #[test]
    fn work_queue_fires_tasks_in_fifo_order_and_rejects_zero_delay() {
        let mut q = rules::WorkQueue::new();
        assert!(q.is_empty());
        assert_eq!(q.enqueue(0, "bad"), None);
        assert!(q.is_empty());

        let a = q.enqueue(1, "first").unwrap();
        let b = q.enqueue(2, "second").unwrap();
        let c = q.enqueue(1, "third").unwrap();
        assert_eq!(q.len(), 3);

        let due1 = q.tick();
        assert_eq!(
            due1.iter().map(|t| (t.id, t.label.as_str())).collect::<Vec<_>>(),
            vec![(a, "first"), (c, "third")]
        );
        assert_eq!(q.len(), 1);

        let due2 = q.tick();
        assert_eq!(
            due2.iter().map(|t| (t.id, t.label.as_str())).collect::<Vec<_>>(),
            vec![(b, "second")]
        );
        assert!(q.is_empty());
        assert!(q.tick().is_empty());
    }
}
