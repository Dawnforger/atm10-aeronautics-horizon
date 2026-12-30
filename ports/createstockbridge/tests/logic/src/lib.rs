#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::{
        self, BridgeNetwork, BridgePos, BridgeState, DEFAULT_PRIORITY, EXTRACT_SLOTS,
        IDLE_POWER_USAGE, INSERT_SLOTS, LAZY_TICK_RATE, MAX_ADDRESS_LEN, MAX_REDSTONE_POWER,
        SYNC_INTERVAL_TICKS, TOTAL_SLOTS,
    };
    use std::collections::BTreeMap;

    #[test]
    fn constants_match_upstream_bytecode() {
        assert_eq!(DEFAULT_PRIORITY, 100);
        assert_eq!(IDLE_POWER_USAGE, 4.0);
        assert_eq!(LAZY_TICK_RATE, 10);
        assert_eq!(SYNC_INTERVAL_TICKS, 20);
        assert_eq!(INSERT_SLOTS, 9);
        assert_eq!(EXTRACT_SLOTS, 9);
        assert_eq!(TOTAL_SLOTS, 18);
        assert_eq!(MAX_REDSTONE_POWER, 15);
    }

    #[test]
    fn id_validation_and_address_sanitization() {
        assert!(rules::is_valid_id(rules::MOD_ID));
        assert!(rules::is_valid_id(rules::AE_BRIDGE_BLOCK));
        assert!(rules::is_valid_id(rules::REQUEST_PATTERN_ITEM));
        assert!(!rules::is_valid_id(""));
        assert!(!rules::is_valid_id("UPPER"));
        assert!(!rules::is_valid_id("has space"));

        assert_eq!(rules::sanitize_address("  frogport_1  "), "frogport_1");
        let long = "a".repeat(MAX_ADDRESS_LEN + 25);
        assert_eq!(rules::sanitize_address(&long).len(), MAX_ADDRESS_LEN);
    }

    #[test]
    fn sync_tick_staggers_by_block_pos_hash() {
        let pos = [12, 64, -7];
        let hits: Vec<i64> = (0..40).filter(|&t| rules::should_sync_tick(t, pos)).collect();
        assert_eq!(hits.len(), 2);
        assert_eq!(hits[1] - hits[0], 20);

        let expected = i64::from(rules::pos_hash(pos).wrapping_abs() % 20);
        assert_eq!(hits[0], expected);
    }

    #[test]
    fn clamp_request_amount_enforces_nine_stack_cap_and_stock() {
        // 64 * 9 = 576 max per call
        assert_eq!(rules::clamp_request_amount(1000, 64, 5000), 576);
        assert_eq!(rules::clamp_request_amount(300, 64, 120), 120);
        assert_eq!(rules::clamp_request_amount(100, 16, 500), 100);
        assert_eq!(rules::clamp_request_amount(200, 16, 500), 144); // 16 * 9
        assert_eq!(rules::clamp_request_amount(10, 1, 50), 9); // 1 * 9
        assert_eq!(rules::clamp_request_amount(0, 64, 500), 0);
        assert_eq!(rules::clamp_request_amount(-5, 64, 500), 0);
        assert_eq!(rules::clamp_request_amount(10, 64, 0), 0);
    }

    #[test]
    fn redstone_power_controls_powered_flag_and_packager_cutoff() {
        let mut st = BridgeState::default();
        assert!(!st.is_powered());
        assert!(st.is_packager_enabled());

        st.set_redstone_power(1);
        assert!(st.is_powered());
        assert!(st.is_packager_enabled());

        st.set_redstone_power(14);
        assert!(st.is_powered());
        assert!(st.is_packager_enabled());

        st.set_redstone_power(15);
        assert!(st.is_powered());
        assert!(!st.is_packager_enabled());

        st.set_redstone_power(200);
        assert_eq!(st.redstone_power, 15);
    }

    #[test]
    fn inventory_insert_extract_and_slot_ranges() {
        let mut inv = rules::StockBridgeInventory::default();
        assert!(inv.is_insert_empty());
        assert!(inv.has_extract_space());
        assert!(rules::StockBridgeInventory::is_insert_slot(0));
        assert!(rules::StockBridgeInventory::is_insert_slot(8));
        assert!(!rules::StockBridgeInventory::is_insert_slot(9));
        assert!(rules::StockBridgeInventory::is_extract_slot(9));
        assert!(rules::StockBridgeInventory::is_extract_slot(17));
        assert!(!rules::StockBridgeInventory::is_extract_slot(18));

        assert_eq!(inv.push_insert("minecraft:iron_ingot", 100, 64), 0);
        assert!(!inv.is_insert_empty());
        assert_eq!(inv.insert_used(), 2);
        let drained = inv.drain_insert();
        assert_eq!(drained.len(), 2);
        assert_eq!(drained[0].count + drained[1].count, 100);
        assert!(inv.is_insert_empty());

        // Fill all 9 extract slots with single unstackables
        for i in 0..EXTRACT_SLOTS {
            assert_eq!(inv.push_extract(&format!("minecraft:item_{i}"), 1, 1), 0);
        }
        assert!(!inv.has_extract_space());
        assert_eq!(inv.push_extract("minecraft:diamond", 1, 64), 1);
    }

    #[test]
    fn push_pattern_and_sync_tick_dispatch_and_remove_zeros() {
        let mut st = BridgeState::new(42);
        st.set_address("factory_a");
        assert!(st.push_pattern("minecraft:iron_ingot", &[32, 600]));
        assert!(!st.push_pattern("minecraft:iron_ingot", &[0, -1]));
        assert!(!st.push_pattern("BAD ID", &[10]));
        assert_eq!(st.item_requests.get("minecraft:iron_ingot"), Some(&632));

        let mut stock = BTreeMap::new();
        stock.insert("minecraft:iron_ingot".to_owned(), 1000);
        let dispatched = st.process_sync_tick(&stock, |_| 64);
        assert_eq!(dispatched.len(), 1);
        assert_eq!(dispatched[0].count, 576); // clamped to 64 * 9
        assert_eq!(dispatched[0].address, "factory_a");
        assert_eq!(st.item_requests.get("minecraft:iron_ingot"), Some(&56));
        assert!(st.take_pulse());
        assert!(!st.take_pulse());

        // Second sync tick clears the remainder and removes zero entry.
        let dispatched2 = st.process_sync_tick(&stock, |_| 64);
        assert_eq!(dispatched2.len(), 1);
        assert_eq!(dispatched2[0].count, 56);
        assert!(st.item_requests.is_empty());
        assert_eq!(st.available_patterns(), vec!["minecraft:iron_ingot"]);
    }

    #[test]
    fn prepare_packages_batches_matching_address_and_order_only() {
        let mut st = BridgeState::default();
        // Occupy 7 of 9 extract slots -> only 2 free slots remain.
        for i in 0..7 {
            st.inventory.push_extract(&format!("minecraft:slot_{i}"), 1, 1);
        }
        let reqs = vec![
            rules::PackagingRequest::new("minecraft:iron_ingot", 16, "addr_a", 7),
            rules::PackagingRequest::new("minecraft:gold_ingot", 8, "addr_a", 7),
            rules::PackagingRequest::new("minecraft:copper_ingot", 8, "addr_a", 7), // no slot left
        ];
        assert_eq!(st.prepare_packages(&reqs).len(), 2);

        // Address / orderId mismatch stops batching immediately.
        let st2 = BridgeState::default();
        let mixed = vec![
            rules::PackagingRequest::new("minecraft:iron_ingot", 16, "addr_a", 7),
            rules::PackagingRequest::new("minecraft:gold_ingot", 8, "addr_b", 7),
            rules::PackagingRequest::new("minecraft:copper_ingot", 8, "addr_a", 7),
        ];
        assert_eq!(st2.prepare_packages(&mixed).len(), 1);

        let mixed_order = vec![
            rules::PackagingRequest::new("minecraft:iron_ingot", 16, "addr_a", 7),
            rules::PackagingRequest::new("minecraft:gold_ingot", 8, "addr_a", 8),
        ];
        assert_eq!(st2.prepare_packages(&mixed_order).len(), 1);
    }

    #[test]
    fn create_request_respects_online_redstone_and_stock() {
        let mut st = BridgeState::default();
        st.ingest_local_stock("minecraft:redstone", 30);
        let req = st.process_create_request("minecraft:redstone", 64, "out", 9).unwrap();
        assert_eq!(req.count, 30);
        assert_eq!(req.address, "out");
        assert_eq!(req.order_id, 9);

        st.set_redstone_power(15);
        assert!(st.process_create_request("minecraft:redstone", 10, "out", 9).is_none());

        st.set_redstone_power(0);
        st.online = false;
        assert!(st.process_create_request("minecraft:redstone", 10, "out", 9).is_none());
        assert_eq!(st.idle_power_usage(), 0.0);
        st.online = true;
        assert_eq!(st.idle_power_usage(), 4.0);
    }

    #[test]
    fn network_aggregates_peers_skips_self_and_fulfills_by_priority() {
        let freq = rules::derive_freq_id("minecraft:overworld", [0, 64, 0]);
        assert_ne!(freq, 0);
        let formatted = rules::format_uuid(freq);
        assert_eq!(rules::parse_freq_id(&formatted), Some(freq));

        let mut net = BridgeNetwork::new();
        let p_a = BridgePos::new("minecraft:overworld", [0, 64, 0]);
        let p_b = BridgePos::new("minecraft:overworld", [10, 64, 0]);
        let p_c = BridgePos::new("minecraft:overworld", [20, 64, 0]);

        let mut a = BridgeState::new(freq);
        a.ingest_local_stock("minecraft:iron_ingot", 999);
        let mut b = BridgeState::new(freq);
        b.set_priority(50);
        b.ingest_local_stock("minecraft:iron_ingot", 40);
        let mut c = BridgeState::new(freq);
        c.set_priority(200);
        c.ingest_local_stock("minecraft:iron_ingot", 60);

        net.upsert(p_a.clone(), a);
        net.upsert(p_b.clone(), b);
        net.upsert(p_c.clone(), c);

        // Summary for A skips A itself: sees B (40) + C (60) = 100 from 2 links.
        let summary = net.aggregate_summary(freq, &p_a);
        assert_eq!(summary.contributing_links, 2);
        assert_eq!(summary.items.get("minecraft:iron_ingot"), Some(&100));

        // Fulfill 80 iron: pulls 60 from higher-priority C first, then 20 from B.
        let got = net.fulfill_requests(
            &p_a,
            freq,
            &[rules::PackagingRequest::new("minecraft:iron_ingot", 80, "", 0)],
        );
        assert_eq!(got, vec![("minecraft:iron_ingot".to_owned(), 80)]);
        assert_eq!(net.get(&p_c).unwrap().local_stock.get("minecraft:iron_ingot"), None);
        assert_eq!(net.get(&p_b).unwrap().local_stock.get("minecraft:iron_ingot"), Some(&20));
    }

    #[test]
    fn disabled_or_different_freq_bridge_excluded_from_summary() {
        let mut net = BridgeNetwork::new();
        let p1 = BridgePos::new("minecraft:overworld", [0, 64, 0]);
        let p2 = BridgePos::new("minecraft:overworld", [2, 64, 0]);
        let p3 = BridgePos::new("minecraft:overworld", [4, 64, 0]);

        let mut b1 = BridgeState::new(10);
        b1.set_redstone_power(15);
        b1.ingest_local_stock("minecraft:gold_ingot", 100);

        let mut b2 = BridgeState::new(99);
        b2.ingest_local_stock("minecraft:gold_ingot", 100);

        let b3 = BridgeState::new(10);
        net.upsert(p1, b1);
        net.upsert(p2, b2);
        net.upsert(p3.clone(), b3);

        let summary = net.aggregate_summary(10, &p3);
        assert_eq!(summary.contributing_links, 0);
        assert!(summary.items.is_empty());
    }

    #[test]
    fn conditional_data_pack_files_require_both_ae2_and_create() {
        assert!(rules::conditional_data_pack_files(false, false).is_empty());
        assert!(rules::conditional_data_pack_files(true, false).is_empty());
        assert!(rules::conditional_data_pack_files(false, true).is_empty());

        let files = rules::conditional_data_pack_files(true, true);
        assert_eq!(files.len(), 2);
        assert_eq!(files[0].0, rules::AE_BRIDGE_RECIPE_KEY);
        assert_eq!(files[1].0, rules::AE_BRIDGE_ADVANCEMENT_KEY);

        let recipe = String::from_utf8(files[0].1.clone()).unwrap();
        assert!(recipe.contains("\"bsb\""));
        assert!(recipe.contains("\"eIe\""));
        assert!(recipe.contains("\"iti\""));
        assert!(recipe.contains("\"I\": \"ae2:interface\""));
        assert!(recipe.contains("\"s\": \"create:stock_link\""));
        assert!(recipe.contains("\"b\": \"#c:plates/brass\""));

        let adv = String::from_utf8(files[1].1.clone()).unwrap();
        assert!(adv.contains("\"recipes\": \"createstockbridge:ae_bridge\""));
        assert!(adv.contains("\"recipes\": [\n      \"createstockbridge:ae_bridge\"\n    ]"));
    }

    #[test]
    fn remove_at_pos_matching_prefers_exact_freq_and_handles_unique_pos() {
        let mut net = BridgeNetwork::new();
        let ow = BridgePos::new("minecraft:overworld", [5, 100, 5]);
        let nether = BridgePos::new("minecraft:the_nether", [5, 100, 5]);
        net.upsert(ow.clone(), BridgeState::new(11));
        net.upsert(nether.clone(), BridgeState::new(22));

        // Exact frequency match removes only the matching dimension's bridge.
        assert_eq!(net.remove_at_pos_matching([5, 100, 5], 11), 1);
        assert!(net.get(&ow).is_none());
        assert!(net.get(&nether).is_some());

        // Single remaining entry at pos is removed even if freq differs.
        assert_eq!(net.remove_at_pos_matching([5, 100, 5], 999), 1);
        assert_eq!(net.bridge_count(), 0);
    }

    #[test]
    fn extract_buffer_merges_partial_stacks_and_returns_overflow() {
        let mut inv = rules::StockBridgeInventory::default();
        assert_eq!(inv.push_extract("minecraft:iron_ingot", 30, 64), 0);
        assert_eq!(inv.extract_used(), 1);
        assert_eq!(inv.push_extract("minecraft:iron_ingot", 50, 64), 0);
        assert_eq!(inv.extract_used(), 2);
        assert_eq!(inv.extract[0].as_ref().unwrap().count, 64);
        assert_eq!(inv.extract[1].as_ref().unwrap().count, 16);

        // Parse freq edge cases
        assert_eq!(rules::parse_freq_id(""), None);
        assert_eq!(rules::parse_freq_id("not-a-uuid"), None);
        assert_eq!(rules::parse_freq_id("12345"), Some(12345));
    }
}
