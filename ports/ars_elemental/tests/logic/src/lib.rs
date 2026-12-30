#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn mod_id_and_prefix_helpers() {
        assert!(is_valid_id(MOD_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("ARS_ELEMENTAL"));
        assert_eq!(strip_mod_prefix("ars_elemental:fire_focus"), "fire_focus");
        assert_eq!(strip_mod_prefix("fire_focus"), "fire_focus");
    }

    #[test]
    fn school_parsing_and_opposites() {
        assert_eq!(School::parse("fire"), Some(School::Fire));
        assert_eq!(School::parse("aqua"), Some(School::Water));
        assert_eq!(School::parse("necromancy"), Some(School::Anima));
        assert_eq!(School::parse("summon"), Some(School::Conjuration));
        assert_eq!(School::parse("void"), None);
        assert_eq!(School::Fire.opposing(), Some(School::Water));
        assert_eq!(School::Air.opposing(), Some(School::Earth));
        assert_eq!(School::Anima.opposing(), None);
        assert!(School::Earth.is_primary_element());
        assert!(!School::Conjuration.is_primary_element());
    }

    #[test]
    fn focus_lookup_discount_and_amplify() {
        assert_eq!(parse_focus_item("ars_elemental:fire_focus"), Some((School::Fire, FocusTier::Greater)));
        assert_eq!(parse_focus_item("lesser_water_focus"), Some((School::Water, FocusTier::Lesser)));
        assert_eq!(parse_focus_item("necrotic_focus"), Some((School::Anima, FocusTier::Greater)));
        assert_eq!(parse_focus_item("minecraft:stick"), None);

        // Lesser focus: 15% discount, +1.0 matching, -1.0 opposing/other element
        assert_eq!(apply_focus_discount(100, School::Fire, FocusTier::Lesser, School::Fire), 85);
        assert_eq!(apply_focus_discount(100, School::Fire, FocusTier::Lesser, School::Water), 100);
        assert_eq!(focus_amplify_delta(School::Fire, FocusTier::Lesser, School::Fire), 1.0);
        assert_eq!(focus_amplify_delta(School::Fire, FocusTier::Lesser, School::Earth), -1.0);

        // Greater focus: 25% discount, +2.0 matching, no dampen on others
        assert_eq!(apply_focus_discount(100, School::Water, FocusTier::Greater, School::Water), 75);
        assert_eq!(focus_amplify_delta(School::Water, FocusTier::Greater, School::Water), 2.0);
        assert_eq!(focus_amplify_delta(School::Water, FocusTier::Greater, School::Fire), 0.0);
    }

    #[test]
    fn bangle_effects_and_earth_immunities() {
        assert_eq!(parse_bangle_item("ars_elemental:earth_bangle"), Some(School::Earth));
        assert_eq!(parse_bangle_item("summon_bangle"), Some(School::Conjuration));
        assert_eq!(parse_bangle_item("base_bangle"), None);

        assert_eq!(bangle_on_hit(School::Fire, false), BangleOnHit::Ignite { ticks: 100 });
        assert_eq!(bangle_on_hit(School::Water, false), BangleOnHit::Freeze { ticks: 100 });
        assert_eq!(bangle_on_hit(School::Earth, false), BangleOnHit::Snare { ticks: 60 });
        assert_eq!(
            bangle_on_hit(School::Anima, true),
            BangleOnHit::AnimaDrain { wither_ticks: 60, apply_wither: true, heal_amount: 1.0 }
        );
        assert_eq!(
            bangle_on_hit(School::Conjuration, false),
            BangleOnHit::RallySummons { range_xz: 30, range_y: 10, speed_ticks: 80, speed_amp: 1 }
        );

        assert!(earth_bangle_blocks_damage("minecraft:cactus"));
        assert!(earth_bangle_blocks_damage("minecraft:sweet_berry_bush"));
        assert!(earth_bangle_blocks_damage("ars_nouveau:source_berry_bush"));
        assert!(!earth_bangle_blocks_damage("minecraft:fall"));
    }

    #[test]
    fn elemental_armor_parsing_and_mana_scaling() {
        assert_eq!(
            parse_armor_item("ars_elemental:fire_hat"),
            Some((School::Fire, ArmorTier::Light, ArmorSlot::Head))
        );
        assert_eq!(
            parse_armor_item("aqua_tunic"),
            Some((School::Water, ArmorTier::Medium, ArmorSlot::Chest))
        );
        assert_eq!(
            parse_armor_item("earth_leggings_heavy"),
            Some((School::Earth, ArmorTier::Heavy, ArmorSlot::Legs))
        );
        assert_eq!(
            parse_armor_item("air_boots_heavy"),
            Some((School::Air, ArmorTier::Heavy, ArmorSlot::Feet))
        );
        assert_eq!(parse_armor_item("minecraft:diamond_chestplate"), None);

        assert_eq!(compute_mana_stats(0), (100.0, 10.0));
        assert_eq!(compute_mana_stats(2), (300.0, 18.0));
        assert_eq!(compute_mana_stats(4), (500.0, 26.0));
        // Capped at 4 armor pieces
        assert_eq!(compute_mana_stats(6), (500.0, 26.0));

        assert!(has_full_set(&[School::Fire; 4], School::Fire));
        assert!(!has_full_set(&[School::Fire, School::Fire, School::Fire, School::Water], School::Fire));
    }

    #[test]
    fn mana_pool_lifecycle() {
        let mut pool = ManaPool::default();
        pool.refresh_for_armor(2);
        assert_eq!(pool.max, 300.0);
        assert_eq!(pool.regen_per_sec, 18.0);
        pool.add(200.0);
        assert_eq!(pool.current, 300.0);
        let spent = pool.consume(120.0);
        assert_eq!(spent, 120.0);
        assert_eq!(pool.current, 180.0);
        pool.regen_one_second();
        assert_eq!(pool.current, 198.0);
        pool.refresh_for_armor(0);
        assert_eq!(pool.current, 100.0);
    }

    #[test]
    fn incoming_and_post_reduction_damage_math() {
        let earth_block = compute_incoming_damage(&IncomingDamageCtx {
            damage_type: "minecraft:cactus".into(),
            amount: 4.0,
            victim_has_earth_bangle: true,
            ..Default::default()
        });
        assert!(earth_block.canceled);
        assert_eq!(earth_block.new_amount, 0.0);

        let earth_res = compute_incoming_damage(&IncomingDamageCtx {
            damage_type: "minecraft:falling_stalactite".into(),
            amount: 10.0,
            victim_has_earth_focus: true,
            ..Default::default()
        });
        assert!(!earth_res.canceled);
        assert!((earth_res.new_amount - 8.5).abs() < 1e-5);

        let water_freeze = compute_incoming_damage(&IncomingDamageCtx {
            damage_type: "minecraft:freeze".into(),
            amount: 8.0,
            attacker_has_water_focus: true,
            victim_frozen_fraction: 0.8,
            ..Default::default()
        });
        assert!((water_freeze.new_amount - 10.0).abs() < 1e-5);

        let air_fall = compute_incoming_damage(&IncomingDamageCtx {
            damage_type: "minecraft:fall".into(),
            amount: 12.0,
            attacker_has_air_focus: true,
            victim_has_levitation: true,
            ..Default::default()
        });
        assert!((air_fall.new_amount - 15.0).abs() < 1e-5);

        let hellfire_bypass = compute_incoming_damage(&IncomingDamageCtx {
            damage_type: "minecraft:on_fire".into(),
            amount: 5.0,
            victim_has_hellfire: true,
            victim_has_fire_resistance: true,
            ..Default::default()
        });
        assert!(hellfire_bypass.bypass_fire_resistance);

        // Hellfire post-reduction armor bypass restores 50% of armor reduction.
        assert!((apply_hellfire_armor_bypass(4.0, 6.0, true) - 7.0).abs() < 1e-5);
        assert!((apply_hellfire_armor_bypass(4.0, 6.0, false) - 4.0).abs() < 1e-5);

        // Mana shield absorbs up to level cap and available mana.
        let mut pool = ManaPool { current: 100.0, max: 100.0, regen_per_sec: 10.0 };
        let res = apply_mana_shield(6.0, 1, 0.0, &mut pool);
        assert!((res.absorbed_damage - 5.0).abs() < 1e-5);
        assert!((res.remaining_damage - 1.0).abs() < 1e-5);
        assert!((res.mana_spent - 100.0).abs() < 1e-5);
        assert!(res.shield_depleted);
    }

    #[test]
    fn mirror_shield_and_head_cut() {
        assert_eq!(mirror_shield_stats(0, 100.0), None);
        let s1 = mirror_shield_stats(1, 100.0).unwrap();
        assert_eq!(s1.chance, 0.25);
        assert_eq!(s1.mana_cost, 50.0);
        assert_eq!(s1.cooldown_ticks, 20);
        assert!(!s1.ignores_homing_owner);

        let s3 = mirror_shield_stats(3, 120.0).unwrap();
        assert_eq!(s3.chance, 0.75);
        assert_eq!(s3.mana_cost, 20.0);
        assert_eq!(s3.cooldown_ticks, 60);

        assert!(try_mirror_reflect(2, 80.0, 0.49).is_some());
        assert!(try_mirror_reflect(2, 80.0, 0.51).is_none());

        assert!(head_cut_triggers(20, 0, &[15]));
        assert!(!head_cut_triggers(20, 0, &[25]));
        assert!(head_cut_triggers(20, 2, &[90, 80, 10]));
        assert!(!head_cut_triggers(20, 0, &[90, 10])); // only 1 attempt at luck 0
    }

    #[test]
    fn prism_lenses_siren_shrine_and_soulbound() {
        assert_eq!(PrismLens::Acceleration.velocity_multiplier(), 1.5);
        assert_eq!(PrismLens::Deceleration.velocity_multiplier(), 0.5);
        assert_eq!(PrismLens::Piercing.clamp_stacks(8, 5), 10);
        assert_eq!(PrismLens::Chaining.clamp_stacks(12, 10), 15);

        assert!((SirenShrine::treasure_chance(50) - 0.1).abs() < 1e-9);
        assert_eq!(SirenShrine::extra_rolls(100), 2);
        let mut shrine = SirenShrine::new(10);
        assert!(!shrine.channel_step()); // no source
        shrine.source_buffer = 1000;
        for _ in 0..29 {
            assert!(!shrine.channel_step());
        }
        assert!(shrine.channel_step());
        assert_eq!(shrine.source_buffer, 0);
        assert_eq!(shrine.progress, 0);

        let mut ledger = SoulboundLedger::default();
        ledger.save_for_player(1, vec!["ars_elemental:fire_focus".into()]);
        assert_eq!(ledger.pending_count(1), 1);
        assert_eq!(ledger.take_for_player(1), vec!["ars_elemental:fire_focus".to_string()]);
        assert_eq!(ledger.pending_count(1), 0);
    }

    #[test]
    fn commands_and_catalog_counts() {
        assert_eq!(MOB_EFFECTS.len(), 15);
        assert_eq!(RITUALS.len(), 8);
        assert_eq!(SQUIRREL_REFRESH_RATE_TICKS, 600);
        assert_eq!(School::Fire.as_str(), "fire");
        assert!(is_magic_damage("ars_elemental:hellfire"));
        assert!(!is_magic_damage("minecraft:cactus"));
        assert_eq!(PrismLens::Piercing.id(), "piercing_prism_lens");
        assert_eq!(parse_command("status", &[]), CommandAction::Status);
        assert_eq!(parse_command("mana", &["add", "50"]), CommandAction::ManaAdd(50.0));
        assert_eq!(
            parse_command("focus", &["aqua", "lesser"]),
            CommandAction::FocusInfo { school: School::Water, tier: FocusTier::Lesser }
        );
        assert_eq!(
            parse_command("shield", &["3", "120"]),
            CommandAction::ShieldInfo { level: 3, resolve_cost: 120.0 }
        );
        assert_eq!(parse_command("siren", &["40"]), CommandAction::SirenInfo { score: 40 });
        assert_eq!(
            parse_command("lens", &["piercing"]),
            CommandAction::LensInfo { lens: PrismLens::Piercing }
        );
    }

    #[test]
    fn all_armor_foci_bangles_lenses_and_catalogs_valid() {
        let schools = [
            ("fire", School::Fire),
            ("aqua", School::Water),
            ("earth", School::Earth),
            ("air", School::Air),
        ];
        let slots = [
            ("hat", ArmorTier::Light, ArmorSlot::Head),
            ("robes", ArmorTier::Light, ArmorSlot::Chest),
            ("pants", ArmorTier::Light, ArmorSlot::Legs),
            ("shoes", ArmorTier::Light, ArmorSlot::Feet),
            ("hood", ArmorTier::Medium, ArmorSlot::Head),
            ("tunic", ArmorTier::Medium, ArmorSlot::Chest),
            ("leggings", ArmorTier::Medium, ArmorSlot::Legs),
            ("boots", ArmorTier::Medium, ArmorSlot::Feet),
            ("helmet", ArmorTier::Heavy, ArmorSlot::Head),
            ("chestplate", ArmorTier::Heavy, ArmorSlot::Chest),
            ("leggings_heavy", ArmorTier::Heavy, ArmorSlot::Legs),
            ("boots_heavy", ArmorTier::Heavy, ArmorSlot::Feet),
        ];
        let mut parsed_armor = 0;
        for (prefix, school) in schools {
            for (suffix, tier, slot) in slots {
                let id = format!("ars_elemental:{prefix}_{suffix}");
                assert_eq!(parse_armor_item(&id), Some((school, tier, slot)), "failed on {id}");
                parsed_armor += 1;
            }
        }
        assert_eq!(parsed_armor, 48);

        let all_foci = [
            "fire_focus", "water_focus", "air_focus", "earth_focus", "necrotic_focus",
            "lesser_fire_focus", "lesser_water_focus", "lesser_air_focus", "lesser_earth_focus",
        ];
        for f in all_foci {
            assert!(parse_focus_item(f).is_some(), "focus should parse: {f}");
        }

        let all_bangles = [
            "fire_bangle", "water_bangle", "air_bangle", "earth_bangle", "summon_bangle", "anima_bangle",
        ];
        for b in all_bangles {
            assert!(parse_bangle_item(b).is_some(), "bangle should parse: {b}");
        }

        let all_lenses = [
            "homing", "arc", "acceleration", "deceleration", "piercing", "chaining", "rainbow",
        ];
        for l in all_lenses {
            let parsed = PrismLens::parse(l).expect("lens should parse");
            assert!(is_valid_id(parsed.id()));
            assert_eq!(PrismLens::parse(parsed.id()), Some(parsed));
        }

        let mut seen_eff = std::collections::HashSet::new();
        for eff in MOB_EFFECTS {
            assert!(is_valid_id(eff.id));
            assert!(seen_eff.insert(eff.id), "duplicate effect {}", eff.id);
        }
        let mut seen_rit = std::collections::HashSet::new();
        for rit in RITUALS {
            assert!(is_valid_id(rit));
            assert!(seen_rit.insert(*rit), "duplicate ritual {rit}");
        }
    }

    #[test]
    fn edge_cases_mana_shield_mirror_and_commands() {
        let mut pool = ManaPool { current: 50.0, max: 100.0, regen_per_sec: 10.0 };
        pool.add(f64::NAN);
        assert_eq!(pool.current, 50.0);
        assert_eq!(pool.consume(-5.0), 0.0);
        assert_eq!(pool.consume(f64::INFINITY), 0.0);
        assert_eq!(pool.current, 50.0);

        // Zero / NaN incoming damage does not drain shield
        let z = apply_mana_shield(0.0, 2, 0.0, &mut pool);
        assert_eq!(z.absorbed_damage, 0.0);
        assert_eq!(z.mana_spent, 0.0);
        assert!(!z.shield_depleted);

        // Discount clamps at 0.75x min cost multiplier (15 mana/hp instead of 20)
        let d = apply_mana_shield(2.0, 0, 0.99, &mut pool);
        assert!((d.absorbed_damage - 2.0).abs() < 1e-5);
        assert!((d.mana_spent - 30.0).abs() < 1e-5);
        assert!((pool.current - 20.0).abs() < 1e-5);

        // Mirror shield level > max sets ignores_homing_owner
        let over = mirror_shield_stats(4, 90.0).unwrap();
        assert!(over.ignores_homing_owner);
        assert_eq!(over.chance, 0.75);
        assert_eq!(over.cooldown_ticks, 60);

        // Invalid command inputs
        assert!(matches!(parse_command("unknown", &[]), CommandAction::Invalid(_)));
        assert!(matches!(parse_command("mana", &["add", "abc"]), CommandAction::Invalid(_)));
        assert!(matches!(parse_command("mana", &["bogus"]), CommandAction::Invalid(_)));
        assert!(matches!(parse_command("focus", &["void"]), CommandAction::Invalid(_)));
        assert!(matches!(parse_command("focus", &["fire", "ultra"]), CommandAction::Invalid(_)));
        assert!(matches!(parse_command("shield", &["x", "y"]), CommandAction::Invalid(_)));
        assert!(matches!(parse_command("siren", &["nope"]), CommandAction::Invalid(_)));
        assert!(matches!(parse_command("lens", &["prism"]), CommandAction::Invalid(_)));
    }
}
