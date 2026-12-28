#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn default_config_matches_upstream() {
        let cfg = TrashConfig::default();
        assert!(!cfg.instant_deletion);
        assert!(cfg.enable_delete_keys_in_creative);
        assert!(cfg.enable_hints);
        assert!(!cfg.allow_deletion_while_invisible);
        assert!(cfg.deletion_deny_list.is_empty());
    }

    #[test]
    fn item_id_normalization_and_validation() {
        assert_eq!(normalize_item_id("diamond").as_deref(), Some("minecraft:diamond"));
        assert_eq!(
            normalize_item_id("minecraft:nether_star").as_deref(),
            Some("minecraft:nether_star")
        );
        assert_eq!(
            normalize_item_id("mymod:sub/item_1").as_deref(),
            Some("mymod:sub/item_1")
        );
        assert_eq!(normalize_item_id(""), None);
        assert_eq!(normalize_item_id("UPPER:case"), None);
        assert_eq!(normalize_item_id(":missing_ns"), None);
        assert_eq!(normalize_item_id("ns:"), None);
        assert_eq!(normalize_item_id("bad space:item"), None);
    }

    #[test]
    fn deny_list_and_cannot_delete_tag_rules() {
        let mut cfg = TrashConfig::default();
        assert_eq!(cfg.deny_add("diamond"), Ok("minecraft:diamond".to_owned()));
        assert!(cfg.deny_add("minecraft:diamond").is_err());
        assert!(cfg.is_denied("diamond"));
        assert!(cfg.is_denied("minecraft:diamond"));

        assert!(!can_delete("minecraft:diamond", false, &cfg.deletion_deny_list));
        assert!(!can_delete("minecraft:dirt", true, &cfg.deletion_deny_list));
        assert!(can_delete("minecraft:dirt", false, &cfg.deletion_deny_list));
        assert!(!can_delete("INVALID", false, &cfg.deletion_deny_list));

        assert_eq!(cfg.deny_remove("diamond"), Some("minecraft:diamond".to_owned()));
        assert_eq!(cfg.deny_remove("diamond"), None);
        assert!(can_delete("minecraft:diamond", false, &cfg.deletion_deny_list));
    }

    #[test]
    fn container_id_separates_double_chests() {
        assert_eq!(
            container_id("inventory", None, 46),
            "screen:inventory"
        );
        assert_eq!(
            container_id("creative", None, 46),
            "minecraft:creative"
        );
        assert_eq!(
            container_id("inventory", Some("minecraft:generic_9x3"), 63),
            "minecraft:generic_9x3"
        );
        assert_eq!(
            container_id("inventory", Some("minecraft:generic_9x6"), 90),
            "minecraft:generic_9x6_large"
        );
        assert_eq!(
            container_id("inventory", Some("minecraft:furnace"), 39),
            "minecraft:furnace"
        );
    }

    #[test]
    fn default_visibility_matches_trashslot_client() {
        assert!(is_enabled_by_default("inventory", None));
        assert!(is_enabled_by_default("inventory", Some("minecraft:crafting")));
        assert!(is_enabled_by_default("inventory", Some("minecraft:generic_9x3")));
        assert!(is_enabled_by_default("inventory", Some("minecraft:generic_9x6")));
        assert!(!is_enabled_by_default("inventory", Some("minecraft:furnace")));
        assert!(!is_enabled_by_default("inventory", Some("minecraft:anvil")));
        assert!(!is_enabled_by_default("creative", None));
        assert!(!is_supported_screen("options"));
        assert!(is_supported_screen("inventory"));
        assert!(is_supported_screen("creative"));
    }

    #[test]
    fn edge_snapping_covers_all_four_edges_and_corners() {
        let panel = Rect::new(100.0, 50.0, 176.0, 166.0);

        // Top left / center / right
        let (x, y, s) = snap_to_panel_edges(panel, 100.0, 20.0);
        assert_eq!((x, y, s), (100.0, 22.0, SlotRenderStyle::AttachTopLeft));
        let (_, y, s) = snap_to_panel_edges(panel, 160.0, 20.0);
        assert_eq!((y, s), (22.0, SlotRenderStyle::AttachTopCenter));
        let (x, y, s) = snap_to_panel_edges(panel, 250.0, 20.0);
        assert_eq!((x, y, s), (248.0, 22.0, SlotRenderStyle::AttachTopRight));

        // Bottom left / center / right
        let (x, y, s) = snap_to_panel_edges(panel, 100.0, 218.0);
        assert_eq!((x, y, s), (100.0, 216.0, SlotRenderStyle::AttachBottomLeft));
        let (_, y, s) = snap_to_panel_edges(panel, 160.0, 218.0);
        assert_eq!((y, s), (216.0, SlotRenderStyle::AttachBottomCenter));
        let (x, y, s) = snap_to_panel_edges(panel, 250.0, 218.0);
        assert_eq!((x, y, s), (248.0, 216.0, SlotRenderStyle::AttachBottomRight));

        // Left top / center / bottom
        let (x, y, s) = snap_to_panel_edges(panel, 70.0, 50.0);
        assert_eq!((x, y, s), (72.0, 50.0, SlotRenderStyle::AttachLeftTop));
        let (x, _, s) = snap_to_panel_edges(panel, 70.0, 120.0);
        assert_eq!((x, s), (72.0, SlotRenderStyle::AttachLeftCenter));
        let (x, y, s) = snap_to_panel_edges(panel, 70.0, 190.0);
        assert_eq!((x, y, s), (72.0, 188.0, SlotRenderStyle::AttachLeftBottom));

        // Right top / center / bottom
        let (x, y, s) = snap_to_panel_edges(panel, 278.0, 50.0);
        assert_eq!((x, y, s), (276.0, 50.0, SlotRenderStyle::AttachRightTop));
        let (x, _, s) = snap_to_panel_edges(panel, 278.0, 120.0);
        assert_eq!((x, s), (276.0, SlotRenderStyle::AttachRightCenter));
        let (x, y, s) = snap_to_panel_edges(panel, 278.0, 190.0);
        assert_eq!((x, y, s), (276.0, 188.0, SlotRenderStyle::AttachRightBottom));

        // Far outside -> Lone
        let (x, y, s) = snap_to_panel_edges(panel, 10.0, 10.0);
        assert_eq!((x, y, s), (10.0, 10.0, SlotRenderStyle::Lone));
    }

    #[test]
    fn detached_collision_pushes_outside_panel() {
        let panel = Rect::new(100.0, 50.0, 176.0, 166.0);
        let (px, _py, style) = snap_to_panel_edges(panel, 120.0, 120.0);
        assert_eq!(style, SlotRenderStyle::Lone);
        let pushed = Rect::new(px, 120.0, 28.0, 28.0);
        assert!(!pushed.intersects(panel));
    }

    #[test]
    fn resolve_layout_clamps_to_viewport_and_computes_inner_slot() {
        let panel = Rect::new(100.0, 50.0, 176.0, 166.0);
        let settings = ContainerSettings::default_for_panel(panel, true);
        let layout = resolve_layout(panel, &settings, false, 400.0, 300.0);
        assert_eq!(layout.style, SlotRenderStyle::AttachBottomRight);
        assert_eq!(layout.item_rect.w, 16.0);
        assert_eq!(layout.item_rect.h, 16.0);
        assert!(layout.frame.x >= 0.0 && layout.frame.x + layout.frame.w <= 400.0);
    }

    #[test]
    fn trash_click_left_right_untrash_and_instant_modes() {
        let cobble64 = ItemSnapshot::new("minecraft:cobblestone", 64).unwrap();
        let dirt5 = ItemSnapshot::new("minecraft:dirt", 5).unwrap();

        // Left-click trash full stack
        assert_eq!(
            plan_trash_click(Some(&cobble64), None, false, false, false, true),
            TrashClickOutcome::Trash {
                trashed: cobble64.clone(),
                remaining_cursor: None,
                instant_discard: false,
            }
        );

        // Right-click trash single item
        assert_eq!(
            plan_trash_click(Some(&cobble64), None, true, false, false, true),
            TrashClickOutcome::Trash {
                trashed: ItemSnapshot::new("minecraft:cobblestone", 1).unwrap(),
                remaining_cursor: Some(ItemSnapshot::new("minecraft:cobblestone", 63).unwrap()),
                instant_discard: false,
            }
        );

        // Left-click empty cursor restores full stored stack
        assert_eq!(
            plan_trash_click(None, Some(&dirt5), false, false, false, true),
            TrashClickOutcome::Untrash {
                restored: dirt5.clone(),
                remaining_trash: None,
            }
        );

        // Right-click empty cursor restores 1 item
        assert_eq!(
            plan_trash_click(None, Some(&dirt5), true, false, false, true),
            TrashClickOutcome::Untrash {
                restored: ItemSnapshot::new("minecraft:dirt", 1).unwrap(),
                remaining_trash: Some(ItemSnapshot::new("minecraft:dirt", 4).unwrap()),
            }
        );

        // Instant/creative disables untrash and flags instant_discard
        assert_eq!(
            plan_trash_click(None, Some(&dirt5), false, false, true, true),
            TrashClickOutcome::NoOp
        );
        assert_eq!(
            plan_trash_click(Some(&dirt5), None, false, false, true, true),
            TrashClickOutcome::Trash {
                trashed: dirt5.clone(),
                remaining_cursor: None,
                instant_discard: true,
            }
        );

        // Denied & spectator
        assert_eq!(
            plan_trash_click(Some(&dirt5), None, false, false, false, false),
            TrashClickOutcome::Denied
        );
        assert_eq!(
            plan_trash_click(Some(&dirt5), None, false, true, false, true),
            TrashClickOutcome::NoOp
        );
    }

    #[test]
    fn delete_key_gating() {
        let mut cfg = TrashConfig::default();
        assert_eq!(
            plan_delete_key(false, false, false, true, true, false, &cfg),
            DeleteKeyDecision::DeleteOne
        );
        assert_eq!(
            plan_delete_key(true, false, false, true, true, false, &cfg),
            DeleteKeyDecision::DeleteAll
        );
        assert_eq!(
            plan_delete_key(false, false, true, true, true, false, &cfg),
            DeleteKeyDecision::Ignore
        );
        assert_eq!(
            plan_delete_key(false, false, false, true, false, false, &cfg),
            DeleteKeyDecision::Ignore
        );
        assert_eq!(
            plan_delete_key(false, false, false, true, true, true, &cfg),
            DeleteKeyDecision::Ignore
        );
        assert_eq!(
            plan_delete_key(false, false, false, false, true, false, &cfg),
            DeleteKeyDecision::Ignore
        );
        cfg.allow_deletion_while_invisible = true;
        assert_eq!(
            plan_delete_key(false, false, false, false, true, false, &cfg),
            DeleteKeyDecision::DeleteOne
        );
        cfg.enable_delete_keys_in_creative = false;
        assert_eq!(
            plan_delete_key(false, true, false, true, true, false, &cfg),
            DeleteKeyDecision::Ignore
        );
    }

    #[test]
    fn wire_codec_round_trip_and_malformed_inputs() {
        let click = ClientMessage::TrashSlotClick {
            right_click: true,
            expected_item: Some("minecraft:stone".to_owned()),
        };
        let bytes = click.encode().unwrap();
        assert_eq!(ClientMessage::decode_click(&bytes).unwrap(), click);

        let click_empty = ClientMessage::TrashSlotClick {
            right_click: false,
            expected_item: None,
        };
        let bytes = click_empty.encode().unwrap();
        assert_eq!(ClientMessage::decode_click(&bytes).unwrap(), click_empty);

        let del = ClientMessage::DeleteFromSlot {
            slot: 14,
            delete_all: true,
        };
        let bytes = del.encode().unwrap();
        assert_eq!(ClientMessage::decode_delete(&bytes).unwrap(), del);

        let del_trash = ClientMessage::DeleteFromSlot {
            slot: -1,
            delete_all: false,
        };
        let bytes = del_trash.encode().unwrap();
        assert_eq!(ClientMessage::decode_delete(&bytes).unwrap(), del_trash);

        let content_some = ContentMessage {
            item: ItemSnapshot::new("minecraft:oak_planks", 32),
        };
        let bytes = content_some.encode().unwrap();
        assert_eq!(ContentMessage::decode(&bytes).unwrap(), content_some);

        let content_none = ContentMessage { item: None };
        let bytes = content_none.encode().unwrap();
        assert_eq!(ContentMessage::decode(&bytes).unwrap(), content_none);

        // Reject invalid / truncated / trailing payloads
        assert!(ClientMessage::decode_click(&[]).is_err());
        assert!(ClientMessage::decode_click(&[2, 0]).is_err());
        assert!(ClientMessage::decode_click(&[0, 0, 99]).is_err());
        assert!(ClientMessage::decode_delete(&[0, 0, 0]).is_err());
        assert!(ClientMessage::decode_delete(&(-2i32).to_le_bytes().into_iter().chain([0]).collect::<Vec<_>>()).is_err());
        assert!(ContentMessage::decode(&[]).is_err());
        assert!(ContentMessage::decode(&[0, 1]).is_err());
        assert!(ContentMessage::decode(&[9]).is_err());
    }

    #[test]
    fn hint_lifecycle_and_once_only_tracking() {
        let mut hints = HintState::default();
        assert!(hints.show(HintKind::ToggleOn, "Press T".into(), 100, 5000, true));
        assert_eq!(hints.current(1000), Some((HintKind::ToggleOn, "Press T")));
        // One-shot hint must not repeat
        assert!(!hints.show(HintKind::ToggleOn, "Press T".into(), 2000, 5000, true));
        // Expires cleanly
        assert_eq!(hints.current(5100), None);
        // Repeating hint (DeletionDenied) shows again
        assert!(hints.show(HintKind::DeletionDenied, "Denied".into(), 6000, 1000, true));
        assert!(hints.show(HintKind::DeletionDenied, "Denied".into(), 8000, 1000, true));
        // Disabled config suppresses hints
        assert!(!hints.show(HintKind::Locked, "Locked".into(), 9000, 1000, false));
    }

    #[test]
    fn procedural_icons_stay_within_bounds() {
        let closed = trash_icon_rects(false, 0xFF4B_4B4B);
        let open = trash_icon_rects(true, 0xFFFF_5555);
        assert_eq!(closed.len(), open.len());
        assert!(open[0].y < closed[0].y); // lid lifts when open
        assert_eq!(lock_icon_rects(0xFFFF_DD66).len(), 4);
        assert_eq!(deny_cross_rects(0xFFFF_2222).len(), 12);
        assert_eq!(format_key_name("key.keyboard.t"), "T");
        assert_eq!(format_key_name("key.keyboard.delete"), "DELETE");
        assert_eq!(format_key_name("key.keyboard.unknown"), "Unbound");
        assert_eq!(format_stack(&ItemSnapshot::new("minecraft:dirt", 1).unwrap()), "dirt");
        assert_eq!(format_stack(&ItemSnapshot::new("minecraft:dirt", 8).unwrap()), "8x dirt");
    }
}
