#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
use rules::{
    ArmorSlot, ClientCache, Config, CosArmorInventory, DisplayArmor, MIN_SLOTS, Rng, SLOT_CHEST,
    SLOT_FEET, SLOT_HEAD, SLOT_LEGS, StoredItem, SyncMessage, format_clear_multiple,
    format_clear_single, is_valid_id,
};

#[test]
fn mod_id_and_slot_mapping_match_original() {
    assert!(is_valid_id("cosmeticarmorreworked"));
    assert!(!is_valid_id(""));
    assert!(!is_valid_id("BadId!"));
    assert_eq!(ArmorSlot::Feet.index(), SLOT_FEET);
    assert_eq!(ArmorSlot::Legs.index(), SLOT_LEGS);
    assert_eq!(ArmorSlot::Chest.index(), SLOT_CHEST);
    assert_eq!(ArmorSlot::Head.index(), SLOT_HEAD);
    assert_eq!(ArmorSlot::Feet.vanilla_inventory_slot(), 36);
    assert_eq!(ArmorSlot::Head.vanilla_inventory_slot(), 39);
    assert_eq!(ArmorSlot::parse("helmet"), Some(ArmorSlot::Head));
    assert_eq!(ArmorSlot::parse("BOOTS"), Some(ArmorSlot::Feet));
    assert_eq!(ArmorSlot::parse("pants"), Some(ArmorSlot::Legs));
    assert_eq!(ArmorSlot::parse("chestplate"), Some(ArmorSlot::Chest));
    assert_eq!(ArmorSlot::parse("cape"), None);
}

#[test]
fn inventory_enforces_min_size_11() {
    let mut inv = CosArmorInventory::new();
    assert_eq!(inv.len(), MIN_SLOTS);
    assert!(inv.is_empty());
    inv.set_size(4);
    assert_eq!(inv.len(), MIN_SLOTS);
    inv.set_size(16);
    assert_eq!(inv.len(), 16);
}

#[test]
fn config_defaults_match_modconfigs_bytecode() {
    let cfg = Config::default();
    assert!(!cfg.keep_through_death);
    assert!(!cfg.disable_recipe_book);
    assert!(!cfg.disable_cos_hat_command);
    assert!(!cfg.gui_button_hidden);
    assert_eq!(cfg.gui_button_left, 65);
    assert_eq!(cfg.gui_button_top, 67);
    assert!(!cfg.toggle_button_hidden);
    assert_eq!(cfg.toggle_button_left, 59);
    assert_eq!(cfg.toggle_button_top, 72);
    assert!(!cfg.creative_gui_button_hidden);
    assert_eq!(cfg.creative_gui_button_left, 95);
    assert_eq!(cfg.creative_gui_button_top, 38);
}

#[test]
fn display_armor_precedence_matches_player_render_handler() {
    let mut inv = CosArmorInventory::new();
    let real = StoredItem::plain("minecraft:netherite_chestplate", 1).unwrap();
    let cos = StoredItem::plain("minecraft:golden_chestplate", 1).unwrap();

    // Empty cosmetic -> shows real armor
    assert_eq!(
        inv.resolve_display(SLOT_CHEST, Some(&real), false),
        DisplayArmor::Real(&real)
    );
    assert_eq!(
        inv.resolve_display(SLOT_CHEST, None, false),
        DisplayArmor::Empty
    );

    // Cosmetic present -> shows cosmetic over real
    inv.set_slot(SLOT_CHEST, Some(cos.clone()));
    assert_eq!(
        inv.resolve_display(SLOT_CHEST, Some(&real), false),
        DisplayArmor::Cosmetic(&cos)
    );

    // Skin armor flag takes precedence over both cosmetic and real
    assert!(inv.set_skin_armor(SLOT_CHEST, true));
    assert!(!inv.set_skin_armor(SLOT_CHEST, true)); // idempotent
    assert_eq!(
        inv.resolve_display(SLOT_CHEST, Some(&real), false),
        DisplayArmor::HiddenSkin
    );

    // Client PVP disable overrides everything and shows real armor
    assert_eq!(
        inv.resolve_display(SLOT_CHEST, Some(&real), true),
        DisplayArmor::Real(&real)
    );
}

