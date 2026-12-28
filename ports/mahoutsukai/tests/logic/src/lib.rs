#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn mod_id_and_catalog_ids_are_valid() {
        assert!(is_valid_id(MOD_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("Bad/ID"));
        assert_eq!(SPELLS.len(), 44);
        assert_eq!(SPECIALIZED_MAHOUJIN_BLOCKS.len(), 53);
        for s in SPELLS {
            assert!(is_valid_id(s.id), "invalid spell id {}", s.id);
            assert!(is_valid_id(s.scroll_item), "invalid scroll id {}", s.scroll_item);
            assert_eq!(spell_by_scroll(s.scroll_item).unwrap().id, s.id);
            assert_eq!(spell_by_id(s.id).unwrap().scroll_item, s.scroll_item);
        }
        for b in SPECIALIZED_MAHOUJIN_BLOCKS {
            assert!(is_valid_id(b), "invalid block id {b}");
            assert!(
                spell_id_from_mahoujin_block(b).is_some(),
                "missing spell mapping for {b}"
            );
        }
    }

    #[test]
    fn mana_clamping_and_max_mana_caps() {
        let mut p = PlayerMahou::default();
        assert_eq!(p.mana, INITIAL_MAX_MANA);
        assert_eq!(p.max_mana, INITIAL_MAX_MANA);

        p.add_mana(500);
        assert_eq!(p.mana, 100);
        p.add_mana(-500);
        assert_eq!(p.mana, 0);

        p.add_max_mana(MAX_MANA_CAP * 2);
        assert_eq!(p.max_mana, MAX_MANA_CAP);
        p.set_max_mana(-50);
        assert_eq!(p.max_mana, 0);
        assert_eq!(p.mana, 0);

        p.set_max_mana(500);
        p.add_mana(500);
        p.set_max_mana(200);
        assert_eq!(p.mana, 200);
    }

    #[test]
    fn mana_regen_hunger_geas_and_william() {
        let mut p = PlayerMahou::default();
        p.set_max_mana(1000);
        p.add_mana(-1000);
        assert_eq!(p.regen_amount(0.0, false), 0);
        assert_eq!(p.regen_amount(1.0, false), 1);

        p.geas_count = 3;
        assert_eq!(p.regen_amount(1.0, false), 1 + 9);
        assert_eq!(p.regen_amount(1.0, true), 1 + 9 + 10);

        let gained = p.regen_tick(1.0, true);
        assert_eq!(gained, 20);
        assert_eq!(p.mana, 20);
    }

    #[test]
    fn sleep_recovery_restores_half_max_mana() {
        let mut p = PlayerMahou::default();
        p.set_max_mana(400);
        p.add_mana(-400);
        assert_eq!(p.on_sleep_recovery(), 200);
        assert_eq!(p.mana, 200);
        assert_eq!(p.on_sleep_recovery(), 200);
        assert_eq!(p.mana, 400);
        assert_eq!(p.on_sleep_recovery(), 0);
    }

    #[test]
    fn spend_advances_max_mana_counter_and_creative_bypasses() {
        let mut p = PlayerMahou::default();
        p.set_max_mana(500);
        p.add_mana(500);

        let fail = p.spend(600, false);
        assert!(!fail.succeeded);
        assert_eq!(fail.deficit, 100);
        assert_eq!(p.mana, 500);

        let ok = p.spend(250, false);
        assert!(ok.succeeded);
        assert_eq!(ok.from_player, 250);
        assert_eq!(ok.max_mana_gained, 2);
        assert_eq!(p.max_mana, 502);
        assert_eq!(p.mana_up_counter, 50);

        let cr = p.spend(999_999, true);
        assert!(cr.succeeded);
        assert_eq!(cr.from_player, 0);
        assert_eq!(p.mana, 250);
    }

    #[test]
    fn mana_circuit_storage_range_and_priority_drain() {
        let mut c1 = ManaCircuit::new(false);
        let mut c2 = ManaCircuit::new(true);
        assert_eq!(c1.capacity, MANA_CIRCUIT_CAPACITY);
        assert_eq!(c2.capacity, MANA_CIRCUIT_MAGITECH_CAPACITY);
        assert_eq!(c1.store(200), 200);
        assert_eq!(c2.store(150_000), 100_000);
        assert!((c2.fill_ratio() - 1.0).abs() < 1e-9);
        assert!(c1.in_range([0, 64, 0], [10, 74, -10]));
        assert!(!c1.in_range([0, 64, 0], [11, 64, 0]));

        let mut p = PlayerMahou::default();
        let mut circuits = [c1, c2];
        let res = p.spend_with_circuits(350, false, &mut circuits);
        assert!(res.succeeded);
        assert_eq!(res.from_circuits, 350);
        assert_eq!(res.from_player, 0);
        assert_eq!(circuits[0].stored, 0);
        assert_eq!(circuits[1].stored, 99_850);
    }

    #[test]
    fn catalyst_recipes_are_order_independent() {
        use Catalyst::*;
        assert_eq!(resolve_circle_recipe([Iron, Gold, Iron]), Some("boundary_alarm"));
        assert_eq!(resolve_circle_recipe([Gold, Iron, Iron]), Some("boundary_alarm"));
        assert_eq!(resolve_circle_recipe([Eye, Diamond, Ender]), Some("gandr"));
        assert_eq!(resolve_circle_recipe([Diamond, Emerald, Eye]), Some("fallen_down"));
        assert_eq!(resolve_circle_recipe([Quartz, Quartz, Eye]), Some("treasury_projection"));
        assert_eq!(resolve_circle_recipe([Iron, Iron, Iron]), None);

        for cat in [Iron, Gold, Diamond, Emerald, Quartz, Ender, Eye] {
            assert_eq!(Catalyst::from_item_id(cat.item_id()), Some(cat));
        }
        assert_eq!(Catalyst::from_item_id("minecraft:stick"), None);

        // Verify all 3-catalyst combinations produce unique spells when matched
        let cats = [Iron, Gold, Diamond, Emerald, Quartz, Ender, Eye];
        let mut seen = std::collections::BTreeMap::new();
        for a in cats {
            for b in cats {
                for c in cats {
                    if let Some(spell) = resolve_circle_recipe([a, b, c]) {
                        let k = sort_catalysts([a, b, c]);
                        if let Some(prev) = seen.insert(k, spell) {
                            assert_eq!(prev, spell);
                        }
                    }
                }
            }
        }
        assert_eq!(seen.len(), 51, "expected 51 distinct 3-catalyst circle recipes");
    }

    #[test]
    fn weapon_scaling_clarent_morgan_strengthening_and_kodoku() {
        let mut p = PlayerMahou::default();
        assert!((p.record_morgan_kill(false) - MORGAN_ADULT_INCREASE).abs() < 1e-9);
        assert!((p.record_morgan_kill(true) - MORGAN_CHILD_INCREASE).abs() < 1e-9);
        assert_eq!(p.souls, 2);

        p.morgan_damage = p.morgan_cap - 0.1;
        assert!((p.record_morgan_kill(true) - 0.1).abs() < 1e-9);
        assert_eq!(p.morgan_damage, p.morgan_cap);

        assert_eq!(p.clarent_absorb_hit(20.0), 10.0);
        p.clarent_decay_block();
        assert!((p.clarent_stored - 9.98).abs() < 1e-9);
        assert!((p.clarent_release_bonus() - 9.98).abs() < 1e-9);
        assert_eq!(p.clarent_stored, 0.0);
        assert_eq!(clarent_mana_cost(100.0), 2);

        assert_eq!(p.record_kodoku_kill(20.0), 2);
        p.set_kodoku(35);
        assert_eq!(p.kodoku_loot_bonus(), 3);
        assert_eq!(kodoku_tool_break_bonus(35), 3);

        p.set_max_mana(1000);
        p.add_mana(1000);
        assert!(p.strengthen_once(false));
        assert_eq!(p.strengthening_level, 1);
        p.strengthening_level = STRENGTHENING_CAP;
        assert!(!p.strengthen_once(true));
        assert_eq!(morgan_upgrade_cap(POWER_CONSOLIDATION_ATTACK_CAP as f64), POWER_CONSOLIDATION_ATTACK_CAP as f64);
    }

    #[test]
    fn damage_exchange_and_spell_scaling_formulas() {
        let mut p = PlayerMahou::default();
        p.set_max_mana(10_000);
        p.add_mana(-10_000);
        assert_eq!(p.exchange_damage_to_mana(5.0), 0); // inactive
        p.damage_exchange_active = true;
        assert_eq!(p.exchange_damage_to_mana(5.0), 100);
        assert_eq!(p.mana, 100);

        assert_eq!(p.gandr_mana_cost(), 500);
        assert!((p.mystic_staff_aoe_damage() - 40.0).abs() < 1e-6);
        assert!((p.mystic_staff_big_damage() - 120.0).abs() < 1e-6);
        assert!(p.mystic_staff_beam_damage(20) > p.mystic_staff_beam_damage(0));
    }

    #[test]
    fn boundaries_drain_life_push_vectors_and_enclosure_ring() {
        let (dmg0, heal0, mana0) = drain_life_pulse(0);
        assert!((dmg0 - 2.0).abs() < 1e-9);
        assert!((heal0 - 1.0).abs() < 1e-9);
        assert_eq!(mana0, 1);
        let (dmg2, _, _) = drain_life_pulse(2);
        assert!((dmg2 - 2.0 * 1.8 * 1.8).abs() < 1e-9);

        let push = boundary_push_vector([0.0, 64.0, 0.0], [3.0, 64.0, 4.0], 1.0);
        assert!((push[0] - 0.6).abs() < 1e-9);
        assert!((push[2] - 0.8).abs() < 1e-9);

        let ring = enclosure_ring_positions([0, 64, 0], 5, 2);
        // Perimeter of 11x11 square is 4 * 10 = 40 blocks per layer * 2 layers = 80
        assert_eq!(ring.len(), 80);

        let mut world = MahouWorldState::new();
        assert!(world.activate_boundary("minecraft:overworld", [0, 64, 0], 1, "mahoutsukai:mahoujin_drain_life_barrier"));
        assert!(!world.activate_boundary("minecraft:overworld", [1, 64, 1], 1, "mahoutsukai:mahoujin"));
        let mut fired_count = 0;
        for _ in 0..DRAIN_LIFE_BARRIER_CYCLE {
            fired_count += world.tick_boundaries().len();
        }
        assert_eq!(fired_count, 1);
        assert_eq!(world.cancel_player_boundaries(2), 0);
        assert_eq!(world.cancel_player_boundaries(1), 1);
    }

    #[test]
    fn world_state_catalyst_cycle_and_removal() {
        let mut w = MahouWorldState::new();
        assert_eq!(
            w.add_circle_catalyst("minecraft:overworld", [2, 64, 2], Catalyst::Quartz),
            CircleCatalystOutcome::Added { count: 1 }
        );
        assert_eq!(
            w.add_circle_catalyst("minecraft:overworld", [2, 64, 2], Catalyst::Quartz),
            CircleCatalystOutcome::Added { count: 2 }
        );
        assert_eq!(
            w.add_circle_catalyst("minecraft:overworld", [2, 64, 2], Catalyst::Gold),
            CircleCatalystOutcome::Transmuted {
                spell_id: "strengthening",
                block_id: "mahoutsukai:mahoujin_strengthening".into(),
            }
        );

        // No-match clears pending catalysts
        w.add_circle_catalyst("minecraft:overworld", [3, 64, 3], Catalyst::Iron);
        w.add_circle_catalyst("minecraft:overworld", [3, 64, 3], Catalyst::Iron);
        assert_eq!(
            w.add_circle_catalyst("minecraft:overworld", [3, 64, 3], Catalyst::Iron),
            CircleCatalystOutcome::NoMatch
        );
        assert!(!w.pending_circles.contains_key(&("minecraft:overworld".into(), [3, 64, 3])));
    }
}
