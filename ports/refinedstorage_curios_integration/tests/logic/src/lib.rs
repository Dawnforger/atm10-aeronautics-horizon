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
}
