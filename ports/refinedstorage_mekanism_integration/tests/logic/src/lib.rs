#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::{
        self, ChemicalStorage, ChemicalStorageVariant as V, EnergyConfig, MACHINE_CASING_ID,
        STORAGE_HOUSING_ID, StorageError, StorageKind, TransferAction,
    };

    #[test]
    fn exact_upstream_constants() {
        assert_eq!(rules::MOD_ID, "refinedstorage_mekanism_integration");
        assert_eq!(rules::BUCKET_AMOUNT, 1_000);
        assert_eq!(rules::PROCESSING_PATTERN_LIMIT, 16_000);
        assert_eq!(rules::DEFAULT_TRANSFER_RATE, 1_000);
        assert_eq!(rules::STACK_UPGRADE_TRANSFER_RATE, 64_000);
    }

    #[test]
    fn exact_capacities_and_energy_usage() {
        let cfg = EnergyConfig::default();
        assert_eq!(V::SixtyFourB.capacity_in_buckets(), Some(64));
        assert_eq!(V::SixtyFourB.capacity_mb(), Some(64_000));
        assert_eq!(cfg.usage_for(V::SixtyFourB), 2);

        assert_eq!(V::TwoHundredFiftySixB.capacity_in_buckets(), Some(256));
        assert_eq!(V::TwoHundredFiftySixB.capacity_mb(), Some(256_000));
        assert_eq!(cfg.usage_for(V::TwoHundredFiftySixB), 4);

        assert_eq!(V::ThousandTwentyFourB.capacity_in_buckets(), Some(1_024));
        assert_eq!(V::ThousandTwentyFourB.capacity_mb(), Some(1_024_000));
        assert_eq!(cfg.usage_for(V::ThousandTwentyFourB), 6);

        assert_eq!(V::EightThousandNinetyTwoB.capacity_in_buckets(), Some(8_192));
        assert_eq!(V::EightThousandNinetyTwoB.capacity_mb(), Some(8_192_000));
        assert_eq!(cfg.usage_for(V::EightThousandNinetyTwoB), 8);

        assert_eq!(V::Creative.capacity_in_buckets(), None);
        assert_eq!(V::Creative.capacity_mb(), None);
        assert_eq!(cfg.usage_for(V::Creative), 16);
    }

    #[test]
    fn ids_and_parsing_round_trip() {
        for v in V::ALL {
            assert_eq!(V::parse(v.name()), Some(v));
            assert_eq!(V::parse(v.block_id()), Some(v));
            assert_eq!(V::parse(v.disk_id()), Some(v));
            assert_eq!(
                V::from_container_id(v.block_id()),
                Some((v, StorageKind::Block))
            );
            assert_eq!(
                V::from_container_id(v.disk_id()),
                Some((v, StorageKind::Disk))
            );
            if let Some(part) = v.part_id() {
                assert_eq!(V::parse(part), Some(v));
                assert_eq!(V::from_part_id(part), Some(v));
            } else {
                assert_eq!(v, V::Creative);
            }
        }
        assert_eq!(V::parse("invalid_tier"), None);
        assert_eq!(V::from_container_id("minecraft:stone"), None);
        assert_eq!(V::from_part_id("minecraft:iron_ingot"), None);
    }

    #[test]
    fn finite_storage_insert_extract_simulate() {
        let mut s = ChemicalStorage::new(V::SixtyFourB);
        assert!(s.is_empty());
        assert_eq!(s.remaining_mb(), Some(64_000));

        // Simulate does not mutate
        assert_eq!(s.insert("mekanism:oxygen", 10_000, TransferAction::Simulate), 10_000);
        assert!(s.is_empty());

        // Execute inserts up to capacity
        assert_eq!(s.insert("mekanism:oxygen", 50_000, TransferAction::Execute), 50_000);
        assert_eq!(s.insert("mekanism:hydrogen", 20_000, TransferAction::Execute), 14_000);
        assert_eq!(s.stored_total(), 64_000);
        assert_eq!(s.remaining_mb(), Some(0));
        assert_eq!(s.chemical_count(), 2);
        assert!((s.fill_percent() - 100.0).abs() < 0.001);

        // Full tank rejects more
        assert_eq!(s.insert("mekanism:chlorine", 1_000, TransferAction::Execute), 0);

        // Simulate extract does not mutate
        assert_eq!(s.extract("mekanism:oxygen", 5_000, TransferAction::Simulate), 5_000);
        assert_eq!(s.amount_of("mekanism:oxygen"), 50_000);

        // Execute extract removes entry when zero
        assert_eq!(s.extract("mekanism:hydrogen", 50_000, TransferAction::Execute), 14_000);
        assert_eq!(s.amount_of("mekanism:hydrogen"), 0);
        assert_eq!(s.chemical_count(), 1);
        assert_eq!(s.remaining_mb(), Some(14_000));
    }

    #[test]
    fn creative_storage_is_infinite_and_non_depleting() {
        let mut s = ChemicalStorage::new(V::Creative);
        assert_eq!(s.insert("mekanism:fissile_fuel", 1_000_000_000, TransferAction::Execute), 1_000_000_000);
        assert_eq!(s.remaining_mb(), None);
        assert_eq!(s.fill_percent(), 0.0);
        // Extract returns requested amount without depleting stored reference
        assert_eq!(s.extract("mekanism:fissile_fuel", 999_999, TransferAction::Execute), 999_999);
        assert_eq!(s.amount_of("mekanism:fissile_fuel"), 1_000_000_000);
        // Absent chemical still extracts 0
        assert_eq!(s.extract("mekanism:nuclear_waste", 100, TransferAction::Execute), 0);
    }

    #[test]
    fn invalid_ids_and_zero_amounts_rejected() {
        let mut s = ChemicalStorage::new(V::SixtyFourB);
        assert_eq!(s.insert("", 1_000, TransferAction::Execute), 0);
        assert_eq!(s.insert("BAD ID!", 1_000, TransferAction::Execute), 0);
        assert_eq!(s.insert("mekanism:steam", 0, TransferAction::Execute), 0);
        assert_eq!(s.extract("mekanism:steam", 0, TransferAction::Execute), 0);
        assert!(s.is_empty());
    }

    #[test]
    fn disassembly_rules_match_upstream() {
        let mut s = ChemicalStorage::new(V::TwoHundredFiftySixB);
        assert_eq!(
            s.try_disassemble(StorageKind::Disk),
            Ok((STORAGE_HOUSING_ID, V::TwoHundredFiftySixB.part_id()))
        );
        assert_eq!(
            s.try_disassemble(StorageKind::Block),
            Ok((MACHINE_CASING_ID, V::TwoHundredFiftySixB.part_id()))
        );

        // Non-empty refuses disassembly
        s.insert("mekanism:oxygen", 1, TransferAction::Execute);
        assert_eq!(s.try_disassemble(StorageKind::Disk), Err(StorageError::NotEmpty));
        assert_eq!(s.try_disassemble(StorageKind::Block), Err(StorageError::NotEmpty));

        // Clear restores disassemblability
        assert_eq!(s.clear(), 1);
        assert!(s.try_disassemble(StorageKind::Disk).is_ok());

        // Creative has no storage part byproduct
        let creative = ChemicalStorage::new(V::Creative);
        assert_eq!(creative.try_disassemble(StorageKind::Disk), Ok((STORAGE_HOUSING_ID, None)));
        assert_eq!(creative.try_disassemble(StorageKind::Block), Ok((MACHINE_CASING_ID, None)));
    }

    #[test]
    fn upgrade_paths_and_craft_matching_preserve_contents() {
        assert!(V::SixtyFourB.can_upgrade_to(V::TwoHundredFiftySixB));
        assert!(V::SixtyFourB.can_upgrade_to(V::ThousandTwentyFourB));
        assert!(V::SixtyFourB.can_upgrade_to(V::EightThousandNinetyTwoB));
        assert!(!V::SixtyFourB.can_upgrade_to(V::SixtyFourB));
        assert!(!V::SixtyFourB.can_upgrade_to(V::Creative));
        assert!(!V::EightThousandNinetyTwoB.can_upgrade_to(V::TwoHundredFiftySixB));
        assert!(!V::Creative.can_upgrade_to(V::EightThousandNinetyTwoB));

        let mut src = ChemicalStorage::new(V::SixtyFourB);
        src.insert("mekanism:ethylene", 42_000, TransferAction::Execute);

        let matched = rules::match_upgrade_craft(&[
            (V::SixtyFourB.disk_id(), Some(&src)),
            (V::ThousandTwentyFourB.part_id().unwrap(), None),
            ("minecraft:air", None),
        ])
        .expect("valid upgrade match");
        assert_eq!(matched.kind, StorageKind::Disk);
        assert_eq!(matched.from, V::SixtyFourB);
        assert_eq!(matched.to, V::ThousandTwentyFourB);
        assert_eq!(matched.upgraded.amount_of("mekanism:ethylene"), 42_000);
        assert_eq!(matched.upgraded.capacity_mb(), Some(1_024_000));

        // Invalid: extra ingredient
        assert!(
            rules::match_upgrade_craft(&[
                (V::SixtyFourB.disk_id(), Some(&src)),
                (V::TwoHundredFiftySixB.part_id().unwrap(), None),
                ("minecraft:stone", None),
            ])
            .is_none()
        );

        // Invalid: downgrade
        assert!(
            rules::match_upgrade_craft(&[
                (V::EightThousandNinetyTwoB.block_id(), None),
                (V::TwoHundredFiftySixB.part_id().unwrap(), None),
            ])
            .is_none()
        );
    }

    #[test]
    fn codec_round_trip_and_clamping() {
        let mut s = ChemicalStorage::new(V::SixtyFourB);
        s.insert("mekanism:oxygen", 12_345, TransferAction::Execute);
        s.insert("mekanism:chlorine", 6_789, TransferAction::Execute);
        let encoded = s.encode_contents();
        // BTreeMap guarantees deterministic alphabetical order
        assert_eq!(encoded, "mekanism:chlorine=6789;mekanism:oxygen=12345");
        let decoded = ChemicalStorage::decode_contents(V::SixtyFourB, &encoded);
        assert_eq!(decoded, s);

        // Overflowing payload clamps cleanly to tier capacity
        let clamped = ChemicalStorage::decode_contents(V::SixtyFourB, "mekanism:oxygen=999999");
        assert_eq!(clamped.stored_total(), 64_000);
        // Malformed segments are skipped safely
        let partial = ChemicalStorage::decode_contents(
            V::SixtyFourB,
            "badentry;mekanism:steam=notanumber;mekanism:oxygen=500",
        );
        assert_eq!(partial.amount_of("mekanism:oxygen"), 500);
        assert_eq!(partial.chemical_count(), 1);
    }

    #[test]
    fn transfer_quota_rules() {
        assert_eq!(rules::transfer_quota(false, 500), 500);
        assert_eq!(rules::transfer_quota(false, 10_000), 1_000);
        assert_eq!(rules::transfer_quota(true, 10_000), 10_000);
        assert_eq!(rules::transfer_quota(true, 100_000), 64_000);
    }

    #[test]
    fn formatting_outputs_contain_key_fields() {
        let cfg = EnergyConfig::default();
        let all = rules::format_all_tiers(cfg);
        assert!(all.contains("64b"));
        assert!(all.contains("8192b"));
        assert!(all.contains("creative"));
        assert!(all.contains("64000 mB/op"));

        let tier = rules::format_tier_info(V::EightThousandNinetyTwoB, cfg);
        assert!(tier.contains("8192B (8192000 mB)"));
        assert!(tier.contains("8 FE/t"));
        assert!(tier.contains("upgrades_from=[64b, 256b, 1024b]"));
    }

    #[test]
    fn smoke_mod_id_valid() {
        assert!(rules::is_valid_id(rules::MOD_ID));
        assert!(rules::is_valid_id(rules::STORAGE_COMPONENT_ID));
        assert!(rules::is_valid_id(rules::STORAGE_BLOCK_ENTITY_ID));
        assert!(!rules::is_valid_id(""));
    }

    #[test]
    fn from_block_id_and_block_upgrade_paths() {
        for v in V::ALL {
            assert_eq!(V::from_block_id(v.block_id()), Some(v));
            assert_eq!(V::from_block_id(v.disk_id()), None);
        }
        assert_eq!(V::from_block_id("minecraft:iron_block"), None);

        let mut src = ChemicalStorage::new(V::TwoHundredFiftySixB);
        src.insert("mekanism:sulfuric_acid", 123_456, TransferAction::Execute);
        let matched = rules::match_upgrade_craft(&[
            (V::TwoHundredFiftySixB.block_id(), Some(&src)),
            (V::EightThousandNinetyTwoB.part_id().unwrap(), None),
        ])
        .expect("block upgrade match");
        assert_eq!(matched.kind, StorageKind::Block);
        assert_eq!(matched.from, V::TwoHundredFiftySixB);
        assert_eq!(matched.to, V::EightThousandNinetyTwoB);
        assert_eq!(matched.upgraded.amount_of("mekanism:sulfuric_acid"), 123_456);
    }

    #[test]
    fn creative_codec_and_summary_format() {
        let mut c = ChemicalStorage::new(V::Creative);
        c.insert("mekanism:antimatter", 1, TransferAction::Execute);
        let encoded = c.encode_contents();
        let mut decoded = ChemicalStorage::decode_contents(V::Creative, &encoded);
        assert_eq!(decoded, c);
        assert!(decoded.summary(StorageKind::Block).contains("Infinite"));
        assert!(decoded.summary(StorageKind::Block).contains("16 FE/t"));
        assert_eq!(decoded.clear(), 1);
        assert!(decoded.summary(StorageKind::Disk).contains("empty (disassemblable)"));
    }
}