#[test]
fn skin_armor_mask_roundtrip() {
    let mut inv = CosArmorInventory::new();
    assert_eq!(inv.skin_armor_mask(), 0);
    assert!(inv.set_skin_armor_mask(0b1010));
    assert!(!inv.is_skin_armor(SLOT_FEET));
    assert!(inv.is_skin_armor(SLOT_LEGS));
    assert!(!inv.is_skin_armor(SLOT_CHEST));
    assert!(inv.is_skin_armor(SLOT_HEAD));
    assert_eq!(inv.skin_armor_mask(), 0b1010);
}

#[test]
fn hidden_flags_track_changes_and_prune_empty_sets() {
    let mut inv = CosArmorInventory::new();
    assert!(!inv.set_hidden("", "ring", true));
    assert!(inv.set_hidden("curios", "ring", true));
    assert!(!inv.set_hidden("curios", "ring", true));
    assert!(inv.is_hidden("curios", "ring"));
    let mut seen = Vec::new();
    inv.for_each_hidden(|m, i| seen.push((m.to_owned(), i.to_owned())));
    assert_eq!(seen, vec![("curios".into(), "ring".into())]);
    assert!(inv.set_hidden("curios", "ring", false));
    assert!(!inv.is_hidden("curios", "ring"));
    assert!(!inv.set_hidden("curios", "ring", false));
}

#[test]
fn clear_all_and_coshat_and_messages_match_original() {
    let mut inv = CosArmorInventory::new();
    inv.set_slot(SLOT_FEET, StoredItem::plain("minecraft:iron_boots", 1));
    inv.set_slot(SLOT_HEAD, StoredItem::plain("minecraft:carved_pumpkin", 1));

    let hand = StoredItem::plain("minecraft:golden_helmet", 1);
    let popped = inv.swap_head_with(hand.clone());
    assert_eq!(popped.unwrap().id, "minecraft:carved_pumpkin");
    assert_eq!(inv.get_slot(SLOT_HEAD), hand.as_ref());

    assert_eq!(inv.clear_all(), 2);
    assert!(inv.is_empty());
    assert_eq!(inv.clear_all(), 0);
    assert_eq!(
        format_clear_single(2, "Steve"),
        "Removed 2 items in cosmetic armor inventory from player Steve"
    );
    assert_eq!(
        format_clear_multiple(5, 3),
        "Removed 5 items in cosmetic armor inventory from 3 players"
    );
}

#[test]
fn death_drops_respect_gamerule_config_and_split_math() {
    let mut cfg = Config::default();
    assert!(CosArmorInventory::should_drop_on_death(false, &cfg));
    assert!(!CosArmorInventory::should_drop_on_death(true, &cfg));
    cfg.keep_through_death = true;
    assert!(!CosArmorInventory::should_drop_on_death(false, &cfg));

    let mut inv = CosArmorInventory::new();
    inv.set_slot(SLOT_HEAD, StoredItem::plain("minecraft:torch", 64));
    let mut rng = Rng::new(42);
    let origin = [10.0, 64.0, -20.0];
    let drops = inv.take_death_drops(origin, &mut rng);

    assert!(inv.is_empty());
    assert!(drops.len() >= 2, "64 items must split into 10..=30 chunks");
    let total: u32 = drops.iter().map(|d| d.item.count).sum();
    assert_eq!(total, 64);
    for d in &drops {
        assert!((1..=30).contains(&d.item.count));
        assert_eq!(d.pickup_delay, 10);
        assert!(d.position[0] >= origin[0] + 0.125 && d.position[0] <= origin[0] + 0.875);
        assert!(d.position[1] >= origin[1] && d.position[1] <= origin[1] + 0.75);
        assert!(d.position[2] >= origin[2] + 0.125 && d.position[2] <= origin[2] + 0.875);
    }
}

