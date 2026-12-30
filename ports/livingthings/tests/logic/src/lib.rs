#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules;

    #[test]
    fn mod_id_and_normalization() {
        assert!(rules::is_valid_id(rules::MOD_ID));
        assert!(rules::is_valid_id(rules::OSTRICH_NEST_BLOCK));
        assert!(!rules::is_valid_id(""));
        assert!(!rules::is_valid_id("LivingThings"));
        assert_eq!(rules::normalize_mod_id("ostrich"), "livingthings:ostrich");
        assert_eq!(
            rules::normalize_mod_id("livingthings:ancient_blaze"),
            "livingthings:ancient_blaze"
        );
        assert_eq!(
            rules::normalize_mod_id("  SHARK "),
            "livingthings:shark"
        );
    }

    #[test]
    fn entity_catalog_has_all_twenty_mobs_with_exact_stats() {
        assert_eq!(rules::ENTITIES.len(), 20);
        for spec in rules::ENTITIES {
            assert!(rules::is_valid_id(spec.id), "invalid id {}", spec.id);
            assert!(spec.id.starts_with("livingthings:"));
            assert!(spec.health > 0.0);
            assert!(spec.speed > 0.0);
            assert!(spec.width > 0.0 && spec.height > 0.0);
            assert!(!spec.summary.is_empty());
        }

        let blaze = rules::find_entity("ancient_blaze").unwrap();
        assert_eq!(blaze.health, 250.0);
        assert_eq!(blaze.attack_damage, Some(6.0));
        assert_eq!(blaze.category, rules::SpawnCategory::Monster);

        let knight = rules::find_entity("nether_knight").unwrap();
        assert_eq!(knight.health, 180.0);
        assert_eq!(knight.attack_damage, Some(10.0));
        assert_eq!(knight.category, rules::SpawnCategory::Monster);

        let elephant = rules::find_entity("elephant").unwrap();
        assert_eq!(elephant.health, 60.0);
        assert_eq!(elephant.attack_damage, Some(7.0));

        let seahorse = rules::find_entity("seahorse").unwrap();
        assert_eq!(seahorse.health, 4.0);
        assert_eq!(seahorse.category, rules::SpawnCategory::WaterAmbient);

        let shark = rules::find_entity("shark").unwrap();
        assert_eq!(shark.health, 22.0);
        assert_eq!(shark.speed, 1.05);
        assert_eq!(shark.category, rules::SpawnCategory::WaterCreature);

        assert!(rules::find_entity("nonexistent").is_none());
    }

    #[test]
    fn foods_and_cookable_pairs_match_mod_foods() {
        assert_eq!(rules::FOODS.len(), 11);
        assert_eq!(rules::COOKABLE_PAIRS.len(), 5);
        for (raw, cooked) in rules::COOKABLE_PAIRS {
            let r = rules::FOODS.iter().find(|f| f.id == *raw).expect("raw food exists");
            let c = rules::FOODS.iter().find(|f| f.id == *cooked).expect("cooked food exists");
            assert!(c.nutrition > r.nutrition);
            assert!(c.saturation_value() > r.saturation_value());
        }
        let ele = rules::FOODS.iter().find(|f| f.id == "livingthings:cooked_elephant").unwrap();
        assert_eq!(ele.nutrition, 7);
        assert!((ele.saturation_value() - 12.6).abs() < 0.01);
        let banana = rules::FOODS.iter().find(|f| f.id == "livingthings:banana").unwrap();
        assert_eq!(banana.nutrition, 4);
        assert!((banana.saturation_value() - 2.4).abs() < 0.01);
    }

    #[test]
    fn banana_drop_rules_match_block_events() {
        // Drops at 45% for survival non-shears non-silk-touch jungle leaves.
        assert!(rules::should_drop_banana(true, false, false, false, 0.0));
        assert!(rules::should_drop_banana(true, false, false, false, 0.449));
        assert!(!rules::should_drop_banana(true, false, false, false, 0.45));
        assert!(!rules::should_drop_banana(true, false, false, false, 0.99));
        assert!(!rules::should_drop_banana(true, false, false, false, -0.1));
        // Blocked by non-banana block, creative/spectator, silk touch, or shears.
        assert!(!rules::should_drop_banana(false, false, false, false, 0.1));
        assert!(!rules::should_drop_banana(true, true, false, false, 0.1));
        assert!(!rules::should_drop_banana(true, false, true, false, 0.1));
        assert!(!rules::should_drop_banana(true, false, false, true, 0.1));
    }

    #[test]
    fn summoning_rituals_and_lightning_ring() {
        assert!(rules::is_ancient_blaze_ritual(
            "minecraft:jack_o_lantern",
            "minecraft:glowstone",
            "minecraft:glowstone"
        ));
        assert!(!rules::is_ancient_blaze_ritual(
            "minecraft:carved_pumpkin",
            "minecraft:glowstone",
            "minecraft:glowstone"
        ));
        assert!(!rules::is_ancient_blaze_ritual(
            "minecraft:jack_o_lantern",
            "minecraft:glowstone",
            "minecraft:stone"
        ));

        assert!(rules::is_baby_ender_dragon_ritual(
            "minecraft:dragon_egg",
            "minecraft:purpur_pillar",
            Some("y"),
            false
        ));
        // Sideways pillar or Nether ceiling must fail.
        assert!(!rules::is_baby_ender_dragon_ritual(
            "minecraft:dragon_egg",
            "minecraft:purpur_pillar",
            Some("x"),
            false
        ));
        assert!(!rules::is_baby_ender_dragon_ritual(
            "minecraft:dragon_egg",
            "minecraft:purpur_pillar",
            Some("y"),
            true
        ));
        assert!(rules::dimension_has_ceiling("minecraft:the_nether"));
        assert!(!rules::dimension_has_ceiling("minecraft:overworld"));
        assert!(!rules::dimension_has_ceiling("minecraft:the_end"));

        let ring = rules::dragon_ritual_lightning_ring([10, 70, -4]);
        assert_eq!(ring.len(), 10);
        for p in &ring {
            let dx = p[0] - 10.0;
            let dz = p[2] - (-4.0);
            let r = (dx * dx + dz * dz).sqrt();
            assert!((r - 6.0).abs() < 1e-6);
            assert_eq!(p[1], 69.0);
        }
    }

    #[test]
    fn ostrich_nest_state_machine() {
        let empty = rules::NestState::EMPTY;
        assert_eq!(rules::nest_interact(empty, Some(rules::OSTRICH_EGG_ITEM)), rules::NestInteract::InsertEgg);
        assert_eq!(rules::nest_interact(empty, None), rules::NestInteract::Pass);
        assert_eq!(rules::nest_interact(empty, Some(rules::LEXICON_ITEM)), rules::NestInteract::ShowGuide);

        let full0 = rules::NestState { has_egg: true, hatch: 0 };
        assert_eq!(rules::nest_interact(full0, None), rules::NestInteract::RemoveEgg);
        assert_eq!(rules::nest_interact(full0, Some(rules::OSTRICH_EGG_ITEM)), rules::NestInteract::Pass);
        assert_eq!(rules::nest_interact(full0, Some(rules::LEXICON_ITEM)), rules::NestInteract::ShowGuide);

        // Empty nest never ticks.
        let t_empty = rules::tick_nest(empty, 0.65, 0);
        assert_eq!(t_empty.next, empty);
        assert!(!t_empty.cracked && !t_empty.hatched);

        // Non-dusk non-lucky roll does not grow.
        let t_wait = rules::tick_nest(full0, 0.25, 42);
        assert_eq!(t_wait.next, full0);
        assert!(!t_wait.cracked && !t_wait.hatched);

        // Dusk window advances 0 -> 1 -> 2 -> hatched & empty.
        let t1 = rules::tick_nest(full0, 0.65, 99);
        assert_eq!(t1.next, rules::NestState { has_egg: true, hatch: 1 });
        assert!(t1.cracked && !t1.hatched);

        let t2 = rules::tick_nest(t1.next, 0.65, 99);
        assert_eq!(t2.next, rules::NestState { has_egg: true, hatch: 2 });
        assert!(t2.cracked && !t2.hatched);

        let t3 = rules::tick_nest(t2.next, 0.25, 0);
        assert_eq!(t3.next, rules::NestState::EMPTY);
        assert!(t3.cracked && t3.hatched);

        // Prop parsing clamps hatch to 0..=2.
        assert_eq!(
            rules::NestState::from_props(Some("true"), Some("9")),
            rules::NestState { has_egg: true, hatch: 2 }
        );
        assert_eq!(rules::NestState::from_props(None, None), empty);
    }

    #[test]
    fn lexicon_links_and_time_of_day() {
        assert!(rules::lexicon_overview().contains("20"));
        assert!(rules::lexicon_entry("ostrich_nest").unwrap().contains("Ostrich Nest"));
        assert!(rules::lexicon_entry("livingthings:seahorse").unwrap().contains("Heart of the Sea"));
        assert!(rules::lexicon_entry("minecraft:cow").is_none());
        assert_eq!(rules::PROJECT_LINKS.len(), 6);
        assert!(rules::find_link("modrinth").unwrap().url.contains("modrinth.com"));
        assert_eq!(rules::NETHER_KNIGHT_SWORDS.len(), 6);
        assert_eq!(rules::NETHER_KNIGHT_AXES.len(), 4);

        assert!(rules::ritual_guide().contains("Jack o'Lantern"));
        assert!(rules::entity_list_text().contains("seahorse"));
        assert_eq!(rules::NestState::EMPTY.egg_str(), "false");
        assert_eq!(rules::NestState::EMPTY.hatch_str(), "0");
        assert_eq!(
            rules::NestState { has_egg: true, hatch: 2 }.egg_str(),
            "true"
        );
        assert_eq!(
            rules::NestState { has_egg: true, hatch: 2 }.hatch_str(),
            "2"
        );

        // Day time 6000 = noon (0.0); 18000 = midnight (0.5).
        assert!((rules::time_of_day_fraction(6000) - 0.0).abs() < 1e-6);
        assert!((rules::time_of_day_fraction(18000) - 0.5).abs() < 1e-6);
        assert!(rules::time_of_day_fraction(21600) > 0.6 && rules::time_of_day_fraction(21600) < 0.7);
    }

    #[test]
    fn deterministic_rng_repeatable_and_bounded() {
        let mut a = rules::DeterministicRng::new(12345);
        let mut b = rules::DeterministicRng::new(12345);
        for _ in 0..50 {
            let ua = a.next_unit_f64();
            let ub = b.next_unit_f64();
            assert_eq!(ua.to_bits(), ub.to_bits());
            assert!((0.0..1.0).contains(&ua));
            let ma = a.next_u32_mod(175);
            let mb = b.next_u32_mod(175);
            assert_eq!(ma, mb);
            assert!(ma < 175);
        }
    }

    #[test]
    fn biome_spawn_rules_match_upstream_configs() {
        assert_eq!(rules::BIOME_SPAWN_RULES.len(), 24);
        for rule in rules::BIOME_SPAWN_RULES {
            assert!(rules::find_entity(rule.entity_id).is_some(), "unknown {}", rule.entity_id);
            assert!(rule.weight > 0);
            assert!(rule.min_count > 0 && rule.max_count >= rule.min_count);
            assert!(!rule.biomes.is_empty());
        }
        let savanna = rules::potential_spawns_for("creature", "minecraft:savanna");
        let savanna_ids: Vec<&str> = savanna.iter().map(|r| r.entity_id).collect();
        for expected in [
            "livingthings:elephant",
            "livingthings:giraffe",
            "livingthings:lion",
            "livingthings:ostrich",
            "livingthings:peacock",
        ] {
            assert!(savanna_ids.contains(&expected), "missing {expected} in savanna");
        }
        let ocean_ambient = rules::potential_spawns_for("water_ambient", "minecraft:ocean");
        let ocean_ids: Vec<&str> = ocean_ambient.iter().map(|r| r.entity_id).collect();
        assert!(ocean_ids.contains(&"livingthings:mantaray"));
        assert!(ocean_ids.contains(&"livingthings:seahorse"));
        let ocean_water = rules::potential_spawns_for("water_creature", "minecraft:ocean");
        assert_eq!(ocean_water.len(), 1);
        assert_eq!(ocean_water[0].entity_id, "livingthings:shark");
        assert!(rules::potential_spawns_for("monster", "minecraft:savanna").is_empty());
    }

    #[test]
    fn ancient_blaze_charging_fireball_shield_and_ranged_deflect() {
        let mut st = rules::AncientBlazeState::newly_summoned();
        assert_eq!(st.charging_ticks, 200);
        assert_eq!(
            rules::evaluate_ancient_blaze_hit(&mut st, "minecraft:player_attack", true, false, 1),
            rules::AncientBlazeHit::CancelCharging
        );
        // Bypass damage still lands while charging.
        assert_eq!(
            rules::evaluate_ancient_blaze_hit(&mut st, "minecraft:out_of_world", false, false, 0),
            rules::AncientBlazeHit::Allow
        );
        for _ in 0..200 {
            st.tick();
        }
        assert_eq!(st.charging_ticks, 0);
        // First 6 player-reflected large fireballs are absorbed.
        for hit in 1..=6 {
            assert_eq!(
                rules::evaluate_ancient_blaze_hit(&mut st, "minecraft:fireball", false, true, 1),
                rules::AncientBlazeHit::CancelFireballShield,
                "fireball hit {hit} should be absorbed"
            );
        }
        assert_eq!(st.fireball_hits, 6);
        assert_eq!(
            rules::evaluate_ancient_blaze_hit(&mut st, "minecraft:fireball", false, true, 1),
            rules::AncientBlazeHit::Allow
        );
        // Non-direct damage deflects 1/4 of the time.
        assert_eq!(
            rules::evaluate_ancient_blaze_hit(&mut st, "minecraft:arrow", false, false, 0),
            rules::AncientBlazeHit::CancelRangedDeflect
        );
        assert_eq!(
            rules::evaluate_ancient_blaze_hit(&mut st, "minecraft:arrow", false, false, 1),
            rules::AncientBlazeHit::Allow
        );
        // Direct melee always lands once charged.
        assert_eq!(
            rules::evaluate_ancient_blaze_hit(&mut st, "minecraft:player_attack", true, false, 0),
            rules::AncientBlazeHit::Allow
        );
    }

    #[test]
    fn nether_knight_loadout_drops_and_shroomie_variants() {
        let mut rng = rules::DeterministicRng::new(77);
        let mut saw_sword_main = false;
        let mut saw_axe_main = false;
        for _ in 0..32 {
            let (main, off) = rules::roll_nether_knight_loadout(&mut rng);
            assert_ne!(main.item_id, off.item_id);
            if main.item_id == "minecraft:netherite_sword" {
                saw_sword_main = true;
            } else {
                saw_axe_main = true;
            }
            assert!(!main.custom_name.is_empty());
            assert!(!off.custom_name.is_empty());
            assert!(!main.enchantments.is_empty());
            assert!(!off.enchantments.is_empty());
        }
        assert!(saw_sword_main && saw_axe_main);
        assert!(rules::should_drop_knight_weapon(0.0));
        assert!(rules::should_drop_knight_weapon(0.149));
        assert!(!rules::should_drop_knight_weapon(0.15));
        assert_eq!(rules::knight_weapon_drop_damage(0), 500);
        assert_eq!(rules::knight_weapon_drop_damage(499), 999);
        assert_eq!(rules::knight_weapon_drop_damage(500), 500);
        assert_eq!(rules::shroomie_mushroom_for_roll(0), "minecraft:brown_mushroom");
        assert_eq!(rules::shroomie_mushroom_for_roll(49), "minecraft:brown_mushroom");
        assert_eq!(rules::shroomie_mushroom_for_roll(50), "minecraft:red_mushroom");
        assert_eq!(rules::shroomie_mushroom_for_roll(99), "minecraft:red_mushroom");
    }
}
