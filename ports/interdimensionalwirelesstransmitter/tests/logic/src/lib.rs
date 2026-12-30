#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;
    use std::collections::BTreeSet;

    #[test]
    fn mod_id_and_constants_match_upstream() {
        assert!(is_valid_id(MOD_ID));
        assert!(is_valid_id(RS_MOD_ID));
        assert!(!HELP_TOOLTIP_KEY.is_empty());
        assert!(!HELP_TOOLTIP_FALLBACK.is_empty());
        assert_eq!(HELP_TOOLTIP_GRAY_COLOR, "#aaaaaa");
        assert_eq!(HELP_TOOLTIP_GRAY_ARGB, 0xFFAA_AAAA);
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("BadId"));
        assert_eq!(DEFAULT_ENERGY_USAGE, 100);
        assert_eq!(MAX_ENERGY_USAGE, i64::MAX as u64);
        assert_eq!(INFINITE_RANGE, i32::MAX);
        assert_eq!(TRANSMITTING_FRAMES, 20);
        assert_eq!(ICON_WIDTH_INACTIVE, 11);
        assert_eq!(ICON_WIDTH_ACTIVE, 20);
        assert!((STATUS_RATE_LIMIT_PER_SEC - 4.0).abs() < f64::EPSILON);
    }

    #[test]
    fn all_16_colors_have_unique_ids_and_default_is_light_blue() {
        assert_eq!(DyeColor::ALL.len(), 16);
        assert_eq!(DyeColor::DEFAULT, DyeColor::LightBlue);
        assert_eq!(
            DyeColor::LightBlue.block_id(),
            "interdimensionalwirelesstransmitter:interdimensional_wireless_transmitter"
        );
        let mut seen = BTreeSet::new();
        for color in DyeColor::ALL {
            assert!(is_valid_id(color.block_id()));
            assert!(seen.insert(color.block_id()));
            assert_eq!(DyeColor::from_name(color.as_str()), Some(color));
            assert_eq!(DyeColor::from_block_id(color.block_id()), Some(color));
            assert_eq!(DyeColor::from_block_id(color.block_path()), Some(color));
        }
        assert_eq!(DyeColor::from_name("rainbow"), None);
        assert_eq!(DyeColor::from_block_id("minecraft:stone"), None);
    }

    #[test]
    fn color_connection_rules_match_refined_storage() {
        // Same colors connect.
        for color in DyeColor::ALL {
            assert!(color.allows_connecting(color));
        }
        // Default light_blue always connects to any color in either direction.
        for color in DyeColor::ALL {
            assert!(DyeColor::LightBlue.allows_connecting(color));
            assert!(color.allows_connecting(DyeColor::LightBlue));
        }
        // Distinct non-default colors do not connect.
        assert!(!DyeColor::Red.allows_connecting(DyeColor::Blue));
        assert!(!DyeColor::Black.allows_connecting(DyeColor::White));
        assert!(!DyeColor::Green.allows_connecting(DyeColor::Yellow));
    }

    #[test]
    fn direction_placement_and_shapes_match_class_bytecode() {
        assert_eq!(Direction::from_clicked_face(Direction::Up), Direction::Down);
        assert_eq!(Direction::from_clicked_face(Direction::Down), Direction::Up);
        assert_eq!(Direction::from_clicked_face(Direction::North), Direction::South);
        assert_eq!(Direction::from_clicked_face(Direction::South), Direction::North);
        assert_eq!(Direction::from_clicked_face(Direction::West), Direction::East);
        assert_eq!(Direction::from_clicked_face(Direction::East), Direction::West);

        for dir in Direction::ALL {
            assert_eq!(Direction::from_name(dir.as_str()), Some(dir));
            assert_eq!(dir.opposite().opposite(), dir);
            let u = dir.shape_box_unit();
            for i in 0..3 {
                assert!(u[i] >= 0.0 && u[i] < u[i + 3] && u[i + 3] <= 1.0);
            }
        }
        assert_eq!(Direction::Down.shape_box_px(), [6.0, 0.0, 6.0, 10.0, 11.0, 10.0]);
        assert_eq!(Direction::Up.shape_box_px(), [6.0, 5.0, 6.0, 10.0, 16.0, 10.0]);
        assert_eq!(Direction::East.shape_box_px(), [5.0, 6.0, 6.0, 16.0, 10.0, 10.0]);
        assert_eq!(Direction::West.shape_box_px(), [0.0, 6.0, 6.0, 11.0, 10.0, 10.0]);
        assert_eq!(Direction::North.shape_box_px(), [6.0, 6.0, 0.0, 10.0, 10.0, 11.0]);
        assert_eq!(Direction::South.shape_box_px(), [6.0, 6.0, 5.0, 10.0, 10.0, 16.0]);
    }

    #[test]
    fn redstone_mode_logic_and_cycle_match_rs() {
        assert!(RedstoneMode::Ignore.is_active(false));
        assert!(RedstoneMode::Ignore.is_active(true));
        assert!(!RedstoneMode::High.is_active(false));
        assert!(RedstoneMode::High.is_active(true));
        assert!(RedstoneMode::Low.is_active(false));
        assert!(!RedstoneMode::Low.is_active(true));

        let m0 = RedstoneMode::Ignore;
        let m1 = m0.toggle();
        let m2 = m1.toggle();
        let m3 = m2.toggle();
        assert_eq!((m0, m1, m2, m3), (RedstoneMode::Ignore, RedstoneMode::High, RedstoneMode::Low, RedstoneMode::Ignore));

        for m in [m0, m1, m2] {
            assert_eq!(RedstoneMode::from_name(m.as_str()), Some(m));
            assert_eq!(RedstoneMode::from_name(m.display_name()), Some(m));
        }
        assert_eq!(RedstoneMode::from_name("pulse"), None);
    }

    #[test]
    fn node_connections_and_cross_dimensional_coverage() {
        let mut node = TransmitterNode::new(DyeColor::Red, Direction::Down, false);
        assert!(node.is_active());
        assert_eq!(node.range(), i32::MAX);
        assert_eq!(node.distance_label(), "Infinite");
        assert_eq!(node.outgoing_connection([10, 64, -5]), ([10, 63, -5], Direction::Up));

        // Incoming accepted only on facing side and compatible color.
        assert!(node.can_accept_incoming(Direction::Down, DyeColor::Red));
        assert!(node.can_accept_incoming(Direction::Down, DyeColor::LightBlue));
        assert!(!node.can_accept_incoming(Direction::Down, DyeColor::Blue));
        assert!(!node.can_accept_incoming(Direction::Up, DyeColor::Red));

        // Cross-dimensional infinite range while active.
        assert!(node.is_valid_for_player("minecraft:the_nether", [1_000_000.0, 64.0, -999_999.0]));
        assert!(node.is_valid_for_player("minecraft:the_end", [0.0, 128.0, 0.0]));

        // Disconnecting network disables wireless access.
        node.network_connected = false;
        assert!(!node.is_active());
        assert_eq!(node.distance_label(), "Inactive");
        assert!(!node.is_valid_for_player("minecraft:overworld", [0.0, 0.0, 0.0]));
    }

    #[test]
    fn transmitting_icon_cycles_every_20_frames() {
        let mut icon = TransmittingIconState::new(false);
        assert_eq!(icon.sprite_index(), 0);
        assert_eq!(icon.width(), 11);
        icon.tick(false);
        assert_eq!(icon.sprite_index(), 0);

        icon.tick(true);
        assert_eq!(icon.width(), 20);
        assert_eq!(icon.sprite_index(), 1);
        for _ in 1..20 {
            icon.tick(true);
        }
        assert_eq!(icon.sprite_index(), 2);
        for _ in 0..20 {
            icon.tick(true);
        }
        assert_eq!(icon.sprite_index(), 3);
        for _ in 0..20 {
            icon.tick(true);
        }
        assert_eq!(icon.sprite_index(), 1);

        // Becoming inactive resets frame counter and cycle.
        icon.tick(false);
        assert_eq!(icon.sprite_index(), 0);
        assert_eq!(icon.width(), 11);
    }

    #[test]
    fn registry_lifecycle_energy_and_serialization_roundtrip() {
        let mut reg = TransmitterRegistry::new();
        assert!(reg.is_empty());
        assert!(!reg.has_coverage("minecraft:overworld", [0.0, 64.0, 0.0]));
        assert_eq!(reg.total_energy_usage(), 0);

        let k1 = TransmitterKey::new("minecraft:overworld", [0, 64, 0]);
        let k2 = TransmitterKey::new("minecraft:the_nether", [12, 80, -4]);

        reg.place(k1.clone(), DyeColor::LightBlue, Direction::Down, false);
        reg.place(k2.clone(), DyeColor::Red, Direction::East, false);
        assert_eq!(reg.len(), 2);
        assert_eq!(reg.active_count(), 2);
        assert_eq!(reg.total_energy_usage(), 200);
        assert!(reg.has_coverage("minecraft:the_end", [9999.0, 100.0, -9999.0]));

        // Toggle k1 -> High (unpowered => inactive).
        let (mode, active) = reg.toggle_redstone_mode(&k1).unwrap();
        assert_eq!(mode, RedstoneMode::High);
        assert!(!active);
        assert_eq!(reg.active_count(), 1);
        assert_eq!(reg.total_energy_usage(), 100);

        // Powering k1 activates it again.
        assert_eq!(reg.set_powered(&k1, true), Some(true));
        assert_eq!(reg.active_count(), 2);

        // Re-placing same key preserves redstone mode.
        reg.place(k1.clone(), DyeColor::Cyan, Direction::Up, true);
        assert_eq!(reg.get(&k1).unwrap().redstone_mode, RedstoneMode::High);
        assert_eq!(reg.get(&k1).unwrap().color, DyeColor::Cyan);

        // Energy clamping matches config range: 2 * i64::MAX == u64::MAX - 1.
        reg.set_energy_usage(u64::MAX);
        assert_eq!(reg.config.energy_usage, i64::MAX as u64);
        assert_eq!(reg.total_energy_usage(), (i64::MAX as u64) * 2);
        reg.set_energy_usage(250);
        assert_eq!(reg.total_energy_usage(), 500);

        // Explicit mode, network connectivity, get_mut, and deterministic iter order.
        assert_eq!(reg.set_redstone_mode(&k1, RedstoneMode::Low), Some(false));
        assert_eq!(reg.set_redstone_mode(&k1, RedstoneMode::Ignore), Some(true));
        assert_eq!(reg.set_network_connected(&k2, false), Some(false));
        assert_eq!(reg.active_count(), 1);
        assert_eq!(reg.set_network_connected(&k2, true), Some(true));
        if let Some(n) = reg.get_mut(&k1) {
            n.powered = false;
        }
        let keys: Vec<String> = reg.iter().map(|(k, _)| k.dimension.clone()).collect();
        assert_eq!(keys, vec!["minecraft:overworld", "minecraft:the_nether"]);

        // Round-trip serialize/deserialize.
        let encoded = reg.serialize();
        let decoded = TransmitterRegistry::deserialize(&encoded).expect("valid serialization");
        assert_eq!(decoded, reg);

        // Removing both disables cross-dimensional coverage.
        assert!(reg.remove(&k1).is_some());
        assert!(reg.remove(&k2).is_some());
        assert!(!reg.has_coverage("minecraft:overworld", [0.0, 64.0, 0.0]));
    }

    #[test]
    fn deserialize_rejects_corrupt_input() {
        assert!(TransmitterRegistry::deserialize("v99\n").is_err());
        assert!(TransmitterRegistry::deserialize("v1\nnode=bad\n").is_err());
        assert!(TransmitterRegistry::deserialize("v1\nenergy=nope\n").is_err());
        assert!(TransmitterRegistry::deserialize("v1\nnode=ow|0|1|2|purple|down|ignore|2|1\n").is_err());
    }

    #[test]
    fn config_toml_parses_defaults_clamps_and_warns() {
        let default_toml = TransmitterConfig::default_toml();
        let (cfg, warnings) = TransmitterConfig::parse_toml(&default_toml);
        assert_eq!(cfg.energy_usage, DEFAULT_ENERGY_USAGE);
        assert!(warnings.is_empty());

        let (cfg2, w2) = TransmitterConfig::parse_toml(
            "# comment\n[other]\nenergyUsage = 999\n[interdimensionalWirelessTransmitter]\nenergyUsage = 350\n",
        );
        assert_eq!(cfg2.energy_usage, 350);
        assert!(w2.is_empty());

        // Snake-case fallback accepted.
        let (cfg3, w3) = TransmitterConfig::parse_toml("energy_usage = 0\n");
        assert_eq!(cfg3.energy_usage, 0);
        assert!(w3.is_empty());

        // Overflowing Long.MAX_VALUE clamps with warning.
        let (cfg4, w4) = TransmitterConfig::parse_toml(&format!(
            "[interdimensionalWirelessTransmitter]\nenergyUsage = {}\n",
            u64::MAX
        ));
        assert_eq!(cfg4.energy_usage, MAX_ENERGY_USAGE);
        assert_eq!(w4.len(), 1);

        // Invalid value preserves default and records warning.
        let (cfg5, w5) = TransmitterConfig::parse_toml(
            "[interdimensionalWirelessTransmitter]\nenergyUsage = -5\n",
        );
        assert_eq!(cfg5.energy_usage, DEFAULT_ENERGY_USAGE);
        assert_eq!(w5.len(), 1);
    }

    #[test]
    fn conditional_data_pack_files_gate_on_refinedstorage() {
        assert!(conditional_data_pack_files(false).is_empty());
        let files = conditional_data_pack_files(true);
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].0, MAIN_RECIPE_KEY);
        let text = std::str::from_utf8(&files[0].1).expect("valid utf-8");
        assert!(text.contains("\"minecraft:crafting_shaped\""));
        assert!(text.contains("\"refinedstorage:wireless_transmitter\""));
        assert!(text.contains("\"minecraft:nether_star\""));
        assert!(text.contains("\"minecraft:elytra\""));
        assert!(text.contains("\"interdimensionalwirelesstransmitter:interdimensional_wireless_transmitter\""));
    }

    #[test]
    fn all_six_directions_connect_along_facing_axis_only() {
        for dir in Direction::ALL {
            let node = TransmitterNode::new(DyeColor::Green, dir, false);
            let origin = [10, 100, -4];
            let (target, face) = node.outgoing_connection(origin);
            assert_eq!(target, dir.relative(origin));
            assert_eq!(face, dir.opposite());
            for incoming in Direction::ALL {
                assert_eq!(
                    node.can_accept_incoming(incoming, DyeColor::Green),
                    incoming == dir
                );
                assert_eq!(
                    node.can_accept_incoming(incoming, DyeColor::LightBlue),
                    incoming == dir
                );
                assert!(!node.can_accept_incoming(incoming, DyeColor::Red));
            }
        }
    }

    #[test]
    fn transmitting_icon_exact_frame_boundaries() {
        let mut icon = TransmittingIconState::new(true);
        for _ in 0..19 {
            icon.tick(true);
            assert_eq!(icon.sprite_index(), 1);
        }
        icon.tick(true); // 20th frame advances cycle
        assert_eq!(icon.sprite_index(), 2);
        for _ in 0..19 {
            icon.tick(true);
            assert_eq!(icon.sprite_index(), 2);
        }
        icon.tick(true); // 40th frame
        assert_eq!(icon.sprite_index(), 3);
        for _ in 0..20 {
            icon.tick(true);
        }
        assert_eq!(icon.sprite_index(), 1);
    }
}
