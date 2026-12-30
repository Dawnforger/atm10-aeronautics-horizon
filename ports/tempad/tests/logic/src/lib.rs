#[cfg(test)]
#[allow(dead_code)] // Full constant/helper set is also consumed by mod/src/lib.rs.
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;
    use std::collections::BTreeSet;

    #[test]
    fn ids_and_capacities_match_upstream() {
        assert!(is_valid_id(MOD_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("BadId"));
        assert_eq!(item_chronon_capacity(ITEM_TEMPAD), Some(6_000));
        assert_eq!(item_chronon_capacity(BLOCK_TIMEDOOR_PROJECTOR), Some(4_000));
        assert_eq!(item_chronon_capacity(ITEM_CHRONON_BATTERY), Some(4_000));
        assert_eq!(item_chronon_capacity(ITEM_CHRONON_CELL), Some(2_000));
        assert_eq!(item_chronon_capacity(ITEM_TIME_TWISTER), Some(3_000));
        assert_eq!(item_chronon_capacity(BLOCK_METRONOME), Some(6_000));
        assert_eq!(item_chronon_capacity(ITEM_CHRONOMETER), Some(0));
        assert_eq!(item_chronon_capacity(ITEM_CHRONON_GENERATOR), Some(0));
        assert_eq!(item_chronon_capacity("minecraft:stone"), None);
    }

    #[test]
    fn auto_charge_blacklist() {
        assert!(is_auto_charge_blacklisted(BLOCK_METRONOME));
        assert!(is_auto_charge_blacklisted(ITEM_CHRONOMETER));
        assert!(is_auto_charge_blacklisted(ITEM_CHRONON_GENERATOR));
        assert!(!is_auto_charge_blacklisted(ITEM_TEMPAD));
        assert!(!is_auto_charge_blacklisted(ITEM_CHRONON_BATTERY));
    }

    #[test]
    fn chronon_store_bounds_transfer_and_infinite() {
        let mut a = ChrononStore::with_amount(2_000, 1_500);
        let mut b = ChrononStore::with_amount(6_000, 5_800);
        assert_eq!(a.transfer_to(&mut b, 500), 200);
        assert_eq!(a.current, 1_300);
        assert_eq!(b.current, 6_000);
        assert!(!a.consume(1_400));
        assert_eq!(a.current, 1_300);
        assert!(a.consume(1_000));
        assert_eq!(a.current, 300);
        assert_eq!(format_chronons(&a), "300/2000 Ch");

        let mut inf = ChrononStore::infinite();
        assert!(inf.can_afford(999_999));
        assert!(inf.consume(500_000));
        assert_eq!(format_chronons(&inf), "Infinite");
        assert_eq!(inf.fill_ratio(), 1.0);
    }

    #[test]
    fn generator_rates_and_metronome_boot_and_jump_start() {
        let mut chrono = GeneratorSchedule::chronometer();
        assert_eq!(chrono.advance(35, 1), 0);
        assert_eq!(chrono.advance(1, 1), 1);
        assert_eq!(chrono.advance(72, 1), 2);

        let mut chrono_gen = GeneratorSchedule::chronon_generator();
        assert_eq!(chrono_gen.advance(47, 1), 0);
        assert_eq!(chrono_gen.advance(1, 1), 1);

        let mut m = MetronomeState::new("minecraft:overworld", [0, 64, 0], 1);
        assert!(!m.is_active());
        assert_eq!(m.boot_ticks_left, 100);
        for _ in 0..99 {
            assert_eq!(m.tick(1, true), 0);
            assert!(!m.is_active());
        }
        assert_eq!(m.tick(1, true), 0);
        assert!(m.is_active());
        for _ in 0..23 {
            assert_eq!(m.tick(3, true), 0);
        }
        assert_eq!(m.tick(3, true), 3);
        assert_eq!(m.chronons.current, 3);

        // Jump-start test
        let mut m2 = MetronomeState::new("minecraft:overworld", [2, 64, 0], 1);
        let mut src = ChrononStore::with_amount(6_000, 1_999);
        assert!(!m2.jump_start(&mut src));
        src.insert(1);
        assert!(m2.jump_start(&mut src));
        assert!(m2.is_active());
        assert_eq!(src.current, 0);
        assert_eq!(m2.chronons.current, 2_000);
    }

    #[test]
    fn location_book_and_travel_history() {
        let mut book = LocationBook::default();
        assert!(book.save(LocationEntry::new("", "minecraft:overworld", [0.0; 3], 0.0, 0.0, LocationSource::Saved)).is_err());
        book.save(LocationEntry::new("zeta", "minecraft:overworld", [1.0, 64.0, 2.0], 0.0, 0.0, LocationSource::Saved)).unwrap();
        book.save(LocationEntry::new("alpha", "minecraft:the_nether", [3.0, 70.0, 4.0], 90.0, 0.0, LocationSource::Saved)).unwrap();
        assert_eq!(book.sorted()[0].name, "alpha");
        assert_eq!(book.toggle_favorite("zeta"), Some(true));
        assert_eq!(book.sorted()[0].name, "zeta");
        assert!(book.pin("ZETA"));
        assert_eq!(book.pinned_entry().unwrap().name, "zeta");
        book.remove("zeta");
        assert!(book.pinned_entry().is_none());

        let mut hist = TravelHistory::new(3);
        for i in 0..5 {
            hist.push(LocationEntry::new(format!("p{i}"), "minecraft:overworld", [i as f64, 64.0, 0.0], 0.0, 0.0, LocationSource::Saved));
        }
        assert_eq!(hist.len(), 3);
        assert_eq!(hist.pop_latest().unwrap().name, "p4");
        assert_eq!(hist.pop_latest().unwrap().name, "p3");
        assert_eq!(hist.pop_latest().unwrap().name, "p2");
        assert!(hist.is_empty());
    }

    #[test]
    fn travel_policy_validation() {
        let mut policy = TravelPolicy::default();
        let store = ChrononStore::with_amount(TEMPAD_CAPACITY, 1_000);
        let low = ChrononStore::with_amount(TEMPAD_CAPACITY, 999);
        let nether = LocationEntry::new("nether", "minecraft:the_nether", [0.0, 64.0, 0.0], 0.0, 0.0, LocationSource::Saved);
        let home = LocationEntry::new("home", "minecraft:overworld", [10.0, 64.0, 10.0], 0.0, 0.0, LocationSource::Saved);

        assert_eq!(validate_travel(&policy, "minecraft:overworld", None, &store, 1_000), Err(TravelError::PositionUninitialized));
        assert_eq!(validate_travel(&policy, "minecraft:overworld", Some(&nether), &low, 1_000), Err(TravelError::NotEnoughChronons));
        assert_eq!(validate_travel(&policy, "minecraft:overworld", Some(&nether), &store, 1_000), Ok(()));

        policy.allow_interdimensional = false;
        assert_eq!(validate_travel(&policy, "minecraft:overworld", Some(&nether), &store, 1_000), Err(TravelError::InterdimensionalDisallowed));
        policy.allow_interdimensional = true;
        policy.blocked_leave.insert("minecraft:overworld".into());
        assert_eq!(validate_travel(&policy, "minecraft:overworld", Some(&nether), &store, 1_000), Err(TravelError::LeavingDimensionDisallowed));
        policy.blocked_leave.clear();
        policy.blocked_enter.insert("minecraft:the_nether".into());
        assert_eq!(validate_travel(&policy, "minecraft:overworld", Some(&nether), &store, 1_000), Err(TravelError::EnteringDimensionDisallowed));
        policy.allow_intradimensional = false;
        assert_eq!(validate_travel(&policy, "minecraft:overworld", Some(&home), &store, 1_000), Err(TravelError::IntradimensionalDisallowed));
    }

    #[test]
    fn workstation_upgrade_download_cycle() {
        let mut ws = WorkstationState::default();
        assert!(ws.start_install(UpgradeId::NewLocation).is_err());
        assert!(ws.dock(99, BTreeSet::new()));
        assert!(!ws.dock(99, BTreeSet::new()));
        ws.start_install(UpgradeId::NewLocation).unwrap();
        assert!(ws.undock().is_none());
        for _ in 0..(UPGRADE_DOWNLOAD_TICKS - 1) {
            assert_eq!(ws.tick(), None);
        }
        assert_eq!(ws.tick(), Some(UpgradeId::NewLocation));
        assert!(ws.installed.contains(&UpgradeId::NewLocation));
        assert!(ws.start_install(UpgradeId::NewLocation).is_err());
        let out = ws.undock().unwrap();
        assert!(out.contains(&UpgradeId::NewLocation));
    }

    #[test]
    fn wallet_and_projector_reject_dynamic_locations() {
        let mut wallet = WalletState::default();
        let dyn_entry = LocationEntry::new("bob", "minecraft:overworld", [0.0; 3], 0.0, 0.0, LocationSource::Player);
        assert_eq!(wallet.insert(dyn_entry.clone()), Err(TravelError::DynamicLocationNotAllowed));
        for i in 0..WALLET_SLOTS {
            wallet.insert(LocationEntry::new(format!("c{i}"), "minecraft:overworld", [i as f64, 64.0, 0.0], 0.0, 0.0, LocationSource::Card)).unwrap();
        }
        assert!(wallet.is_full());
        assert_eq!(
            wallet.insert(LocationEntry::new("overflow", "minecraft:overworld", [0.0; 3], 0.0, 0.0, LocationSource::Card)),
            Err(TravelError::WalletFull)
        );
        assert!(wallet.remove_by_name("C0").is_some());
        assert!(!wallet.is_full());

        let mut proj = ProjectorState::new("minecraft:overworld", [0, 64, 0], 1);
        assert_eq!(proj.load_card(dyn_entry), Err(TravelError::DynamicLocationNotAllowed));
        let card = LocationEntry::new("base", "minecraft:overworld", [5.0, 64.0, 5.0], 0.0, 0.0, LocationSource::Card);
        proj.load_card(card).unwrap();
        assert_eq!(proj.eject_card().unwrap().name, "base");
    }

    #[test]
    fn screening_modes_and_door_placement_and_expiry() {
        let mut wl = BTreeSet::new();
        wl.insert(2u128);
        assert!(ScreeningMode::Off.allows(1, 1, &wl));
        assert!(!ScreeningMode::Off.allows(1, 2, &wl));
        assert!(ScreeningMode::Whitelist.allows(1, 2, &wl));
        assert!(!ScreeningMode::Whitelist.allows(1, 3, &wl));
        assert!(ScreeningMode::Everyone.allows(1, 3, &wl));
        assert_eq!(ScreeningMode::Off.next().next().next(), ScreeningMode::Off);
        assert_eq!(ScreeningMode::parse("tempad:whitelist"), Some(ScreeningMode::Whitelist));
        assert_eq!(ScreeningMode::parse("minecraft:whitelist"), Some(ScreeningMode::Whitelist));
        assert_eq!(ScreeningMode::parse("minecraft:off"), Some(ScreeningMode::Off));
        assert_eq!(ScreeningMode::parse("minecraft:everyone"), Some(ScreeningMode::Everyone));
        assert_eq!(ScreeningMode::parse("whitelist"), Some(ScreeningMode::Whitelist));
        assert_eq!(ScreeningMode::parse("minecraft:invalid"), None);

        let pos = compute_door_placement([0.0, 64.0, 0.0], 0.0, TIMEDOOR_PLACEMENT_DISTANCE, [99, -99, 2]);
        assert!((pos[0] - 5.0).abs() < 1e-6);
        assert!((pos[1] - 59.0).abs() < 1e-6);
        assert!((pos[2] - 5.0).abs() < 1e-6);

        let dst = LocationEntry::new("dest", "minecraft:the_end", [100.0, 65.0, 100.0], 90.0, 0.0, LocationSource::Saved);
        let mut door = ActiveTimedoor::new(1, 1, "minecraft:overworld", pos, 0.0, &dst, false);
        assert_eq!(door.check_entry("minecraft:overworld", [pos[0], pos[1] + 0.5, pos[2]]).unwrap().0, "minecraft:the_end");
        assert_eq!(door.check_entry("minecraft:the_end", [100.0, 65.5, 100.0]).unwrap().0, "minecraft:overworld");
        assert!(door.check_entry("minecraft:overworld", [50.0, 64.0, 50.0]).is_none());

        door.held_by_redstone = true;
        assert!(door.tick());
        assert_eq!(door.ticks_left, TIMEDOOR_TIME_IN_WORLD);
        door.held_by_redstone = false;
        for _ in 0..(TIMEDOOR_TIME_IN_WORLD - 1) {
            assert!(door.tick());
        }
        assert!(!door.tick());
    }

    #[test]
    fn marker_and_dim_helpers() {
        let mut m = AnchorMarker::new("minecraft:overworld", [10, 64, -5], 1, true);
        m.locked = true;
        assert!(m.can_access(1));
        assert!(!m.can_access(2));
        let e = m.landing_entry();
        assert_eq!(e.pos, [10.5, 65.0, -4.5]);
        assert_eq!(e.source, LocationSource::Anchor);
        assert!(e.source.is_dynamic());

        assert_eq!(normalize_dim("the_nether"), "minecraft:the_nether");
        assert_eq!(normalize_dim("minecraft:the_end"), "minecraft:the_end");
        assert_eq!(short_id("tempad:home"), "home");
        assert_eq!(short_id("home"), "home");
    }

    #[test]
    fn placement_orientation_and_workstation_child_offset() {
        assert_eq!(facing_from_yaw(0.0), "north");
        assert_eq!(facing_from_yaw(90.0), "east");
        assert_eq!(facing_from_yaw(180.0), "south");
        assert_eq!(facing_from_yaw(270.0), "west");
        assert_eq!(facing_from_yaw(-90.0), "west");
        assert!(up_from_pitch(45.0));
        assert!(up_from_pitch(0.0));
        assert!(!up_from_pitch(-30.0));
        assert_eq!(workstation_child_offset("south"), [1, 0, 0]);
        assert_eq!(workstation_child_offset("west"), [0, 0, 1]);
        assert_eq!(workstation_child_offset("north"), [-1, 0, 0]);
        assert_eq!(workstation_child_offset("east"), [0, 0, -1]);
    }

    #[test]
    fn projector_capacity_and_error_messages() {
        let mut p = ProjectorState::new("minecraft:overworld", [0, 100, 0], 1);
        assert_eq!(p.chronons.capacity, RUDIMENTARY_TEMPAD_CAPACITY);
        assert_eq!(p.chronons.current, 0);
        assert_eq!(p.chronons.insert(5_000), 4_000);
        assert_eq!(p.chronons.current, 4_000);
        assert_eq!(TravelError::WalletFull.message(), "Error: Card Wallet is full (18/18)");
    }
}
