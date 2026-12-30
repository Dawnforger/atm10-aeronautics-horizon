#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn ids_and_config_validation() {
        assert!(is_valid_id(MOD_ID));
        assert!(is_valid_id(REQUESTER_BLOCK));
        assert!(is_valid_id(REQUESTER_TERMINAL_ITEM));
        assert!(is_valid_id(WIRELESS_REQUESTER_TERMINAL_ITEM));
        assert!(is_valid_id(EXPORTED_REQUESTS_COMPONENT));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("Bad:ID"));
        assert!(!is_valid_id("has space"));

        let cfg = Config {
            requests: 0,
            idle_energy: -3.0,
            require_channel: false,
        }
        .validated();
        assert_eq!(cfg.requests, MIN_REQUEST_SLOTS);
        assert_eq!(cfg.idle_energy, DEFAULT_IDLE_ENERGY);
        assert!(!cfg.require_channel);

        let too_big = Config {
            requests: 999,
            idle_energy: f64::NAN,
            require_channel: true,
        }
        .validated();
        assert_eq!(too_big.requests, MAX_REQUEST_SLOTS);
        assert_eq!(too_big.idle_energy, DEFAULT_IDLE_ENERGY);
        assert!(too_big.require_channel);
    }

    #[test]
    fn facing_with_vertical_spin_rules() {
        assert_eq!(apply_vertical_spin(Facing::North, 3), (Facing::North, 0));
        assert_eq!(apply_vertical_spin(Facing::East, 2), (Facing::East, 0));
        assert_eq!(apply_vertical_spin(Facing::South, 1), (Facing::South, 0));
        assert_eq!(apply_vertical_spin(Facing::West, 7), (Facing::West, 0));
        assert_eq!(apply_vertical_spin(Facing::Up, 5), (Facing::Up, 1));
        assert_eq!(apply_vertical_spin(Facing::Down, 6), (Facing::Down, 2));
        for f in [
            Facing::North,
            Facing::East,
            Facing::South,
            Facing::West,
            Facing::Up,
            Facing::Down,
        ] {
            assert_eq!(Facing::parse(f.as_str()), Some(f));
        }
        assert_eq!(Facing::parse("sideways"), None);
    }

    #[test]
    fn request_status_translation_locking_and_serialization() {
        assert_eq!(RequestStatus::Idle.translate_to_client(), RequestStatus::Idle);
        assert_eq!(RequestStatus::Request.translate_to_client(), RequestStatus::Idle);
        assert_eq!(RequestStatus::Plan.translate_to_client(), RequestStatus::Idle);
        assert_eq!(RequestStatus::Missing.translate_to_client(), RequestStatus::Missing);
        assert_eq!(RequestStatus::Cpu.translate_to_client(), RequestStatus::Cpu);
        assert_eq!(RequestStatus::Link.translate_to_client(), RequestStatus::Link);
        assert_eq!(RequestStatus::Export.translate_to_client(), RequestStatus::Export);

        assert!(RequestStatus::Link.locks_request());
        assert!(RequestStatus::Export.locks_request());
        assert!(!RequestStatus::Idle.locks_request());
        assert!(!RequestStatus::Plan.locks_request());
        assert!(!RequestStatus::Missing.locks_request());
        assert!(!RequestStatus::Cpu.locks_request());

        for id in 0..=6 {
            let s = RequestStatus::from_id(id);
            assert_eq!(RequestStatus::parse(s.as_str()), Some(s));
        }
        assert_eq!(RequestStatus::from_id(99), RequestStatus::Idle);
        assert_eq!(RequestStatus::Link.color_label(), "yellow");
        assert_eq!(RequestStatus::Export.color_label(), "purple");
        assert_eq!(RequestStatus::Missing.color_label(), "red");
    }

    #[test]
    fn submit_error_cpu_classification() {
        assert!(SubmitError::NoCpuFound.is_cpu_error());
        assert!(SubmitError::NoSuitableCpuFound.is_cpu_error());
        assert!(SubmitError::CpuBusy.is_cpu_error());
        assert!(SubmitError::CpuOffline.is_cpu_error());
        assert!(SubmitError::CpuTooSmall.is_cpu_error());
        assert!(!SubmitError::Other.is_cpu_error());
    }

    #[test]
    fn request_edit_reset_and_component_round_trip() {
        let mut req = Request::default();
        assert!(!req.is_requesting());
        assert_eq!(req.update_key(Some("INVALID".into())), Err(RequestEditError::InvalidKey));
        assert_eq!(req.update_key(Some("minecraft:iron_ingot".into())), Ok(true));
        assert!(req.update_amount(64));
        assert!(!req.update_batch(0));
        assert_eq!(req.batch(), 1);
        assert!(req.update_batch(8));
        assert!(req.is_requesting());
        assert!(req.update_batch(0));
        assert_eq!(req.batch(), 1);
        assert!(req.update_batch(8));

        let comp = req.to_component();
        let mut copy = Request::default();
        copy.apply_component(&comp);
        assert_eq!(copy.key(), Some("minecraft:iron_ingot"));
        assert_eq!(copy.amount(), 64);
        assert_eq!(copy.batch(), 8);
        assert!(copy.state());

        // Amount <= 0 resets slot while keeping enabled flag
        assert!(copy.update_amount(0));
        assert_eq!(copy.key(), None);
        assert_eq!(copy.amount(), 0);
        assert_eq!(copy.batch(), 1);
        assert!(copy.state());
    }

    #[test]
    fn storage_slot_buffer_mismatch_and_partial_export() {
        let mut st = StorageSlot::default();
        assert_eq!(st.get_buffer_amount(), 0);
        st.update_buffer("minecraft:glass", 10).unwrap();
        assert_eq!(
            st.update_buffer("minecraft:sand", 5),
            Err(StorageError::KeyMismatch)
        );
        st.total_amount = 10;
        assert!(st.compute_exported(4));
        assert_eq!(st.get_buffer_amount(), 6);
        assert_eq!(st.pending_amount, 4);
        assert_eq!(st.total_amount, 6);
        assert!(!st.compute_exported(6));
        assert_eq!(st.buffer_key, None);
        assert_eq!(st.get_buffer_amount(), 0);
        assert_eq!(st.pending_amount, 10);
    }

    #[test]
    fn full_state_machine_craft_and_export_cycle() {
        let cfg = Config::default();
        let mut r = Requester::new("minecraft:overworld", [4, 64, 8], &cfg);
        let mut net = StandaloneNetwork::new();
        net.patterns.insert("minecraft:glass".into(), true);
        net.stock.insert("minecraft:glass".into(), 0);

        r.configure_slot(0, true, Some("minecraft:glass".into()), 32, 16)
            .unwrap();

        // Step 1: Idle -> Request
        assert!(r.handle_requests(&mut net, &cfg));
        assert_eq!(r.slot_state(0), Some(&SlotState::Request));
        assert_eq!(r.tick_rate, TickRateModulation::Slower);

        // Step 2: Request -> Plan
        assert!(r.handle_requests(&mut net, &cfg));
        assert!(matches!(r.slot_state(0), Some(SlotState::Plan { .. })));
        assert_eq!(r.tick_rate, TickRateModulation::Urgent);

        // Step 3: Plan -> Link (locks slot editing!)
        assert!(r.handle_requests(&mut net, &cfg));
        let link_id = match r.slot_state(0) {
            Some(SlotState::Link { link_id }) => *link_id,
            other => panic!("expected Link, got {other:?}"),
        };
        assert_eq!(
            r.configure_slot(0, false, None, 0, 1),
            Err(RequestEditError::Locked)
        );
        assert_eq!(r.toggle_slot(0, false), Err(RequestEditError::Locked));
        assert_eq!(r.clear_slot(0), Err(RequestEditError::Locked));
        assert!(r.is_active());

        // Deliver crafted items & finish link
        assert_eq!(
            r.insert_crafted_items(link_id, "minecraft:glass", 16, true),
            Ok(16)
        );
        assert_eq!(
            r.insert_crafted_items(link_id, "minecraft:glass", 16, false),
            Ok(16)
        );
        net.links.insert(link_id, LinkPoll::Done);

        // Step 4: Link -> Export
        assert!(r.handle_requests(&mut net, &cfg));
        assert_eq!(r.slot_state(0), Some(&SlotState::Export));

        // Step 5: Export -> Request (16 < 32) and stock inserted into network
        assert!(r.handle_requests(&mut net, &cfg));
        assert_eq!(net.stored_amount("minecraft:glass"), 16);
        assert_eq!(r.slot_state(0), Some(&SlotState::Request));

        // Once stock meets threshold, returns to Idle
        net.stock.insert("minecraft:glass".into(), 32);
        assert!(r.handle_requests(&mut net, &cfg));
        assert_eq!(r.slot_state(0), Some(&SlotState::Idle));
        assert!(!r.is_active());
    }

    #[test]
    fn missing_and_cpu_error_states_plus_channel_gating() {
        let cfg = Config::default();
        let mut r = Requester::new("minecraft:overworld", [0, 70, 0], &cfg);
        let mut net = StandaloneNetwork::new();
        r.configure_slot(0, true, Some("minecraft:diamond".into()), 4, 1)
            .unwrap();

        // Missing pattern -> Missing
        r.handle_requests(&mut net, &cfg); // Idle -> Request
        r.handle_requests(&mut net, &cfg); // Request -> Plan
        r.handle_requests(&mut net, &cfg); // Plan -> Missing
        assert!(matches!(r.slot_state(0), Some(SlotState::Missing { .. })));
        assert!(r.is_active());

        // Add pattern, set CPU error -> Cpu
        r.clear_slot(0).unwrap();
        r.configure_slot(0, true, Some("minecraft:diamond".into()), 4, 1)
            .unwrap();
        net.patterns.insert("minecraft:diamond".into(), true);
        net.cpu_error = Some(SubmitError::CpuBusy);
        r.handle_requests(&mut net, &cfg);
        r.handle_requests(&mut net, &cfg);
        r.handle_requests(&mut net, &cfg);
        assert!(matches!(r.slot_state(0), Some(SlotState::Cpu { .. })));

        // Without channel, ticking is gated off when require_channel = true
        r.has_channel = false;
        assert!(!r.handle_requests(&mut net, &cfg));
        assert_eq!(r.tick_rate, TickRateModulation::Idle);
    }

    #[test]
    fn partial_export_stays_in_export_until_empty() {
        let cfg = Config::default();
        let mut r = Requester::new("minecraft:overworld", [0, 64, 0], &cfg);
        let mut net = StandaloneNetwork::new();
        net.patterns.insert("minecraft:torch".into(), true);
        net.insert_limit = Some(4);
        r.configure_slot(0, true, Some("minecraft:torch".into()), 10, 10)
            .unwrap();
        r.handle_requests(&mut net, &cfg);
        r.handle_requests(&mut net, &cfg);
        r.handle_requests(&mut net, &cfg);
        let link_id = match r.slot_state(0) {
            Some(SlotState::Link { link_id }) => *link_id,
            _ => panic!("expected link"),
        };
        r.insert_crafted_items(link_id, "minecraft:torch", 10, false)
            .unwrap();
        net.links.insert(link_id, LinkPoll::Done);
        r.handle_requests(&mut net, &cfg); // -> Export
        r.handle_requests(&mut net, &cfg); // exports 4, 6 remaining
        assert_eq!(r.slot_state(0), Some(&SlotState::Export));
        assert_eq!(net.stored_amount("minecraft:torch"), 4);
        r.handle_requests(&mut net, &cfg); // exports 4, 2 remaining
        assert_eq!(r.slot_state(0), Some(&SlotState::Export));
        r.handle_requests(&mut net, &cfg); // exports final 2
        assert_eq!(net.stored_amount("minecraft:torch"), 10);
        assert_eq!(r.slot_state(0), Some(&SlotState::Request));
    }

    #[test]
    fn cooldown_ticking_and_terminal_grouping_and_encode_decode() {
        let cfg = Config::default();
        let mut reg = RequesterRegistry::new();

        let mut a = Requester::new("minecraft:overworld", [10, 64, 2], &cfg);
        a.custom_name = Some("Smelter".into());
        a.set_orientation(Facing::Up, 3);
        a.configure_slot(0, true, Some("minecraft:glass".into()), 64, 16)
            .unwrap();

        let mut b = Requester::new("minecraft:overworld", [1, 64, 2], &cfg);
        b.custom_name = Some("Smelter".into());
        b.configure_slot(0, true, Some("minecraft:stone".into()), 128, 32)
            .unwrap();

        let mut c = Requester::new("minecraft:the_nether", [0, 32, 0], &cfg);
        c.configure_slot(0, true, Some("minecraft:quartz".into()), 32, 8)
            .unwrap();

        reg.insert(a);
        reg.insert(b);
        reg.insert(c);

        let groups = reg.grouped("");
        assert_eq!(groups.len(), 2);
        assert_eq!(groups["Smelter"].len(), 2);
        assert_eq!(groups["Smelter"][0].pos, [1, 64, 2]);
        assert_eq!(groups["Smelter"][1].pos, [10, 64, 2]);
        assert_eq!(reg.grouped("GLASS").len(), 1);
        assert_eq!(reg.grouped("quartz")["ME Requester"].len(), 1);

        // Cooldown test (tick chains Idle -> Request -> Plan -> Missing when no pattern exists)
        let mut net = StandaloneNetwork::new();
        let r = reg.get_mut("minecraft:overworld", [10, 64, 2]).unwrap();
        assert!(r.tick(&mut net, &cfg));
        assert!(matches!(r.slot_state(0), Some(SlotState::Missing { .. })));
        assert_eq!(r.tick_cooldown, 19);
        assert!(!r.tick(&mut net, &cfg));
        assert_eq!(r.tick_cooldown, 18);

        // Encode/decode round-trip
        let encoded = reg.encode();
        let decoded = RequesterRegistry::decode(&encoded, &cfg);
        assert_eq!(decoded.len(), 3);
        let da = decoded.get("minecraft:overworld", [10, 64, 2]).unwrap();
        assert_eq!(da.terminal_name(), "Smelter");
        assert_eq!(da.facing, Facing::Up);
        assert_eq!(da.spin, 3);
        assert_eq!(da.request(0).unwrap().key(), Some("minecraft:glass"));
        assert_eq!(da.request(0).unwrap().batch(), 16);

        // Malformed header safely returns empty registry
        assert!(RequesterRegistry::decode("garbage\nR\tfoo", &cfg).is_empty());
    }

    #[test]
    fn multi_batch_craft_resets_pending_and_reaches_target() {
        let cfg = Config::default();
        let mut r = Requester::new("minecraft:overworld", [2, 64, 2], &cfg);
        let mut net = StandaloneNetwork::new();
        net.patterns.insert("minecraft:glass".into(), true);
        net.stock.insert("minecraft:glass".into(), 0);
        r.configure_slot(0, true, Some("minecraft:glass".into()), 32, 16)
            .unwrap();

        // Batch 1: chained Idle -> Request -> Plan -> Link in one call
        assert!(r.handle_requests_chained(&mut net, &cfg));
        let link1 = match r.slot_state(0) {
            Some(SlotState::Link { link_id }) => *link_id,
            other => panic!("expected Link 1, got {other:?}"),
        };
        r.insert_crafted_items(link1, "minecraft:glass", 16, false)
            .unwrap();
        net.links.insert(link1, LinkPoll::Done);

        // Link -> Export (16 inserted, known_amount refreshes to 16, pending resets to 0)
        // -> Request -> Plan -> Link 2 for the second batch!
        assert!(r.handle_requests_chained(&mut net, &cfg));
        assert_eq!(net.stored_amount("minecraft:glass"), 16);
        assert_eq!(r.storage(0).unwrap().known_amount, 16);
        assert_eq!(r.storage(0).unwrap().pending_amount, 0);
        let link2 = match r.slot_state(0) {
            Some(SlotState::Link { link_id }) => *link_id,
            other => panic!("expected Link 2, got {other:?}"),
        };
        assert_ne!(link1, link2);

        // Batch 2 finishes -> Export 16 -> stock = 32 -> returns to Idle!
        r.insert_crafted_items(link2, "minecraft:glass", 16, false)
            .unwrap();
        net.links.insert(link2, LinkPoll::Done);
        assert!(r.handle_requests_chained(&mut net, &cfg));
        assert_eq!(net.stored_amount("minecraft:glass"), 32);
        assert_eq!(r.slot_state(0), Some(&SlotState::Idle));
        assert!(!r.is_active());
    }

    #[test]
    fn chained_missing_and_cpu_states_do_not_loop_and_drops_exclude_pending() {
        let cfg = Config::default();
        let mut r = Requester::new("minecraft:overworld", [0, 64, 0], &cfg);
        let mut net = StandaloneNetwork::new();
        r.configure_slot(0, true, Some("minecraft:diamond".into()), 4, 2)
            .unwrap();
        assert!(r.handle_requests_chained(&mut net, &cfg));
        assert!(matches!(r.slot_state(0), Some(SlotState::Missing { .. })));

        // Re-running chained handle stays in Missing without panicking or looping
        assert!(!r.handle_requests_chained(&mut net, &cfg));
        assert!(matches!(r.slot_state(0), Some(SlotState::Missing { .. })));

        // Enabling pattern lets the very next chained tick recover Missing -> Link immediately
        net.patterns.insert("minecraft:diamond".into(), true);
        assert!(r.handle_requests_chained(&mut net, &cfg));
        assert!(
            matches!(r.slot_state(0), Some(SlotState::Link { .. })),
            "expected recovery to Link, got {:?}",
            r.slot_state(0)
        );

        // Add CPU busy error on fresh slot -> transitions cleanly to Cpu
        r.clear_slot(0).unwrap_err(); // locked in Link
        let mut r_cpu = Requester::new("minecraft:overworld", [1, 64, 0], &cfg);
        r_cpu
            .configure_slot(0, true, Some("minecraft:diamond".into()), 4, 2)
            .unwrap();
        net.cpu_error = Some(SubmitError::CpuTooSmall);
        assert!(r_cpu.handle_requests_chained(&mut net, &cfg));
        assert!(matches!(r_cpu.slot_state(0), Some(SlotState::Cpu { .. })));

        // Verify on_storage_changed resets pending_amount and drain_drops ignores pending
        net.cpu_error = None;
        net.patterns.insert("minecraft:iron_ingot".into(), true);
        let mut d = Requester::new("minecraft:overworld", [5, 64, 5], &cfg);
        d.configure_slot(0, true, Some("minecraft:iron_ingot".into()), 16, 4)
            .unwrap();
        assert!(d.drain_drops().is_empty());
        assert!(d.handle_requests_chained(&mut net, &cfg));
        let link = match d.slot_state(0) {
            Some(SlotState::Link { link_id }) => *link_id,
            other => panic!("expected Link, got {other:?}"),
        };
        d.insert_crafted_items(link, "minecraft:iron_ingot", 4, false)
            .unwrap();
        assert_eq!(d.drain_drops(), vec![("minecraft:iron_ingot".into(), 4)]);
        d.on_storage_changed("minecraft:iron_ingot", 10);
        assert_eq!(d.storage(0).unwrap().known_amount, 10);
        assert_eq!(d.storage(0).unwrap().pending_amount, 0);
    }
}
