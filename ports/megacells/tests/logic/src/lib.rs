#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn mod_id_validation() {
        assert!(is_valid_id(MOD_ID));
        assert!(is_valid_id("minecraft:iron_ingot"));
        assert!(is_valid_id("megacells:1m_crafting_storage"));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("BadCase"));
        assert!(!is_valid_id("has space"));
    }

    #[test]
    fn storage_tiers_match_megaitems_bytecode() {
        let expected = [
            (CellTier::M1, 6, "1m", 1_024, 1_048_576, 8_192, 3.0, 27),
            (CellTier::M4, 7, "4m", 4_096, 4_194_304, 32_768, 3.5, 36),
            (CellTier::M16, 8, "16m", 16_384, 16_777_216, 131_072, 4.0, 45),
            (CellTier::M64, 9, "64m", 65_536, 67_108_864, 524_288, 4.5, 54),
            (CellTier::M256, 10, "256m", 262_144, 268_435_456, 2_097_152, 5.0, 63),
        ];
        for (tier, idx, prefix, kb, bytes, bpt, drain, p_slots) in expected {
            assert_eq!(tier.index(), idx);
            assert_eq!(tier.prefix(), prefix);
            assert_eq!(tier.kilo_bytes(), kb);
            assert_eq!(tier.bytes(), bytes);
            assert_eq!(tier.bytes_per_type(), bpt);
            assert!((tier.idle_drain() - drain).abs() < 1e-9);
            assert_eq!(tier.portable_item_slots(), p_slots);
            assert_eq!(tier.portable_other_slots(), 18);
        }
    }

    #[test]
    fn tier_parsing_from_item_and_block_ids() {
        assert_eq!(CellTier::from_item_id("megacells:item_storage_cell_1m"), Some(CellTier::M1));
        assert_eq!(CellTier::from_item_id("megacells:portable_item_cell_16m"), Some(CellTier::M16));
        assert_eq!(CellTier::from_item_id("megacells:fluid_storage_cell_256m"), Some(CellTier::M256));
        assert_eq!(CellTier::from_item_id("megacells:1m_crafting_storage"), Some(CellTier::M1));
        assert_eq!(CellTier::from_item_id("megacells:bulk_item_cell"), None);
    }

    #[test]
    fn energy_cell_exact_limits_and_fullness() {
        assert_eq!(MEGA_ENERGY_CELL_MAX_AE, 12_800_000);
        assert_eq!(MEGA_ENERGY_CELL_MAX_RATE_AE, 3_200);
        assert_eq!(MEGA_ENERGY_CELL_MAX_FE, 25_600_000);
        assert_eq!(MEGA_ENERGY_CELL_MAX_RATE_FE, 6_400);

        let mut cell = EnergyCell::new_superdense();
        assert_eq!(cell.fullness(), 0);
        assert_eq!(cell.insert_ae(50_000), 3_200);
        assert_eq!(cell.stored_ae(), 3_200);
        assert_eq!(cell.stored_fe(), 6_400);

        // Fill completely in 4,000 ticks at max rate
        for _ in 0..3_999 {
            assert_eq!(cell.insert_ae(10_000), 3_200);
        }
        assert_eq!(cell.stored_ae(), MEGA_ENERGY_CELL_MAX_AE);
        assert_eq!(cell.fullness(), 4);
        assert_eq!(cell.insert_ae(100), 0);

        assert_eq!(cell.extract_ae(9_999), 3_200);
        assert_eq!(cell.stored_ae(), MEGA_ENERGY_CELL_MAX_AE - 3_200);
        assert_eq!(EnergyCell::fullness_from_fe(0), 0);
        assert_eq!(EnergyCell::fullness_from_fe(12_800_000), 2);
        assert_eq!(EnergyCell::fullness_from_fe(25_600_000), 4);
    }

    #[test]
    fn crafting_unit_specs_and_threads() {
        let acc = CraftingUnitSpec::from_block_id("megacells:mega_crafting_accelerator").unwrap();
        assert_eq!(acc.co_processors(), 4);
        assert_eq!(acc.storage_bytes(), 0);

        let s256 = CraftingUnitSpec::from_block_id("megacells:256m_crafting_storage").unwrap();
        assert_eq!(s256.storage_bytes(), 268_435_456);
        assert_eq!(s256.co_processors(), 0);

        let mon = CraftingUnitSpec::from_block_id("megacells:mega_crafting_monitor").unwrap();
        assert_eq!(mon.co_processors(), 0);
        assert_eq!(mon.storage_bytes(), 0);
        assert!(CraftingUnitSpec::from_block_id("minecraft:stone").is_none());
    }

    #[test]
    fn compression_registry_and_overrides() {
        let reg = CompressionRegistry::default();
        assert!(reg.chain_count() >= 25);

        // 3-tier metal chain
        let iron = reg.chain_for("minecraft:iron_ingot");
        assert_eq!(iron.len(), 3);
        assert_eq!(iron.unit_factor("minecraft:iron_nugget"), 1);
        assert_eq!(iron.unit_factor("minecraft:iron_ingot"), 9);
        assert_eq!(iron.unit_factor("minecraft:iron_block"), 81);

        // Ice override chain: ice -> packed_ice -> blue_ice
        let ice = reg.chain_for("minecraft:packed_ice");
        assert_eq!(ice.len(), 3);
        assert_eq!(ice.unit_factor("minecraft:blue_ice"), 81);

        // Amethyst override: 4 shards -> 1 block
        let am = reg.chain_for("minecraft:amethyst_shard");
        assert_eq!(am.len(), 2);
        assert_eq!(am.unit_factor("minecraft:amethyst_block"), 4);

        // Seeds disabled (#c:seeds -> NONE)
        let seeds = reg.chain_for("minecraft:wheat_seeds");
        assert_eq!(seeds.len(), 1);
        assert_eq!(seeds.unit_factor("minecraft:wheat_seeds"), 1);

        // Decompression pairs
        let pairs = iron.decompression_pairs(2);
        assert_eq!(pairs.len(), 2);
        assert_eq!(pairs[0], ("minecraft:iron_ingot".into(), 1, "minecraft:iron_nugget".into(), 9));
        assert_eq!(pairs[1], ("minecraft:iron_block".into(), 1, "minecraft:iron_ingot".into(), 9));
    }

    #[test]
    fn compression_decompose_and_trace_units() {
        let reg = CompressionRegistry::default();
        let iron = reg.chain_for("minecraft:iron_ingot");
        // 2 blocks (162) + 3 ingots (27) + 4 nuggets (4) = 193 nuggets
        let stacks = iron.decompose(193, 2);
        assert_eq!(
            stacks,
            vec![
                ("minecraft:iron_nugget".into(), 4),
                ("minecraft:iron_ingot".into(), 3),
                ("minecraft:iron_block".into(), 2),
            ]
        );
        assert_eq!(iron.trace_units(193, 2), 31);
        assert_eq!(iron.trace_units(193, 1), 4);
        assert_eq!(iron.trace_units(193, 0), 0);

        // With cutoff at ingots (1): 21 ingots, 4 nuggets
        let stacks_ingot = iron.decompose(193, 1);
        assert_eq!(
            stacks_ingot,
            vec![
                ("minecraft:iron_nugget".into(), 4),
                ("minecraft:iron_ingot".into(), 21),
            ]
        );
    }

    #[test]
    fn bulk_cell_insert_extract_filter_and_codec() {
        let reg = CompressionRegistry::default();
        let mut cell = BulkCell::default();
        assert_eq!(cell.status(), CellState::Empty);

        // Store 2 iron blocks (= 162 nuggets)
        assert_eq!(cell.insert("minecraft:iron_block", 2, &reg), 2);
        assert_eq!(cell.status(), CellState::NotEmpty);
        assert_eq!(cell.stored_item.as_deref(), Some("minecraft:iron_nugget"));
        assert_eq!(cell.unit_count, 162);

        // Reject unrelated item
        assert_eq!(cell.insert("minecraft:gold_ingot", 10, &reg), 0);

        // Extract 5 iron ingots (= 45 nuggets, leaves 117)
        assert_eq!(cell.extract("minecraft:iron_ingot", 5, &reg), 5);
        assert_eq!(cell.unit_count, 117);

        // Mismatched filter rejected while non-empty
        assert!(cell.set_filter(Some("minecraft:diamond".into()), &reg).is_err());
        // Compatible chain filter accepted
        assert!(cell.set_filter(Some("minecraft:iron_ingot".into()), &reg).is_ok());

        // Huge u128 insert (beyond u64::MAX!)
        let big: u128 = 1_000_000_000_000_000_000_000;
        assert_eq!(cell.insert("minecraft:iron_block", big, &reg), big);

        // Round-trip encode/decode preserves exact u128 value
        let encoded = cell.encode();
        let decoded = BulkCell::decode(&encoded).unwrap();
        assert_eq!(decoded, cell);
        assert_eq!(decoded.unit_count, 117 + big * 81);
    }

    #[test]
    fn radioactive_cell_config_gating_and_capacity() {
        assert_eq!(RADIOACTIVE_CELL_MAX_MB, 256_000);
        let default_cfg = MegaConfig::default();
        assert!(!default_cfg.spent_nuclear_waste_allowed);

        let mut cell = RadioactiveCell::default();
        assert_eq!(cell.status(), CellState::Empty);

        // Spent nuclear waste rejected by default
        assert_eq!(cell.insert("mekanism:spent_nuclear_waste", 1_000, &default_cfg), 0);
        assert_eq!(cell.status(), CellState::Empty);

        // Allowed when config enabled
        let allow_cfg = MegaConfig { spent_nuclear_waste_allowed: true };
        assert_eq!(cell.insert("mekanism:spent_nuclear_waste", 150_000, &allow_cfg), 150_000);
        assert_eq!(cell.status(), CellState::TypesFull); // >= 50%

        // Clamps to 256,000 mB
        assert_eq!(cell.insert("mekanism:spent_nuclear_waste", 200_000, &allow_cfg), 106_000);
        assert_eq!(cell.status(), CellState::Full);

        // Extract empties back to Empty
        assert_eq!(cell.extract("mekanism:spent_nuclear_waste", 300_000), 256_000);
        assert_eq!(cell.status(), CellState::Empty);
        assert!(cell.stored_chemical.is_none());
    }

    #[test]
    fn standard_cell_byte_and_type_accounting() {
        let mut cell = StandardCell::new_item(CellTier::M1);
        assert_eq!(cell.status(), CellState::Empty);
        assert_eq!(cell.max_types, 63);
        assert_eq!(cell.total_bytes(), 1_048_576);
        assert_eq!(cell.bytes_per_type(), 8_192);

        // First type: 8,192 bytes overhead + ceil(9/8) = 2 bytes data
        assert_eq!(cell.insert("minecraft:stone", 9), 9);
        assert_eq!(cell.used_types(), 1);
        assert_eq!(cell.used_bytes(), 8_194);
        assert_eq!(cell.status(), CellState::NotEmpty);

        // Fill up to 63 types
        for i in 1..63 {
            assert_eq!(cell.insert(&format!("minecraft:item_{i}"), 1), 1);
        }
        assert_eq!(cell.used_types(), 63);
        assert_eq!(cell.status(), CellState::TypesFull);
        // 64th type refused
        assert_eq!(cell.insert("minecraft:item_overflow", 1), 0);

        // Serialization round-trip
        let enc = cell.encode();
        let dec = StandardCell::decode(&enc).unwrap();
        assert_eq!(dec, cell);

        // Extract removes type when zero
        assert_eq!(cell.extract("minecraft:stone", 9), 9);
        assert_eq!(cell.used_types(), 62);
    }

    #[test]
    fn push_direction_cycles_all_seven_states() {
        let mut d = PushDirection::All;
        let seen: Vec<&str> = (0..7)
            .map(|_| {
                let s = d.as_str();
                d = d.next();
                s
            })
            .collect();
        assert_eq!(seen, vec!["ALL", "DOWN", "UP", "NORTH", "SOUTH", "WEST", "EAST"]);
        assert_eq!(d, PushDirection::All);
    }

    #[test]
    fn lava_transforms_and_commands() {
        assert_eq!(LAVA_TRANSFORMS.len(), 3);
        assert!(LAVA_TRANSFORMS.iter().all(|r| r.result_count == 2));

        assert_eq!(MegaCommand::parse("/megacells"), Some(MegaCommand::Info));
        assert_eq!(MegaCommand::parse("megacells cells"), Some(MegaCommand::Cells));
        assert_eq!(
            MegaCommand::parse("megacells compress minecraft:amethyst_shard"),
            Some(MegaCommand::Compress {
                item_id: "minecraft:amethyst_shard".into()
            })
        );
        assert_eq!(MegaCommand::parse("megacells cutoff 2"), Some(MegaCommand::Cutoff { step: 2 }));
        assert_eq!(MegaCommand::parse("megacells store 64"), Some(MegaCommand::Store { amount: 64 }));
        assert_eq!(MegaCommand::parse("megacells unknown"), None);
        assert_eq!(MegaCommand::parse("say hello"), None);
    }

    #[test]
    fn formatting_helper() {
        assert_eq!(format_commas(0), "0");
        assert_eq!(format_commas(999), "999");
        assert_eq!(format_commas(1_048_576), "1,048,576");
        assert_eq!(format_commas(268_435_456), "268,435,456");
    }

    #[test]
    fn diamond_and_emerald_and_all_override_chains() {
        let reg = CompressionRegistry::default();
        let diamond = reg.chain_for("minecraft:diamond");
        assert_eq!(diamond.len(), 2);
        assert_eq!(diamond.unit_factor("minecraft:diamond"), 1);
        assert_eq!(diamond.unit_factor("minecraft:diamond_block"), 9);
        assert_eq!(
            diamond.decompose(19, 1),
            vec![
                ("minecraft:diamond".into(), 1),
                ("minecraft:diamond_block".into(), 2),
            ]
        );

        let emerald = reg.chain_for("minecraft:emerald");
        assert_eq!(emerald.len(), 2);
        assert_eq!(emerald.unit_factor("minecraft:emerald_block"), 9);

        let overrides = [
            ("minecraft:amethyst_shard", "minecraft:amethyst_block", 4),
            ("minecraft:clay_ball", "minecraft:clay", 4),
            ("minecraft:glowstone_dust", "minecraft:glowstone", 4),
            ("minecraft:honeycomb", "minecraft:honeycomb_block", 4),
            ("minecraft:ice", "minecraft:blue_ice", 81),
            ("minecraft:magma_cream", "minecraft:magma_block", 4),
            ("minecraft:melon_slice", "minecraft:melon", 9),
            ("minecraft:pointed_dripstone", "minecraft:dripstone_block", 4),
            ("minecraft:quartz", "minecraft:quartz_block", 4),
            ("minecraft:snowball", "minecraft:snow_block", 4),
            ("minecraft:string", "minecraft:white_wool", 4),
        ];
        for (base, compressed, factor) in overrides {
            let chain = reg.chain_for(base);
            assert_eq!(chain.unit_factor(compressed), factor, "bad factor for {base}->{compressed}");
        }
    }

    #[test]
    fn fluid_standard_cell_enforces_18_types() {
        let mut cell = StandardCell::new_fluid(CellTier::M4);
        assert_eq!(cell.max_types, 18);
        assert_eq!(cell.total_bytes(), 4_194_304);
        for i in 0..18 {
            assert_eq!(cell.insert(&format!("minecraft:fluid_{i}"), 8), 8);
        }
        assert_eq!(cell.status(), CellState::TypesFull);
        assert_eq!(cell.insert("minecraft:fluid_overflow", 8), 0);
        let decoded = StandardCell::decode(&cell.encode()).unwrap();
        assert_eq!(decoded, cell);
    }

    #[test]
    fn bulk_cell_edge_cases_cutoff_and_uncompressed_mode() {
        let reg = CompressionRegistry::default();
        let mut cell = BulkCell::default();
        assert_eq!(cell.extract("minecraft:iron_ingot", 1, &reg), 0);
        assert_eq!(cell.insert("minecraft:iron_ingot", 0, &reg), 0);

        // Insert diamond blocks -> 9 diamonds per block
        assert_eq!(cell.insert("minecraft:diamond_block", 3, &reg), 3);
        assert_eq!(cell.stored_item.as_deref(), Some("minecraft:diamond"));
        assert_eq!(cell.unit_count, 27);
        assert_eq!(cell.compression_cutoff, 1);
        assert_eq!(cell.cycle_cutoff(&reg), 0);
        assert_eq!(cell.cycle_cutoff(&reg), 1);

        // Uncompressed mode rejects block variant when base stored
        let mut raw = BulkCell {
            compression_enabled: false,
            ..Default::default()
        };
        assert_eq!(raw.insert("minecraft:iron_ingot", 10, &reg), 10);
        assert_eq!(raw.insert("minecraft:iron_block", 1, &reg), 0);
        assert_eq!(raw.extract("minecraft:iron_ingot", 10, &reg), 10);
        assert_eq!(raw.status(), CellState::Empty);
        assert!(raw.stored_item.is_none());
    }

    #[test]
    fn all_crafting_units_and_command_edge_cases() {
        let expected_storage = [
            ("megacells:1m_crafting_storage", 1_048_576),
            ("megacells:4m_crafting_storage", 4_194_304),
            ("megacells:16m_crafting_storage", 16_777_216),
            ("megacells:64m_crafting_storage", 67_108_864),
            ("megacells:256m_crafting_storage", 268_435_456),
        ];
        for (id, bytes) in expected_storage {
            let spec = CraftingUnitSpec::from_block_id(id).unwrap();
            assert_eq!(spec.storage_bytes(), bytes);
            assert_eq!(spec.co_processors(), 0);
        }
        assert_eq!(
            CraftingUnitSpec::from_block_id("megacells:mega_crafting_unit")
                .unwrap()
                .storage_bytes(),
            0
        );
        assert_eq!(MegaCommand::parse("/megacells blocks"), Some(MegaCommand::Blocks));
        assert_eq!(MegaCommand::parse("megacells cell"), Some(MegaCommand::Cell));
        assert_eq!(MegaCommand::parse("megacells compress BadID!"), None);
        assert_eq!(MegaCommand::parse("megacells cutoff abc"), None);
        assert_eq!(MegaCommand::parse("megacells store"), None);
    }

    #[test]
    fn all_declared_ids_are_valid() {
        for id in ALL_BLOCKS
            .iter()
            .chain(CRAFTING_UNIT_BLOCKS.iter())
            .chain(ITEM_STORAGE_CELLS.iter())
            .chain(PORTABLE_ITEM_CELLS.iter())
            .chain(FLUID_STORAGE_CELLS.iter())
            .chain(PORTABLE_FLUID_CELLS.iter())
            .chain(ADDON_INFO_CELLS.iter())
        {
            assert!(is_valid_id(id), "invalid id: {id}");
        }
        assert_eq!(ALL_BLOCKS.len(), 15);
    }
}