#[test]
fn persistence_encode_decode_roundtrip_and_resilience() {
    let mut inv = CosArmorInventory::new();
    inv.set_size(12);
    inv.set_slot(
        SLOT_HEAD,
        StoredItem::with_nbt("minecraft:diamond_helmet", 1, Some("0a0000".into())),
    );
    inv.set_skin_armor(SLOT_LEGS, true);
    inv.set_hidden("curios", "back", true);
    assert!(inv.is_dirty());

    let encoded = inv.encode();
    let decoded = CosArmorInventory::decode(&encoded);
    assert!(!decoded.is_dirty());
    assert_eq!(decoded.len(), 12);
    assert_eq!(decoded.get_slot(SLOT_HEAD), inv.get_slot(SLOT_HEAD));
    assert!(decoded.is_skin_armor(SLOT_LEGS));
    assert!(decoded.is_hidden("curios", "back"));

    // Corrupt lines do not panic and valid lines still load.
    let noisy = "garbage\nitem=notanint|bad|x\nskin=3\nitem=2|minecraft:iron_chestplate|1|\n";
    let partial = CosArmorInventory::decode(noisy);
    assert!(partial.is_skin_armor(SLOT_HEAD));
    assert_eq!(
        partial.get_slot(SLOT_CHEST).unwrap().id,
        "minecraft:iron_chestplate"
    );
}

#[test]
fn sync_binary_codec_and_client_cache_roundtrip() {
    let messages = vec![
        SyncMessage::SlotMask {
            player_uuid: 0x0123_4567_89AB_CDEF_FEDC_BA98_7654_3210,
            entity_id: 99,
            mask: 0b0101,
        },
        SyncMessage::HiddenFlag {
            player_uuid: 7,
            modid: "curios".into(),
            identifier: "belt".into(),
            hidden: true,
        },
        SyncMessage::SetClientDisabled { disabled: true },
    ];
    for msg in messages {
        let bytes = msg.encode();
        assert_eq!(SyncMessage::decode(&bytes), Some(msg));
    }
    assert_eq!(SyncMessage::decode(&[]), None);
    assert_eq!(SyncMessage::decode(&[99]), None);

    let mut cache = ClientCache::new();
    cache.on_login(99, 7);
    cache.apply_sync(SyncMessage::SlotMask {
        player_uuid: 7,
        entity_id: 99,
        mask: 0b0101,
    });
    assert_eq!(cache.hidden_mask_for_entity(99), 0b0101);
    cache.apply_sync(SyncMessage::HiddenFlag {
        player_uuid: 7,
        modid: "curios".into(),
        identifier: "belt".into(),
        hidden: true,
    });
    assert!(cache.is_hidden(7, "curios", "belt"));
    cache.apply_sync(SyncMessage::SetClientDisabled { disabled: true });
    assert_eq!(cache.hidden_mask_for_entity(99), 0);
    cache.on_logout();
    assert!(!cache.disabled);
    assert_eq!(cache.hidden_mask_for_entity(99), 0);
    assert!(!cache.is_hidden(7, "curios", "belt"));
}

#[test]
fn hex_encode_decode_roundtrip_and_rejection() {
    let raw = [0x00u8, 0x0A, 0x7F, 0x80, 0xFE, 0xFF];
    let encoded = rules::hex_encode(&raw);
    assert_eq!(encoded, "000a7f80feff");
    assert_eq!(rules::hex_decode(&encoded), Some(raw.to_vec()));
    assert_eq!(rules::hex_decode("000A7F80FEFF"), Some(raw.to_vec()));
    assert_eq!(rules::hex_decode("abc"), None);
    assert_eq!(rules::hex_decode("zz"), None);
}

