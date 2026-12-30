#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::{
        self, CAPACITORS, CONDUITS, CompatModule, ConduitKind, GRINDING_BALLS, RECIPES, Rarity,
        RecipeKind, SOURCE_JAR_BLOCK, SOURCE_JAR_CAPACITY, SOURCE_JAR_LEGACY_ID,
        SOURCE_JAR_MAX_FILL, SourceJarState, Tier,
    };

    #[test]
    fn mod_id_validation() {
        assert!(rules::is_valid_id(rules::MOD_ID));
        assert!(rules::is_valid_id(SOURCE_JAR_BLOCK));
        assert!(!rules::is_valid_id(""));
        assert!(!rules::is_valid_id("UpperCase"));
        assert!(!rules::is_valid_id("has space"));
    }

    #[test]
    fn compat_module_activation_matches_upstream() {
        let eio = CompatModule::AllthemodiumEnderio;
        assert_eq!(eio.name(), "ALLTHEMODIUM_ENDERIO");
        assert_eq!(eio.original_namespace(), "allthemodium");
        assert!(eio.is_active(&["allthemodium", "enderio"]));
        assert!(!eio.is_active(&["allthemodium"]));
        assert!(!eio.is_active(&["enderio"]));

        let ars = CompatModule::AllthemodiumArsNouveau;
        assert_eq!(ars.name(), "ALLTHEMODIUM_ARS_NOUVEAU");
        assert!(ars.is_active(&["allthemodium", "ars_nouveau"]));
        assert!(!ars.is_active(&["ars_nouveau"]));
    }

    #[test]
    fn source_jar_constants_match_bytecode() {
        assert_eq!(SOURCE_JAR_CAPACITY, 100_000);
        assert_eq!(rules::SOURCE_JAR_MAX_TRANSFER, 100_000);
        assert_eq!(rules::SOURCE_JAR_FILL_STEP, 10_000);
        assert_eq!(SOURCE_JAR_MAX_FILL, 11);
        assert_eq!(rules::SOURCE_JAR_HARDNESS, 1.5);
        assert_eq!(rules::SOURCE_JAR_EXPLOSION_RESISTANCE, 6.0);
    }

    #[test]
    fn source_jar_fill_level_matches_exact_java_formula() {
        let cases = [
            (0, 0),
            (1, 1),
            (9_999, 1),
            (10_000, 2),
            (19_999, 2),
            (20_000, 3),
            (25_000, 3),
            (50_000, 6),
            (75_000, 8),
            (99_999, 10),
            (100_000, 11),
        ];
        for (amount, expected) in cases {
            let jar = SourceJarState::from_amount(amount);
            assert_eq!(jar.fill_level(), expected, "amount={amount}");
            assert_eq!(jar.fill_property_str(), expected.to_string());
        }
    }

    #[test]
    fn source_jar_fullness_and_item_property_and_comparator() {
        assert_eq!(SourceJarState::from_amount(0).fullness_percent(), 0);
        assert_eq!(SourceJarState::from_amount(999).fullness_percent(), 0);
        assert_eq!(SourceJarState::from_amount(1_000).fullness_percent(), 1);
        assert_eq!(SourceJarState::from_amount(25_000).fullness_percent(), 25);
        assert_eq!(SourceJarState::from_amount(75_000).fullness_percent(), 75);
        assert_eq!(SourceJarState::from_amount(100_000).fullness_percent(), 100);

        let half = SourceJarState::from_amount(50_000);
        assert!((half.item_fill_property() - 0.5).abs() < 1e-6);
        assert_eq!(half.comparator_signal(), 7);
        assert_eq!(SourceJarState::from_amount(100_000).comparator_signal(), 15);
        assert_eq!(SourceJarState::from_amount(0).comparator_signal(), 0);
    }

    #[test]
    fn source_jar_insert_extract_simulate_and_delta() {
        let mut jar = SourceJarState::new();
        assert!(jar.is_empty());
        assert!(!jar.is_full());

        assert_eq!(jar.insert(30_000, true), 30_000);
        assert_eq!(jar.amount(), 0);

        assert_eq!(jar.insert(30_000, false), 30_000);
        assert_eq!(jar.amount(), 30_000);

        assert_eq!(jar.insert(90_000, false), 70_000);
        assert_eq!(jar.amount(), SOURCE_JAR_CAPACITY);
        assert!(jar.is_full());

        assert_eq!(jar.extract(10_000, true), 10_000);
        assert_eq!(jar.amount(), SOURCE_JAR_CAPACITY);

        assert_eq!(jar.apply_delta(-25_000), -25_000);
        assert_eq!(jar.amount(), 75_000);

        assert_eq!(jar.apply_delta(-200_000), -75_000);
        assert!(jar.is_empty());

        assert_eq!(jar.insert(-50, false), 0);
        assert_eq!(jar.extract(-50, false), 0);
        assert!(!jar.set_amount(0));
        assert!(jar.set_amount(250_000));
        assert_eq!(jar.amount(), SOURCE_JAR_CAPACITY);
    }

    #[test]
    fn capacitor_specs_match_enderio_items_bytecode() {
        assert_eq!(CAPACITORS.len(), 3);
        let atm = rules::capacitor_by_id("allthemodium:allthemodium_capacitor").unwrap();
        assert_eq!(atm.tier, Tier::Allthemodium);
        assert_eq!(atm.base_modifier, 4.0);
        assert_eq!(atm.rarity, Rarity::Rare);
        assert!(!atm.enchantment_glint);
        assert_eq!(atm.scale_energy(100_000), 400_000);

        let vib = rules::capacitor_by_id("atmcompat:vibranium_capacitor").unwrap();
        assert_eq!(vib.tier, Tier::Vibranium);
        assert_eq!(vib.base_modifier, 5.0);
        assert_eq!(vib.rarity, Rarity::Epic);
        assert!(!vib.enchantment_glint);
        assert_eq!(vib.scale_value(10.0), 50.0);

        let uno = rules::capacitor_by_id("atmcompat:unobtainium_capacitor").unwrap();
        assert_eq!(uno.tier, Tier::Unobtainium);
        assert_eq!(uno.base_modifier, 6.0);
        assert_eq!(uno.rarity, Rarity::Epic);
        assert!(uno.enchantment_glint);
        assert_eq!(uno.scale_energy(100_000), 600_000);
    }

    #[test]
    fn grinding_ball_specs_match_datamap() {
        assert_eq!(GRINDING_BALLS.len(), 3);
        let atm = rules::grinding_ball_by_id("atmcompat:allthemodium_grinding_ball").unwrap();
        assert!((atm.output_multiplier - 1.85).abs() < 1e-6);
        assert!((atm.bonus_multiplier - 1.75).abs() < 1e-6);
        assert!((atm.power_use - 0.7).abs() < 1e-6);
        assert_eq!(atm.durability, 2500);
        assert_eq!(atm.adjusted_power(1000), 700);
        assert_eq!(atm.consume_durability(2500, 100), 2400);
        assert_eq!(atm.consume_durability(50, 200), 0);

        let vib = rules::grinding_ball_by_id("allthemodium:vibranium_grinding_ball").unwrap();
        assert!((vib.output_multiplier - 2.0).abs() < 1e-6);
        assert!((vib.bonus_multiplier - 1.9).abs() < 1e-6);
        assert!((vib.power_use - 0.6).abs() < 1e-6);
        assert_eq!(vib.durability, 5000);
        assert_eq!(vib.adjusted_output_chance(0.8), 1.0);

        let uno = rules::grinding_ball_by_id("atmcompat:unobtainium_grinding_ball").unwrap();
        assert!((uno.output_multiplier - 2.25).abs() < 1e-6);
        assert!((uno.bonus_multiplier - 2.1).abs() < 1e-6);
        assert!((uno.power_use - 0.5).abs() < 1e-6);
        assert_eq!(uno.durability, 7500);
        assert_eq!(uno.adjusted_power(1000), 500);
        assert!((uno.adjusted_bonus_chance(0.25) - 0.525).abs() < 1e-5);
    }

    #[test]
    fn conduit_specs_match_json() {
        assert_eq!(CONDUITS.len(), 3);
        let energy = rules::conduit_by_id("allthemodium:allthemodium_energy").unwrap();
        assert_eq!(energy.kind, ConduitKind::Energy);
        assert_eq!(energy.transfer_rate, 1_000_000);
        assert_eq!(energy.kind.type_id(), "enderio:energy");

        let fluid = rules::conduit_by_id("allthemodium:allthemodium_fluid").unwrap();
        assert_eq!(fluid.kind, ConduitKind::Fluid);
        assert_eq!(fluid.transfer_rate, 10_000);

        let item = rules::conduit_by_id("allthemodium:allthemodium_item").unwrap();
        assert_eq!(item.kind, ConduitKind::Item);
        assert_eq!(item.transfer_rate, 64);
        assert_eq!(item.ticks_per_cycle, 1);
    }

    #[test]
    fn recipe_catalog_and_canonical_resolution() {
        assert_eq!(RECIPES.len(), 10);
        assert_eq!(
            RECIPES
                .iter()
                .filter(|r| r.kind == RecipeKind::CraftingShaped)
                .count(),
            9
        );
        assert_eq!(
            RECIPES
                .iter()
                .filter(|r| r.kind == RecipeKind::EnchantingApparatus)
                .count(),
            1
        );
        let jar_recipe = RECIPES
            .iter()
            .find(|r| r.result_id == SOURCE_JAR_BLOCK)
            .unwrap();
        assert_eq!(jar_recipe.source_cost, 10_000);
        assert!(jar_recipe.keep_nbt_of_reagent);

        assert_eq!(
            rules::resolve_canonical_id(SOURCE_JAR_LEGACY_ID),
            Some(SOURCE_JAR_BLOCK)
        );
        assert_eq!(
            rules::resolve_canonical_id("allthemodium:unobtainium_capacitor"),
            Some("atmcompat:unobtainium_capacitor")
        );
        assert_eq!(rules::resolve_canonical_id("minecraft:stone"), None);
    }

    #[test]
    fn tooltips_and_reports_format_cleanly() {
        let jar_tt = rules::format_source_jar_tooltip(25_000);
        assert!(jar_tt[0].contains("25%"));
        assert!(jar_tt[1].contains("25000/100000"));
        assert!(jar_tt[1].contains("fill=3"));

        let cap_tt = rules::format_capacitor_tooltip(&CAPACITORS[2]);
        assert!(cap_tt[0].contains("6.0x"));
        assert!(cap_tt[1].contains("Epic"));

        let ball_tt = rules::format_grinding_ball_tooltip(&GRINDING_BALLS[0]);
        assert!(ball_tt[0].contains("1.85x"));
        assert!(ball_tt[1].contains("2500"));

        let summary = rules::format_status_summary();
        assert!(summary.contains("atmcompat"));
        assert!(summary.contains("100000"));

        let specs = rules::format_specs_report();
        assert_eq!(specs.len(), 10);
    }

    #[test]
    fn display_names_match_upstream_en_us_lang() {
        assert_eq!(CAPACITORS[0].display_name, "Modial Capacitor");
        assert_eq!(CAPACITORS[1].display_name, "Vibranic Capacitor");
        assert_eq!(CAPACITORS[2].display_name, "Unobtained Capacitor");
        assert_eq!(GRINDING_BALLS[0].display_name, "Modium Grinding Ball");
        assert_eq!(GRINDING_BALLS[1].display_name, "Vibranium Grinding Ball");
        assert_eq!(GRINDING_BALLS[2].display_name, "Unobtainium Grinding Ball");
    }

    #[test]
    fn all_ids_namespaced_and_valid_and_clamping_extremes() {
        assert!(rules::is_valid_id(SOURCE_JAR_BLOCK));
        assert!(SOURCE_JAR_BLOCK.starts_with("atmcompat:"));
        assert!(SOURCE_JAR_LEGACY_ID.starts_with("allthemodium:"));
        for c in &CAPACITORS {
            assert!(rules::is_valid_id(c.id));
            assert!(c.id.starts_with("atmcompat:"));
            assert!(c.legacy_id.starts_with("allthemodium:"));
        }
        for g in &GRINDING_BALLS {
            assert!(rules::is_valid_id(g.id));
            assert!(g.id.starts_with("atmcompat:"));
            assert!(g.legacy_id.starts_with("allthemodium:"));
        }
        for k in &CONDUITS {
            assert!(rules::is_valid_id(k.id));
            assert!(k.id.starts_with("atmcompat:"));
            assert!(k.legacy_id.starts_with("allthemodium:"));
        }

        let mut jar = SourceJarState::new();
        assert_eq!(jar.apply_delta(0), 0);
        assert_eq!(jar.apply_delta(i32::MAX), SOURCE_JAR_CAPACITY);
        assert_eq!(jar.apply_delta(i32::MIN), -SOURCE_JAR_CAPACITY);
        assert!(jar.is_empty());

        let mut prev_cmp = 0;
        let mut prev_fill = 0;
        for step in (0..=SOURCE_JAR_CAPACITY).step_by(5_000) {
            let s = SourceJarState::from_amount(step);
            assert!(s.comparator_signal() >= prev_cmp);
            assert!(s.fill_level() >= prev_fill);
            prev_cmp = s.comparator_signal();
            prev_fill = s.fill_level();
        }
        assert_eq!(prev_cmp, 15);
        assert_eq!(prev_fill, 11);
    }

    #[test]
    fn grinding_ball_chance_clamps_to_unit_interval() {
        let uno = &GRINDING_BALLS[2];
        assert_eq!(uno.adjusted_output_chance(0.9), 1.0);
        assert_eq!(uno.adjusted_output_chance(-0.5), 0.0);
        assert_eq!(uno.adjusted_bonus_chance(0.9), 1.0);
        assert_eq!(uno.adjusted_bonus_chance(-0.1), 0.0);
    }
}
