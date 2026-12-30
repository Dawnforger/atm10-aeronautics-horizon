#[cfg(test)]
#[allow(dead_code)] // Shared module: items used only by the Horizon crate or tests.
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::{self, BoatVariant, ClientConfig, ModCommand, WoodKind};

    #[test]
    fn mod_id_and_item_ids_are_valid() {
        assert!(rules::is_valid_id(rules::MOD_ID));
        assert!(!rules::is_valid_id(""));
        assert!(!rules::is_valid_id("Bad_ID"));
        for id in rules::ALL_ITEMS {
            assert!(rules::is_valid_id(id), "invalid item id: {id}");
            assert!(id.starts_with("fireproofboats:"));
        }
    }

    #[test]
    fn nether_planks_are_fireproof_and_overworld_planks_burn() {
        assert_eq!(rules::planks_burn_odds("minecraft:crimson_planks"), 0);
        assert_eq!(rules::planks_burn_odds("minecraft:warped_planks"), 0);
        assert!(rules::is_fireproof_planks("crimson_planks"));
        assert!(rules::is_fireproof_planks("minecraft:warped_planks"));
        assert!(rules::is_fireproof_planks("minecraft:stripped_crimson_stem"));

        for flammable in [
            "minecraft:oak_planks",
            "minecraft:spruce_planks",
            "minecraft:birch_planks",
            "minecraft:jungle_planks",
            "minecraft:acacia_planks",
            "minecraft:dark_oak_planks",
            "minecraft:mangrove_planks",
            "minecraft:cherry_planks",
            "minecraft:bamboo_planks",
            "minecraft:pale_oak_planks",
            "othermod:mystery_planks",
        ] {
            assert_eq!(rules::planks_burn_odds(flammable), 20, "{flammable}");
            assert!(!rules::is_fireproof_planks(flammable), "{flammable}");
        }
    }

    #[test]
    fn boat_variant_roundtrip_items_and_tags() {
        let all = [
            (BoatVariant::CRIMSON, rules::CRIMSON_BOAT_ID, "Crimson Boat", false),
            (BoatVariant::CRIMSON_CHEST, rules::CRIMSON_CHEST_BOAT_ID, "Crimson Chest Boat", true),
            (BoatVariant::WARPED, rules::WARPED_BOAT_ID, "Warped Boat", false),
            (BoatVariant::WARPED_CHEST, rules::WARPED_CHEST_BOAT_ID, "Warped Chest Boat", true),
        ];
        for (variant, expected_id, expected_name, is_chest) in all {
            assert_eq!(variant.item_id(), Some(expected_id));
            assert_eq!(variant.display_name(), expected_name);
            assert_eq!(BoatVariant::from_item_id(expected_id), Some(variant));
            let tags = variant.tags();
            assert!(tags.contains(&rules::TAG_FIREPROOF));
            assert_eq!(tags.contains(&rules::TAG_CHEST), is_chest);
            assert_eq!(BoatVariant::from_tags(&tags), Some(variant));
            assert_eq!(
                variant.entity_id(),
                if is_chest {
                    rules::VANILLA_CHEST_BOAT_ENTITY
                } else {
                    rules::VANILLA_BOAT_ENTITY
                }
            );
        }

        // Overworld wood cannot form a fireproof BoatVariant.
        assert_eq!(BoatVariant::new(WoodKind::Oak, false), None);
        assert_eq!(BoatVariant::from_item_id("minecraft:oak_boat"), None);
        assert_eq!(BoatVariant::from_tags(&["random_tag"]), None);
    }

    #[test]
    fn wood_kind_parsing_handles_prefixes_and_planks_suffix() {
        assert_eq!(WoodKind::parse("crimson"), Some(WoodKind::Crimson));
        assert_eq!(WoodKind::parse("minecraft:warped_planks"), Some(WoodKind::Warped));
        assert_eq!(WoodKind::parse("DARK_OAK"), Some(WoodKind::DarkOak));
        assert_eq!(WoodKind::parse("pale_oak_planks"), Some(WoodKind::PaleOak));
        assert_eq!(WoodKind::parse("stone"), None);
        assert!(WoodKind::Crimson.is_fireproof());
        assert!(WoodKind::Warped.is_fireproof());
        assert!(!WoodKind::Oak.is_fireproof());
        assert!(!WoodKind::Bamboo.is_fireproof());
    }

    #[test]
    fn fire_damage_types_and_fluid_boating_rules() {
        for dt in [
            "minecraft:lava",
            "lava",
            "minecraft:in_fire",
            "minecraft:on_fire",
            "minecraft:hot_floor",
            "minecraft:campfire",
            "minecraft:fireball",
            "minecraft:unattributed_fireball",
        ] {
            assert!(rules::is_fire_damage_type(dt), "{dt}");
        }
        for dt in [
            "minecraft:player_attack",
            "minecraft:cactus",
            "minecraft:fall",
            "minecraft:drown",
            "minecraft:arrow",
        ] {
            assert!(!rules::is_fire_damage_type(dt), "{dt}");
        }

        assert!(rules::can_boat_in_fluid("minecraft:water", false));
        assert!(rules::can_boat_in_fluid("minecraft:water", true));
        assert!(!rules::can_boat_in_fluid("minecraft:lava", false));
        assert!(rules::can_boat_in_fluid("minecraft:lava", true));
        assert!(rules::can_boat_in_fluid("minecraft:flowing_lava", true));
        assert!(!rules::can_boat_in_fluid("minecraft:air", true));
    }

    #[test]
    fn lava_surface_height_matches_vanilla_fluid_formula() {
        let eps = 1e-6;
        assert!((rules::lava_surface_y_from_fluid_level(64, 0) - (64.0 + 8.0 / 9.0)).abs() < eps);
        assert!((rules::lava_surface_y_from_fluid_level(64, 1) - (64.0 + 7.0 / 9.0)).abs() < eps);
        assert!((rules::lava_surface_y_from_fluid_level(64, 7) - (64.0 + 1.0 / 9.0)).abs() < eps);
        assert!((rules::lava_surface_y_from_fluid_level(64, 8) - 65.0).abs() < eps);
    }

    #[test]
    fn lava_buoyancy_raises_submerged_boat_and_stabilizes_at_surface() {
        let surface_y = 64.0 + 8.0 / 9.0;
        let rest_y = surface_y - rules::LAVA_SURFACE_REST_OFFSET;

        // Deeply submerged boat gets upward velocity + lift displacement.
        let deep = rules::compute_lava_tick(63.9, [0.2, -0.1, 0.0], surface_y, true);
        assert!(deep.lift_dy > 0.0);
        assert!(deep.velocity[1] > -0.1);
        // Piloted drag keeps momentum water-like (~0.92).
        assert!((deep.velocity[0] - 0.2 * rules::LAVA_PILOTED_DRAG).abs() < 1e-6);

        // Boat resting right at surface stays buoyant without sinking.
        let at_rest = rules::compute_lava_tick(rest_y, [0.1, 0.0, 0.0], surface_y, false);
        assert!(at_rest.floating);
        assert_eq!(at_rest.lift_dy, 0.0);
        assert!(at_rest.velocity[1].abs() < 1e-6);
        assert!((at_rest.velocity[0] - 0.1 * rules::LAVA_HORIZONTAL_DRAG).abs() < 1e-6);

        // Boat well above surface experiences gravity downward.
        let above = rules::compute_lava_tick(surface_y + 0.5, [0.0, 0.0, 0.0], surface_y, false);
        assert!(!above.floating);
        assert!(above.velocity[1] < 0.0);
    }

    #[test]
    fn drop_replacement_matcher_matches_nearest_and_prunes_stale() {
        let mut matcher = rules::DropReplacementMatcher::new();
        matcher.record_destroy([0.0, 64.0, 0.0], BoatVariant::CRIMSON, 10);
        matcher.record_destroy([1.0, 64.0, 0.0], BoatVariant::WARPED, 10);
        matcher.record_destroy([50.0, 64.0, 50.0], BoatVariant::CRIMSON_CHEST, 10);

        // Nearest plain boat drop at x=0.9 matches warped, leaving crimson.
        assert_eq!(
            matcher.match_spawn("minecraft:oak_boat", [0.9, 64.0, 0.0], 11),
            Some(rules::WARPED_BOAT_ID)
        );
        assert_eq!(
            matcher.match_spawn("minecraft:oak_boat", [0.1, 64.0, 0.0], 12),
            Some(rules::CRIMSON_BOAT_ID)
        );
        // Far-away drop doesn't match chest boat at (50,64,50).
        assert_eq!(
            matcher.match_spawn("minecraft:oak_chest_boat", [0.0, 64.0, 0.0], 12),
            None
        );
        // After TTL expires, entry is pruned.
        matcher.prune(10 + rules::DROP_MATCH_MAX_AGE_TICKS + 1);
        assert!(matcher.is_empty());
    }

    #[test]
    fn command_parser_covers_all_subcommands_and_errors() {
        assert_eq!(rules::parse_command_args(&[]), Ok(ModCommand::Status));
        assert_eq!(
            rules::parse_command_args(&["status".into()]),
            Ok(ModCommand::Status)
        );
        assert_eq!(
            rules::parse_command_args(&["list".into()]),
            Ok(ModCommand::List)
        );
        assert_eq!(
            rules::parse_command_args(&["check".into(), "warped_planks".into()]),
            Ok(ModCommand::Check {
                target: "warped_planks".into()
            })
        );
        assert_eq!(
            rules::parse_command_args(&["spawn".into(), "crimson".into()]),
            Ok(ModCommand::Spawn {
                variant: BoatVariant::CRIMSON
            })
        );
        assert_eq!(
            rules::parse_command_args(&["spawn".into(), "warped".into(), "chest".into()]),
            Ok(ModCommand::Spawn {
                variant: BoatVariant::WARPED_CHEST
            })
        );
        assert_eq!(
            rules::parse_command_args(&["spawn".into(), "warped".into(), "chest_boat".into()]),
            Ok(ModCommand::Spawn {
                variant: BoatVariant::WARPED_CHEST
            })
        );
        assert_eq!(
            rules::parse_command_args(&["spawn".into(), "crimson".into(), "boat".into()]),
            Ok(ModCommand::Spawn {
                variant: BoatVariant::CRIMSON
            })
        );
        assert_eq!(
            rules::parse_command_args(&["config".into()]),
            Ok(ModCommand::ConfigShow)
        );
        assert_eq!(
            rules::parse_command_args(&["config".into(), "change_lava_render_type".into()]),
            Ok(ModCommand::ConfigShow)
        );
        assert_eq!(
            rules::parse_command_args(&[
                "config".into(),
                "changeLavaRenderType".into(),
                "true".into()
            ]),
            Ok(ModCommand::ConfigSetLavaRenderType(true))
        );
        assert_eq!(
            rules::parse_command_args(&[
                "config".into(),
                "change_lava_render_type".into(),
                "false".into()
            ]),
            Ok(ModCommand::ConfigSetLavaRenderType(false))
        );
        assert!(rules::parse_command_args(&["spawn".into(), "oak".into()]).is_err());
        assert!(rules::parse_command_args(&["spawn".into(), "crimson".into(), "raft".into()]).is_err());
        assert!(rules::parse_command_args(&["config".into(), "bad_key".into(), "true".into()]).is_err());
        assert!(rules::parse_command_args(&["config".into(), "changeLavaRenderType".into(), "maybe".into()]).is_err());
        assert!(rules::parse_command_args(&["bogus".into()]).is_err());
    }

    #[test]
    fn config_defaults_match_upstream() {
        let cfg = ClientConfig::default();
        assert!(cfg.change_lava_render_type);
        assert!(cfg.should_override_lava_render_type());
        assert!(!ClientConfig {
            change_lava_render_type: false
        }
        .should_override_lava_render_type());
    }

    #[test]
    fn client_config_toml_roundtrip_and_comments() {
        assert_eq!(rules::CONFIG_FILE, "fireproofboats-client.toml");
        let default_cfg = rules::parse_client_config_toml(rules::DEFAULT_CLIENT_CONFIG_TOML);
        assert!(default_cfg.change_lava_render_type);

        let parsed_false = rules::parse_client_config_toml(
            "# top comment\n[Other]\nchangeLavaRenderType = true\n[Client]\n# disable\nchangeLavaRenderType = false # inline\n",
        );
        assert!(!parsed_false.change_lava_render_type);

        let serialized = rules::format_client_config_toml(parsed_false);
        assert_eq!(rules::parse_client_config_toml(&serialized), parsed_false);

        let snake = rules::parse_client_config_toml("change_lava_render_type = false\n");
        assert!(!snake.change_lava_render_type);

        let malformed = rules::parse_client_config_toml("[Client]\nchangeLavaRenderType = nonsense\n");
        assert!(malformed.change_lava_render_type);
    }

    #[test]
    fn lava_buoyancy_converges_over_200_ticks_with_gravity() {
        let surface_y = rules::lava_surface_y_from_fluid_level(100, 0);
        let rest_y = surface_y - rules::LAVA_SURFACE_REST_OFFSET;

        // Case 1: Deeply submerged boat rises cleanly to the surface and never sinks back down.
        let mut y = 95.0;
        let mut vel = [0.25, -0.08, 0.0];
        for _ in 0..200 {
            // Simulate vanilla boat gravity before entity_tick_post runs.
            vel[1] -= rules::BOAT_GRAVITY;
            y += vel[1];
            let step = rules::compute_lava_tick(y, vel, surface_y, true);
            vel = step.velocity;
            if step.lift_dy > 0.001 {
                y += step.lift_dy;
            }
        }
        assert!(
            (y - rest_y).abs() < 0.15,
            "deep boat failed to settle near rest_y={rest_y:.3}, got y={y:.3}"
        );
        assert!(vel[0].abs() < 1e-3, "horizontal velocity should damp smoothly");

        // Case 2: Flowing lava (level=5, height=3/9) stabilizes at the flowing surface.
        let flow_surface = rules::lava_surface_y_from_fluid_level(100, 5);
        let flow_rest = flow_surface - rules::LAVA_SURFACE_REST_OFFSET;
        let mut fy = flow_surface;
        let mut fvel = [0.0, 0.0, 0.0];
        for _ in 0..100 {
            fvel[1] -= rules::BOAT_GRAVITY;
            fy += fvel[1];
            let step = rules::compute_lava_tick(fy, fvel, flow_surface, false);
            fvel = step.velocity;
            if step.lift_dy > 0.001 {
                fy += step.lift_dy;
            }
        }
        assert!(
            (fy - flow_rest).abs() < 0.15,
            "flowing lava boat failed to settle near {flow_rest:.3}, got {fy:.3}"
        );
    }

    #[test]
    fn boat_spawn_pos_and_drop_boundary_checks() {
        let on_lava = rules::boat_spawn_pos([10.5, 100.8889, 10.5], true);
        let on_solid = rules::boat_spawn_pos([10.5, 101.0, 10.5], false);
        assert!((on_lava[1] - 100.9389).abs() < 1e-6);
        assert!((on_solid[1] - 101.1).abs() < 1e-6);

        let mut matcher = rules::DropReplacementMatcher::new();
        matcher.record_destroy([0.0, 64.0, 0.0], BoatVariant::CRIMSON, 50);
        assert_eq!(matcher.len(), 1);
        // Outside radius (2.6 > 2.5) does not match.
        assert_eq!(matcher.match_spawn("minecraft:oak_boat", [2.6, 64.0, 0.0], 51), None);
        assert_eq!(matcher.len(), 1);
        // Exactly at TTL boundary still matches.
        assert_eq!(
            matcher.match_spawn(
                "minecraft:oak_boat",
                [2.5, 64.0, 0.0],
                50 + rules::DROP_MATCH_MAX_AGE_TICKS
            ),
            Some(rules::CRIMSON_BOAT_ID)
        );
        assert!(matcher.is_empty());
    }

    #[test]
    fn check_formatting_and_boat_entity_detection() {
        let c = rules::format_check_result("minecraft:crimson_planks");
        assert!(c.contains("fireproof=true") && c.contains("burn_odds=0"));
        let w = rules::format_check_result("fireproofboats:warped_chest_boat");
        assert!(w.contains("Warped Chest Boat") && w.contains("can_boat_in_lava=true"));
        let o = rules::format_check_result("oak_planks");
        assert!(o.contains("fireproof=false") && o.contains("burn_odds=20"));
        assert!(rules::is_boat_entity_kind("boat"));
        assert!(rules::is_boat_entity_kind("chest_boat"));
        assert!(rules::is_boat_entity_kind("raft"));
        assert!(rules::is_boat_entity_kind("minecraft:oak_boat"));
        assert!(rules::is_boat_entity_kind("minecraft:oak_chest_boat"));
        assert!(rules::is_boat_entity_kind("minecraft:bamboo_raft"));
        assert!(!rules::is_boat_entity_kind("minecraft:zombie"));
    }
}
