#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/catalog.rs"]
mod catalog;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::{
        self, can_fruit_grow, find_pollination, find_sawmill_for_item, find_tree, fruit_growth_divisor,
        is_leaves_id, is_valid_id, machine_speed_multiplier, resolve_pollination, roll_mutation,
        strip_drop_for_log, stripped_block_for, stripper_batch_size, tree_by_block, PollenSifterState,
        SawmillState, Stack, StripperState, WoodWorkerState, FRUIT_MAX_AGE,
    };

    #[test]
    fn catalog_counts_and_sort_order() {
        assert_eq!(rules::TREES.len(), 163);
        assert_eq!(rules::POLLINATION_RECIPES.len(), 148);
        assert_eq!(rules::SAWMILL_RECIPES.len(), 173);
        for w in rules::TREES.windows(2) {
            assert!(w[0].id < w[1].id, "TREES must be strictly sorted for binary search: {} >= {}", w[0].id, w[1].id);
        }
        for tree in rules::TREES {
            assert!(is_valid_id(tree.id), "invalid tree id: {}", tree.id);
        }
    }

    #[test]
    fn tree_lookup_and_block_mapping() {
        let beech = find_tree("beech").expect("beech exists");
        assert_eq!(beech.mutation_target, Some("productivetrees:copper_beech"));
        assert!((beech.mutation_chance - 0.05).abs() < 1e-6);
        assert_eq!(beech.fruit.expect("beech fruit").item, "productivetrees:beechnut");
        assert_eq!(find_tree("productivetrees:beech"), Some(beech));
        assert_eq!(tree_by_block("productivetrees:beech_stripped_wood"), Some(beech));
        assert_eq!(tree_by_block("productivetrees:beech_pressure_plate"), Some(beech));
        assert_eq!(tree_by_block("productivetrees:beech_leaves"), Some(beech));
        assert!(tree_by_block("minecraft:oak_log").is_none());
    }

    #[test]
    fn pollination_order_independent_and_list_variants() {
        let fwd = find_pollination("productivetrees:beech_leaves", "minecraft:birch_leaves").expect("alder recipe");
        let rev = find_pollination("minecraft:birch_leaves", "productivetrees:beech_leaves").expect("reverse alder");
        assert_eq!(fwd.result, "productivetrees:alder_sapling");
        assert_eq!(rev.result, fwd.result);

        // Multi-option list recipe: red_delicious_apple = cherry_leaves + [oak_leaves | dark_oak_leaves]
        let oak = find_pollination("minecraft:cherry_leaves", "minecraft:oak_leaves").expect("oak variant");
        let dark = find_pollination("minecraft:dark_oak_leaves", "minecraft:cherry_leaves").expect("dark oak variant");
        assert_eq!(oak.result, "productivetrees:red_delicious_apple_sapling");
        assert_eq!(dark.result, "productivetrees:red_delicious_apple_sapling");

        // Fallback when no recipe matches
        let (res_a, cnt_a, _, matched_a) = resolve_pollination("minecraft:oak_leaves", "minecraft:oak_leaves", true);
        assert!(!matched_a);
        assert_eq!(cnt_a, 1);
        assert_eq!(res_a, "minecraft:oak_leaves");
    }

    #[test]
    fn sawmill_recipes_including_tertiary_dyes() {
        let acacia = find_sawmill_for_item("minecraft:acacia_log").expect("acacia sawmill");
        assert_eq!(acacia.output, "minecraft:acacia_planks");
        assert_eq!(acacia.output_count, 6);
        assert_eq!(acacia.secondary, Some("productivetrees:sawdust"));
        assert_eq!(acacia.secondary_count, 2);
        assert_eq!(acacia.tertiary, None);

        let logwood = find_sawmill_for_item("productivetrees:logwood_log").expect("logwood sawmill");
        assert_eq!(logwood.output, "productivetrees:logwood_planks");
        assert_eq!(logwood.tertiary, Some("productivetrees:haematoxylin"));
        assert_eq!(logwood.tertiary_count, 1);

        let fustic = find_sawmill_for_item("productivetrees:old_fustic_log").expect("old_fustic sawmill");
        assert_eq!(fustic.tertiary, Some("productivetrees:fustic"));

        assert!(find_sawmill_for_item("minecraft:cobblestone").is_none());
    }

    #[test]
    fn sawmill_state_machine_timing_and_upgrades() {
        let mut sm = SawmillState::default();
        let mut input = Some(Stack::new("productivetrees:logwood_log", 2));
        let mut out = None;
        let mut sec = None;
        let mut tert = None;

        // Default speed (1x): tickRate=10, recipeTime=200 => finishes on tick 200.
        for t in 1..200 {
            assert!(sm.tick(&mut input, &mut out, &mut sec, &mut tert, 0, 0, 64).is_none(), "too early at {t}");
        }
        let outcome = sm.tick(&mut input, &mut out, &mut sec, &mut tert, 0, 0, 64).expect("done at 200");
        assert_eq!(outcome.primary, Stack::new("productivetrees:logwood_planks", 6));
        assert_eq!(out, Some(Stack::new("productivetrees:logwood_planks", 6)));
        assert_eq!(sec, Some(Stack::new("productivetrees:sawdust", 2)));
        assert_eq!(tert, Some(Stack::new("productivetrees:haematoxylin", 1)));
        assert_eq!(input, Some(Stack::new("productivetrees:logwood_log", 1)));

        // Speed upgrade (1x speed + 1x speed2 = 4x): 40 progress per 10 ticks => 50 ticks!
        assert_eq!(machine_speed_multiplier(1, 1), 4);
        let mut done = false;
        for _ in 0..50 {
            if sm.tick(&mut input, &mut out, &mut sec, &mut tert, 1, 1, 64).is_some() {
                done = true;
            }
        }
        assert!(done);
        assert_eq!(input, None);
        assert_eq!(out, Some(Stack::new("productivetrees:logwood_planks", 12)));
    }

    #[test]
    fn pollen_sifter_chance_and_timing() {
        assert!(is_leaves_id("minecraft:oak_leaves"));
        assert!(!is_leaves_id("minecraft:oak_log"));

        let mut ps = PollenSifterState::default();
        let mut input = Some(Stack::new("minecraft:oak_leaves", 2));
        let mut out = None;

        // 600 ticks to finish, roll=9 succeeds (< 10%)
        for _ in 1..600 {
            assert!(ps.tick(&mut input, &mut out, 0, 0, 64, 0).is_none());
        }
        assert_eq!(ps.tick(&mut input, &mut out, 0, 0, 64, 9).as_deref(), Some("minecraft:oak_leaves"));
        assert_eq!(out, Some(Stack::new("productivetrees:pollen", 1)));
        assert_eq!(input, Some(Stack::new("minecraft:oak_leaves", 1)));

        // roll=10 fails (>= 10%), still consumes leaf
        for _ in 1..600 {
            assert!(ps.tick(&mut input, &mut out, 0, 0, 64, 10).is_none());
        }
        assert!(ps.tick(&mut input, &mut out, 0, 0, 64, 10).is_none());
        assert_eq!(input, None);
        assert_eq!(out, Some(Stack::new("productivetrees:pollen", 1)));
    }

    #[test]
    fn stripper_batch_and_bark_drops() {
        assert_eq!(stripper_batch_size(0, 0), 1);
        assert_eq!(stripper_batch_size(1, 0), 4);
        assert_eq!(stripper_batch_size(0, 1), 8);
        assert_eq!(stripper_batch_size(1, 1), 12);

        assert_eq!(strip_drop_for_log("productivetrees:cinnamon_log"), Some("productivetrees:cinnamon"));
        assert_eq!(strip_drop_for_log("productivetrees:cork_oak_log"), Some("productivetrees:cork"));
        assert_eq!(strip_drop_for_log("productivetrees:slimy_delight_log"), Some("minecraft:slime_ball"));
        assert_eq!(strip_drop_for_log("productivetrees:alder_log"), None);
        assert_eq!(stripped_block_for("productivetrees:cinnamon_log").as_deref(), Some("productivetrees:cinnamon_stripped_log"));

        let mut st = StripperState::default();
        let mut input = Some(Stack::new("productivetrees:cinnamon_log", 10));
        let mut out = None;
        let mut bark = None;

        // Without axe, nothing happens.
        for _ in 0..10 {
            assert!(st.tick(&mut input, &mut out, &mut bark, false, 1, 0, 64).is_none());
        }
        // With axe and 1 speed upgrade => strips 4 logs and drops 4 cinnamon bark on tick 20.
        for _ in 0..9 {
            assert!(st.tick(&mut input, &mut out, &mut bark, true, 1, 0, 64).is_none());
        }
        let outcome = st.tick(&mut input, &mut out, &mut bark, true, 1, 0, 64).expect("stripped batch");
        assert_eq!(outcome.count, 4);
        assert_eq!(outcome.stripped_item, "productivetrees:cinnamon_stripped_log");
        assert_eq!(outcome.bark_drop, Some(Stack::new("productivetrees:cinnamon", 4)));
        assert_eq!(input, Some(Stack::new("productivetrees:cinnamon_log", 6)));
        assert_eq!(out, Some(Stack::new("productivetrees:cinnamon_stripped_log", 4)));
        assert_eq!(bark, Some(Stack::new("productivetrees:cinnamon", 4)));
    }

    #[test]
    fn fruit_growth_mutation_and_wood_worker() {
        // growthSpeed=0.5 => int(25.0 / 0.5) + 1 = 51
        assert_eq!(fruit_growth_divisor(0.5), 51);
        assert_eq!(fruit_growth_divisor(0.25), 101);
        assert!(can_fruit_grow(0, 9));
        assert!(can_fruit_grow(FRUIT_MAX_AGE - 1, 15));
        assert!(!can_fruit_grow(FRUIT_MAX_AGE, 15));
        assert!(!can_fruit_grow(0, 8));

        let beech = find_tree("beech").expect("beech");
        assert_eq!(roll_mutation(beech, 0.05), Some("productivetrees:copper_beech"));
        assert_eq!(roll_mutation(beech, 0.051), None);

        let mut ww = WoodWorkerState::default();
        for _ in 0..9 {
            assert!(!ww.tick());
        }
        assert!(ww.tick());
    }
}
