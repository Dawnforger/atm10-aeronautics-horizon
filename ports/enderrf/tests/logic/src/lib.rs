#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn constants_match_upstream_jar() {
        assert_eq!(MOD_ID, "enderrf");
        assert_eq!(ENDER_BATTERY_ID, "enderrf:ender_battery");
        assert_eq!(ENDER_FLASK_ID, "enderrf:ender_flask");
        assert_eq!(ENDER_BATTERY_CAPACITY, 100_000);
        assert_eq!(ENDER_BATTERY_EJECT_RATE, 4_000);
        assert_eq!(ENDER_FLASK_CAPACITY, 64_000);
        assert_eq!(ENDER_FLASK_EJECT_RATE, 400);
        assert_eq!(SYNC_INTERVAL_TICKS, 20);
        assert_eq!(PUBLIC_FREQUENCY_COUNT, 4096);
        assert_eq!(ALL_OFFSETS.len(), 6);
        assert!(is_valid_id(MOD_ID));
        assert!(is_valid_id(ENDER_BATTERY_ID));
        assert!(is_valid_id(ENDER_FLASK_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("BAD ID"));
    }

    #[test]
    fn colors_and_item_ids_round_trip() {
        assert_eq!(Color::ALL.len(), 16);
        for (i, c) in Color::ALL.iter().enumerate() {
            assert_eq!(c.index() as usize, i);
            assert_eq!(Color::from_index(i as u8), *c);
            assert_eq!(Color::parse(c.name()), Some(*c));
            assert_eq!(
                Color::from_item_id(&format!("minecraft:{}_dye", c.name())),
                Some(*c)
            );
            assert_eq!(
                Color::from_item_id(&format!("minecraft:{}_wool", c.name())),
                Some(*c)
            );
        }
        assert_eq!(Color::parse("grey"), Some(Color::Gray));
        assert_eq!(Color::parse("silver"), Some(Color::LightGray));
        assert_eq!(Color::parse("light-blue"), Some(Color::LightBlue));
        assert_eq!(Color::parse("nope"), None);
        assert_eq!(Color::from_item_id("minecraft:diamond"), None);
        assert_eq!(Color::Black.next(), Color::White);
    }

    #[test]
    fn frequency_parsing_locking_and_slots() {
        let f = Frequency::parse("red:green:blue").unwrap();
        assert_eq!(f, Frequency::public(Color::Red, Color::Green, Color::Blue));
        assert_eq!(f.colors_string(), "red:green:blue");
        assert_eq!(f.storage_key(), "red:green:blue");
        assert!(!f.is_locked());
        assert!(f.can_access(None));
        assert!(f.can_access(Some("alice")));

        let p = Frequency::parse("cyan/orange/black@alice").unwrap();
        assert!(p.is_locked());
        assert_eq!(p.storage_key(), "private:alice:cyan:orange:black");
        assert!(p.can_access(Some("alice")));
        assert!(!p.can_access(Some("bob")));
        assert!(!p.can_access(None));
        assert!(p.display().contains("[private]"));

        assert_eq!(f.with_slot(0, Color::Yellow).left, Color::Yellow);
        assert_eq!(f.with_slot(1, Color::Pink).middle, Color::Pink);
        assert_eq!(f.with_slot(2, Color::Lime).right, Color::Lime);

        assert_eq!(
            Frequency::public(Color::White, Color::White, Color::White).public_index(),
            0
        );
        assert_eq!(
            Frequency::public(Color::Black, Color::Black, Color::Black).public_index(),
            4095
        );

        assert!(Frequency::parse("red:green").is_none());
        assert!(Frequency::parse("red:bogus:blue").is_none());
        assert!(Frequency::parse("").is_none());
    }

    #[test]
    fn pressure_state_matches_upstream_valve_rules() {
        let mut ps = PressureState::default();
        assert_eq!(ps.mode_name(), "Input");
        assert!(ps.can_receive());
        assert!(!ps.can_extract());
        assert_eq!(ps.approach_rotate(), 90.0);

        // Powered with invert_redstone == false forces Output mode.
        assert!(ps.update_server(true));
        assert!(ps.a_pressure);
        assert_eq!(ps.mode_name(), "Output");
        assert!(!ps.can_receive());
        assert!(ps.can_extract());
        assert_eq!(ps.approach_rotate(), -90.0);

        // Staying powered does not re-trigger sync.
        assert!(!ps.update_server(true));

        // Losing signal keeps current mode (exact upstream TileEnderBattery.PressureState rule).
        assert!(!ps.update_server(false));
        assert!(ps.a_pressure);

        // Toggle flips BOTH a_pressure and invert_redstone.
        assert_eq!(ps.toggle(), "Input");
        assert!(!ps.a_pressure);
        assert!(ps.invert_redstone);

        // Now powered forces Input (since invert_redstone == true).
        assert!(!ps.update_server(true));
        assert!(!ps.a_pressure);

        // Toggle again -> Output and invert_redstone == false.
        assert_eq!(ps.toggle(), "Output");
        assert!(ps.a_pressure);
        assert!(!ps.invert_redstone);

        // Client angle approaches target exponentially clamped at 20 deg/tick.
        ps.a_rotate = 90.0;
        ps.update_client();
        assert_eq!(ps.b_rotate, 90.0);
        assert_eq!(ps.a_rotate, 70.0);
        for _ in 0..40 {
            ps.update_client();
        }
        assert_eq!(ps.a_rotate, -90.0);
    }

    #[test]
    fn rotation_sync_comparator_and_slot_hit() {
        assert_eq!(rotation_from_yaw(0.0), 2);
        assert_eq!(rotation_from_yaw(90.0), 3);
        assert_eq!(rotation_from_yaw(180.0), 0);
        assert_eq!(rotation_from_yaw(270.0), 1);

        let mut r = 0;
        for expected in [1, 2, 3, 0, 1] {
            r = next_rotation(r);
            assert_eq!(r, expected);
        }

        assert!(should_sync_tick(0));
        assert!(should_sync_tick(20));
        assert!(should_sync_tick(40));
        assert!(!should_sync_tick(1));
        assert!(!should_sync_tick(19));

        assert_eq!(comparator_output(0, 100_000), 0);
        assert_eq!(comparator_output(1, 100_000), 1);
        assert_eq!(comparator_output(50_000, 100_000), 8);
        assert_eq!(comparator_output(99_999, 100_000), 14);
        assert_eq!(comparator_output(100_000, 100_000), 15);
        assert_eq!(comparator_output(200_000, 100_000), 15);
        assert_eq!(comparator_output(10, 0), 0);

        assert_eq!(frequency_slot_from_hit(0.1, 0.5, 0), 0);
        assert_eq!(frequency_slot_from_hit(0.5, 0.5, 0), 1);
        assert_eq!(frequency_slot_from_hit(0.9, 0.5, 0), 2);
        assert_eq!(frequency_slot_from_hit(0.1, 0.5, 2), 2);
        assert_eq!(frequency_slot_from_hit(0.5, 0.1, 1), 0);
        assert_eq!(frequency_slot_from_hit(0.5, 0.1, 3), 2);
    }

    #[test]
    fn energy_buffer_simulate_and_bounds() {
        let mut buf = EnderEnergyBuffer::default();
        assert_eq!(buf.capacity(), 100_000);
        assert_eq!(buf.receive(50_000, true), 50_000);
        assert_eq!(buf.stored(), 0);
        assert_eq!(buf.receive(60_000, false), 60_000);
        assert_eq!(buf.receive(60_000, false), 40_000);
        assert_eq!(buf.stored(), 100_000);
        assert_eq!(buf.comparator(), 15);

        assert_eq!(buf.extract(4_000, true), 4_000);
        assert_eq!(buf.stored(), 100_000);
        assert_eq!(buf.extract(4_000, false), 4_000);
        assert_eq!(buf.stored(), 96_000);
        buf.clear();
        assert_eq!(buf.stored(), 0);
        assert_eq!(buf.comparator(), 0);
    }

    #[test]
    fn chemical_buffer_rejects_mixing_and_bounds() {
        let mut buf = EnderChemicalBuffer::default();
        assert_eq!(buf.capacity(), 64_000);
        assert_eq!(buf.insert("mekanism:oxygen", 10_000, true), 10_000);
        assert_eq!(buf.stored(), 0);
        assert_eq!(buf.insert("mekanism:oxygen", 50_000, false), 50_000);
        assert_eq!(buf.insert("mekanism:hydrogen", 1_000, false), 0);
        assert_eq!(buf.insert("mekanism:oxygen", 20_000, false), 14_000);
        assert_eq!(buf.stored(), 64_000);
        assert_eq!(buf.chemical_id(), Some("mekanism:oxygen"));
        assert_eq!(buf.comparator(), 15);

        let sim = buf.extract(400, true).unwrap();
        assert_eq!(sim.amount, 400);
        assert_eq!(buf.stored(), 64_000);
        let real = buf.extract(400, false).unwrap();
        assert_eq!(real.id, "mekanism:oxygen");
        assert_eq!(real.amount, 400);
        assert_eq!(buf.stored(), 63_600);

        buf.extract(999_999, false);
        assert_eq!(buf.stored(), 0);
        assert_eq!(buf.chemical_id(), None);
        // Once empty, a different chemical is accepted.
        assert_eq!(buf.insert("mekanism:hydrogen", 500, false), 500);
        assert_eq!(buf.chemical_id(), Some("mekanism:hydrogen"));
    }

    #[test]
    fn network_channels_isolation_and_text_codec() {
        let mut net = EnderNetwork::new();
        let pub_f = Frequency::public(Color::Red, Color::Red, Color::Red);
        let priv_f = Frequency::private(Color::Red, Color::Red, Color::Red, "alice");
        let other_f = Frequency::public(Color::Blue, Color::White, Color::Blue);

        assert_eq!(net.receive_energy(&pub_f, 25_000, false), 25_000);
        assert_eq!(net.receive_energy(&priv_f, 5_000, false), 5_000);
        assert_eq!(net.energy_stored(&pub_f), 25_000);
        assert_eq!(net.energy_stored(&priv_f), 5_000);
        assert_eq!(net.energy_stored(&other_f), 0);

        assert_eq!(
            net.insert_chemical(&pub_f, "mekanism:sulfuric_acid", 12_000, false),
            12_000
        );
        assert_eq!(net.energy_channel_count(), 2);
        assert_eq!(net.chemical_channel_count(), 1);
        assert_eq!(net.total_energy(), 30_000);
        assert_eq!(net.total_chemical(), 12_000);

        let encoded = net.encode_text();
        let restored = EnderNetwork::decode_text(&encoded);
        assert_eq!(restored, net);

        assert_eq!(net.extract_energy(&priv_f, 5_000, false), 5_000);
        assert_eq!(net.energy_channel_count(), 1);
        assert!(net.clear_chemical(&pub_f));
        assert_eq!(net.chemical_channel_count(), 0);
    }

    #[test]
    fn command_parser_handles_all_subcommands() {
        assert_eq!(parse_command("/enderrf"), Some(EnderRfCmd::Status));
        assert_eq!(parse_command("enderrf status"), Some(EnderRfCmd::Status));
        assert_eq!(
            parse_command("/enderrf battery set red:green:blue 42000"),
            Some(EnderRfCmd::BatterySet {
                freq: Frequency::public(Color::Red, Color::Green, Color::Blue),
                amount: 42_000,
            })
        );
        assert_eq!(
            parse_command("/enderrf battery add white/white/white 1000"),
            Some(EnderRfCmd::BatteryAdd {
                freq: Frequency::default(),
                amount: 1_000,
            })
        );
        assert_eq!(
            parse_command("/enderrf flask set cyan:cyan:cyan mekanism:steam 16000"),
            Some(EnderRfCmd::FlaskSet {
                freq: Frequency::public(Color::Cyan, Color::Cyan, Color::Cyan),
                chemical: "mekanism:steam".into(),
                amount: 16_000,
            })
        );
        assert_eq!(
            parse_command("/enderrf at 10 64 -5 freq red orange yellow"),
            Some(EnderRfCmd::AtFreq {
                pos: [10, 64, -5],
                freq: Frequency::public(Color::Red, Color::Orange, Color::Yellow),
            })
        );
        assert_eq!(
            parse_command("/enderrf at 10 64 -5 mode"),
            Some(EnderRfCmd::AtMode { pos: [10, 64, -5] })
        );
        assert_eq!(
            parse_command("/enderrf at 10 64 -5 rotate"),
            Some(EnderRfCmd::AtRotate { pos: [10, 64, -5] })
        );
        assert_eq!(
            parse_command("/enderrf at 10 64 -5 lock"),
            Some(EnderRfCmd::AtLock { pos: [10, 64, -5] })
        );
        assert_eq!(
            parse_command("/enderrf at 10 64 -5 unlock"),
            Some(EnderRfCmd::AtUnlock { pos: [10, 64, -5] })
        );
        assert_eq!(parse_command("/other cmd"), None);
        assert_eq!(parse_command("/enderrf battery set bad 1"), None);
    }

    #[test]
    fn mode_messages_match_upstream() {
        assert_eq!(
            battery_mode_message("Output"),
            "Ender Battery set to: Output"
        );
        assert_eq!(
            battery_mode_message("Input"),
            "Ender Battery set to: Input"
        );
        assert_eq!(flask_mode_message("Output"), "Ender Flask set to: Output");
        assert_eq!(flask_mode_message("Input"), "Ender Flask set to: Input");
        assert_eq!(
            DeviceKind::Battery.mode_message("Output"),
            "Ender Battery set to: Output"
        );
        assert_eq!(
            DeviceKind::Flask.mode_message("Input"),
            "Ender Flask set to: Input"
        );
    }

    #[test]
    fn frequency_separators_and_decode_text_resilience() {
        assert_eq!(
            Frequency::parse("  orange , light_gray - purple @ bob "),
            Some(Frequency::private(
                Color::Orange,
                Color::LightGray,
                Color::Purple,
                "bob"
            ))
        );
        // Trailing empty @ owner stays public.
        assert_eq!(
            Frequency::parse("red:white:blue@"),
            Some(Frequency::public(Color::Red, Color::White, Color::Blue))
        );

        let raw = "\
E\tred:red:red\t999999
E\tbad\tnotanumber
E\tzero:zero:zero\t0
C\tcyan:cyan:cyan\tmekanism:steam\t999999
C\tempty:chem:id\t\t100
garbage line
";
        let net = EnderNetwork::decode_text(raw);
        assert_eq!(net.energy_channel_count(), 1);
        assert_eq!(
            net.energy_stored(&Frequency::public(Color::Red, Color::Red, Color::Red)),
            ENDER_BATTERY_CAPACITY
        );
        assert_eq!(net.chemical_channel_count(), 1);
        assert_eq!(
            net.chemical_stored(&Frequency::public(Color::Cyan, Color::Cyan, Color::Cyan))
                .unwrap()
                .amount,
            ENDER_FLASK_CAPACITY
        );
    }

    #[test]
    fn tile_state_placed_rotate_and_summary() {
        let mut tile = TileState::placed(180.0);
        assert_eq!(tile.rotation, 0);
        assert_eq!(tile.rotate(), 1);
        assert_eq!(tile.rotate(), 2);
        let summary = tile.summary(DeviceKind::Battery, 50_000, u64::from(ENDER_BATTERY_CAPACITY));
        assert!(summary.contains("Ender Battery [white/white/white]"));
        assert!(summary.contains("mode=Input rot=2"));
        assert!(summary.contains("50000/100000 FE (cmp=8)"));

        let fsum = tile.summary(DeviceKind::Flask, 16_000, ENDER_FLASK_CAPACITY);
        assert!(fsum.contains("Ender Flask [white/white/white]"));
        assert!(fsum.contains("16000/64000 mB (cmp=4)"));
    }
}
