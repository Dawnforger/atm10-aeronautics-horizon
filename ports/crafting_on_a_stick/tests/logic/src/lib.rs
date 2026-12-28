#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::{
        self, AnvilDamageOutcome, AnvilTier, DeterministicRng, StationKind, WheelType,
        ANVIL_BREAK_CHANCE, ANVIL_KEEP_IDS, CRAFTING_GRID_SLOTS, MOD_ID, STICKS,
    };

    #[test]
    fn smoke_mod_id_valid() {
        assert!(rules::is_valid_id(MOD_ID));
        assert!(!rules::is_valid_id(""));
        assert!(!rules::is_valid_id("CraftingOnAStick"));
        assert!(!rules::is_valid_id("bad id"));
    }

    #[test]
    fn stick_table_has_all_nine_unique_items() {
        assert_eq!(STICKS.len(), 9);
        for (i, a) in STICKS.iter().enumerate() {
            assert!(rules::is_valid_id(a.item_id));
            assert!(a.item_id.starts_with("crafting_on_a_stick:"));
            assert_eq!(rules::lookup_stick(a.item_id), Some(a));
            for b in &STICKS[i + 1..] {
                assert_ne!(a.item_id, b.item_id);
                assert_ne!(a.path, b.path);
            }
        }
    }

    #[test]
    fn only_crafting_table_stores_items() {
        for def in STICKS {
            if def.station == StationKind::CraftingTable {
                assert!(def.stores_items);
            } else {
                assert!(!def.stores_items);
            }
        }
        assert_eq!(CRAFTING_GRID_SLOTS, 9);
    }

    #[test]
    fn anvil_tiers_share_keep_list_and_wheel_rep() {
        for id in ANVIL_KEEP_IDS {
            let def = rules::lookup_stick(id).expect("anvil stick present");
            assert_eq!(def.menu_id, "minecraft:anvil");
            assert_eq!(def.wheel_rep, "crafting_on_a_stick:anvil");
            assert_eq!(def.keep_ids, &ANVIL_KEEP_IDS);
            assert!(def.anvil_tier.is_some());
        }
        assert_eq!(
            AnvilTier::Intact.degraded_item_id(),
            Some("crafting_on_a_stick:chipped_anvil")
        );
        assert_eq!(
            AnvilTier::Chipped.degraded_item_id(),
            Some("crafting_on_a_stick:damaged_anvil")
        );
        assert_eq!(AnvilTier::Damaged.degraded_item_id(), None);
    }

    #[test]
    fn resolve_station_arg_accepts_full_path_and_vanilla() {
        assert_eq!(
            rules::resolve_station_arg("crafting_on_a_stick:loom").map(|d| d.path),
            Some("loom")
        );
        assert_eq!(
            rules::resolve_station_arg("stonecutter").map(|d| d.menu_id),
            Some("minecraft:stonecutter")
        );
        assert_eq!(
            rules::resolve_station_arg("minecraft:smithing_table").map(|d| d.menu_id),
            Some("minecraft:smithing")
        );
        assert!(rules::resolve_station_arg("minecraft:furnace").is_none());
    }

    #[test]
    fn anvil_damage_respects_creative_and_chance_threshold() {
        let inv = ["crafting_on_a_stick:anvil"];
        assert_eq!(
            rules::anvil_damage_plan(&inv, true, 0.0),
            AnvilDamageOutcome::NoDamage
        );
        assert_eq!(
            rules::anvil_damage_plan(&inv, false, ANVIL_BREAK_CHANCE),
            AnvilDamageOutcome::NoDamage
        );
        assert_eq!(
            rules::anvil_damage_plan(&inv, false, 0.99),
            AnvilDamageOutcome::NoDamage
        );
        assert_eq!(
            rules::anvil_damage_plan(&inv, false, -0.1),
            AnvilDamageOutcome::NoDamage
        );
        assert_eq!(
            rules::anvil_damage_plan(&inv, false, 1.0),
            AnvilDamageOutcome::NoDamage
        );
    }

    #[test]
    fn anvil_damage_prioritizes_damaged_then_chipped_then_intact() {
        let inv = [
            "crafting_on_a_stick:anvil",
            "minecraft:stick",
            "crafting_on_a_stick:chipped_anvil",
            "crafting_on_a_stick:damaged_anvil",
        ];
        let o1 = rules::anvil_damage_plan(&inv, false, 0.01);
        assert_eq!(o1, AnvilDamageOutcome::Broken { slot: 3 });
        assert_eq!(o1.sound_id(), "minecraft:block.anvil.destroy");

        let inv2 = [
            "crafting_on_a_stick:anvil",
            "crafting_on_a_stick:chipped_anvil",
        ];
        let o2 = rules::anvil_damage_plan(&inv2, false, 0.05);
        assert_eq!(
            o2,
            AnvilDamageOutcome::Degraded {
                slot: 1,
                new_item_id: "crafting_on_a_stick:damaged_anvil"
            }
        );
        assert_eq!(o2.sound_id(), "minecraft:block.anvil.use");

        let inv3 = ["minecraft:cobblestone", "crafting_on_a_stick:anvil"];
        let o3 = rules::anvil_damage_plan(&inv3, false, 0.119);
        assert_eq!(
            o3,
            AnvilDamageOutcome::Degraded {
                slot: 1,
                new_item_id: "crafting_on_a_stick:chipped_anvil"
            }
        );
        assert_eq!(o3.sound_id(), "minecraft:block.anvil.use");

        assert_eq!(
            rules::anvil_damage_plan(&["minecraft:stick"], false, 0.0),
            AnvilDamageOutcome::NoAnvilFound
        );
    }

    #[test]
    fn dedup_wheel_entries_collapses_anvils_and_preserves_order() {
        let inv = [
            "minecraft:dirt",
            "crafting_on_a_stick:loom",
            "crafting_on_a_stick:damaged_anvil",
            "crafting_on_a_stick:loom",
            "crafting_on_a_stick:anvil",
            "crafting_on_a_stick:stonecutter",
            "crafting_on_a_stick:chipped_anvil",
        ];
        let entries: Vec<&str> = rules::dedup_wheel_entries(&inv)
            .into_iter()
            .map(|d| d.item_id)
            .collect();
        assert_eq!(
            entries,
            vec![
                "crafting_on_a_stick:loom",
                "crafting_on_a_stick:anvil",
                "crafting_on_a_stick:stonecutter",
            ]
        );
    }

    #[test]
    fn find_matching_inventory_slot_matches_any_anvil_tier() {
        let inv = ["minecraft:stick", "crafting_on_a_stick:chipped_anvil"];
        let found = rules::find_matching_inventory_slot(&inv, "crafting_on_a_stick:anvil")
            .expect("should match chipped anvil");
        assert_eq!(found.0, 1);
        assert_eq!(found.1.item_id, "crafting_on_a_stick:chipped_anvil");
        assert!(rules::find_matching_inventory_slot(&inv, "crafting_on_a_stick:loom").is_none());
    }

    #[test]
    fn should_store_item_id_blocks_nested_containers_and_self() {
        assert!(rules::should_store_item_id("minecraft:oak_planks"));
        assert!(rules::should_store_item_id("minecraft:diamond"));
        assert!(!rules::should_store_item_id(""));
        assert!(!rules::should_store_item_id("crafting_on_a_stick:crafting_table"));
        assert!(!rules::should_store_item_id("minecraft:shulker_box"));
        assert!(!rules::should_store_item_id("minecraft:red_shulker_box"));
        assert!(!rules::should_store_item_id("minecraft:bundle"));
        assert!(!rules::should_store_item_id("minecraft:red_bundle"));
    }

    #[test]
    fn round_wheel_geometry_and_hit_testing() {
        let center = [100.0, 100.0];
        let pos = rules::round_wheel_positions(4, center, 50.0);
        assert_eq!(pos.len(), 4);
        assert!((pos[0][0] - 100.0).abs() < 0.01 && (pos[0][1] - 50.0).abs() < 0.01); // top
        assert!((pos[1][0] - 150.0).abs() < 0.01 && (pos[1][1] - 100.0).abs() < 0.01); // right
        assert!((pos[2][0] - 100.0).abs() < 0.01 && (pos[2][1] - 150.0).abs() < 0.01); // bottom
        assert!((pos[3][0] - 50.0).abs() < 0.01 && (pos[3][1] - 100.0).abs() < 0.01); // left

        assert_eq!(rules::round_wheel_hit(4, center, 15.0, 80.0, [100.0, 100.0]), None);
        assert_eq!(rules::round_wheel_hit(4, center, 15.0, 80.0, [100.0, 10.0]), None);
        assert_eq!(rules::round_wheel_hit(4, center, 15.0, 80.0, [100.0, 50.0]), Some(0));
        assert_eq!(rules::round_wheel_hit(4, center, 15.0, 80.0, [150.0, 100.0]), Some(1));
        assert_eq!(rules::round_wheel_hit(4, center, 15.0, 80.0, [100.0, 150.0]), Some(2));
        assert_eq!(rules::round_wheel_hit(4, center, 15.0, 80.0, [50.0, 100.0]), Some(3));
        assert_eq!(rules::round_wheel_hit(0, center, 15.0, 80.0, [100.0, 50.0]), None);
    }

    #[test]
    fn list_wheel_geometry_and_hit_testing() {
        let center = [200.0, 150.0];
        let rects = rules::list_wheel_rects(3, center, 120.0, 20.0, 4.0);
        assert_eq!(rects.len(), 3);
        // Hit middle row directly at center.
        assert_eq!(rules::list_wheel_hit(3, center, 120.0, 20.0, 4.0, center), Some(1));
        assert_eq!(rules::list_wheel_hit(3, center, 120.0, 20.0, 4.0, [200.0, 126.0]), Some(0));
        assert_eq!(rules::list_wheel_hit(3, center, 120.0, 20.0, 4.0, [200.0, 174.0]), Some(2));
        assert_eq!(rules::list_wheel_hit(3, center, 120.0, 20.0, 4.0, [0.0, 0.0]), None);
    }

    #[test]
    fn open_payload_codec_validates_strictly() {
        for def in STICKS {
            let enc = rules::encode_open_payload(def.item_id).unwrap();
            assert_eq!(rules::decode_open_payload(&enc).map(|d| d.item_id), Some(def.item_id));
        }
        assert!(rules::encode_open_payload("").is_none());
        assert!(rules::encode_open_payload("BAD ID").is_none());
        assert!(rules::decode_open_payload(&[]).is_none());
        assert!(rules::decode_open_payload(&[2, 1, b'a']).is_none()); // wrong version
        assert!(rules::decode_open_payload(&[1, 5, b'a', b'b']).is_none()); // truncated
        let unknown = rules::encode_open_payload("minecraft:stick").unwrap();
        assert!(rules::decode_open_payload(&unknown).is_none());
    }

    #[test]
    fn wheel_type_parsing_and_rng_determinism() {
        assert_eq!(WheelType::from_choice_index(0), WheelType::Round);
        assert_eq!(WheelType::from_choice_index(1), WheelType::List);
        assert_eq!(WheelType::from_choice_index(99), WheelType::Round);
        assert_eq!(WheelType::from_name("list"), WheelType::List);
        assert_eq!(WheelType::from_name("round"), WheelType::Round);
        assert_eq!(WheelType::from_name("unknown"), WheelType::Round);

        let mut a = DeterministicRng::new(0);
        let mut b = DeterministicRng::new(0);
        for _ in 0..50 {
            let va = a.next_f32();
            let vb = b.next_f32();
            assert_eq!(va.to_bits(), vb.to_bits());
            assert!((0.0..1.0).contains(&va));
        }
    }

    #[test]
    fn status_summary_contains_key_fields() {
        let s = rules::format_status_summary(true, 3, WheelType::List);
        assert!(s.contains("9 items registered"));
        assert!(s.contains("3 unique station(s)"));
        assert!(s.contains("store_items=true"));
        assert!(s.contains("wheel_type=list"));
    }
}
