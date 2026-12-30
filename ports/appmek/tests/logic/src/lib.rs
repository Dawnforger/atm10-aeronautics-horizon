#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn mod_and_item_ids_are_valid() {
        assert!(is_valid_id(MOD_ID));
        assert!(is_valid_id(KEY_TYPE_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("Bad:ID"));
        assert_eq!(ALL_ITEMS.len(), 12);
        for item in ALL_ITEMS {
            assert!(is_valid_id(item), "invalid item id: {item}");
            assert!(item.starts_with("appmek:"), "wrong namespace: {item}");
        }
    }

    #[test]
    fn key_type_constants_match_upstream() {
        assert_eq!(KEY_TYPE_ID, "appmek:chemical");
        assert_eq!(AMOUNT_PER_OPERATION, 125);
        assert_eq!(AMOUNT_PER_BYTE, 8_000);
        assert_eq!(AMOUNT_PER_UNIT, 1_000);
        assert_eq!(UNIT_SYMBOL, "B");
        assert_eq!(PORTABLE_CELL_TINT, 0x80CAFF);
        assert_eq!(PORTABLE_BASE_ENERGY, 20_000.0);
        assert_eq!(STORAGE_CELL_TOTAL_TYPES, 5);
        assert_eq!(PORTABLE_CELL_TOTAL_TYPES, 18);
    }

    #[test]
    fn tier_specs_match_ae2_storage_tier_and_appmek() {
        let cases = [
            (Tier::T1k, 1_024, 512, 8, 0.5),
            (Tier::T4k, 4_096, 2_048, 32, 1.0),
            (Tier::T16k, 16_384, 8_192, 128, 1.5),
            (Tier::T64k, 65_536, 32_768, 512, 2.0),
            (Tier::T256k, 262_144, 131_072, 2_048, 2.5),
        ];
        for (tier, cell_b, port_b, per_type, drain) in cases {
            assert_eq!(tier.cell_bytes(), cell_b);
            assert_eq!(tier.portable_bytes(), port_b);
            assert_eq!(tier.bytes_per_type(), per_type);
            assert_eq!(tier.cell_idle_drain(), drain);
            assert_eq!(Tier::parse(tier.label()), Some(tier));

            let storage = CellSpec::from_item_id(tier.storage_cell_id()).unwrap();
            assert!(!storage.portable);
            assert_eq!(storage.item_id(), tier.storage_cell_id());
            assert_eq!(storage.total_bytes(), cell_b);
            assert_eq!(storage.total_types(), 5);
            assert_eq!(storage.idle_drain(), drain);

            let portable = CellSpec::from_item_id(tier.portable_cell_id()).unwrap();
            assert!(portable.portable);
            assert_eq!(portable.item_id(), tier.portable_cell_id());
            assert_eq!(portable.total_bytes(), port_b);
            assert_eq!(portable.total_types(), 18);
            assert_eq!(portable.idle_drain(), 0.5);
        }
        assert!(CellSpec::from_item_id("appmek:chemical_cell_housing").is_none());
        assert!(CellSpec::from_item_id("appmek:chemical_p2p_tunnel").is_none());
    }

    #[test]
    fn cell_insert_extract_and_byte_math() {
        let spec = CellSpec {
            tier: Tier::T1k,
            portable: false,
        };
        let mut cell = ChemicalCellState::new(spec);
        assert!(cell.is_empty());
        assert_eq!(cell.status(), CellStatus::Empty);
        assert_eq!(cell.item_bar(), None);

        // 1,000 mB oxygen => 8 bytes/type + ceil(1000 / 8000) = 9 bytes used.
        assert_eq!(
            cell.insert("oxygen", 1_000, false, false),
            InsertResult::Inserted(1_000)
        );
        assert_eq!(cell.used_types(), 1);
        assert_eq!(cell.used_bytes(), 9);
        assert_eq!(cell.remaining_bytes(), 1_024 - 9);
        assert_eq!(cell.amount_of("mekanism:oxygen"), 1_000);
        assert_eq!(cell.status(), CellStatus::NotEmpty);
        assert!(cell.item_bar().is_some());

        // Simulate does not mutate.
        assert_eq!(
            cell.insert("hydrogen", 2_000, false, true),
            InsertResult::Inserted(2_000)
        );
        assert_eq!(cell.used_types(), 1);

        // Extract exact amount removes key completely.
        assert_eq!(cell.extract("mekanism:oxygen", 500, true), 500);
        assert_eq!(cell.amount_of("mekanism:oxygen"), 1_000);
        assert_eq!(cell.extract("mekanism:oxygen", 2_000, false), 1_000);
        assert!(cell.is_empty());
        assert_eq!(cell.used_bytes(), 0);
        assert_eq!(cell.item_bar(), None);
    }

    #[test]
    fn cell_enforces_type_limit_and_byte_capacity() {
        let spec = CellSpec {
            tier: Tier::T1k,
            portable: false,
        };
        let mut cell = ChemicalCellState::new(spec);
        for name in ["oxygen", "hydrogen", "chlorine", "sulfuric_acid", "ethene"] {
            assert_eq!(
                cell.insert(name, 1_000, false, false),
                InsertResult::Inserted(1_000)
            );
        }
        assert_eq!(cell.used_types(), 5);
        assert_eq!(cell.status(), CellStatus::TypesFull);
        assert_eq!(cell.item_bar().unwrap().1, CellStatus::TypesFull.color_rgb());

        // 6th type rejected.
        assert_eq!(
            cell.insert("brine", 1_000, false, false),
            InsertResult::Inserted(0)
        );

        // Existing type can fill remaining byte headroom: (1024 - 5*8) * 8000 = 7,872,000 mB total.
        let max_total = (1_024u64 - 5 * 8) * AMOUNT_PER_BYTE;
        let room = max_total - 5_000;
        assert_eq!(cell.available_space_for("mekanism:oxygen"), room);
        assert_eq!(
            cell.insert("oxygen", room + 50_000, false, false),
            InsertResult::Inserted(room)
        );
        assert_eq!(cell.used_bytes(), 1_024);
        assert_eq!(cell.remaining_bytes(), 0);
        assert_eq!(cell.status(), CellStatus::Full);
        assert_eq!(cell.item_bar(), Some((13, CellStatus::Full.color_rgb())));
    }

    #[test]
    fn radioactive_chemicals_blacklisted_everywhere() {
        let mut cell = ChemicalCellState::new(CellSpec {
            tier: Tier::T4k,
            portable: true,
        });
        assert_eq!(
            cell.insert("mekanism:polonium", 1_000, false, false),
            InsertResult::Blacklisted
        );
        assert_eq!(
            cell.insert("mekanism:nuclear_waste", 1_000, false, false),
            InsertResult::Blacklisted
        );
        assert_eq!(
            cell.insert("custom:spicy_gas", 1_000, true, false),
            InsertResult::Blacklisted
        );
        assert!(cell.is_empty());

        // Condenser & overflow voiding mirror mixin guards.
        assert!(!condenser_accepts("mekanism:plutonium", false));
        assert!(condenser_accepts("mekanism:oxygen", false));
        assert!(!can_void_overflow(true, "mekanism:polonium", false));
        assert!(!can_void_overflow(true, "custom:rad", true));
        assert!(can_void_overflow(true, "mekanism:hydrogen", false));
        assert!(!can_void_overflow(false, "mekanism:hydrogen", false));
    }

    #[test]
    fn upgrade_preserves_contents_and_disassemble_guards_non_empty() {
        let mut cell = ChemicalCellState::new(CellSpec {
            tier: Tier::T1k,
            portable: false,
        });
        assert_eq!(
            cell.insert("oxygen", 16_000, false, false),
            InsertResult::Inserted(16_000)
        );
        // Non-empty cannot disassemble.
        assert_eq!(cell.disassemble(), Err(DisassembleError::NotEmpty));

        // Same or lower tier rejected.
        assert_eq!(cell.upgrade_to(Tier::T1k), Err(UpgradeError::NotAnUpgrade));
        // Higher tier succeeds and refunds old component, keeping contents.
        assert_eq!(cell.upgrade_to(Tier::T16k), Ok("ae2:cell_component_1k"));
        assert_eq!(cell.spec.tier, Tier::T16k);
        assert_eq!(cell.amount_of("mekanism:oxygen"), 16_000);

        // Drain and disassemble returns exact recipe outputs.
        cell.extract("mekanism:oxygen", 16_000, false);
        assert_eq!(
            cell.disassemble().unwrap(),
            vec!["appmek:chemical_cell_housing", "ae2:cell_component_16k"]
        );

        let portable = ChemicalCellState::new(CellSpec {
            tier: Tier::T64k,
            portable: true,
        });
        assert_eq!(
            portable.disassemble().unwrap(),
            vec![
                "ae2:chest",
                "ae2:energy_cell",
                "appmek:chemical_cell_housing",
                "ae2:cell_component_64k"
            ]
        );
    }

    #[test]
    fn encode_decode_roundtrip_is_deterministic() {
        let spec = CellSpec {
            tier: Tier::T4k,
            portable: true,
        };
        let mut cell = ChemicalCellState::new(spec);
        cell.insert("oxygen", 4_500, false, false);
        cell.insert("hydrogen", 750, false, false);
        let encoded = cell.encode();
        assert_eq!(encoded, "mekanism:hydrogen=750;mekanism:oxygen=4500");
        let decoded = ChemicalCellState::decode(spec, &encoded);
        assert_eq!(decoded, cell);
        assert_eq!(
            decoded.entries(),
            vec![("mekanism:hydrogen", 750), ("mekanism:oxygen", 4_500)]
        );
    }

    #[test]
    fn p2p_tunnel_distribution_matches_upstream_algorithm() {
        // Empty outputs returns full remainder.
        let res = distribute_p2p_chemical(1_000, &[]);
        assert_eq!(res.total_inserted, 0);
        assert_eq!(res.remainder, 1_000);

        // Exact split.
        let res = distribute_p2p_chemical(1_000, &[500, 500]);
        assert_eq!(res.delivered, vec![500, 500]);
        assert_eq!(res.total_inserted, 1_000);
        assert_eq!(res.remainder, 0);

        // Spillover when first output caps out.
        let res = distribute_p2p_chemical(1_000, &[100, 1_000, 1_000]);
        // each = 333, overflow = 1000 % 333 = 1; first gets 334 -> accepts 100, overflow 234;
        // second gets 333 + 234 = 567; third gets 333.
        assert_eq!(res.delivered, vec![100, 567, 333]);
        assert_eq!(res.total_inserted, 1_000);
        assert_eq!(res.remainder, 0);

        // Amount smaller than output count: each=0, overflow=amount -> first output receives all.
        let res = distribute_p2p_chemical(2, &[10, 10, 10]);
        assert_eq!(res.delivered, vec![2, 0, 0]);
        assert_eq!(res.total_inserted, 2);
        assert_eq!(res.remainder, 0);

        // Insufficient total capacity leaves remainder.
        let res = distribute_p2p_chemical(1_000, &[200, 150]);
        assert_eq!(res.delivered, vec![200, 150]);
        assert_eq!(res.total_inserted, 350);
        assert_eq!(res.remainder, 650);
    }

    #[test]
    fn qio_adapter_enforces_security_and_capacity() {
        let owner = 0xAAu128;
        let stranger = 0xBBu128;
        let mut qio = QioAdapterState::new("base", QioAccess::Private { owner_uuid: owner }, 100);
        assert_eq!(qio.insert(Some(stranger), "minecraft:iron_ingot", 10), 0);
        assert_eq!(qio.insert(None, "minecraft:iron_ingot", 10), 0);
        assert_eq!(qio.insert(Some(owner), "minecraft:iron_ingot", 80), 80);
        assert_eq!(qio.insert(Some(owner), "minecraft:gold_ingot", 50), 20);
        assert_eq!(qio.total_items(), 100);
        assert_eq!(qio.extract(Some(stranger), "minecraft:iron_ingot", 10), 0);
        assert_eq!(qio.extract(Some(owner), "minecraft:iron_ingot", 30), 30);
        assert_eq!(qio.total_items(), 70);

        let mut pub_qio = QioAdapterState::new("shared", QioAccess::Public, 50);
        assert_eq!(pub_qio.insert(Some(stranger), "minecraft:cobblestone", 25), 25);
        assert_eq!(pub_qio.extract(None, "minecraft:cobblestone", 10), 10);
    }

    #[test]
    fn formatting_and_helpers() {
        assert_eq!(format_amount(0), "0 mB");
        assert_eq!(format_amount(125), "125 mB");
        assert_eq!(format_amount(1_000), "1 B");
        assert_eq!(format_amount(12_500), "12.5 B");
        assert_eq!(format_amount(12_050), "12.05 B");
        assert_eq!(portable_charge_rate(0), 80.0);
        assert_eq!(portable_charge_rate(2), 240.0);
        assert!(is_p2p_attunement_item("mekanism:basic_chemical_tank"));
        assert!(!is_p2p_attunement_item("minecraft:bucket"));
        assert_eq!(parse_capacities("100,200, 300"), Some(vec![100, 200, 300]));
        assert_eq!(parse_capacities("0,0"), Some(vec![0, 0]));
        assert_eq!(parse_capacities(""), None);
        assert_eq!(parse_capacities("100,"), None);
        assert_eq!(parse_capacities("bad"), None);
        assert_eq!(format_qio_frequency("base"), "QIO Frequency (base)");
    }

    #[test]
    fn available_space_and_blacklist_normalize_unnamespaced_ids() {
        let mut cell = ChemicalCellState::new(CellSpec {
            tier: Tier::T1k,
            portable: false,
        });
        for name in ["oxygen", "hydrogen", "chlorine", "sulfuric_acid", "ethene"] {
            assert_eq!(
                cell.insert(name, 1_000, false, false),
                InsertResult::Inserted(1_000)
            );
        }
        // Cell is at 5/5 types, so unnormalized "oxygen" MUST match stored "mekanism:oxygen".
        let expected = (1_024u64 - 5 * 8) * AMOUNT_PER_BYTE - 5_000;
        assert_eq!(cell.available_space_for("oxygen"), expected);
        assert_eq!(cell.available_space_for("MEKANISM:OXYGEN"), expected);
        assert_eq!(cell.available_space_for("brine"), 0);

        // Unnamespaced radioactive ids are rejected across all guards.
        assert!(is_chemical_blacklisted("polonium", false));
        assert!(is_chemical_blacklisted("PLUTONIUM", false));
        assert!(!condenser_accepts("nuclear_waste", false));
        assert!(!can_void_overflow(true, "spent_nuclear_waste", false));
    }

    #[test]
    fn upgrade_cards_and_equal_distribution_match_upstream() {
        let storage_1k = CellSpec {
            tier: Tier::T1k,
            portable: false,
        };
        assert_eq!(
            storage_1k.supported_upgrades(),
            &[
                (UpgradeCard::Inverter, 1),
                (UpgradeCard::EqualDistribution, 1),
                (UpgradeCard::Void, 1),
            ]
        );
        assert_eq!(UpgradeCard::Inverter.label(), "Inverter");
        assert_eq!(UpgradeCard::EqualDistribution.label(), "Equal Distribution");
        assert_eq!(UpgradeCard::Void.label(), "Void");
        assert_eq!(UpgradeCard::Energy.label(), "Energy");
        assert_eq!(UpgradeCard::Inverter.item_id(), "ae2:inverter_card");
        assert_eq!(
            UpgradeCard::EqualDistribution.item_id(),
            "ae2:equal_distribution_card"
        );
        assert_eq!(UpgradeCard::Void.item_id(), "ae2:void_card");
        assert_eq!(UpgradeCard::Energy.item_id(), "ae2:energy_card");

        // (1024 - 5 * 8) * 8000 / 5 = 1,574,400 mB per type.
        assert_eq!(storage_1k.equal_distribution_per_type_limit(), 1_574_400);

        let portable_1k = CellSpec {
            tier: Tier::T1k,
            portable: true,
        };
        assert_eq!(
            portable_1k.supported_upgrades(),
            &[(UpgradeCard::Inverter, 1), (UpgradeCard::Energy, 2)]
        );
    }

    #[test]
    fn decode_skips_invalid_and_zero_entries() {
        let spec = CellSpec {
            tier: Tier::T4k,
            portable: false,
        };
        let decoded = ChemicalCellState::decode(
            spec,
            " ;mekanism:oxygen=0;BAD ID=500;mekanism:chlorine=abc;mekanism:hydrogen=250; ",
        );
        assert_eq!(decoded.entries(), vec![("mekanism:hydrogen", 250)]);
    }
}