#[test]
fn config_encode_decode_roundtrip_and_resilience() {
    let mut cfg = Config::default();
    cfg.keep_through_death = true;
    cfg.disable_cos_hat_command = true;
    cfg.gui_button_left = 42;
    cfg.creative_gui_button_hidden = true;
    let text = cfg.encode();
    assert_eq!(Config::decode(&text), cfg);

    let partial = "# comment\nCosArmorKeepThroughDeath=true\nCosArmorGuiButton_Top=notanint\nUnknown=1\n";
    let decoded = Config::decode(partial);
    assert!(decoded.keep_through_death);
    assert_eq!(decoded.gui_button_top, 67);
}

#[test]
fn cos_slot_and_toggle_sync_codec_and_cache() {
    let item = StoredItem::with_nbt("minecraft:netherite_helmet", 1, Some("0a00ff".into()));
    let messages = vec![
        SyncMessage::CosSlot {
            player_uuid: 0xABCD,
            entity_id: 12,
            slot: SLOT_HEAD as u8,
            item: item.clone(),
        },
        SyncMessage::CosSlot {
            player_uuid: 0xABCD,
            entity_id: 12,
            slot: SLOT_FEET as u8,
            item: None,
        },
        SyncMessage::ToggleClientDisabled,
    ];
    for msg in messages {
        assert_eq!(SyncMessage::decode(&msg.encode()), Some(msg));
    }

    assert_eq!(
        rules::ClientRequest::decode(&rules::ClientRequest::OpenMenu.encode()),
        Some(rules::ClientRequest::OpenMenu)
    );
    assert_eq!(
        rules::ClientRequest::decode(&rules::ClientRequest::ToggleDisabled.encode()),
        Some(rules::ClientRequest::ToggleDisabled)
    );
    assert_eq!(rules::ClientRequest::decode(&[99]), None);

    let mut cache = ClientCache::new();
    cache.on_login(12, 0xABCD);
    cache.apply_sync(SyncMessage::CosSlot {
        player_uuid: 0xABCD,
        entity_id: 12,
        slot: SLOT_HEAD as u8,
        item: item.clone(),
    });
    assert_eq!(cache.cos_slot_for_entity(12, SLOT_HEAD), item.as_ref());
    cache.apply_sync(SyncMessage::ToggleClientDisabled);
    assert_eq!(cache.cos_slot_for_entity(12, SLOT_HEAD), None);
    cache.apply_sync(SyncMessage::ToggleClientDisabled);
    assert_eq!(cache.cos_slot_for_entity(12, SLOT_HEAD), item.as_ref());
}

#[test]
fn classify_menu_click_routes_all_slots_correctly() {
    use rules::MenuAction;
    assert_eq!(rules::classify_menu_click(0, 0, 0), MenuAction::SwapSlot(0));
    assert_eq!(
        rules::classify_menu_click(3, 1, 0),
        MenuAction::ToggleVisibility(3)
    );
    assert_eq!(
        rules::classify_menu_click(2, 0, 1),
        MenuAction::QuickUnequip(2)
    );
    assert_eq!(
        rules::classify_menu_click(4, 0, 0),
        MenuAction::ToggleVisibility(0)
    );
    assert_eq!(
        rules::classify_menu_click(7, 0, 0),
        MenuAction::ToggleVisibility(3)
    );
    assert_eq!(
        rules::classify_menu_click(8, 0, 0),
        MenuAction::TogglePvpDisabled
    );
    assert_eq!(rules::classify_menu_click(9, 0, 0), MenuAction::Ignore);
    assert_eq!(rules::classify_menu_click(-999, 0, 0), MenuAction::Ignore);
}

