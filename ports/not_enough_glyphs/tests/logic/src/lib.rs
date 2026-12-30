#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn mod_id_and_id_helpers() {
        assert!(is_valid_id(MOD_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("BadId!"));
        assert_eq!(bare_id("not_enough_glyphs:glyph_plow"), "glyph_plow");
        assert_eq!(bare_id("glyph_plow"), "glyph_plow");
        assert_eq!(full_id("glyph_plow"), "not_enough_glyphs:glyph_plow");
    }

    #[test]
    fn catalog_matches_upstream_counts() {
        assert_eq!(GLYPHS.len(), 45);
        assert_eq!(count_glyphs_by_kind(GlyphKind::Effect), 8);
        assert_eq!(count_glyphs_by_kind(GlyphKind::Form), 6);
        assert_eq!(count_glyphs_by_kind(GlyphKind::Propagator), 8);
        assert_eq!(count_glyphs_by_kind(GlyphKind::Filter), 16);
        assert_eq!(count_glyphs_by_kind(GlyphKind::Contingency), 7);
        assert_eq!(THREADS.len(), 13);

        // Spot check exact upstream mana costs & tiers.
        let chaining = find_glyph("not_enough_glyphs:glyph_chaining").unwrap();
        assert_eq!(chaining.mana_cost, 300);
        assert_eq!(chaining.tier, SpellTier::Two);

        let homing_prop = find_glyph("glyph_propagator_homing").unwrap();
        assert_eq!(homing_prop.mana_cost, 400);
        assert_eq!(homing_prop.tier, SpellTier::Three);

        let ray = find_glyph("glyph_ray").unwrap();
        assert_eq!(ray.mana_cost, 15);
        assert_eq!(ray.tier, SpellTier::One);

        let momentum = find_glyph("glyph_momentum").unwrap();
        assert!(!momentum.enabled_by_default);

        let overhead = find_glyph("glyph_overhead").unwrap();
        assert_eq!(overhead.mana_cost, 5);
    }

    #[test]
    fn random_filter_probability_matches_upstream_formula() {
        assert!((random_filter_chance(0) - 0.5).abs() < 1e-12);
        assert!((random_filter_chance(1) - 0.75).abs() < 1e-12);
        assert!((random_filter_chance(2) - 0.875).abs() < 1e-12);
        assert!((random_filter_chance(3) - 0.9375).abs() < 1e-12);
        assert!((random_filter_chance(-1) - 0.25).abs() < 1e-12);
        assert!((random_filter_chance(-2) - 0.125).abs() < 1e-12);
    }

    #[test]
    fn all_filters_evaluate_accurately() {
        let mut rng = Rng::new(42);
        let monster = TargetSnapshot {
            is_entity: true,
            is_living: true,
            is_monster: true,
            light_level: 3,
            ..Default::default()
        };
        assert_eq!(evaluate_filter("glyph_filter_monster", monster, 0, &mut rng), Some(true));
        assert_eq!(evaluate_filter("glyph_filter_living_not_monster", monster, 0, &mut rng), Some(false));
        assert_eq!(evaluate_filter("glyph_filter_living_not_player", monster, 0, &mut rng), Some(true));
        assert_eq!(evaluate_filter("glyph_filter_dark", monster, 0, &mut rng), Some(true));
        assert_eq!(evaluate_filter("glyph_filter_light", monster, 0, &mut rng), Some(false));
        assert_eq!(evaluate_filter("glyph_filter_block", monster, 0, &mut rng), Some(false));
        assert_eq!(evaluate_filter("glyph_filter_entity", monster, 0, &mut rng), Some(true));
        assert_eq!(evaluate_filter("glyph_filter_living", monster, 0, &mut rng), Some(true));

        let baby_animal = TargetSnapshot {
            is_entity: true,
            is_living: true,
            is_animal: true,
            is_baby: true,
            light_level: 12,
            ..Default::default()
        };
        assert_eq!(evaluate_filter("glyph_filter_animal", baby_animal, 0, &mut rng), Some(true));
        assert_eq!(evaluate_filter("glyph_filter_is_baby", baby_animal, 0, &mut rng), Some(true));
        assert_eq!(evaluate_filter("glyph_filter_is_mature", baby_animal, 0, &mut rng), Some(false));
        assert_eq!(evaluate_filter("glyph_filter_light", baby_animal, 0, &mut rng), Some(true));

        let self_player = TargetSnapshot {
            is_entity: true,
            is_living: true,
            is_player: true,
            is_self: true,
            ..Default::default()
        };
        assert_eq!(evaluate_filter("glyph_filter_self", self_player, 0, &mut rng), Some(true));
        assert_eq!(evaluate_filter("glyph_filter_not_self", self_player, 0, &mut rng), Some(false));
        assert_eq!(evaluate_filter("glyph_filter_player", self_player, 0, &mut rng), Some(true));

        let item = TargetSnapshot { is_entity: true, is_item: true, ..Default::default() };
        assert_eq!(evaluate_filter("glyph_filter_item", item, 0, &mut rng), Some(true));
        assert_eq!(evaluate_filter("glyph_filter_living", item, 0, &mut rng), Some(false));

        let block = TargetSnapshot { is_block: true, light_level: 9, ..Default::default() };
        assert_eq!(evaluate_filter("glyph_filter_block", block, 0, &mut rng), Some(true));
        assert_eq!(evaluate_filter("glyph_filter_unknown", block, 0, &mut rng), None);

        // Upstream FilterLight/FilterDark adjust the threshold by amp (8.0 + amp).
        assert_eq!(evaluate_filter("glyph_filter_light", block, 0, &mut rng), Some(true));
        assert_eq!(evaluate_filter("glyph_filter_dark", block, 0, &mut rng), Some(false));
        assert_eq!(evaluate_filter("glyph_filter_light", block, 2, &mut rng), Some(false)); // 9 < 10
        assert_eq!(evaluate_filter("glyph_filter_dark", block, 2, &mut rng), Some(true));   // 9 < 10
        let dim = TargetSnapshot { is_block: true, light_level: 6, ..Default::default() };
        assert_eq!(evaluate_filter("glyph_filter_light", dim, -2, &mut rng), Some(true));   // 6 >= 6
        assert_eq!(evaluate_filter("glyph_filter_dark", dim, -2, &mut rng), Some(false));   // 6 < 6

        // Statistical sanity on FilterRandom over 1000 draws.
        let mut hits = 0;
        let mut r = Rng::new(12345);
        for _ in 0..1000 {
            if evaluate_filter("glyph_filter_random", block, 0, &mut r) == Some(true) {
                hits += 1;
            }
        }
        assert!((440..=560).contains(&hits), "expected ~500 hits, got {hits}");
    }

    #[test]
    fn ray_and_chaining_formulas() {
        assert_eq!(ray_range(0), 16.0);
        assert_eq!(ray_range(2), 48.0);

        assert_eq!(chaining_block_limits(0, 0), (16, 1.75));
        assert_eq!(chaining_block_limits(2, 1), (48, 2.75));
        assert_eq!(chaining_entity_limits(0, 0), (8, 8.0));
        assert_eq!(chaining_entity_limits(1, 2), (24, 16.0));

        // BFS respects diagonal Euclidean distance <= 1.75 (sqrt(3) = 1.732 <= 1.75)
        let candidates = vec![[0, 0, 0], [1, 1, 1], [2, 2, 2], [10, 0, 0]];
        let chain = plan_block_chain([0, 0, 0], &candidates, 0, 0);
        assert_eq!(chain, vec![[0, 0, 0], [1, 1, 1], [2, 2, 2]]);
    }

    #[test]
    fn resize_stuffed_and_flatten_math() {
        assert_eq!(compute_resize(0, 0, 0), ResizeOutcome::Clear);
        assert_eq!(
            compute_resize(1, 0, 0),
            ResizeOutcome::Grow {
                amplifier: 0,
                duration_ticks: 1200,
                scale_delta: 0.5
            }
        );
        assert_eq!(
            compute_resize(-2, 1, 0),
            ResizeOutcome::Shrink {
                amplifier: 1,
                duration_ticks: 3600,
                scale_delta: -0.4
            }
        );
        // Stuffed crush damage: 10 * (1 + 0.25 * (amp + 1))
        assert!((stuffed_crush_damage(10.0, 0) - 12.5).abs() < 1e-5);
        assert!((stuffed_crush_damage(10.0, 3) - 20.0).abs() < 1e-5);
        assert!((stuffed_explosion_chance(0) - 0.1).abs() < 1e-9);
        assert!((stuffed_explosion_chance(15) - 1.0).abs() < 1e-9);

        // Exact upstream EffectFlatten formula:
        // hardness=0 -> h=0 -> raw=0 -> clamped to 0.5
        assert!((flatten_damage(0.0, 0.0) - 0.5).abs() < 1e-5);
        // hardness=1.5 (stone) -> h=sqrt(1.5)*4=4.899 -> 0.165*4.899*1*3.5=2.829
        let stone = flatten_damage(1.5, 0.0);
        assert!((stone - (0.165 * (1.5_f32.sqrt() * 4.0) * 3.5)).abs() < 1e-4, "stone={stone}");
        // hardness=50 (obsidian) and -1 (unbreakable) map identically:
        // h=sqrt(50)*4=28.284 -> softcap: 10+(18.284/4)=14.571 -> 0.165*14.571*3.5=8.4148
        let obsidian = flatten_damage(50.0, 0.0);
        let unbreakable = flatten_damage(-1.0, 0.0);
        assert!((obsidian - unbreakable).abs() < 1e-5);
        assert!((obsidian - 8.4148).abs() < 1e-3, "obsidian={obsidian}");
        // Amplified obsidian scales by (amp + 1) and clamps at 500.0
        assert!((flatten_damage(50.0, 1.0) - obsidian * 2.0).abs() < 1e-3);
        assert_eq!(flatten_damage(50.0, 100.0), 500.0);
    }

    #[test]
    fn contingency_thresholds_and_spell_binder_combat_rolls() {
        assert_eq!(fall_contingency_threshold(0), 5.0);
        assert_eq!(fall_contingency_threshold(2), 7.0);
        assert_eq!(fall_contingency_threshold(-3), 2.0);
        assert_eq!(fall_contingency_threshold(-10), 0.0);

        assert!((heroics_health_threshold(0) - 0.2).abs() < 1e-6);
        assert!((heroics_health_threshold(3) - 0.5).abs() < 1e-6);
        assert!((heroics_health_threshold(10) - 1.0).abs() < 1e-6);

        let mut tracker = ContingencyTracker::default();
        tracker.arm(
            ActiveContingency::new(ContingencyTrigger::Fall, 10, "fall_7")
                .with_threshold(fall_contingency_threshold(2)),
        );
        assert!(tracker.trigger_fall(5.0).is_none());
        assert_eq!(tracker.trigger_fall(7.0).unwrap().label, "fall_7");

        // All 45 glyph IDs and 13 thread IDs are unique and valid Horizon identifiers.
        let mut seen = std::collections::BTreeSet::new();
        for g in GLYPHS {
            assert!(is_valid_id(g.id), "invalid glyph id {}", g.id);
            assert!(seen.insert(g.id), "duplicate glyph id {}", g.id);
        }
        for t in THREADS {
            assert!(is_valid_id(t.id), "invalid thread id {}", t.id);
            assert!(seen.insert(t.id), "duplicate thread id {}", t.id);
        }

        // Spell damage bonus + crit/wild-magic rolls work deterministically.
        let mut binder = SpellBinderState::default();
        assert_eq!(binder.toggle_thread("thread_slow_power"), Some(true));
        assert_eq!(binder.toggle_thread("thread_scritchance"), Some(true));
        assert_eq!(binder.toggle_thread("thread_scritdamage"), Some(true));
        assert_eq!(binder.toggle_thread("thread_wild_magic"), Some(true));
        let mut rng = Rng::new(77);
        let mut crits = 0;
        let mut wilds = 0;
        for _ in 0..1000 {
            let (dmg, crit) = binder.apply_spell_damage(10.0, &mut rng);
            if crit {
                crits += 1;
                assert!((dmg - 11.0 * 1.75).abs() < 1e-6);
            } else {
                assert!((dmg - 11.0).abs() < 1e-6);
            }
            if binder.roll_wild_magic(&mut rng) {
                wilds += 1;
            }
        }
        assert!((60..=145).contains(&crits), "expected ~100 crits, got {crits}");
        assert!((290..=410).contains(&wilds), "expected ~350 wild procs, got {wilds}");
    }

    #[test]
    fn contingency_lifecycle_and_expire_bounds() {
        assert_eq!(expire_contingency_seconds(0), 60);
        assert_eq!(expire_contingency_seconds(2), 120);
        assert_eq!(expire_contingency_seconds(10), 200);

        let mut tracker = ContingencyTracker::default();
        tracker.arm(ActiveContingency::new(ContingencyTrigger::Fall, 10, "slow_fall"));
        tracker.arm(ActiveContingency::new(ContingencyTrigger::Expire, 1, "boom"));

        // Fall fires immediately on demand.
        let fired = tracker.trigger(ContingencyTrigger::Fall).unwrap();
        assert_eq!(fired.label, "slow_fall");
        assert!(tracker.trigger(ContingencyTrigger::Fall).is_none());

        // Expire fires after exactly 20 ticks (1 second).
        for _ in 0..19 {
            assert!(tracker.tick_all().is_empty());
        }
        let expired = tracker.tick_all();
        assert_eq!(expired.len(), 1);
        assert_eq!(expired[0].trigger, ContingencyTrigger::Expire);
        assert!(tracker.armed.is_empty());
    }

    #[test]
    fn spell_binder_slots_dyes_and_thread_modifiers() {
        let mut binder = SpellBinderState::default();
        assert_eq!(binder.active_slot, 0);
        assert!(binder.set_active_slot(9));
        assert!(!binder.set_active_slot(10));
        assert_eq!(binder.cycle_slot(), 0);
        assert!(binder.set_dye("cyan"));
        assert!(!binder.set_dye("rainbow"));
        assert_eq!(binder.dye, "cyan");

        // Equip Pacific + Sharp Paper + Heavy Cover + Precision + Devastation + Wild Magic + Fire Focus
        assert_eq!(binder.toggle_thread("thread_cheap_damage"), Some(true));
        assert_eq!(binder.toggle_thread("not_enough_glyphs:thread_sharp_paper"), Some(true));
        assert_eq!(binder.toggle_thread("thread_knockback"), Some(true));
        assert_eq!(binder.toggle_thread("thread_scritchance"), Some(true));
        assert_eq!(binder.toggle_thread("thread_scritdamage"), Some(true));
        assert_eq!(binder.toggle_thread("thread_wild_magic"), Some(true));
        assert_eq!(binder.toggle_thread("thread_fire_focus"), Some(true));

        let m = binder.modifiers();
        assert_eq!(m.mana_discount, 50);
        assert!((m.spell_damage_bonus - (-3.0)).abs() < 1e-9);
        assert!((m.melee_damage - 5.0).abs() < 1e-9);
        assert!((m.melee_knockback - 1.5).abs() < 1e-9);
        assert!((m.melee_attack_speed - (-0.5)).abs() < 1e-9);
        assert!((m.spell_crit_chance - 0.1).abs() < 1e-9);
        assert!((m.spell_crit_damage - 0.25).abs() < 1e-9);
        assert!((m.wild_magic_chance - 0.35).abs() < 1e-6);
        assert_eq!(m.focus_schools, vec![SpellSchool::ElementalFire]);

        assert_eq!(binder.effective_mana_cost(100), 50);
        assert_eq!(binder.effective_mana_cost(30), 0);

        // Toggle off.
        assert_eq!(binder.toggle_thread("thread_cheap_damage"), Some(false));
        assert_eq!(binder.effective_mana_cost(100), 100);
    }

    #[test]
    fn damage_source_classifiers() {
        assert!(is_fire_damage_source("minecraft:on_fire"));
        assert!(is_fire_damage_source("lava"));
        assert!(!is_fire_damage_source("minecraft:fall"));
        assert!(is_crush_damage_source("minecraft:anvil"));
        assert!(is_crush_damage_source("falling_block"));
        assert!(!is_crush_damage_source("minecraft:arrow"));
    }
}
