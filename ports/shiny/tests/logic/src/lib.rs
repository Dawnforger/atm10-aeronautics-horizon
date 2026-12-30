#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules;

    #[test]
    fn mod_id_and_constants_match_upstream() {
        assert!(rules::is_valid_id(rules::MOD_ID));
        assert!(!rules::is_valid_id(""));
        assert!(!rules::is_valid_id("Bad_ID"));
        assert_eq!(rules::MOD_ID, "shiny");
        assert_eq!(rules::SHINY_TAG, "shiny:shiny");
        assert_eq!(rules::SPAWN_CHANCE_MAP_ID, "shiny:spawn_chance_map");
        assert_eq!(rules::DEFAULT_SHINY_CHANCE, 0.002);
        assert_eq!(rules::DEFAULT_ENDER_DRAGON_CHANCE, 0.05);
        assert_eq!(rules::BREEDING_ONE_PARENT_CHANCE, 0.5);
        assert_eq!(rules::BREEDING_TWO_PARENT_CHANCE, 1.0);
    }

    #[test]
    fn entity_roster_is_sorted_unique_and_exact() {
        assert_eq!(rules::SHINY_ENTITY_IDS.len(), 82);
        for w in rules::SHINY_ENTITY_IDS.windows(2) {
            assert!(
                w[0] < w[1],
                "SHINY_ENTITY_IDS must be strictly sorted & unique: {:?} vs {:?}",
                w[0],
                w[1]
            );
        }
        assert!(rules::is_shiny_eligible("minecraft:ender_dragon"));
        assert!(rules::is_shiny_eligible("ender_dragon"));
        assert!(rules::is_shiny_eligible("minecraft:allay"));
        assert!(rules::is_shiny_eligible("minecraft:zombified_piglin"));
        assert!(!rules::is_shiny_eligible("shiny:shiny_cow"));
        assert!(!rules::is_shiny_eligible("minecraft:armor_stand_fake"));
        assert!(!rules::is_shiny_eligible("modded:dragon"));
    }

    #[test]
    fn variant_and_base_id_round_trip() {
        for &id in rules::SHINY_ENTITY_IDS {
            let shiny = rules::shiny_variant_id(id).expect("variant id");
            assert!(shiny.starts_with("shiny:shiny_"));
            let back = rules::base_entity_id(&shiny).expect("base id");
            assert_eq!(back, id);
        }
        assert_eq!(rules::shiny_variant_id("shiny:shiny_pig"), None);
        assert_eq!(rules::base_entity_id("minecraft:pig"), None);
        assert_eq!(rules::base_entity_id("shiny:shiny_unknown"), None);
    }

    #[test]
    fn bucket_round_trips_cover_all_five_items() {
        assert_eq!(rules::SHINY_BUCKETS.len(), 5);
        for &(mob, bucket) in rules::SHINY_BUCKETS {
            assert!(rules::is_shiny_eligible(mob));
            assert_eq!(rules::bucket_for_mob(mob), Some(bucket));
            assert_eq!(rules::mob_for_bucket(bucket), Some(mob));
            assert!(rules::is_shiny_bucket(bucket));
        }
        assert_eq!(
            rules::mob_for_bucket("shiny_axolotl_bucket"),
            Some("minecraft:axolotl")
        );
        assert_eq!(rules::bucket_for_mob("minecraft:cow"), None);
        assert!(!rules::is_shiny_bucket("minecraft:water_bucket"));
    }

    #[test]
    fn canonical_conversions_match_upstream_subclasses() {
        assert_eq!(rules::SHINY_CONVERSIONS.len(), 5);
        assert_eq!(
            rules::canonical_conversion_cause("minecraft:zombie", "minecraft:drowned"),
            Some("underwater")
        );
        assert_eq!(
            rules::canonical_conversion_cause("minecraft:husk", "minecraft:zombie"),
            Some("underwater")
        );
        assert_eq!(
            rules::canonical_conversion_cause("minecraft:skeleton", "minecraft:stray"),
            Some("freezing")
        );
        assert_eq!(
            rules::canonical_conversion_cause("minecraft:villager", "minecraft:zombie_villager"),
            Some("zombification")
        );
        assert_eq!(
            rules::canonical_conversion_cause("minecraft:zombie_villager", "minecraft:villager"),
            Some("cure")
        );
        assert_eq!(
            rules::canonical_conversion_cause("minecraft:cow", "minecraft:pig"),
            None
        );
    }

    #[test]
    fn spawn_kind_gating_matches_event_handler() {
        use rules::ShinySpawnKind::*;
        for ok in [Natural, ChunkGeneration, SpawnEgg, Breeding, Structure] {
            assert!(ok.is_valid_for_shiny(), "{ok:?} should be valid");
        }
        for bad in [
            Spawner,
            TrialSpawner,
            Reinforcement,
            Patrol,
            Event,
            Command,
            MobSummoned,
            Conversion,
            Bucket,
            Other,
        ] {
            assert!(!bad.is_valid_for_shiny(), "{bad:?} should be invalid");
        }
    }

    #[test]
    fn effective_spawn_chance_precedence_and_clamping() {
        assert_eq!(
            rules::effective_spawn_chance("minecraft:cow", None, 0.002),
            0.002
        );
        assert_eq!(
            rules::effective_spawn_chance("minecraft:cow", Some(0.25), 0.002),
            0.25
        );
        assert_eq!(
            rules::effective_spawn_chance("minecraft:ender_dragon", None, 0.002),
            0.05
        );
        assert_eq!(
            rules::effective_spawn_chance("minecraft:ender_dragon", Some(0.1), 0.002),
            0.1
        );
        assert_eq!(
            rules::effective_spawn_chance("minecraft:pig", Some(2.5), 0.002),
            1.0
        );
        assert_eq!(
            rules::effective_spawn_chance("minecraft:pig", Some(-0.5), 0.002),
            0.0
        );
        assert_eq!(rules::validate_chance(f64::NAN), None);
        assert_eq!(rules::validate_chance(f64::INFINITY), None);
    }

    #[test]
    fn basis_points_conversion_and_bounds() {
        assert_eq!(rules::chance_from_basis_points(0), Some(0.0));
        assert_eq!(rules::chance_from_basis_points(20), Some(0.002));
        assert_eq!(rules::chance_from_basis_points(500), Some(0.05));
        assert_eq!(rules::chance_from_basis_points(10_000), Some(1.0));
        assert_eq!(rules::chance_from_basis_points(-1), None);
        assert_eq!(rules::chance_from_basis_points(10_001), None);
    }

    #[test]
    fn breeding_inheritance_probabilities() {
        assert_eq!(rules::breeding_shiny_chance(false, false, false), 0.0);
        assert_eq!(rules::breeding_shiny_chance(true, false, false), 0.5);
        assert_eq!(rules::breeding_shiny_chance(false, true, false), 0.5);
        assert_eq!(rules::breeding_shiny_chance(true, true, false), 1.0);
        assert_eq!(rules::breeding_shiny_chance(true, true, true), 0.0);

        // Full breeding chance also applies base spawn chance when neither parent is shiny.
        assert_eq!(
            rules::effective_breeding_shiny_chance(false, false, false, 0.002),
            0.002
        );
        assert_eq!(
            rules::effective_breeding_shiny_chance(true, false, false, 0.002),
            0.5
        );
        assert_eq!(
            rules::effective_breeding_shiny_chance(true, true, false, 0.002),
            1.0
        );
        assert_eq!(
            rules::effective_breeding_shiny_chance(false, false, true, 1.0),
            0.0
        );
        assert_eq!(
            rules::effective_breeding_shiny_chance(false, false, false, f64::NAN),
            0.0
        );
    }

    #[test]
    fn join_and_finalize_routing_prevents_double_roll() {
        assert!(rules::should_skip_finalize_spawn("minecraft:ender_dragon"));
        assert!(rules::should_skip_finalize_spawn("ender_dragon"));
        assert!(!rules::should_skip_finalize_spawn("minecraft:pig"));
        assert!(!rules::should_skip_finalize_spawn("minecraft:armor_stand"));

        assert!(rules::should_roll_on_join("minecraft:ender_dragon"));
        assert!(rules::should_roll_on_join("minecraft:armor_stand"));
        assert!(rules::should_roll_on_join("armor_stand"));
        assert!(!rules::should_roll_on_join("minecraft:cow"));
    }

    #[test]
    fn conversion_name_updates_only_unnamed_or_auto_shiny_names() {
        assert!(rules::should_update_shiny_name(None));
        assert!(rules::should_update_shiny_name(Some("Shiny Zombie")));
        assert!(rules::should_update_shiny_name(Some("Shiny Villager")));
        assert!(!rules::should_update_shiny_name(Some("Bob")));
        assert!(!rules::should_update_shiny_name(Some("Mr. Pig")));
    }

    #[test]
    fn canonical_entity_id_handles_case_and_missing_namespace() {
        assert_eq!(rules::canonical_entity_id("Pig"), "minecraft:pig");
        assert_eq!(
            rules::canonical_entity_id("Minecraft:Ender_Dragon"),
            "minecraft:ender_dragon"
        );
        assert_eq!(rules::canonical_entity_id("shiny:shiny_cow"), "shiny:shiny_cow");
        assert!(!rules::is_shiny_eligible("minecraft:boat"));
        assert!(!rules::is_shiny_eligible("minecraft:player"));
        assert!(!rules::is_shiny_eligible("shiny:shiny_killer_bunny"));
    }

    #[test]
    fn display_names_and_tags() {
        assert_eq!(
            rules::display_name_for_kind("minecraft:ender_dragon"),
            "Shiny Ender Dragon"
        );
        assert_eq!(
            rules::display_name_for_kind("minecraft:zombified_piglin"),
            "Shiny Zombified Piglin"
        );
        assert_eq!(rules::display_name_for_kind("cow"), "Shiny Cow");
        assert!(rules::is_shiny_name("Shiny Cow"));
        assert!(!rules::is_shiny_name("Golden Cow"));
        let tags = vec!["other".to_owned(), "shiny:shiny".to_owned()];
        assert!(rules::has_shiny_tag(&tags));
        assert!(rules::should_preserve_shiny_on_conversion(&tags));
        assert!(!rules::has_shiny_tag(&["other".to_owned()]));
    }

    #[test]
    fn roll_and_rng_are_deterministic_and_bounded() {
        assert!(!rules::roll_succeeds(0.0, 0.0));
        assert!(rules::roll_succeeds(0.999999, 1.0));
        assert!(rules::roll_succeeds(0.049, 0.05));
        assert!(!rules::roll_succeeds(0.05, 0.05));

        let mut a = rules::ShinyRng::new(12345);
        let mut b = rules::ShinyRng::new(12345);
        let mut hits_half = 0u32;
        for _ in 0..1000 {
            let va = a.next_f64();
            let vb = b.next_f64();
            assert_eq!(va, vb);
            assert!((0.0..1.0).contains(&va));
            if va < 0.5 {
                hits_half += 1;
            }
        }
        assert!((400..=600).contains(&hits_half), "biased rng: {hits_half}");

        let r1 = rules::deterministic_spawn_roll(99, "minecraft:overworld", "minecraft:cow", [1.0, 64.0, 2.0]);
        let r2 = rules::deterministic_spawn_roll(99, "minecraft:overworld", "minecraft:cow", [1.0, 64.0, 2.0]);
        let r3 = rules::deterministic_spawn_roll(99, "minecraft:overworld", "minecraft:cow", [2.0, 64.0, 2.0]);
        assert_eq!(r1, r2);
        assert_ne!(r1, r3);
        assert!((0.0..1.0).contains(&r1));
        assert!((0.0..1.0).contains(&r3));
    }

    #[test]
    fn tint_shimmer_is_opaque_and_animates() {
        let t0 = rules::shiny_tint_argb(0.0);
        let t1 = rules::shiny_tint_argb(10.0);
        assert_eq!(t0 >> 24, 0xFF);
        assert_eq!(t1 >> 24, 0xFF);
        assert_ne!(t0, t1);
        assert_eq!(rules::format_chance_percent(0.002), "0.20%");
        assert_eq!(rules::format_chance_percent(0.05), "5.00%");
        assert_eq!(rules::format_chance_percent(1.0), "100.00%");
    }
}