#[test]
fn screen_button_rects_honors_visibility_and_offsets() {
    let mut cfg = Config::default();
    let survival = rules::screen_button_rects("inventory", false, [10.0, 20.0, 176.0, 166.0], &cfg, false);
    assert_eq!(survival.len(), 2);
    assert_eq!(survival[0].rect, [75.0, 87.0, 10.0, 10.0]);
    assert_eq!(survival[1].rect, [69.0, 92.0, 5.0, 5.0]);

    cfg.gui_button_hidden = true;
    let only_toggle = rules::screen_button_rects("inventory", false, [10.0, 20.0, 176.0, 166.0], &cfg, true);
    assert_eq!(only_toggle.len(), 1);
    assert_eq!(only_toggle[0].id, rules::WIDGET_TOGGLE_PVP);
    assert_eq!(only_toggle[0].label, "X");

    assert!(rules::screen_button_rects("inventory", true, [0.0, 0.0, 176.0, 166.0], &cfg, false).is_empty());
    assert!(rules::screen_button_rects("paused", false, [0.0, 0.0, 176.0, 166.0], &cfg, false).is_empty());

    let creative = rules::screen_button_rects("creative", false, [5.0, 10.0, 195.0, 136.0], &cfg, false);
    assert_eq!(creative.len(), 1);
    assert_eq!(creative[0].rect, [100.0, 48.0, 10.0, 10.0]);
    cfg.creative_gui_button_hidden = true;
    assert!(rules::screen_button_rects("creative", false, [5.0, 10.0, 195.0, 136.0], &cfg, false).is_empty());
}

#[test]
fn drain_all_for_death_reports_exact_old_slots() {
    let mut inv = CosArmorInventory::new();
    inv.set_slot(SLOT_FEET, StoredItem::plain("minecraft:iron_boots", 1));
    inv.set_slot(SLOT_HEAD, StoredItem::plain("minecraft:carved_pumpkin", 1));
    let mut rng = Rng::new(7);
    let (cleared, drops) = inv.drain_all_for_death([0.0, 64.0, 0.0], &mut rng);
    assert_eq!(cleared.len(), 2);
    assert_eq!(cleared[0].0, SLOT_FEET);
    assert_eq!(cleared[0].1.id, "minecraft:iron_boots");
    assert_eq!(cleared[1].0, SLOT_HEAD);
    assert_eq!(cleared[1].1.id, "minecraft:carved_pumpkin");
    assert_eq!(drops.len(), 2);
    assert!(inv.is_empty());
}

#[test]
fn can_equip_and_plan_single_equip_match_container_rules() {
    assert!(rules::can_equip_in_slot(Some("head"), ArmorSlot::Head));
    assert!(rules::can_equip_in_slot(Some("chest"), ArmorSlot::Chest));
    assert!(rules::can_equip_in_slot(Some("legs"), ArmorSlot::Legs));
    assert!(rules::can_equip_in_slot(Some("feet"), ArmorSlot::Feet));
    assert!(!rules::can_equip_in_slot(Some("head"), ArmorSlot::Chest));
    assert!(!rules::can_equip_in_slot(Some("offhand"), ArmorSlot::Head));
    assert!(!rules::can_equip_in_slot(Some("body"), ArmorSlot::Chest));
    assert!(!rules::can_equip_in_slot(None, ArmorSlot::Head));

    // Single item swaps 1-for-1.
    let hel = StoredItem::plain("minecraft:golden_helmet", 1).unwrap();
    let old = StoredItem::plain("minecraft:iron_helmet", 1).unwrap();
    assert_eq!(
        rules::plan_single_equip(hel.clone(), Some(old.clone())),
        Ok((hel.clone(), Some(old.clone())))
    );
    // Stack splits 1 into empty slot, keeping remainder in hand.
    let stack = StoredItem::plain("minecraft:carved_pumpkin", 16).unwrap();
    let (placed, rem) = rules::plan_single_equip(stack.clone(), None).unwrap();
    assert_eq!(placed.count, 1);
    assert_eq!(rem.unwrap().count, 15);
    // Stack rejected when cosmetic slot is occupied.
    assert!(rules::plan_single_equip(stack, Some(old)).is_err());
}

