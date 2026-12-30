#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::{
        self, CodecError, CuriosSlotReference, EntityBinding, PlaceKeyTable, SlotContainer,
        SlotDefinition, SlotMutationError,
    };

    #[test]
    fn upstream_constants_match_jar_metadata() {
        assert_eq!(rules::MOD_ID, "refinedstorage_curios_integration");
        assert_eq!(rules::SLOT_IDENTIFIER, "refinedstorage_curios_integration");
        assert_eq!(rules::SLOT_ORDER, 5);
        assert_eq!(rules::SLOT_SIZE, 2);
        assert_eq!(rules::SLOT_ICON, "refinedstorage_curios_integration:slot/curios");
        assert_eq!(rules::FACTORY_ID, "refinedstorage_curios_integration:curios");
        assert_eq!(rules::ITEM_TAG, "curios:refinedstorage_curios_integration");
        assert_eq!(
            rules::LANG_KEY,
            "curios.identifier.refinedstorage_curios_integration"
        );
        assert_eq!(rules::LANG_DISPLAY, "Refined Storage");
        assert_eq!(rules::REQUIRED_ITEMS.len(), 4);
        assert_eq!(rules::OPTIONAL_ITEMS.len(), 2);
        assert_eq!(rules::ELIGIBLE_ITEMS.len(), 6);
        assert!(rules::is_valid_id(rules::MOD_ID));
        assert!(rules::is_valid_id(rules::FACTORY_ID));
        assert!(rules::is_valid_id(rules::ITEM_TAG));
        assert!(!rules::is_valid_id(""));
        assert!(!rules::is_valid_id("UpperCase"));
    }

    #[test]
    fn eligible_items_match_curios_tag() {
        for item in [
            "refinedstorage:portable_grid",
            "refinedstorage:creative_portable_grid",
            "refinedstorage:wireless_grid",
            "refinedstorage:creative_wireless_grid",
            "refinedstorage_quartz_arsenal:wireless_crafting_grid",
            "refinedstorage_quartz_arsenal:creative_wireless_crafting_grid",
        ] {
            assert!(rules::is_eligible_item_id(item), "expected eligible: {item}");
        }
        assert!(!rules::is_eligible_item_id("minecraft:dirt"));
        assert!(!rules::is_eligible_item_id("refinedstorage:grid"));
    }

    #[test]
    fn eligible_entities_and_binding() {
        let binding = EntityBinding::upstream_default();
        assert!(rules::is_eligible_entity_id("player"));
        assert!(rules::is_eligible_entity_id("minecraft:player"));
        assert!(!rules::is_eligible_entity_id("minecraft:zombie"));
        assert!(binding.grants_slot("player", rules::SLOT_IDENTIFIER));
        assert!(binding.grants_slot("minecraft:player", rules::SLOT_IDENTIFIER));
        assert!(!binding.grants_slot("minecraft:pig", rules::SLOT_IDENTIFIER));
        assert!(!binding.grants_slot("player", "ring"));
    }

    #[test]
    fn slot_definition_validation() {
        let def = SlotDefinition::upstream_default();
        assert_eq!(def.validate(), Ok(()));
        assert_eq!(def.order, 5);
        assert_eq!(def.size, 2);

        let mut bad_size = def.clone();
        bad_size.size = 0;
        assert!(bad_size.validate().is_err());

        let mut bad_icon = def.clone();
        bad_icon.icon = "no_namespace".into();
        assert!(bad_icon.validate().is_err());

        let mut bad_id = def;
        bad_id.identifier = "BAD ID".into();
        assert!(bad_id.validate().is_err());
    }

    #[test]
    fn slot_reference_flags_and_bounds() {
        let r0 = CuriosSlotReference::for_rs(0);
        assert_eq!(r0.identifier, rules::SLOT_IDENTIFIER);
        assert_eq!(r0.index, 0);
        assert_eq!(r0.factory_id(), rules::FACTORY_ID);
        assert!(!r0.is_disabled_slot(0));
        assert!(!r0.is_disabled_slot(1));
        assert!(!r0.is_disabled_slot(99));
        assert!(rules::is_valid_slot_index(0));
        assert!(rules::is_valid_slot_index(1));
        assert!(!rules::is_valid_slot_index(-1));
        assert!(!rules::is_valid_slot_index(2));
    }

    #[test]
    fn stream_codec_round_trips_exact_wire_format() {
        let original = CuriosSlotReference::for_rs(1);
        let bytes = original.encode_stream().unwrap();
        // Length of "refinedstorage_curios_integration" is 33 (fits in 1 VarInt byte = 0x21).
        assert_eq!(bytes[0], 33);
        assert_eq!(&bytes[1..34], rules::SLOT_IDENTIFIER.as_bytes());
        assert_eq!(&bytes[34..38], &1i32.to_be_bytes());
        assert_eq!(bytes.len(), 38);

        let decoded = CuriosSlotReference::decode_stream_exact(&bytes).unwrap();
        assert_eq!(decoded, original);

        // Multi-byte VarInt string (> 127 bytes) + negative index edge case.
        let long_id = "a".repeat(200);
        let r_long = CuriosSlotReference::new(long_id.clone(), -7);
        let long_bytes = r_long.encode_stream().unwrap();
        assert_eq!(long_bytes[0], 0xC8); // 200 = 0x48 | 0x80, 0x01
        assert_eq!(long_bytes[1], 0x01);
        let decoded_long = CuriosSlotReference::decode_stream_exact(&long_bytes).unwrap();
        assert_eq!(decoded_long, r_long);

        // Empty identifier round-trip.
        let empty = CuriosSlotReference::new("", 0);
        let empty_bytes = empty.encode_stream().unwrap();
        assert_eq!(empty_bytes, vec![0, 0, 0, 0, 0]);
        assert_eq!(CuriosSlotReference::decode_stream_exact(&empty_bytes).unwrap(), empty);
    }

    #[test]
    fn stream_codec_rejects_malformed_input() {
        assert_eq!(CuriosSlotReference::decode_stream(&[]), Err(CodecError::UnexpectedEof));
        // Unterminated VarInt
        assert_eq!(
            CuriosSlotReference::decode_stream(&[0x80, 0x80, 0x80, 0x80, 0x80]),
            Err(CodecError::VarIntTooLong)
        );
        // Declared length exceeds buffer
        assert_eq!(
            CuriosSlotReference::decode_stream(&[5, b'a', b'b']),
            Err(CodecError::UnexpectedEof)
        );
        // Invalid UTF-8
        assert_eq!(
            CuriosSlotReference::decode_stream(&[2, 0xFF, 0xFE, 0, 0, 0, 0]),
            Err(CodecError::InvalidUtf8)
        );
        // Missing int bytes
        assert_eq!(
            CuriosSlotReference::decode_stream(&[1, b'x', 0, 0]),
            Err(CodecError::UnexpectedEof)
        );
        // Trailing bytes rejected by exact decode
        let mut bytes = CuriosSlotReference::for_rs(0).encode_stream().unwrap();
        bytes.push(0x42);
        assert_eq!(
            CuriosSlotReference::decode_stream_exact(&bytes),
            Err(CodecError::TrailingBytes(1))
        );
        // Negative VarInt length (-1 encoded as 5-byte two's-complement)
        assert_eq!(
            CuriosSlotReference::decode_stream(&[0xFF, 0xFF, 0xFF, 0xFF, 0x0F]),
            Err(CodecError::NegativeLength(-1))
        );
    }

    #[test]
    fn slot_container_lifecycle_and_bounds() {
        let mut c: SlotContainer<&'static str> = SlotContainer::new();
        assert_eq!(c.occupied_count(), 0);
        assert_eq!(c.first_empty(), Some(0));

        c.equip(0, "refinedstorage:wireless_grid").unwrap();
        assert_eq!(c.occupied_count(), 1);
        assert_eq!(c.first_empty(), Some(1));
        assert_eq!(
            c.equip(0, "refinedstorage:portable_grid"),
            Err(SlotMutationError::SlotOccupied(0))
        );

        c.equip(1, "refinedstorage:portable_grid").unwrap();
        assert_eq!(c.occupied_count(), 2);
        assert_eq!(c.first_empty(), None);

        assert_eq!(
            c.equip(2, "refinedstorage:wireless_grid"),
            Err(SlotMutationError::InvalidSlotIndex(2))
        );
        assert_eq!(c.unequip(0), Ok("refinedstorage:wireless_grid"));
        assert_eq!(c.unequip(0), Err(SlotMutationError::SlotEmpty(0)));
        assert_eq!(c.first_empty(), Some(0));
        assert_eq!(c.get(1), Some(&"refinedstorage:portable_grid"));
        assert_eq!(c.set(0, Some("refinedstorage:creative_portable_grid")).unwrap(), None);
        assert_eq!(c.take(0).unwrap(), Some("refinedstorage:creative_portable_grid"));
        assert_eq!(c.iter_indexed().count(), rules::SLOT_SIZE);
        assert_eq!(
            SlotMutationError::ItemNotEligible("minecraft:dirt".into()),
            SlotMutationError::ItemNotEligible("minecraft:dirt".into())
        );
        assert_eq!(SlotMutationError::Cancelled, SlotMutationError::Cancelled);
        assert_eq!(
            SlotMutationError::InvalidStackCount(2),
            SlotMutationError::InvalidStackCount(2)
        );
        assert_eq!(
            SlotMutationError::PersistenceFailed("io".into()),
            SlotMutationError::PersistenceFailed("io".into())
        );
    }

    #[test]
    fn provider_find_and_resolve_match_upstream_semantics() {
        let mut c: SlotContainer<&'static str> = SlotContainer::new();
        c.equip(0, "refinedstorage:wireless_grid").unwrap();
        c.equip(1, "refinedstorage_quartz_arsenal:wireless_crafting_grid").unwrap();

        let allowed_both = [
            "refinedstorage:wireless_grid",
            "refinedstorage_quartz_arsenal:wireless_crafting_grid",
        ];
        let found = rules::find_references(c.as_slice(), rules::SLOT_IDENTIFIER, &allowed_both, |s| s);
        assert_eq!(
            found,
            vec![
                CuriosSlotReference::for_rs(0),
                CuriosSlotReference::for_rs(1),
            ]
        );

        let only_crafting = ["refinedstorage_quartz_arsenal:wireless_crafting_grid"];
        let found_one =
            rules::find_references(c.as_slice(), rules::SLOT_IDENTIFIER, &only_crafting, |s| s);
        assert_eq!(found_one, vec![CuriosSlotReference::for_rs(1)]);
        assert_eq!(
            rules::resolve_reference(&found_one[0], rules::SLOT_IDENTIFIER, c.as_slice()),
            Some(&"refinedstorage_quartz_arsenal:wireless_crafting_grid")
        );
        assert_eq!(
            rules::resolve_reference(
                &CuriosSlotReference::new("other_slot", 1),
                rules::SLOT_IDENTIFIER,
                c.as_slice()
            ),
            None
        );
        assert_eq!(
            rules::resolve_reference(&CuriosSlotReference::for_rs(9), rules::SLOT_IDENTIFIER, c.as_slice()),
            None
        );
        assert_eq!(
            rules::resolve_reference(&CuriosSlotReference::for_rs(-1), rules::SLOT_IDENTIFIER, c.as_slice()),
            None
        );
    }

    #[test]
    fn place_key_table_is_deterministic_and_deduplicating() {
        let mut table = PlaceKeyTable::new();
        assert!(table.is_empty());
        let p1 = 0x1111_2222_3333_4444_5555_6666_7777_8888u128;
        let p2 = 0x9999_aaaa_bbbb_cccc_dddd_eeee_ffff_0000u128;

        let k1_0 = table.key_for(p1, 0).unwrap();
        let k1_1 = table.key_for(p1, 1).unwrap();
        let k2_0 = table.key_for(p2, 0).unwrap();
        assert_eq!(k1_0, 1);
        assert_eq!(k1_1, 2);
        assert_eq!(k2_0, 3);
        assert_eq!(table.key_for(p1, 0).unwrap(), k1_0);
        assert_eq!(table.resolve(k1_0), Some((p1, 0)));
        assert_eq!(table.resolve(k1_1), Some((p1, 1)));
        assert_eq!(table.resolve(k2_0), Some((p2, 0)));
        assert_eq!(table.resolve(999), None);
        assert_eq!(table.key_for(p1, 2), Err(SlotMutationError::InvalidSlotIndex(2)));
        assert_eq!(table.len(), 3);
    }

    #[test]
    fn status_and_reference_formatting() {
        let header = rules::format_status_header();
        assert!(header.contains("refinedstorage_curios_integration"));
        assert!(header.contains("order=5"));
        assert!(header.contains("size=2"));
        assert!(header.contains("Refined Storage"));
        assert_eq!(rules::format_slot_line(0, None), "  slot[0]: (empty)");
        assert_eq!(
            rules::format_slot_line(1, Some(("refinedstorage:portable_grid", 1))),
            "  slot[1]: refinedstorage:portable_grid x1"
        );
        assert!(rules::format_reference_list(&[]).contains("0 matching"));
        let msg = rules::format_reference_list(&[CuriosSlotReference::for_rs(1)]);
        assert!(msg.contains("1 match(es)"));
        assert!(msg.contains("refinedstorage_curios_integration:curios:refinedstorage_curios_integration[1]"));
    }

    #[test]
    fn stream_codec_handles_extreme_indices_utf8_and_max_length() {
        use std::collections::HashSet;

        let max_ref = CuriosSlotReference::new("refinedstorage_curios_integration", i32::MAX);
        let min_ref = CuriosSlotReference::new("slot_αβγ", i32::MIN);
        for r in [&max_ref, &min_ref] {
            let wire = r.encode_stream().unwrap();
            let decoded = CuriosSlotReference::decode_stream_exact(&wire).unwrap();
            assert_eq!(&decoded, r);
        }

        // Hash/Eq contract matches upstream Java record semantics.
        let mut set = HashSet::new();
        set.insert(CuriosSlotReference::for_rs(0));
        assert!(set.contains(&CuriosSlotReference::new(rules::SLOT_IDENTIFIER, 0)));
        assert!(!set.contains(&CuriosSlotReference::for_rs(1)));

        // Exceeding MAX_UTF8_STRING_BYTES is rejected on both encode and decode.
        let oversized = CuriosSlotReference::new("x".repeat(rules::MAX_UTF8_STRING_BYTES + 1), 0);
        assert_eq!(
            oversized.encode_stream(),
            Err(CodecError::LengthTooLarge(rules::MAX_UTF8_STRING_BYTES + 1))
        );
        let mut bad_len = Vec::new();
        let over = (rules::MAX_UTF8_STRING_BYTES + 1) as u32;
        let mut v = over;
        loop {
            if (v & !0x7F) == 0 {
                bad_len.push(v as u8);
                break;
            }
            bad_len.push(((v & 0x7F) | 0x80) as u8);
            v >>= 7;
        }
        assert_eq!(
            CuriosSlotReference::decode_stream(&bad_len),
            Err(CodecError::LengthTooLarge(rules::MAX_UTF8_STRING_BYTES + 1))
        );
    }

    #[test]
    fn packaged_manifest_data_assets_and_notice_match_rules() {
        use std::fs;
        use std::path::Path;

        let port_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");

        // Manifest declares zero foreign/compat namespaces.
        let manifest = fs::read_to_string(port_root.join("mod/horizon-mod.toml")).unwrap();
        assert!(manifest.contains("id = \"refinedstorage_curios_integration\""));
        assert!(
            !manifest.contains("namespaces"),
            "horizon-mod.toml must not declare foreign/compat namespaces: {manifest}"
        );

        // Slot JSON matches SLOT_ORDER / SLOT_SIZE / SLOT_ICON.
        let slot_json = fs::read_to_string(
            port_root.join("mod/data/refinedstorage_curios_integration/curios/slots/refinedstorage_curios_integration.json"),
        )
        .unwrap();
        assert!(slot_json.contains(&format!("\"order\": {}", rules::SLOT_ORDER)));
        assert!(slot_json.contains(&format!("\"size\": {}", rules::SLOT_SIZE)));
        assert!(slot_json.contains(&format!("\"icon\": \"{}\"", rules::SLOT_ICON)));

        // Entity JSON binds player -> refinedstorage_curios_integration.
        let entity_json = fs::read_to_string(
            port_root.join("mod/data/refinedstorage_curios_integration/curios/entities/refinedstorage_curios_integration.json"),
        )
        .unwrap();
        assert!(entity_json.contains("\"player\""));
        assert!(entity_json.contains(&format!("\"{}\"", rules::SLOT_IDENTIFIER)));

        // Foreign `curios` data directory must not be packaged in mod/data; tag is emitted via
        // Hooks::data_pack_files instead so horizon-mod.toml never claims the `curios` namespace.
        assert!(
            !port_root.join("mod/data/curios").exists(),
            "mod/data/curios must not exist when `curios` namespace is not owned"
        );
        assert_eq!(
            rules::ITEM_TAG_PACK_KEY,
            "tags/curios:item/refinedstorage_curios_integration"
        );
        let tag_json = rules::item_tag_json();
        assert!(tag_json.contains("\"replace\": false"));
        for item in rules::ELIGIBLE_ITEMS {
            assert!(tag_json.contains(item), "tag JSON missing {item}");
        }
        assert_eq!(
            tag_json.matches("\"required\": false").count(),
            rules::ELIGIBLE_ITEMS.len()
        );

        // Lang JSON matches LANG_KEY / LANG_DISPLAY.
        let lang_json = fs::read_to_string(
            port_root.join("mod/assets/refinedstorage_curios_integration/lang/en_us.json"),
        )
        .unwrap();
        assert!(lang_json.contains(&format!("\"{}\": \"{}\"", rules::LANG_KEY, rules::LANG_DISPLAY)));

        // Slot icon PNG is valid 16x16 PNG matching upstream jar size.
        let png = fs::read(
            port_root.join("mod/assets/refinedstorage_curios_integration/textures/slot/curios.png"),
        )
        .unwrap();
        assert_eq!(png.len(), 257);
        assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
        let width = u32::from_be_bytes([png[16], png[17], png[18], png[19]]);
        let height = u32::from_be_bytes([png[20], png[21], png[22], png[23]]);
        assert_eq!((width, height), (16, 16));

        // MIT NOTICE attribution preserved (PERMISSIVE_EXTRACT).
        let notice = fs::read_to_string(port_root.join("NOTICE")).unwrap();
        assert!(notice.contains("MIT"));
        assert!(notice.contains("Refined Mods"));
        assert!(notice.contains("PERMISSIVE_EXTRACT"));
    }

    #[test]
    fn find_references_skips_ineligible_items_and_preserves_order() {
        let slots = [
            Some("minecraft:dirt"),
            Some("refinedstorage:wireless_grid"),
        ];
        let found = rules::find_references(
            &slots,
            rules::SLOT_IDENTIFIER,
            rules::ELIGIBLE_ITEMS,
            |s| s,
        );
        assert_eq!(found, vec![CuriosSlotReference::for_rs(1)]);

        let none = rules::find_references(
            &slots,
            rules::SLOT_IDENTIFIER,
            &["refinedstorage:portable_grid"],
            |s| s,
        );
        assert!(none.is_empty());
    }
}
