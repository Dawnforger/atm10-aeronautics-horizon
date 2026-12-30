#[cfg(test)]
#[allow(dead_code)] // Shared module includes helpers exercised by mod/ integration hooks.
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn ids_and_registry_counts_match_jar() {
        assert!(is_valid_id(MOD_ID));
        assert!(is_valid_id(SOURCE_KEY_ID));
        assert_eq!(COMP_CELL_AMOUNT, "arseng:source_amount");
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("BadId!"));
        assert_eq!(ALL_BLOCKS.len(), 2);
        assert_eq!(ALL_ITEMS.len(), 16);
        assert_eq!(STORAGE_CELL_ITEMS.len(), 5);
        assert_eq!(PORTABLE_CELL_ITEMS.len(), 5);
        assert_eq!(ALL_CELL_ITEMS.len(), 10);
        for id in ALL_BLOCKS.iter().chain(ALL_ITEMS.iter()) {
            assert!(id.starts_with("arseng:"), "unexpected namespace in {id}");
            assert!(is_valid_id(id), "invalid id {id}");
        }
    }

    #[test]
    fn storage_and_portable_cell_capacities_match_bytecode() {
        // SourceCellItem: 100 * 4^(tier.index - 1) bytes * 1000 source/byte
        let expected_storage = [
            (StorageTier::K1, 100, 100_000, 0.5),
            (StorageTier::K4, 400, 400_000, 1.0),
            (StorageTier::K16, 1_600, 1_600_000, 1.5),
            (StorageTier::K64, 6_400, 6_400_000, 2.0),
            (StorageTier::K256, 25_600, 25_600_000, 2.5),
        ];
        for (tier, bytes, cap, drain) in expected_storage {
            assert_eq!(tier.storage_bytes(), bytes);
            assert_eq!(tier.storage_capacity(), cap);
            assert!((tier.idle_drain() - drain).abs() < 1e-9);
            assert_eq!(tier.portable_bytes(), bytes / 2);
            assert_eq!(tier.portable_capacity(), cap / 2);
            assert_eq!(
                parse_cell_item(tier.storage_cell_item()),
                Some((CellKind::Storage, tier))
            );
            assert_eq!(
                parse_cell_item(tier.portable_cell_item()),
                Some((CellKind::Portable, tier))
            );
        }
        assert_eq!(parse_cell_item("arseng:source_cell_housing"), None);
        assert_eq!(PORTABLE_CELL_TINT, 11_562_973);
        assert_eq!(CellKind::Storage.upgrade_slots(), 1);
        assert_eq!(CellKind::Portable.upgrade_slots(), 3);
        assert_eq!(PORTABLE_CELL_MAX_ENERGY_CARDS, 2);
        assert!((SPELL_P2P_POWER_DRAIN_PER_TICK - 0.5).abs() < 1e-6);
    }

    #[test]
    fn portable_charge_rate_scales_with_energy_cards() {
        assert!((portable_charge_rate(0) - 80.0).abs() < 1e-9);
        assert!((portable_charge_rate(1) - 160.0).abs() < 1e-9);
        assert!((portable_charge_rate(2) - 240.0).abs() < 1e-9);
        // Bytecode ArsEngItems.initCellUpgrades caps portable cells at 2 Energy Cards.
        assert!((portable_charge_rate(3) - 240.0).abs() < 1e-9);
        assert!((portable_charge_rate(10) - 240.0).abs() < 1e-9);
    }

    #[test]
    fn cell_insert_extract_simulate_statuses_and_void_card() {
        let mut cell = SourceCell::new(CellKind::Storage, StorageTier::K1);
        assert_eq!(cell.status(), CellStatus::Empty);
        assert_eq!(cell.used_bytes(), 0);
        assert!(cell.can_disassemble());

        // Simulate does not mutate.
        assert_eq!(cell.insert(2_500, true), 2_500);
        assert_eq!(cell.amount, 0);

        // Actual insert updates bytes (ceil div by 1000).
        assert_eq!(cell.insert(2_500, false), 2_500);
        assert_eq!(cell.amount, 2_500);
        assert_eq!(cell.used_bytes(), 3);
        assert_eq!(cell.status(), CellStatus::NotEmpty);
        assert!(!cell.can_disassemble());

        // Exact half stays NotEmpty; strictly over half enters TypesFull (matches bytecode).
        assert_eq!(cell.insert(47_500, false), 47_500);
        assert_eq!(cell.amount, 50_000);
        assert_eq!(cell.status(), CellStatus::NotEmpty);
        assert_eq!(cell.insert(1, false), 1);
        assert_eq!(cell.status(), CellStatus::TypesFull);
        assert_eq!(cell.status().label(), "Over Half");

        // Overfill without void card stops at capacity.
        assert_eq!(cell.insert(200_000, false), 49_999);
        assert_eq!(cell.amount, 100_000);
        assert_eq!(cell.status(), CellStatus::Full);
        assert_eq!(cell.free_space(), 0);
        assert!((cell.fill_ratio() - 1.0).abs() < 1e-9);
        assert_eq!(cell.insert(500, false), 0);

        // Void card accepts full requested (unclamped per bytecode) while staying capped.
        cell.has_void_card = true;
        assert_eq!(cell.insert(500, false), 500);
        assert_eq!(cell.amount, 100_000);
        assert_eq!(cell.insert(MAX_TRANSFER + 50, false), MAX_TRANSFER + 50);
        assert_eq!(cell.amount, 100_000);

        // Negative/zero requests are no-ops.
        assert_eq!(cell.insert(0, false), 0);
        assert_eq!(cell.insert(-10, false), 0);
        assert_eq!(cell.extract(0, false), 0);
        assert_eq!(cell.extract(-5, false), 0);

        // Simulate extract does not mutate; extract clamps to MAX_TRANSFER.
        assert_eq!(cell.extract(40_000, true), 40_000);
        assert_eq!(cell.amount, 100_000);
        assert_eq!(cell.extract(40_000, false), 40_000);
        assert_eq!(cell.amount, 60_000);
        assert_eq!(cell.status(), CellStatus::TypesFull);
        assert_eq!(cell.extract(999_999, false), 60_000);
        assert_eq!(cell.amount, 0);
        assert!(cell.can_disassemble());

        // Portable cells clamp energy_cards to 2 in from_item_id.
        let p = SourceCell::from_item_id(ITEM_PORTABLE_CELL_4K, 500_000, false, 99).unwrap();
        assert_eq!(p.amount, 200_000);
        assert_eq!(p.energy_cards, 2);
        assert_eq!(p.charge_rate(), Some(240.0));
        let s = SourceCell::from_item_id(ITEM_SOURCE_CELL_4K, 0, false, 2).unwrap();
        assert_eq!(s.energy_cards, 0);
        assert_eq!(s.charge_rate(), None);
    }

    #[test]
    fn cell_disassembly_matches_recipes() {
        let storage = SourceCell::new(CellKind::Storage, StorageTier::K16);
        assert_eq!(
            storage.disassembly_items(),
            vec![
                ("ae2:cell_component_16k", 1),
                ("arseng:source_cell_housing", 1),
            ]
        );
        let portable = SourceCell::new(CellKind::Portable, StorageTier::K256);
        assert_eq!(
            portable.disassembly_items(),
            vec![
                ("ae2:cell_component_256k", 1),
                ("arseng:source_cell_housing", 1),
                ("ae2:chest", 1),
                ("ae2:energy_cell", 1),
            ]
        );
    }

    #[test]
    fn converter_math_matches_source_energy_adaptor() {
        assert!((converter::source_to_ae(10, DEFAULT_AE_PER_SOURCE) - 160.0).abs() < 1e-9);
        assert!((converter::source_to_ae(0, DEFAULT_AE_PER_SOURCE) - 0.0).abs() < 1e-9);
        assert!((converter::source_to_ae(-5, DEFAULT_AE_PER_SOURCE) - 0.0).abs() < 1e-9);
        assert_eq!(converter::ae_to_source_capacity(16_000.0, 16.0), 1_000);
        assert_eq!(converter::ae_to_source_capacity(0.0, 16.0), 0);
        assert_eq!(converter::current_source(1_000, 3_200.0, 16.0), 800);
        assert_eq!(converter::current_source(1_000, 20_000.0, 16.0), 0);

        let (accepted, ae) = converter::receive_source(500, 800, 1_000, 16.0);
        assert_eq!(accepted, 200);
        assert!((ae - 3_200.0).abs() < 1e-9);
        assert_eq!(converter::receive_source(500, 1_000, 1_000, 16.0), (0, 0.0));

        assert_eq!(
            swap_converter_form(ITEM_SOURCE_ACCEPTOR),
            Some(ITEM_CABLE_SOURCE_ACCEPTOR)
        );
        assert_eq!(
            swap_converter_form(ITEM_CABLE_SOURCE_ACCEPTOR),
            Some(ITEM_SOURCE_ACCEPTOR)
        );
        assert_eq!(swap_converter_form(ITEM_ME_SOURCE_JAR), None);
    }

    #[test]
    fn jar_sides_clamped_fill_and_comparator_signal() {
        assert_eq!(
            jar_connectable_sides(Facing::North),
            [Direction::Up, Direction::Down, Direction::South]
        );
        assert_eq!(
            jar_connectable_sides(Facing::East),
            [Direction::Up, Direction::Down, Direction::West]
        );
        assert_eq!(jar_clamped_fill(-100), 0);
        assert_eq!(jar_clamped_fill(4_200), 4_200);
        assert_eq!(jar_clamped_fill(500_000), 10_000);

        // Bytecode MESourceJarBlock.getAnalogOutputSignal: floor(clampedFill / 10000.0 * 15.0)
        assert_eq!(jar_comparator_output(-50), 0);
        assert_eq!(jar_comparator_output(0), 0);
        assert_eq!(jar_comparator_output(666), 0);
        assert_eq!(jar_comparator_output(667), 1);
        assert_eq!(jar_comparator_output(5_000), 7);
        assert_eq!(jar_comparator_output(9_999), 14);
        assert_eq!(jar_comparator_output(10_000), 15);
        assert_eq!(jar_comparator_output(50_000), 15);
    }

    #[test]
    fn p2p_tunnels_and_spell_redirection() {
        let mut tunnel = SourceP2PTunnel::new(42, DEFAULT_OUTPUT_P2P_BUFFER);
        assert_eq!(tunnel.receive(600, true), 600);
        assert_eq!(tunnel.buffer, 0);
        assert_eq!(tunnel.receive(600, false), 600);
        assert_eq!(tunnel.receive(600, false), 400);
        assert_eq!(tunnel.buffer, 1_000);
        assert_eq!(tunnel.extract(250, true), 250);
        assert_eq!(tunnel.buffer, 1_000);
        assert_eq!(tunnel.extract(250, false), 250);
        assert_eq!(tunnel.buffer, 750);
        assert_eq!(tunnel.extract(9_000, false), 750);
        assert_eq!(tunnel.buffer, 0);

        // SpellP2PTunnelPart formula: max(0.1, 0.5 + 0.1 * min(2.0, accel - 0.5 * decel))
        assert!((spell_p2p_speed(0, 0) - 0.5).abs() < 1e-9);
        assert!((spell_p2p_speed(1, 0) - 0.6).abs() < 1e-9);
        assert!((spell_p2p_speed(2, 0) - 0.7).abs() < 1e-9);
        assert!((spell_p2p_speed(10, 0) - 0.7).abs() < 1e-9);
        assert!((spell_p2p_speed(0, 2) - 0.4).abs() < 1e-9);
        assert!((spell_p2p_speed(0, 20) - 0.1).abs() < 1e-9);
        assert_eq!(spell_p2p_velocity(Direction::East, 2, 0), [0.7, 0.0, 0.0]);
        assert!(is_spell_p2p_attunement("ars_nouveau:archmage_spell_book"));
        assert!(!is_spell_p2p_attunement("minecraft:stick"));
    }

    #[test]
    fn config_validation_and_world_state_pool() {
        let mut cfg = Config::default();
        assert_eq!(cfg.set_ae_per_source(32.0), Ok(32.0));
        assert!(cfg.set_ae_per_source(-1.0).is_err());
        assert!(cfg.set_ae_per_source(f64::NAN).is_err());
        assert_eq!(cfg.set_output_p2p_buffer(2_000), Ok(2_000));
        assert!(cfg.set_output_p2p_buffer(-5).is_err());

        let mut world = WorldState::new();
        assert_eq!(world.network_capacity(), 0);
        world.place_jar("minecraft:overworld", [0, 64, 0], Facing::North);
        world.place_jar("minecraft:overworld", [1, 64, 0], Facing::East);
        assert_eq!(world.network_capacity(), 20_000);
        assert_eq!(world.insert_network_source(12_500), 12_500);
        assert_eq!(world.network_source, 12_500);
        // Visual fill clamps at 10,000.
        assert_eq!(world.jars.values().next().unwrap().visual_fill, 10_000);
        assert_eq!(world.extract_network_source(5_000), 5_000);
        assert_eq!(world.jars.values().next().unwrap().visual_fill, 7_500);
        // Removing a jar shrinks capacity and clamps stored source.
        world.remove_jar("minecraft:overworld", [1, 64, 0]);
        assert_eq!(world.network_capacity(), 10_000);
        assert_eq!(world.network_source, 7_500);

        let ae = world.convert_at("minecraft:overworld", [2, 64, 0], 100);
        assert!((ae - 1_600.0).abs() < 1e-9);
        assert!((world.total_ae_generated - 1_600.0).abs() < 1e-9);
    }

    #[test]
    fn command_parser_and_formatting() {
        assert_eq!(format_source(0), "0");
        assert_eq!(format_source(999), "999");
        assert_eq!(format_source(1_000), "1,000");
        assert_eq!(format_source(25_600_000), "25,600,000");
        assert_eq!(format_source(-1_234), "-1,234");

        assert_eq!(parse_command("/arseng"), Ok(ArsengCommand::Status));
        assert_eq!(parse_command("arseng status"), Ok(ArsengCommand::Status));
        assert_eq!(
            parse_command("/arseng cell fill 5000"),
            Ok(ArsengCommand::CellFill(5_000))
        );
        assert_eq!(
            parse_command("/arseng cell drain 200"),
            Ok(ArsengCommand::CellDrain(200))
        );
        assert_eq!(
            parse_command("/arseng cell void on"),
            Ok(ArsengCommand::CellVoid(true))
        );
        assert_eq!(
            parse_command("/arseng convert 25"),
            Ok(ArsengCommand::Convert(25))
        );
        assert_eq!(
            parse_command("/arseng p2p source 7"),
            Ok(ArsengCommand::P2pSource(Some(7)))
        );
        assert_eq!(
            parse_command("/arseng p2p spell 2 1"),
            Ok(ArsengCommand::P2pSpell { accel: 2, decel: 1 })
        );
        assert_eq!(
            parse_command("/arseng config ae_per_source 24.5"),
            Ok(ArsengCommand::ConfigSetAe(24.5))
        );
        assert_eq!(
            parse_command("/arseng config output_p2p_buffer"),
            Ok(ArsengCommand::ConfigGetBuffer)
        );
        assert!(parse_command("/arseng unknown").is_err());
        assert!(parse_command("/other cmd").is_err());
        assert_eq!(APPARATUS_RECIPES.len(), 3);
    }
}
