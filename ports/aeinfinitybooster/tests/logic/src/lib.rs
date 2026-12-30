#[cfg(test)]
#[allow(dead_code)] // Shared rules module also defines host-facing constants.
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::{
        self, AccessPointFilter, AccessPointSignal, AccessPointSnapshot, BoosterConfig, CardKind,
    };

    #[test]
    fn ids_and_constants_match_upstream() {
        assert!(rules::is_valid_id(rules::MOD_ID));
        assert!(rules::is_valid_id(rules::INFINITY_CARD_ID));
        assert!(rules::is_valid_id(rules::DIMENSION_CARD_ID));
        assert!(rules::is_valid_id(rules::AE2_WIRELESS_BOOSTER_ID));
        assert!(!rules::is_valid_id(""));
        assert!(!rules::is_valid_id("UPPER"));

        assert_eq!(rules::CARD_MAX_STACK_SIZE, 1);
        assert_eq!(
            rules::CREATIVE_TAB_TRANSLATION_KEY,
            "item_group.aeinfinitybooster.tab"
        );
        assert_eq!(rules::DEFAULT_INFINITY_CARD_DRAIN, 50);
        assert_eq!(rules::DEFAULT_DIMENSION_CARD_DRAIN, 100);
        assert_eq!(rules::INFINITE_RANGE, 9_223_372_036_854_775_807);
        assert_eq!(rules::DRAIN_SCALE, 100);
        assert_eq!(rules::INFINITY_SIGNAL_DISTANCE, 256.0);
        assert_eq!(rules::DIMENSION_SIGNAL_DISTANCE, 1024.0);
    }

    #[test]
    fn card_classification_and_foil() {
        assert_eq!(
            CardKind::from_item_id("aeinfinitybooster:infinity_card"),
            CardKind::InfinityCard
        );
        assert_eq!(
            CardKind::from_item_id("infinity_card"),
            CardKind::InfinityCard
        );
        assert_eq!(
            CardKind::from_item_id("aeinfinitybooster:dimension_card"),
            CardKind::DimensionCard
        );
        assert_eq!(
            CardKind::from_item_id("ae2:wireless_booster"),
            CardKind::WirelessBooster
        );
        assert_eq!(CardKind::from_item_id("minecraft:paper"), CardKind::Other);

        assert!(!CardKind::InfinityCard.is_foil());
        assert!(CardKind::DimensionCard.is_foil());
        assert!(!CardKind::WirelessBooster.is_foil());
        assert!(!CardKind::Other.is_foil());
    }

    #[test]
    fn wap_filter_and_restricted_slot_match_mixins() {
        assert!(AccessPointFilter::allow_extract(0, 64));

        assert!(AccessPointFilter::allow_insert(
            0,
            rules::AE2_WIRELESS_BOOSTER_ID
        ));
        assert!(AccessPointFilter::allow_insert(0, rules::INFINITY_CARD_ID));
        assert!(AccessPointFilter::allow_insert(
            0,
            rules::DIMENSION_CARD_ID
        ));
        assert!(!AccessPointFilter::allow_insert(0, "minecraft:nether_star"));
        assert!(!AccessPointFilter::allow_insert(0, "ae2:speed_card"));

        assert_eq!(
            AccessPointFilter::may_place_override(rules::INFINITY_CARD_ID),
            Some(true)
        );
        assert_eq!(
            AccessPointFilter::may_place_override(rules::DIMENSION_CARD_ID),
            Some(true)
        );
        assert_eq!(
            AccessPointFilter::may_place_override(rules::AE2_WIRELESS_BOOSTER_ID),
            None
        );
        assert_eq!(
            AccessPointFilter::may_place_override("minecraft:stick"),
            None
        );
    }

    #[test]
    fn config_default_toml_round_trips() {
        let text = BoosterConfig::default_toml();
        let (cfg, warnings) = BoosterConfig::parse_toml(&text);
        assert!(warnings.is_empty(), "unexpected warnings: {warnings:?}");
        assert_eq!(cfg, BoosterConfig::default());
    }

    #[test]
    fn config_toml_handles_comments_clamping_and_invalid_values() {
        let text = "
        # leading comment
        [other]
        dimensionCardDrain = 999999

        [general]
        infinityCardDrain = 42 # inline comment
        dimensionCardDrain = -5
        unknownKey = 123
        bad line without equals
        ";
        let (cfg, warnings) = BoosterConfig::parse_toml(text);
        assert_eq!(cfg.infinity_card_drain, 42);
        assert_eq!(cfg.dimension_card_drain, 0);
        assert!(warnings.len() >= 3, "warnings={warnings:?}");

        let (overflow_cfg, overflow_warn) = BoosterConfig::parse_toml(
            "[general]\ndimensionCardDrain = 999999999999\ninfinityCardDrain = abc\n",
        );
        assert_eq!(overflow_cfg.dimension_card_drain, i32::MAX);
        assert_eq!(
            overflow_cfg.infinity_card_drain,
            rules::DEFAULT_INFINITY_CARD_DRAIN
        );
        assert_eq!(overflow_warn.len(), 2);

        // Quoted hashes are not treated as comments.
        let (quoted_cfg, quoted_warn) =
            BoosterConfig::parse_toml("[general]\ninfinityCardDrain = \"#50\"\n");
        assert_eq!(
            quoted_cfg.infinity_card_drain,
            rules::DEFAULT_INFINITY_CARD_DRAIN
        );
        assert_eq!(quoted_warn.len(), 1);
    }

    #[test]
    fn menu_stats_and_formatting_match_mixins() {
        let cfg = BoosterConfig::default();
        let inf = rules::compute_menu_stats(CardKind::InfinityCard, &cfg).unwrap();
        assert_eq!(inf.range, i64::MAX);
        assert_eq!(inf.drain, 5000);
        assert_eq!(rules::format_range_label(inf.range), "∞");
        assert_eq!(rules::format_power_drain(inf.drain), "50 AE/t");

        let dim = rules::compute_menu_stats(CardKind::DimensionCard, &cfg).unwrap();
        assert_eq!(dim.range, i64::MAX);
        assert_eq!(dim.drain, 10000);
        assert_eq!(rules::format_range_label(dim.range), "∞");
        assert_eq!(rules::format_power_drain(dim.drain), "100 AE/t");

        assert!(rules::compute_menu_stats(CardKind::WirelessBooster, &cfg).is_none());
        assert!(rules::compute_menu_stats(CardKind::Other, &cfg).is_none());

        assert_eq!(rules::format_range_label(160), "16");
        assert_eq!(rules::format_range_label(165), "16.5");
        assert_eq!(rules::format_range_label(0), "");
        assert_eq!(rules::format_range_label(-10), "");
        assert_eq!(rules::format_power_drain(150), "1.5 AE/t");
        assert_eq!(rules::format_power_drain(125), "1.25 AE/t");
        assert_eq!(rules::format_power_drain(0), "0 AE/t");

        let max_cfg = BoosterConfig::new(i32::MAX, i32::MAX);
        let max_dim = rules::compute_menu_stats(CardKind::DimensionCard, &max_cfg).unwrap();
        assert_eq!(max_dim.drain, i64::from(i32::MAX) * 100);
    }

    #[test]
    fn wap_signal_same_and_cross_dimension() {
        let inf_wap = AccessPointSnapshot {
            dimension: "minecraft:overworld",
            slot0_item: rules::INFINITY_CARD_ID,
        };
        let dim_wap = AccessPointSnapshot {
            dimension: "minecraft:overworld",
            slot0_item: rules::DIMENSION_CARD_ID,
        };
        let plain_wap = AccessPointSnapshot {
            dimension: "minecraft:overworld",
            slot0_item: rules::AE2_WIRELESS_BOOSTER_ID,
        };

        assert_eq!(
            rules::evaluate_single_wap_signal("minecraft:overworld", &inf_wap),
            Some(AccessPointSignal::INFINITY)
        );
        assert_eq!(
            rules::evaluate_single_wap_signal("minecraft:the_nether", &inf_wap),
            None
        );
        assert_eq!(
            rules::evaluate_single_wap_signal("minecraft:the_nether", &dim_wap),
            Some(AccessPointSignal::DIMENSION)
        );
        assert_eq!(
            rules::evaluate_single_wap_signal("minecraft:the_end", &dim_wap),
            Some(AccessPointSignal::DIMENSION)
        );
        assert_eq!(
            rules::evaluate_single_wap_signal("minecraft:overworld", &plain_wap),
            None
        );

        // Deterministic priority: Dimension Card dominates even if Infinity Card comes later.
        assert_eq!(
            rules::evaluate_wap_signal("minecraft:overworld", &[dim_wap, inf_wap]),
            Some(AccessPointSignal::DIMENSION)
        );
        assert_eq!(
            rules::evaluate_wap_signal("minecraft:the_nether", &[plain_wap, inf_wap, dim_wap]),
            Some(AccessPointSignal::DIMENSION)
        );
        assert_eq!(
            rules::evaluate_wap_signal("minecraft:the_nether", &[plain_wap, inf_wap]),
            None
        );
        assert_eq!(rules::evaluate_wap_signal("minecraft:overworld", &[]), None);

        // Documented upstream Java Set.forEach overwrite order quirk.
        assert_eq!(
            rules::evaluate_wap_signal_upstream_foreach_order(
                "minecraft:overworld",
                &[dim_wap, inf_wap]
            ),
            Some(AccessPointSignal::INFINITY)
        );
    }

    #[test]
    fn test_wap_checks_tested_wap_dimension_not_card_holder_dimension() {
        let nether_inf = AccessPointSnapshot {
            dimension: "minecraft:the_nether",
            slot0_item: rules::INFINITY_CARD_ID,
        };
        let overworld_dim = AccessPointSnapshot {
            dimension: "minecraft:overworld",
            slot0_item: rules::DIMENSION_CARD_ID,
        };

        // Player & tested WAP are both in Overworld; Infinity Card sits in a Nether WAP on the same grid.
        // Upstream compares player.level == tested_wap.level -> true -> INFINITY (256, 256).
        assert_eq!(
            rules::evaluate_grid_machine_signal(
                "minecraft:overworld",
                "minecraft:overworld",
                &nether_inf,
            ),
            Some(AccessPointSignal::INFINITY)
        );

        // Player is in Nether, tested WAP is in Overworld, Infinity Card is in Nether.
        // Upstream compares player.level (nether) == tested_wap.level (overworld) -> false -> None.
        assert_eq!(
            rules::evaluate_grid_machine_signal(
                "minecraft:the_nether",
                "minecraft:overworld",
                &nether_inf,
            ),
            None
        );

        // Dimension Card anywhere on the grid grants (1024, 1024) regardless of tested WAP dimension.
        assert_eq!(
            rules::evaluate_wap_signal_for_tested_wap(
                "minecraft:the_end",
                "minecraft:the_nether",
                &[nether_inf, overworld_dim],
            ),
            Some(AccessPointSignal::DIMENSION)
        );

        // Upstream Set.forEach order lets a later remote Infinity Card overwrite an earlier Dimension Card
        // whenever player_dimension == tested_wap_dimension.
        assert_eq!(
            rules::evaluate_wap_signal_for_tested_wap_upstream_order(
                "minecraft:overworld",
                "minecraft:overworld",
                &[overworld_dim, nether_inf],
            ),
            Some(AccessPointSignal::INFINITY)
        );
    }

    #[test]
    fn conditional_data_pack_files_match_upstream_infinity_card_recipe() {
        assert!(rules::conditional_data_pack_files(false).is_empty());

        let files = rules::conditional_data_pack_files(true);
        assert_eq!(files.len(), 2);
        assert_eq!(files[0].0, "recipe/aeinfinitybooster:infinity_card");
        assert_eq!(
            files[1].0,
            "advancement/aeinfinitybooster:recipes/misc/infinity_card"
        );

        let recipe = std::str::from_utf8(&files[0].1).unwrap();
        assert!(recipe.contains("\"type\": \"minecraft:crafting_shaped\""));
        assert!(recipe.contains("\"R\": \"ae2:wireless_booster\""));
        assert!(recipe.contains("\"E\": \"minecraft:ender_eye\""));
        assert!(recipe.contains("\"S\": \"minecraft:nether_star\""));
        assert!(recipe.contains("\"N\": \"minecraft:netherite_ingot\""));
        assert!(recipe.contains("\"ERE\""));
        assert!(recipe.contains("\"RSR\""));
        assert!(recipe.contains("\"NNN\""));
        assert!(recipe.contains("\"id\": \"aeinfinitybooster:infinity_card\""));

        let adv = std::str::from_utf8(&files[1].1).unwrap();
        assert!(adv.contains("\"items\": \"minecraft:netherite_ingot\""));
        assert!(adv.contains("\"recipe\": \"aeinfinitybooster:infinity_card\""));
    }

    #[test]
    fn command_formatters_produce_expected_output() {
        let cfg = BoosterConfig::default();
        let status = rules::format_status_report(&cfg, false, 1);
        assert!(status.contains("ae2_loaded=false"));
        assert!(status.contains("stack=1"));
        assert!(status.contains("warnings=1"));
        assert!(status.contains("50 AE/t"));
        assert!(status.contains("100 AE/t"));

        let check = rules::format_card_check(rules::DIMENSION_CARD_ID, &cfg);
        assert!(check.contains("foil=true"));
        assert!(check.contains("wap_allowed=true"));
        assert!(check.contains("stack=1"));
        assert!(check.contains("raw=10000"));

        let ok = rules::format_signal_check("cross", rules::DIMENSION_CARD_ID).unwrap();
        assert!(ok.contains("distance=1024"));
        let remote = rules::format_signal_check("remote_card", rules::INFINITY_CARD_ID).unwrap();
        assert!(remote.contains("distance=256"));
        assert!(rules::format_signal_check("invalid", rules::INFINITY_CARD_ID).is_err());
    }
}
