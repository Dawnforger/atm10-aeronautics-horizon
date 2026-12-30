#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;
    use std::collections::BTreeMap;

    const DIM: &str = "minecraft:overworld";

    #[test]
    fn upstream_constants_match_atm10a_jar() {
        assert!(is_valid_id(MOD_ID));
        assert_eq!(POWERABLE_AREA_RADIUS, 80);
        assert_eq!(MAX_LINKS_PER_NODE, 6);
        assert_eq!(MAX_LINKS_PER_GENERATOR, 12);
        assert_eq!(FUEL_TO_POWER_RATIO, 16);
        assert_eq!(MAX_NODES_IN_NETWORK, 64);
        assert_eq!(MAX_LINK_LENGTH, 512.0);
        assert_eq!(KITCHEN_SINK_CAPACITY_MB, 3_000);
        assert_eq!(BASIN_CAPACITY_MB, 1_000);
        assert_eq!(BATH_CAPACITY_MB, 10_000);
        assert_eq!(TOILET_CAPACITY_MB, 1_000);
        assert_eq!(MAX_MAILBOXES_PER_PLAYER, 16);
        assert_eq!(MAILBOX_SLOTS_DEFAULT, 9);
        assert_eq!(POST_BOX_SLOTS, 6);
        assert_eq!(DELIVERY_QUEUE_SIZE, 32);
        assert_eq!(RECYCLE_PROCESSING_TICKS, 10);
        assert_eq!(RECYCLE_MAX_XP_LEVELS, 5);
        assert_eq!(TRAMPOLINE_MAX_BOUNCE_HEIGHT, 8.0);
        assert_eq!(DOORBELL_MAX_NAME_LENGTH, 32);
    }

    #[test]
    fn food_stats_match_moditems_bytecode() {
        assert_eq!(FOODS.len(), 9);
        let pizza = food_spec("refurbished_furniture:meatlovers_pizza_slice").unwrap();
        assert_eq!(pizza.nutrition, 8);
        assert!((pizza.saturation_points() - 12.8).abs() < 1e-4);
        assert_eq!(pizza.effect, Some(("minecraft:haste", 100)));

        let toast = food_spec("refurbished_furniture:toast").unwrap();
        assert_eq!(toast.nutrition, 1);
        assert!(toast.fast);
        assert!((toast.saturation_points() - 0.6).abs() < 1e-4);
    }

    #[test]
    fn block_classifiers_and_container_slot_counts() {
        assert!(is_generator("refurbished_furniture:light_electricity_generator"));
        assert!(is_stove("refurbished_furniture:dark_stove"));
        assert!(is_sittable("refurbished_furniture:oak_chair"));
        assert!(is_sittable("refurbished_furniture:white_sofa"));
        assert!(is_sittable("refurbished_furniture:red_stool"));
        assert!(is_sittable("refurbished_furniture:oak_toilet"));
        assert!(is_trampoline("refurbished_furniture:blue_trampoline"));
        assert!(is_heat_source("refurbished_furniture:light_stove"));
        assert!(is_heat_source("minecraft:campfire"));
        assert!(!is_heat_source("minecraft:oak_planks"));

        assert_eq!(container_slot_count("refurbished_furniture:oak_crate"), Some(27));
        assert_eq!(container_slot_count("refurbished_furniture:blue_cooler"), Some(9));
        assert_eq!(container_slot_count("refurbished_furniture:oak_storage_jar"), Some(18));
        assert_eq!(container_slot_count("refurbished_furniture:workbench"), Some(12));
        assert_eq!(container_slot_count("refurbished_furniture:post_box"), Some(6));
        assert_eq!(container_slot_count("refurbished_furniture:recycle_bin"), Some(3));
        assert_eq!(container_slot_count("refurbished_furniture:light_toaster"), Some(2));
        assert_eq!(container_slot_count("refurbished_furniture:frying_pan"), Some(1));
        assert_eq!(fluid_capacity_mb("refurbished_furniture:oak_bath"), Some(10_000));
        assert_eq!(fluid_capacity_mb("refurbished_furniture:white_kitchen_sink"), Some(3_000));
        assert_eq!(fluid_capacity_mb("refurbished_furniture:oak_basin"), Some(1_000));
    }

    #[test]
    fn electricity_network_links_powers_and_depletes_fuel() {
        let mut net = ElectricityNetwork::new();
        let gen_pos = [0, 64, 0];
        let lamp = [4, 64, 0];
        net.ensure_node(DIM, gen_pos, NodeKind::Source);
        net.ensure_node(DIM, lamp, NodeKind::Module);

        assert_eq!(net.link(DIM, gen_pos, gen_pos), Err(LinkError::SamePosition));
        assert!(net.link(DIM, gen_pos, lamp).is_ok());
        assert_eq!(net.link(DIM, gen_pos, lamp), Err(LinkError::AlreadyLinked));
        assert!(!net.is_powered(DIM, lamp));

        // 1 stick = 100 burn ticks * 16 = 1600 energy ticks
        let added = net.add_fuel(DIM, gen_pos, vanilla_fuel_burn_ticks("minecraft:stick"));
        assert_eq!(added, 1600);
        assert!(net.is_powered(DIM, gen_pos));
        assert!(net.is_powered(DIM, lamp));

        // Deplete remaining energy
        for _ in 0..1599 {
            assert!(net.tick_dim(DIM).is_empty());
        }
        let changes = net.tick_dim(DIM);
        assert_eq!(changes.len(), 2);
        assert!(!net.is_powered(DIM, lamp));
    }

    #[test]
    fn lightswitch_gates_downstream_power() {
        let mut net = ElectricityNetwork::new();
        let gen_pos = [0, 64, 0];
        let sw = [2, 64, 0];
        let fan = [4, 64, 0];
        net.ensure_node(DIM, gen_pos, NodeKind::Source);
        net.ensure_node(DIM, sw, NodeKind::Switch);
        net.ensure_node(DIM, fan, NodeKind::Module);
        net.link(DIM, gen_pos, sw).unwrap();
        net.link(DIM, sw, fan).unwrap();
        net.add_fuel(DIM, gen_pos, 100);
        assert!(net.is_powered(DIM, fan));

        assert_eq!(net.toggle_enabled(DIM, sw), Some(false));
        assert!(net.is_powered(DIM, sw));
        assert!(!net.is_powered(DIM, fan));

        assert_eq!(net.toggle_enabled(DIM, sw), Some(true));
        assert!(net.is_powered(DIM, fan));
    }

    #[test]
    fn electricity_enforces_radius_degree_and_overload() {
        let mut net = ElectricityNetwork::new();
        let gen_pos = [0, 64, 0];
        net.ensure_node(DIM, gen_pos, NodeKind::Source);
        let far = [POWERABLE_AREA_RADIUS + 1, 64, 0];
        net.ensure_node(DIM, far, NodeKind::Module);
        assert!(matches!(net.link(DIM, gen_pos, far), Err(LinkError::TooFar(_))));

        // Test max_links_per_generator = 12
        for i in 1..=MAX_LINKS_PER_GENERATOR {
            let p = [i as i32, 64, 0];
            net.ensure_node(DIM, p, NodeKind::Module);
            net.link(DIM, gen_pos, p).unwrap();
        }
        let extra = [20, 64, 0];
        net.ensure_node(DIM, extra, NodeKind::Module);
        assert_eq!(net.link(DIM, gen_pos, extra), Err(LinkError::NodeLinkLimitReached(gen_pos)));

        // Test overload when reachable modules exceed max_nodes_in_network
        let mut small = ElectricityNetwork::new();
        small.max_nodes_in_network = 2;
        small.ensure_node(DIM, [0, 64, 0], NodeKind::Source);
        small.ensure_node(DIM, [1, 64, 0], NodeKind::Module);
        small.ensure_node(DIM, [2, 64, 0], NodeKind::Module);
        small.ensure_node(DIM, [3, 64, 0], NodeKind::Module);
        small.link(DIM, [0, 64, 0], [1, 64, 0]).unwrap();
        small.link(DIM, [1, 64, 0], [2, 64, 0]).unwrap();
        small.link(DIM, [2, 64, 0], [3, 64, 0]).unwrap();
        small.add_fuel(DIM, [0, 64, 0], 100);
        assert!(small.get(DIM, [0, 64, 0]).unwrap().overloaded);
        assert!(!small.is_powered(DIM, [1, 64, 0]));
    }

    #[test]
    fn generator_cannot_link_directly_to_another_generator() {
        let mut net = ElectricityNetwork::new();
        net.ensure_node(DIM, [0, 64, 0], NodeKind::Source);
        net.ensure_node(DIM, [4, 64, 0], NodeKind::Source);
        assert_eq!(net.link(DIM, [0, 64, 0], [4, 64, 0]), Err(LinkError::TwoSources));
    }

    #[test]
    fn recipe_parsers_handle_all_custom_json_shapes() {
        let wb_json = r#"{
            "type": "refurbished_furniture:workbench_constructing",
            "materials": [
                {"count": 3, "ingredient": {"item": "minecraft:oak_planks"}},
                {"count": 2, "ingredient": {"item": "minecraft:iron_ingot"}}
            ],
            "result": {"count": 1, "id": "refurbished_furniture:oak_basin"}
        }"#;
        let wb = parse_workbench_recipe("refurbished_furniture:oak_basin", wb_json).unwrap();
        assert_eq!(wb.materials.len(), 2);
        assert_eq!(wb.result_id, "refurbished_furniture:oak_basin");
        let mut inv = BTreeMap::new();
        inv.insert("minecraft:oak_planks".to_string(), 3);
        inv.insert("minecraft:iron_ingot".to_string(), 1);
        assert!(!can_craft_workbench(&wb, &inv));
        inv.insert("minecraft:iron_ingot".to_string(), 2);
        assert!(can_craft_workbench(&wb, &inv));

        let oven_json = r#"{"ingredient":{"item":"minecraft:potato"},"result":{"count":1,"id":"minecraft:baked_potato"},"time":200}"#;
        let oven = parse_simple_recipe("baked_potato", oven_json, 200).unwrap();
        assert_eq!(oven.time, 200);
        assert_eq!(oven.result_id, "minecraft:baked_potato");

        let comb_json = r#"{"ingredients":[{"item":"refurbished_furniture:bread_slice"},{"item":"refurbished_furniture:cheese"},{"item":"refurbished_furniture:bread_slice"}],"result":{"count":1,"id":"refurbished_furniture:cheese_sandwich"}}"#;
        let comb = parse_combining_recipe("cheese_sandwich", comb_json).unwrap();
        assert_eq!(comb.ingredients.len(), 3);
    }

    #[test]
    fn recycle_bin_and_cutting_board_and_processing_slot() {
        let mut bin = RecycleBinState::default();
        assert!(!bin.tick(true));
        for _ in 0..25 {
            bin.insert("minecraft:cobblestone");
        }
        let mut done = 0;
        for _ in 0..250 {
            if bin.tick(true) {
                done += 1;
            }
        }
        assert_eq!(done, 25);
        assert_eq!(bin.withdraw_xp(), 1); // 25 * 0.05 = 1.25 -> withdraws 1, keeps 0.25
        assert!((bin.stored_xp - 0.25).abs() < 1e-6);

        let mut board = CuttingBoardState::default();
        assert!(board.push("refurbished_furniture:bread_slice"));
        assert!(board.push("refurbished_furniture:cheese"));
        assert!(board.push("refurbished_furniture:bread_slice"));
        let comb = vec![CombiningRecipe {
            id: "s".into(),
            ingredients: vec![
                "refurbished_furniture:bread_slice".into(),
                "refurbished_furniture:cheese".into(),
                "refurbished_furniture:bread_slice".into(),
            ],
            result_id: "refurbished_furniture:cheese_sandwich".into(),
            result_count: 1,
        }];
        assert_eq!(board.try_combine(&comb), Some(("refurbished_furniture:cheese_sandwich".into(), 1)));
        assert!(board.stack.is_empty());

        let mut slot = ProcessingSlot::new("minecraft:potato", "minecraft:baked_potato", 1, 3);
        assert_eq!(slot.tick(), None);
        assert_eq!(slot.tick(), None);
        assert_eq!(slot.tick(), Some(("minecraft:baked_potato".into(), 1)));
    }

    #[test]
    fn mail_system_validates_limits_and_banned_items() {
        let mut mail = MailSystem::default();
        for i in 0..MAX_MAILBOXES_PER_PLAYER {
            mail.register_mailbox(1, format!("Box{i}"), DIM, [i as i32, 64, 0]).unwrap();
        }
        assert_eq!(mail.register_mailbox(1, "Overflow", DIM, [99, 64, 0]), Err(MailError::MailboxLimitReached));

        let bad = PackagePayload {
            sender: 2,
            sender_name: "Bob".into(),
            message: "hi".into(),
            items: vec![("minecraft:shulker_box".into(), 1)],
        };
        assert!(matches!(mail.send_to_name("Box0", bad), Err(MailError::BannedInventoryItem(_))));

        let good = PackagePayload {
            sender: 2,
            sender_name: "Bob".into(),
            message: "snacks".into(),
            items: vec![("refurbished_furniture:cheese_toastie".into(), 2)],
        };
        let pos = mail.send_to_name("box0", good).unwrap();
        assert_eq!(pos, [0, 64, 0]);
        assert!(mail.take_next(DIM, pos).is_some());
        assert!(mail.take_next(DIM, pos).is_none());
    }

    #[test]
    fn fluid_tank_seating_trampoline_and_tv_rules() {
        let mut bath = FluidTank::new(BATH_CAPACITY_MB);
        assert!(!bath.drain_bucket());
        assert!(bath.fill_bucket());
        assert_eq!(bath.water_mb, 1_000);
        assert!(bath.drain_bucket());
        assert_eq!(bath.water_mb, 0);

        let mut seats = SeatingRegistry::default();
        assert!(seats.sit(DIM, [0, 64, 0], 1));
        assert!(!seats.sit(DIM, [0, 64, 0], 2));
        assert!(seats.sit(DIM, [1, 64, 0], 1));
        assert_eq!(seats.occupant(DIM, [0, 64, 0]), None);
        assert_eq!(seats.seat_of(1), Some([1, 64, 0]));

        let v_low = trampoline_bounce_velocity(1.0, TRAMPOLINE_MAX_BOUNCE_HEIGHT);
        let v_high = trampoline_bounce_velocity(100.0, TRAMPOLINE_MAX_BOUNCE_HEIGHT);
        let v_cap = trampoline_bounce_velocity(TRAMPOLINE_MAX_BOUNCE_HEIGHT, TRAMPOLINE_MAX_BOUNCE_HEIGHT);
        assert!(v_high > v_low);
        assert!((v_high - v_cap).abs() < 1e-9);

        let mut tv = TelevisionState::default();
        assert_eq!(tv.current_name(true), "No Signal (Thunderstorm)");
        let first = tv.current_name(false);
        assert_ne!(tv.next_channel(), first);
    }

    #[test]
    fn active_state_property_matches_upstream_blockstates() {
        assert_eq!(active_state_property("refurbished_furniture:frying_pan"), Some("lit"));
        assert_eq!(active_state_property("refurbished_furniture:dark_electricity_generator"), Some("powered"));
        assert_eq!(active_state_property("refurbished_furniture:light_toaster"), Some("powered"));
        assert_eq!(active_state_property("refurbished_furniture:white_lamp"), Some("powered"));
        assert_eq!(active_state_property("refurbished_furniture:dark_ceiling_light"), Some("powered"));
        assert_eq!(active_state_property("refurbished_furniture:oak_dark_ceiling_fan"), Some("powered"));
        assert_eq!(active_state_property("refurbished_furniture:dark_lightswitch"), Some("powered"));
        assert_eq!(active_state_property("refurbished_furniture:computer"), Some("powered"));
        assert_eq!(active_state_property("refurbished_furniture:television"), Some("powered"));
        assert_eq!(active_state_property("refurbished_furniture:dark_stove"), None);
        assert_eq!(active_state_property("refurbished_furniture:oak_chair"), None);
    }

    #[test]
    fn workbench_craft_resolves_tags_across_multiple_stacks() {
        let wb_json = r#"{
            "type": "refurbished_furniture:workbench_constructing",
            "materials": [
                {"count": 5, "ingredient": {"tag": "minecraft:planks"}},
                {"count": 2, "ingredient": {"item": "minecraft:iron_ingot"}}
            ],
            "result": {"count": 1, "id": "refurbished_furniture:oak_table"}
        }"#;
        let wb = parse_workbench_recipe("refurbished_furniture:oak_table", wb_json).unwrap();
        let mut inv = BTreeMap::new();
        inv.insert("minecraft:oak_planks".to_string(), 3);
        inv.insert("minecraft:birch_planks".to_string(), 2);
        inv.insert("minecraft:iron_ingot".to_string(), 2);
        let plan = plan_workbench_craft(&wb, &inv, |tag| {
            if tag == "minecraft:planks" {
                vec!["minecraft:oak_planks".into(), "minecraft:birch_planks".into()]
            } else {
                vec![]
            }
        })
        .expect("should satisfy tag across oak + birch planks");
        assert_eq!(
            plan,
            vec![
                ("minecraft:oak_planks".to_string(), 3),
                ("minecraft:birch_planks".to_string(), 2),
                ("minecraft:iron_ingot".to_string(), 2),
            ]
        );
        inv.remove("minecraft:birch_planks");
        assert!(!can_craft_workbench_with(&wb, &inv, |_| vec!["minecraft:oak_planks".into()]));
    }

    #[test]
    fn electricity_remove_node_and_unlink_recompute_power() {
        let mut net = ElectricityNetwork::new();
        let g = [0, 100, 0];
        let n1 = [2, 100, 0];
        let n2 = [4, 100, 0];
        net.ensure_node(DIM, g, NodeKind::Source);
        net.ensure_node(DIM, n1, NodeKind::Module);
        net.ensure_node(DIM, n2, NodeKind::Module);
        net.link(DIM, g, n1).unwrap();
        net.link(DIM, n1, n2).unwrap();
        net.add_fuel(DIM, g, 100);
        assert!(net.is_powered(DIM, n2));

        net.remove_node(DIM, n1);
        assert!(!net.is_powered(DIM, n2));
        assert_eq!(net.link_count(), 0);
        assert!(net.is_powered(DIM, g));
    }

    #[test]
    fn cutting_board_capacity_and_slicing_and_recycle_xp_cap() {
        let mut board = CuttingBoardState::default();
        for _ in 0..5 {
            assert!(board.push("minecraft:bread"));
        }
        assert!(!board.push("minecraft:bread"));
        let slice = vec![SimpleRecipe {
            id: "bread_slice".into(),
            ingredient: "minecraft:bread".into(),
            result_id: "refurbished_furniture:bread_slice".into(),
            result_count: 6,
            time: 1,
        }];
        assert_eq!(board.try_slice(&slice), Some(("refurbished_furniture:bread_slice".into(), 6)));
        assert_eq!(board.stack.len(), 4);

        let mut bin = RecycleBinState::default();
        for _ in 0..2000 {
            bin.insert("minecraft:dirt");
        }
        for _ in 0..20000 {
            bin.tick(true);
        }
        assert!((bin.stored_xp - total_xp_for_level(RECYCLE_MAX_XP_LEVELS)).abs() < 1e-6);
    }
}
