#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::{
        self, ClientClickStep, FORCED_FUELS_TAG, FUEL_SLOT_INDEX, FuelRoutePlan, FurnaceContext,
        GLFW_MOD_SHIFT, GLFW_MOUSE_LEFT, GLFW_MOUSE_RIGHT, QUICK_MOVE_MODE, StackView,
    };

    #[test]
    fn smoke_mod_id_and_tag_valid() {
        assert!(rules::is_valid_id(rules::MOD_ID));
        assert!(rules::is_valid_id(rules::COMMAND_NAME));
        assert!(rules::is_valid_id(FORCED_FUELS_TAG));
        assert!(!rules::is_valid_id(""));
        assert!(!rules::is_valid_id("FuelGoesHere"));
    }

    #[test]
    fn supported_furnace_menu_kinds() {
        assert!(rules::is_furnace_menu_kind("minecraft:furnace"));
        assert!(rules::is_furnace_menu_kind("minecraft:blast_furnace"));
        assert!(rules::is_furnace_menu_kind("minecraft:smoker"));
        assert!(!rules::is_furnace_menu_kind("minecraft:chest"));
        assert!(!rules::is_furnace_menu_kind("minecraft:generic_9x3"));
        assert!(!rules::is_furnace_menu_kind("minecraft:crafting"));
        assert!(!rules::is_furnace_menu_kind("minecraft:brewing_stand"));
    }

    #[test]
    fn default_forced_fuels_match_upstream_tag() {
        assert!(rules::is_default_forced_fuel("minecraft:coal"));
        assert!(rules::is_default_forced_fuel("minecraft:charcoal"));
        assert!(!rules::is_default_forced_fuel("minecraft:coal_block"));
        assert!(!rules::is_default_forced_fuel("minecraft:oak_planks"));
        assert!(!rules::is_default_forced_fuel("minecraft:stick"));
        assert!(!rules::is_default_forced_fuel("minecraft:iron_ore"));
    }

    #[test]
    fn forces_fuel_into_empty_fuel_slot() {
        let plan = rules::plan_fuel_route(
            true,
            true,
            FurnaceContext::vanilla(),
            StackView::new(16, 64),
            None,
            false,
        );
        assert_eq!(
            plan,
            FuelRoutePlan::MoveToFuel {
                move_count: 16,
                remaining: 0
            }
        );
    }

    #[test]
    fn forces_fuel_into_partial_matching_fuel_slot_with_remainder() {
        let plan = rules::plan_fuel_route(
            true,
            true,
            FurnaceContext::vanilla(),
            StackView::new(20, 64),
            Some(StackView::new(50, 64)),
            true,
        );
        assert_eq!(
            plan,
            FuelRoutePlan::MoveToFuel {
                move_count: 14,
                remaining: 6
            }
        );
    }

    #[test]
    fn forces_fuel_into_partial_matching_fuel_slot_exact_fit() {
        let plan = rules::plan_fuel_route(
            true,
            true,
            FurnaceContext::vanilla(),
            StackView::new(14, 64),
            Some(StackView::new(50, 64)),
            true,
        );
        assert_eq!(
            plan,
            FuelRoutePlan::MoveToFuel {
                move_count: 14,
                remaining: 0
            }
        );
    }

    #[test]
    fn does_not_force_when_fuel_slot_full() {
        let plan = rules::plan_fuel_route(
            true,
            true,
            FurnaceContext::vanilla(),
            StackView::new(8, 64),
            Some(StackView::new(64, 64)),
            true,
        );
        assert_eq!(plan, FuelRoutePlan::Default);
    }

    #[test]
    fn does_not_force_when_fuel_slot_has_different_or_nonstackable_item() {
        let plan = rules::plan_fuel_route(
            true,
            true,
            FurnaceContext::vanilla(),
            StackView::new(8, 64),
            Some(StackView::new(10, 64)),
            false,
        );
        assert_eq!(plan, FuelRoutePlan::Default);
    }

    #[test]
    fn does_not_force_non_fuel_or_non_forced_fuel() {
        assert_eq!(
            rules::plan_fuel_route(
                false,
                true,
                FurnaceContext::vanilla(),
                StackView::new(8, 64),
                None,
                false,
            ),
            FuelRoutePlan::Default
        );
        assert_eq!(
            rules::plan_fuel_route(
                true,
                false,
                FurnaceContext::vanilla(),
                StackView::new(8, 64),
                None,
                false,
            ),
            FuelRoutePlan::Default
        );
    }

    #[test]
    fn does_not_force_for_iron_furnaces_factory_or_generator() {
        let factory = FurnaceContext {
            is_factory: true,
            is_generator: false,
        };
        let generator = FurnaceContext {
            is_factory: false,
            is_generator: true,
        };
        assert!(!factory.allows_forced_fuel());
        assert!(!generator.allows_forced_fuel());
        assert_eq!(
            rules::plan_fuel_route(true, true, factory, StackView::new(8, 64), None, false),
            FuelRoutePlan::Default
        );
        assert_eq!(
            rules::plan_fuel_route(true, true, generator, StackView::new(8, 64), None, false),
            FuelRoutePlan::Default
        );
    }

    #[test]
    fn does_not_force_empty_source_or_zero_max_stack() {
        assert_eq!(
            rules::plan_fuel_route(
                true,
                true,
                FurnaceContext::vanilla(),
                StackView::new(0, 64),
                None,
                false,
            ),
            FuelRoutePlan::Default
        );
        assert_eq!(
            rules::plan_fuel_route(
                true,
                true,
                FurnaceContext::vanilla(),
                StackView::new(4, 0),
                None,
                false,
            ),
            FuelRoutePlan::Default
        );
    }

    #[test]
    fn treats_zero_count_existing_fuel_as_empty() {
        assert_eq!(
            rules::plan_fuel_route(
                true,
                true,
                FurnaceContext::vanilla(),
                StackView::new(5, 64),
                Some(StackView::new(0, 64)),
                false,
            ),
            FuelRoutePlan::MoveToFuel {
                move_count: 5,
                remaining: 0
            }
        );
    }

    #[test]
    fn client_mouse_interception_rules() {
        // Valid shift left/right press in player inventory of furnace menu
        assert!(rules::should_intercept_client_mouse(
            Some("minecraft:furnace"),
            GLFW_MOUSE_LEFT,
            true,
            GLFW_MOD_SHIFT,
            Some(30),
            false,
        ));
        assert!(rules::should_intercept_client_mouse(
            Some("minecraft:blast_furnace"),
            GLFW_MOUSE_RIGHT,
            true,
            GLFW_MOD_SHIFT | 2, // shift + ctrl still counts as shift-click
            Some(3),
            false,
        ));
        // Release event -> no
        assert!(!rules::should_intercept_client_mouse(
            Some("minecraft:furnace"),
            GLFW_MOUSE_LEFT,
            false,
            GLFW_MOD_SHIFT,
            Some(30),
            false,
        ));
        // No shift -> no
        assert!(!rules::should_intercept_client_mouse(
            Some("minecraft:furnace"),
            GLFW_MOUSE_LEFT,
            true,
            0,
            Some(30),
            false,
        ));
        // Middle click -> no
        assert!(!rules::should_intercept_client_mouse(
            Some("minecraft:furnace"),
            2,
            true,
            GLFW_MOD_SHIFT,
            Some(30),
            false,
        ));
        // Furnace own slots (0, 1, 2) -> no
        for slot in [0, 1, 2] {
            assert!(!rules::should_intercept_client_mouse(
                Some("minecraft:furnace"),
                GLFW_MOUSE_LEFT,
                true,
                GLFW_MOD_SHIFT,
                Some(slot),
                false,
            ));
        }
        // Cursor occupied -> let server handle
        assert!(!rules::should_intercept_client_mouse(
            Some("minecraft:furnace"),
            GLFW_MOUSE_LEFT,
            true,
            GLFW_MOD_SHIFT,
            Some(30),
            true,
        ));
        // Non-furnace menu -> no
        assert!(!rules::should_intercept_client_mouse(
            Some("minecraft:generic_9x3"),
            GLFW_MOUSE_LEFT,
            true,
            GLFW_MOD_SHIFT,
            Some(30),
            false,
        ));
    }

    #[test]
    fn server_click_interception_rules() {
        assert!(rules::should_intercept_server_click(1, QUICK_MOVE_MODE, 0, 3));
        assert!(rules::should_intercept_server_click(5, QUICK_MOVE_MODE, 1, 38));
        assert!(!rules::should_intercept_server_click(0, QUICK_MOVE_MODE, 0, 10));
        assert!(!rules::should_intercept_server_click(1, 0, 0, 10));
        assert!(!rules::should_intercept_server_click(1, QUICK_MOVE_MODE, 2, 10));
        assert!(!rules::should_intercept_server_click(1, QUICK_MOVE_MODE, 0, 0));
        assert!(!rules::should_intercept_server_click(1, QUICK_MOVE_MODE, 0, 1));
        assert!(!rules::should_intercept_server_click(1, QUICK_MOVE_MODE, 0, 2));
        assert!(!rules::should_intercept_server_click(1, QUICK_MOVE_MODE, 0, -999));
    }

    #[test]
    fn plans_exact_client_click_batches() {
        assert!(
            rules::plan_client_clicks(30, FUEL_SLOT_INDEX, FuelRoutePlan::Default).is_empty()
        );
        assert_eq!(
            rules::plan_client_clicks(
                30,
                FUEL_SLOT_INDEX,
                FuelRoutePlan::MoveToFuel {
                    move_count: 16,
                    remaining: 0
                }
            ),
            vec![
                ClientClickStep::PickupLeft { slot: 30 },
                ClientClickStep::PickupLeft { slot: 1 },
            ]
        );
        assert_eq!(
            rules::plan_client_clicks(
                30,
                FUEL_SLOT_INDEX,
                FuelRoutePlan::MoveToFuel {
                    move_count: 14,
                    remaining: 6
                }
            ),
            vec![
                ClientClickStep::PickupLeft { slot: 30 },
                ClientClickStep::PickupLeft { slot: 1 },
                ClientClickStep::PickupLeft { slot: 30 },
            ]
        );
    }

    #[test]
    fn formats_status_message_cleanly() {
        let msg = rules::format_status_message(
            true,
            &["minecraft:coal".to_owned(), "minecraft:charcoal".to_owned()],
        );
        assert!(msg.contains("Fuel Goes Here active"));
        assert!(msg.contains("#fuelgoeshere:forced_fuels (tag)"));
        assert!(msg.contains("minecraft:coal, minecraft:charcoal"));
        assert!(msg.contains("minecraft:blast_furnace"));
        assert!(msg.contains("minecraft:smoker"));

        let empty = rules::format_status_message(false, &[]);
        assert!(empty.contains("(fallback)=[(empty)]"));

        let bound_empty = rules::format_status_message(true, &[]);
        assert!(bound_empty.contains("(tag)=[(empty)]"));
    }

    #[test]
    fn forced_fuels_tag_json_matches_defaults() {
        let raw = include_str!("../../../mod/data/fuelgoeshere/tags/item/forced_fuels.json");
        assert!(
            raw.contains("\"replace\": false"),
            "expected replace: false in forced_fuels.json: {raw}"
        );
        for fuel in rules::DEFAULT_FORCED_FUELS {
            let needle = format!("\"{fuel}\"");
            assert!(
                raw.contains(&needle),
                "missing default fuel {needle} in forced_fuels.json: {raw}"
            );
        }
    }

    #[test]
    fn handles_custom_fuel_slot_caps_and_overstacked_sources() {
        // Non-stackable fuel (e.g., lava bucket added via datapack)
        assert_eq!(
            rules::plan_fuel_route(
                true,
                true,
                FurnaceContext::vanilla(),
                StackView::new(1, 1),
                None,
                false,
            ),
            FuelRoutePlan::MoveToFuel {
                move_count: 1,
                remaining: 0
            }
        );
        assert_eq!(
            rules::plan_fuel_route(
                true,
                true,
                FurnaceContext::vanilla(),
                StackView::new(1, 1),
                Some(StackView::new(1, 1)),
                true,
            ),
            FuelRoutePlan::Default
        );
        // Modded fuel slot limit (16) with 20 coal source
        let plan = rules::plan_fuel_route(
            true,
            true,
            FurnaceContext::vanilla(),
            StackView::new(20, 16),
            None,
            false,
        );
        assert_eq!(
            plan,
            FuelRoutePlan::MoveToFuel {
                move_count: 16,
                remaining: 4
            }
        );
        assert_eq!(
            rules::plan_client_clicks(30, FUEL_SLOT_INDEX, plan).len(),
            3
        );
        // Overstacked source into empty fuel slot (max 64)
        assert_eq!(
            rules::plan_fuel_route(
                true,
                true,
                FurnaceContext::vanilla(),
                StackView::new(80, 64),
                None,
                false,
            ),
            FuelRoutePlan::MoveToFuel {
                move_count: 64,
                remaining: 16
            }
        );
    }

    #[test]
    fn iron_furnaces_combined_factory_generator_disallowed() {
        let both = FurnaceContext {
            is_factory: true,
            is_generator: true,
        };
        assert!(!both.allows_forced_fuel());
        assert_eq!(
            rules::plan_fuel_route(true, true, both, StackView::new(16, 64), None, false),
            FuelRoutePlan::Default
        );
    }

    #[test]
    fn sequential_shift_click_routing_scenario_across_all_furnace_menus() {
        for menu_kind in ["minecraft:furnace", "minecraft:blast_furnace", "minecraft:smoker"] {
            assert!(rules::should_intercept_client_mouse(
                Some(menu_kind),
                GLFW_MOUSE_LEFT,
                true,
                GLFW_MOD_SHIFT,
                Some(30),
                false,
            ));
            // 1. Shift-click 40 coal into empty fuel slot -> all 40 move (2 clicks)
            let p1 = rules::plan_fuel_route(
                true,
                true,
                FurnaceContext::vanilla(),
                StackView::new(40, 64),
                None,
                false,
            );
            assert_eq!(
                p1,
                FuelRoutePlan::MoveToFuel {
                    move_count: 40,
                    remaining: 0
                }
            );
            assert_eq!(rules::plan_client_clicks(30, FUEL_SLOT_INDEX, p1).len(), 2);

            // 2. Shift-click 32 more coal when fuel slot has 40 -> 24 move, 8 remain (3 clicks)
            let p2 = rules::plan_fuel_route(
                true,
                true,
                FurnaceContext::vanilla(),
                StackView::new(32, 64),
                Some(StackView::new(40, 64)),
                true,
            );
            assert_eq!(
                p2,
                FuelRoutePlan::MoveToFuel {
                    move_count: 24,
                    remaining: 8
                }
            );
            assert_eq!(rules::plan_client_clicks(30, FUEL_SLOT_INDEX, p2).len(), 3);

            // 3. Shift-click remaining 8 coal when fuel slot is full (64) -> vanilla default (0 clicks)
            let p3 = rules::plan_fuel_route(
                true,
                true,
                FurnaceContext::vanilla(),
                StackView::new(8, 64),
                Some(StackView::new(64, 64)),
                true,
            );
            assert_eq!(p3, FuelRoutePlan::Default);
            assert!(rules::plan_client_clicks(30, FUEL_SLOT_INDEX, p3).is_empty());
        }
    }

    #[test]
    fn client_mouse_edge_cases_none_and_non_shift_modifiers() {
        assert!(!rules::should_intercept_client_mouse(
            None,
            GLFW_MOUSE_LEFT,
            true,
            GLFW_MOD_SHIFT,
            Some(30),
            false,
        ));
        assert!(!rules::should_intercept_client_mouse(
            Some("minecraft:smoker"),
            GLFW_MOUSE_LEFT,
            true,
            GLFW_MOD_SHIFT,
            None,
            false,
        ));
        // Ctrl (2) and Alt (4) without Shift (1) must not intercept
        for mods in [2, 4, 6, 8] {
            assert!(!rules::should_intercept_client_mouse(
                Some("minecraft:furnace"),
                GLFW_MOUSE_LEFT,
                true,
                mods,
                Some(30),
                false,
            ));
        }
    }

    #[test]
    fn server_click_edge_cases() {
        assert!(!rules::should_intercept_server_click(1, QUICK_MOVE_MODE, 0, i32::MIN));
        assert!(!rules::should_intercept_server_click(1, QUICK_MOVE_MODE, -1, 30));
        for mode in [0, 2, 3, 4, 5, 6] {
            assert!(!rules::should_intercept_server_click(1, mode, 0, 30));
        }
        assert!(rules::should_intercept_server_click(100, QUICK_MOVE_MODE, 0, 30));
        assert!(!rules::should_intercept_server_click(0, QUICK_MOVE_MODE, 0, 30));
    }
}
