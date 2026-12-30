#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;
    use std::collections::BTreeMap;

    #[test]
    fn mod_id_and_constants_valid() {
        assert!(is_valid_id(MOD_ID));
        assert!(is_valid_id(CHANNEL_OPEN_MOUNTED_STORAGE));
        assert!(is_valid_id(CHANNEL_STORAGE_OPENNESS));
        assert!(is_valid_id(MENU_MOUNTED_STORAGE));
        assert!(is_valid_id(MENU_MOUNTED_STORAGE_SETTINGS));
        assert!(is_valid_id(MENU_MOUNTED_LIMITED_BARREL));
        assert!(is_valid_id(MENU_MOUNTED_LIMITED_BARREL_SETTINGS));
        assert_eq!(StorageKind::Chest.settings_menu_id(), MENU_MOUNTED_STORAGE_SETTINGS);
        assert_eq!(
            StorageKind::LimitedBarrel.settings_menu_id(),
            MENU_MOUNTED_LIMITED_BARREL_SETTINGS
        );
        assert_eq!(StorageKind::Barrel.as_str(), "barrel");
        assert_eq!(SAFE_NBT_WOODEN_BE_TYPES.len(), 3);
        assert_eq!(SAFE_NBT_BASE_BE_TYPES.len(), 1);
        assert!((PACKING_TAPE_LINKED_SOUND_PITCH - 0.7).abs() < f32::EPSILON);
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("INVALID"));
        assert_eq!(CHEST_TRANSFORMER_BLOCKS.len(), 6);
        assert_eq!(NBT_COMPONENT_MAPPERS.len(), 11);
        assert_eq!(NETWORK_PROTOCOL_VERSION, "0.1.23");
    }

    #[test]
    fn enum_parsers_and_display_round_trip() {
        for d in [Direction::North, Direction::East, Direction::South, Direction::West] {
            assert_eq!(Direction::parse(d.as_str()), Some(d));
        }
        for c in [ChestType::Single, ChestType::Left, ChestType::Right] {
            assert_eq!(ChestType::parse(c.as_str()), Some(c));
        }
        assert_eq!(Mirror::parse("none"), Some(Mirror::None));
        assert_eq!(Mirror::parse("left_right"), Some(Mirror::LeftRight));
        assert_eq!(Mirror::parse("front_back"), Some(Mirror::FrontBack));
        assert_eq!(Rotation::parse("none"), Some(Rotation::None));
        assert_eq!(Rotation::parse("clockwise_90"), Some(Rotation::Clockwise90));
        assert_eq!(Rotation::parse("clockwise_180"), Some(Rotation::Clockwise180));
        assert_eq!(
            Rotation::parse("counterclockwise_90"),
            Some(Rotation::CounterClockwise90)
        );
        assert_eq!(Direction::parse("up"), None);
    }

    #[test]
    fn movement_allowed_check_matches_storage_blocks() {
        assert_eq!(KNOWN_STORAGE_BLOCKS.len(), 42);
        for block in KNOWN_STORAGE_BLOCKS {
            assert_eq!(check_movement_allowed(block), MovementCheckResult::Success, "{block}");
            assert!(StorageKind::from_block_id(block).is_some(), "{block}");
        }
        // Real upstream tiered limited barrel ID order: limited_<tier>_barrel_<1..=4>.
        assert_eq!(
            check_movement_allowed("sophisticatedstorage:limited_netherite_barrel_4"),
            MovementCheckResult::Success
        );
        assert_eq!(
            StorageKind::from_block_id("sophisticatedstorage:limited_copper_barrel_1"),
            Some(StorageKind::LimitedBarrel)
        );
        assert_eq!(limited_barrel_slots("sophisticatedstorage:limited_barrel_1"), Some(1));
        assert_eq!(limited_barrel_slots("sophisticatedstorage:limited_iron_barrel_3"), Some(3));
        assert_eq!(
            limited_barrel_slots("sophisticatedstorage:limited_diamond_barrel_4"),
            Some(4)
        );
        // Reversed (wrong) order and out-of-range suffixes must NOT match.
        assert_eq!(
            check_movement_allowed("sophisticatedstorage:copper_limited_barrel_1"),
            MovementCheckResult::Pass
        );
        assert_eq!(
            check_movement_allowed("sophisticatedstorage:limited_iron_barrel_5"),
            MovementCheckResult::Pass
        );
        // Non-StorageBlockBase blocks in sophisticatedstorage must return Pass.
        for non_storage in [
            "sophisticatedstorage:controller",
            "sophisticatedstorage:storage_io",
            "sophisticatedstorage:storage_input",
            "sophisticatedstorage:storage_output",
            "sophisticatedstorage:storage_link",
            "sophisticatedstorage:decoration_table",
            "sophisticatedstorage:oak_storage_connector",
            "minecraft:chest",
            "create:depot",
        ] {
            assert_eq!(
                check_movement_allowed(non_storage),
                MovementCheckResult::Pass,
                "{non_storage}"
            );
            assert_eq!(StorageKind::from_block_id(non_storage), None, "{non_storage}");
        }
    }

    #[test]
    fn chest_transformer_blocks_exact() {
        for chest in CHEST_TRANSFORMER_BLOCKS {
            assert!(has_chest_transformer(chest));
            assert_eq!(StorageKind::from_block_id(chest), Some(StorageKind::Chest));
        }
        assert!(!has_chest_transformer("sophisticatedstorage:barrel"));
        assert!(!has_chest_transformer("sophisticatedstorage:shulker_box"));
        assert!(!has_chest_transformer("minecraft:chest"));
    }

    #[test]
    fn chest_transformer_mirror_and_y_rotation() {
        let single_north = ChestState { facing: Direction::North, chest_type: ChestType::Single };
        let res = transform_chest_state(
            single_north,
            StructureTransform {
                mirror: Some(Mirror::LeftRight),
                rotation_axis: Axis::Y,
                rotation: Some(Rotation::Clockwise90),
            },
        );
        // Mirror LR flips North -> South, SINGLE stays SINGLE, then CW90 rotates South -> West.
        assert_eq!(res, ChestState { facing: Direction::West, chest_type: ChestType::Single });

        // Double chest LEFT flips to RIGHT on mirror.
        let left_east = ChestState { facing: Direction::East, chest_type: ChestType::Left };
        let mirrored_fb = transform_chest_state(
            left_east,
            StructureTransform {
                mirror: Some(Mirror::FrontBack),
                rotation_axis: Axis::X,
                rotation: Some(Rotation::Clockwise90), // ignored because axis != Y
            },
        );
        // Mirror FB flips East -> West, LEFT -> RIGHT, X-axis rotation ignored.
        assert_eq!(mirrored_fb, ChestState { facing: Direction::West, chest_type: ChestType::Right });

        // RIGHT flips to LEFT on mirror with LR (facing East stays East for LR).
        let right_east = ChestState { facing: Direction::East, chest_type: ChestType::Right };
        let mirrored_lr = transform_chest_state(
            right_east,
            StructureTransform {
                mirror: Some(Mirror::LeftRight),
                rotation_axis: Axis::Z,
                rotation: Some(Rotation::Clockwise180),
            },
        );
        assert_eq!(mirrored_lr, ChestState { facing: Direction::East, chest_type: ChestType::Left });
    }

    #[test]
    fn double_chest_left_redirects_to_right_half() {
        let pos = [10, 64, 20];
        let left_north = ChestState { facing: Direction::North, chest_type: ChestType::Left };
        assert_eq!(connected_chest_pos(pos, left_north), [11, 64, 20]); // clockwise of North is East (+X)

        let left_south = ChestState { facing: Direction::South, chest_type: ChestType::Left };
        assert_eq!(connected_chest_pos(pos, left_south), [9, 64, 20]); // clockwise of South is West (-X)

        let right_north = ChestState { facing: Direction::North, chest_type: ChestType::Right };
        assert_eq!(connected_chest_pos(pos, right_north), pos);

        let single_north = ChestState { facing: Direction::North, chest_type: ChestType::Single };
        assert_eq!(connected_chest_pos(pos, single_north), pos);

        // Partner lookup matches unmount: LEFT -> CW, RIGHT -> CCW, SINGLE -> self.
        assert_eq!(double_chest_partner_pos(pos, Direction::North, ChestType::Left), [11, 64, 20]);
        assert_eq!(double_chest_partner_pos(pos, Direction::North, ChestType::Right), [9, 64, 20]);
        assert_eq!(double_chest_partner_pos(pos, Direction::East, ChestType::Left), [10, 64, 21]);
        assert_eq!(double_chest_partner_pos(pos, Direction::East, ChestType::Right), [10, 64, 19]);
        assert_eq!(double_chest_partner_pos(pos, Direction::South, ChestType::Single), pos);
    }

    #[test]
    fn transform_mirror_none_option_vs_some_none_matches_upstream_bytecode() {
        let left_north = ChestState { facing: Direction::North, chest_type: ChestType::Left };
        // transform.mirror == null -> does NOT flip ChestType.
        assert_eq!(
            transform_chest_state(
                left_north,
                StructureTransform {
                    mirror: None,
                    rotation_axis: Axis::Y,
                    rotation: Some(Rotation::None),
                },
            ),
            left_north
        );
        // transform.mirror != null (even Mirror.NONE) -> flips LEFT <-> RIGHT per bytecode.
        assert_eq!(
            transform_chest_state(
                left_north,
                StructureTransform {
                    mirror: Some(Mirror::None),
                    rotation_axis: Axis::Y,
                    rotation: Some(Rotation::None),
                },
            ),
            ChestState { facing: Direction::North, chest_type: ChestType::Right }
        );
    }

    #[test]
    fn apply_components_to_nbt_removes_absent_keys() {
        let mut nbt = BTreeMap::new();
        nbt.insert("locked".into(), TagValue::Bool(true));
        nbt.insert("displayName".into(), TagValue::String("Old".into()));
        nbt.insert("woodType".into(), TagValue::String("spruce".into()));
        nbt.insert("unrelatedTag".into(), TagValue::Bool(true));

        let mut components = BTreeMap::new();
        components.insert("sophisticatedstorage:wood_type".into(), TagValue::String("birch".into()));

        apply_components_to_nbt(StorageKind::Chest, &mut nbt, &components);
        assert!(!nbt.contains_key("locked"));
        assert!(!nbt.contains_key("displayName"));
        assert_eq!(nbt.get("woodType"), Some(&TagValue::String("birch".into())));
        // Non-mapper tags are untouched.
        assert_eq!(nbt.get("unrelatedTag"), Some(&TagValue::Bool(true)));
    }

    #[test]
    fn auxiliary_double_chest_half_and_contraption_destroyed_lifecycle() {
        let mut reg = MountedStorageRegistry::default();
        let aux_key = MountedKey { contraption_entity_id: 9, local_pos: [0, 0, 0] };
        let main_key = MountedKey { contraption_entity_id: 9, local_pos: [1, 0, 0] };

        reg.mount_with_options(
            aux_key,
            "sophisticatedstorage:chest",
            true,
            Some("should-not-stick".into()),
        )
        .unwrap();
        let aux = reg.get(aux_key).unwrap();
        assert!(!aux.has_external_item_handler());
        assert!(aux.storage_uuid.is_none());

        reg.mount_with_options(
            main_key,
            "sophisticatedstorage:limited_gold_barrel_2",
            false,
            Some("uuid-main".into()),
        )
        .unwrap();
        let main = reg.get_mut(main_key).unwrap();
        assert!(main.has_external_item_handler());
        assert_eq!(main.slot_count, 2);
        assert!(main.is_linked_link_candidate(true));
        assert!(!main.is_linked_link_candidate(false));
        main.is_packed = true;
        assert!(!main.is_linked_link_candidate(true));
        main.is_packed = false;

        let (detached, removed) = main.on_contraption_destroyed();
        assert!(detached.is_none());
        assert_eq!(removed.as_deref(), Some("uuid-main"));
        assert!(main.storage_uuid.is_none());

        assert_eq!(reg.entries().count(), 2);
        assert_eq!(HeldItemAction::parse("packing_tape"), Some(HeldItemAction::PackingTape));
        assert_eq!(HeldItemAction::parse("tool_lock"), Some(HeldItemAction::StorageTool(StorageToolMode::Lock)));
        assert_eq!(HeldItemAction::parse("unknown"), None);
        let summary = InteractionOutcome::DeniedPacked.as_summary();
        assert_eq!(summary, "DeniedPacked");
    }

    #[test]
    fn nbt_component_mappers_round_trip_and_scope_filter() {
        let mut nbt = BTreeMap::new();
        nbt.insert("displayName".into(), TagValue::String("{\"text\":\"Vault\"}".into()));
        nbt.insert("locked".into(), TagValue::Bool(true));
        nbt.insert("showLock".into(), TagValue::Bool(false));
        nbt.insert("showTier".into(), TagValue::Bool(true));
        nbt.insert("showUpgrades".into(), TagValue::Bool(true));
        nbt.insert("showCounts".into(), TagValue::Bool(true));
        nbt.insert("showFillLevels".into(), TagValue::Bool(false));
        nbt.insert("woodType".into(), TagValue::String("spruce".into()));
        nbt.insert("packed".into(), TagValue::Bool(true));
        let mut colors = BTreeMap::new();
        colors.insert("0".into(), 14u8);
        nbt.insert("slotColors".into(), TagValue::SlotColors(colors));
        let mut mats = BTreeMap::new();
        mats.insert("trim".into(), "minecraft:oak_planks".into());
        nbt.insert("materials".into(), TagValue::Materials(mats));

        // Barrel gets all 11 mappers.
        let barrel_comp = map_nbt_to_components(StorageKind::Barrel, &nbt);
        assert_eq!(barrel_comp.len(), 11);
        assert_eq!(map_components_to_nbt(StorageKind::Barrel, &barrel_comp), nbt);

        // Chest gets Storage (5) + Wood (2) = 7 mappers (no barrel mappers).
        let chest_comp = map_nbt_to_components(StorageKind::Chest, &nbt);
        assert_eq!(chest_comp.len(), 7);
        assert!(!chest_comp.contains_key("sophisticatedstorage:counts_visible"));
        assert!(chest_comp.contains_key("sophisticatedstorage:wood_type"));

        // Shulker box gets only Storage (5) mappers (no wood, no barrel).
        let shulker_comp = map_nbt_to_components(StorageKind::ShulkerBox, &nbt);
        assert_eq!(shulker_comp.len(), 5);
        assert!(!shulker_comp.contains_key("sophisticatedstorage:wood_type"));
        assert!(!shulker_comp.contains_key("sophisticatedstorage:packed"));
    }

    #[test]
    fn unknown_wood_type_falls_back_to_acacia() {
        let mut nbt = BTreeMap::new();
        nbt.insert("woodType".into(), TagValue::String("mystery_wood".into()));
        let comp = map_nbt_to_components(StorageKind::Chest, &nbt);
        assert_eq!(
            comp.get("sophisticatedstorage:wood_type"),
            Some(&TagValue::String("acacia".into()))
        );
    }

    #[test]
    fn safe_schematic_nbt_writer_strips_contents_and_handles_wooden() {
        let chest = write_safe_nbt(StorageKind::Chest, 100, 200, Some("birch"));
        assert_eq!(
            chest.to_json(),
            "{\"storageWrapper\":{\"mainColor\":100,\"accentColor\":200},\"woodType\":\"birch\"}"
        );

        let shulker = write_safe_nbt(StorageKind::ShulkerBox, -1, 55, Some("oak"));
        assert_eq!(shulker.wood_type, None);
        assert_eq!(
            shulker.to_json(),
            "{\"storageWrapper\":{\"mainColor\":-1,\"accentColor\":55}}"
        );
    }

    #[test]
    fn linked_compatibility_matches_adapter_logic() {
        assert_eq!(
            check_linked_compatibility(false, "a", "a", true, true),
            LinkedCompatibility::Incompatible
        );
        assert_eq!(
            check_linked_compatibility(true, "a", "b", true, true),
            LinkedCompatibility::Incompatible
        );
        assert_eq!(
            check_linked_compatibility(true, "a", "a", true, true),
            LinkedCompatibility::Compatible
        );
        assert_eq!(
            check_linked_compatibility(true, "a", "a", false, true),
            LinkedCompatibility::HasContents
        );
        assert_eq!(
            check_linked_compatibility(true, "a", "a", true, false),
            LinkedCompatibility::HasContents
        );
    }

    #[test]
    fn interaction_priority_tree_exact() {
        let base = InteractionContext {
            storage_kind: StorageKind::Chest,
            is_packed: false,
            is_linked: false,
            drop_packed_config: false,
            local_pos: [1, 2, 3],
            chest_state: Some(ChestState { facing: Direction::North, chest_type: ChestType::Left }),
            held: HeldItemAction::None,
        };

        // 1. Packed storage denies everything.
        assert_eq!(
            resolve_interaction(InteractionContext { is_packed: true, ..base }),
            InteractionOutcome::DeniedPacked
        );

        // 2. Packing tape on linked storage (drop_packed=false -> bass sound 0.7).
        assert_eq!(
            resolve_interaction(InteractionContext {
                is_linked: true,
                held: HeldItemAction::PackingTape,
                ..base
            }),
            InteractionOutcome::DenyPackingLinked {
                target_pos: [2, 2, 3],
                play_bass_sound: true,
                message_key: "gui.sophisticatedstorage.status.packing_tape_linked_storage",
            }
        );

        // 2b. Packing tape on linked storage (drop_packed=true -> disabled message, no bass sound).
        assert_eq!(
            resolve_interaction(InteractionContext {
                is_linked: true,
                drop_packed_config: true,
                held: HeldItemAction::PackingTape,
                ..base
            }),
            InteractionOutcome::DenyPackingLinked {
                target_pos: [2, 2, 3],
                play_bass_sound: false,
                message_key: "gui.sophisticatedstorage.status.packing_tape_disabled",
            }
        );

        // 3. Ender linker.
        assert_eq!(
            resolve_interaction(InteractionContext { held: HeldItemAction::EnderLinker, ..base }),
            InteractionOutcome::TryLink { target_pos: [2, 2, 3] }
        );

        // 4. Tier upgrade updates aux half on double chest.
        assert_eq!(
            resolve_interaction(InteractionContext { held: HeldItemAction::StorageTierUpgrade, ..base }),
            InteractionOutcome::TryTierUpgrade { target_pos: [2, 2, 3], update_aux_half: true }
        );

        // 5. Storage tool only refreshes render in LOCK mode.
        assert_eq!(
            resolve_interaction(InteractionContext {
                held: HeldItemAction::StorageTool(StorageToolMode::Lock),
                ..base
            }),
            InteractionOutcome::TryTool { target_pos: [2, 2, 3], refresh_render: true }
        );
        assert_eq!(
            resolve_interaction(InteractionContext {
                held: HeldItemAction::StorageTool(StorageToolMode::Other),
                ..base
            }),
            InteractionOutcome::TryTool { target_pos: [2, 2, 3], refresh_render: false }
        );

        // 6. Upgrade item & paintbrush.
        assert_eq!(
            resolve_interaction(InteractionContext { held: HeldItemAction::UpgradeItem, ..base }),
            InteractionOutcome::TryAddUpgrade { target_pos: [2, 2, 3] }
        );
        assert_eq!(
            resolve_interaction(InteractionContext { held: HeldItemAction::Paintbrush, ..base }),
            InteractionOutcome::TryPaint { target_pos: [2, 2, 3], refresh_render: true }
        );

        // 7. Open menu routes limited barrel to its own menu id.
        assert_eq!(
            resolve_interaction(base),
            InteractionOutcome::OpenMenu {
                target_pos: [2, 2, 3],
                menu_id: MENU_MOUNTED_STORAGE,
            }
        );
        assert_eq!(
            resolve_interaction(InteractionContext {
                storage_kind: StorageKind::LimitedBarrel,
                chest_state: None,
                ..base
            }),
            InteractionOutcome::OpenMenu {
                target_pos: [1, 2, 3],
                menu_id: MENU_MOUNTED_LIMITED_BARREL,
            }
        );
    }

    #[test]
    fn holder_lifecycle_and_registry() {
        let mut reg = MountedStorageRegistry::default();
        let key = MountedKey { contraption_entity_id: 42, local_pos: [1, 2, 3] };

        assert!(reg.mount(key, "minecraft:chest").is_err());
        assert_eq!(reg.mount(key, "sophisticatedstorage:iron_chest"), Ok(StorageKind::Chest));
        assert_eq!(reg.len(), 1);

        let entry = reg.get_mut(key).unwrap();
        entry.storage_uuid = Some("uuid-old".into());
        entry.tick_movement();
        assert!(entry.cleared_nbt);

        entry.visit_new_position([100, 70, -50]);
        assert_eq!(entry.world_pos, [100.0, 70.0, -50.0]);

        let evicted = entry.bind_endpoint(
            LinkedEndpointData {
                group_id: "g1".into(),
                endpoint_id: "e1".into(),
            },
            true,
        );
        assert_eq!(evicted.as_deref(), Some("uuid-old"));
        assert!(entry.storage_uuid.is_none());
        assert!(entry.is_primary_endpoint);

        let canon = entry.canonical_contents();
        assert_eq!(canon.number_of_inventory_slots, 27);
        assert_eq!(canon.number_of_upgrade_slots, 1);
        assert_eq!(canon.sort_by, "name");

        assert!(reg.set_openness(key, true));
        assert!(reg.get(key).unwrap().should_be_open);
        assert_eq!(reg.get(key).unwrap().safe_nbt().wood_type.as_deref(), Some("oak"));
        assert!(reg.unmount(key).is_some());
        assert!(reg.is_empty());
        assert!(!reg.set_openness(key, false));

        assert_eq!(reg.mount(key, "sophisticatedstorage:barrel"), Ok(StorageKind::Barrel));
        reg.clear();
        assert!(reg.is_empty());
    }

    #[test]
    fn payload_wire_codecs_round_trip_and_reject_bad_bytes() {
        let open = OpenMountedStoragePayload {
            contraption_entity_id: -7,
            local_pos: [12, -3, 456],
        };
        let encoded = open.encode();
        assert_eq!(encoded.len(), OpenMountedStoragePayload::WIRE_LEN);
        assert_eq!(OpenMountedStoragePayload::decode(&encoded), Ok(open));
        assert!(OpenMountedStoragePayload::decode(&encoded[..15]).is_err());

        let state = StorageOpennessPayload {
            contraption_entity_id: 99,
            local_pos: [-1, 64, 128],
            should_be_open: true,
        };
        let encoded = state.encode();
        assert_eq!(encoded.len(), StorageOpennessPayload::WIRE_LEN);
        assert_eq!(StorageOpennessPayload::decode(&encoded), Ok(state));

        let mut bad = encoded.clone();
        bad[16] = 2;
        assert!(StorageOpennessPayload::decode(&bad).is_err());
        assert!(StorageOpennessPayload::decode(&[0u8; 4]).is_err());
    }
}