#[test]
fn drain_all_for_clear_reports_all_11_slots_and_total_count() {
    let mut inv = CosArmorInventory::new();
    inv.set_slot(SLOT_HEAD, StoredItem::plain("minecraft:golden_helmet", 1));
    inv.set_slot(4, StoredItem::plain("minecraft:stick", 5));
    inv.set_slot(10, StoredItem::plain("minecraft:feather", 3));
    inv.mark_clean();

    let (cleared, total) = inv.drain_all_for_clear();
    assert_eq!(total, 9);
    assert_eq!(cleared.len(), 3);
    assert_eq!(cleared[0].0, SLOT_HEAD);
    assert_eq!(cleared[1].0, 4);
    assert_eq!(cleared[2].0, 10);
    assert!(inv.is_empty());
    assert!(inv.is_dirty());
}

#[test]
fn sync_codec_rejects_invalid_cos_slot_and_client_set_disabled_roundtrips() {
    let bad_slot = SyncMessage::CosSlot {
        player_uuid: 1,
        entity_id: 2,
        slot: 4,
        item: None,
    }
    .encode();
    assert_eq!(SyncMessage::decode(&bad_slot), None);

    // Manually encode CosSlot with present=1, count=0.
    let mut zero_count = Vec::new();
    zero_count.push(4); // MSG_COS_SLOT
    zero_count.extend_from_slice(&1u128.to_le_bytes());
    zero_count.extend_from_slice(&2u32.to_le_bytes());
    zero_count.push(0); // slot=feet
    zero_count.push(1); // present=1
    let id = b"minecraft:iron_boots";
    zero_count.extend_from_slice(&(id.len() as u16).to_le_bytes());
    zero_count.extend_from_slice(id);
    zero_count.extend_from_slice(&0u32.to_le_bytes()); // count=0
    zero_count.push(0); // no nbt
    assert_eq!(SyncMessage::decode(&zero_count), None);

    assert_eq!(
        rules::ClientRequest::decode(&rules::ClientRequest::SetDisabled(true).encode()),
        Some(rules::ClientRequest::SetDisabled(true))
    );
    assert_eq!(
        rules::ClientRequest::decode(&rules::ClientRequest::SetDisabled(false).encode()),
        Some(rules::ClientRequest::SetDisabled(false))
    );
    assert_eq!(rules::ClientRequest::decode(&[3, 2]), None);
    assert_eq!(rules::ClientRequest::decode(&[3]), None);
}

#[test]
fn client_cache_clears_stale_entity_when_uuid_changes() {
    let mut cache = ClientCache::new();
    cache.apply_sync(SyncMessage::SlotMask {
        player_uuid: 0xAA,
        entity_id: 77,
        mask: ArmorSlot::Head.mask_bit(),
    });
    cache.apply_sync(SyncMessage::CosSlot {
        player_uuid: 0xAA,
        entity_id: 77,
        slot: SLOT_CHEST as u8,
        item: StoredItem::plain("minecraft:diamond_chestplate", 1),
    });
    assert_eq!(cache.hidden_mask_for_entity(77), ArmorSlot::Head.mask_bit());
    assert!(cache.cos_slot_for_entity(77, SLOT_CHEST).is_some());

    // New player UUID claims entity_id 77 -> old player's chest cosmetic slot must disappear.
    cache.apply_sync(SyncMessage::SlotMask {
        player_uuid: 0xBB,
        entity_id: 77,
        mask: 0,
    });
    assert_eq!(cache.hidden_mask_for_entity(77), 0);
    assert_eq!(cache.cos_slot_for_entity(77, SLOT_CHEST), None);
}

#[test]
fn upstream_lang_keys_match_jar_en_us_count() {
    assert_eq!(rules::UPSTREAM_LANG_KEYS.len(), 5);
    assert!(rules::UPSTREAM_LANG_KEYS.contains(&"cos.key.opencosarmorinventory"));
    assert!(rules::UPSTREAM_LANG_KEYS.contains(&"cos.gui.buttoncos"));
    assert!(rules::UPSTREAM_LANG_KEYS.contains(&"cos.gui.buttonnormal"));
    assert!(rules::UPSTREAM_LANG_KEYS.contains(&"cos.command.clearcosarmor.success.single"));
    assert!(rules::UPSTREAM_LANG_KEYS.contains(&"cos.command.clearcosarmor.success.multiple"));
}
