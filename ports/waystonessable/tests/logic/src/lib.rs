#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;
    use std::collections::{BTreeMap, BTreeSet};
    use std::f64::consts::FRAC_PI_2;

    #[test]
    fn ids_and_group_metadata_match_upstream() {
        assert!(is_valid_id(MOD_ID));
        assert!(is_valid_id(SABLE_GROUP_ID));
        assert!(is_valid_id(SABLE_GROUP_ICON));
        assert!(is_valid_id(SABLE_TELEPORT_PAYLOAD_ID));
        assert!(is_valid_id(SUBLEVEL_GUARD_PAYLOAD_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("WaystonesSable"));

        let g = SableWaystoneGroup::default_group();
        assert_eq!(g.identifier, "waystonessable:sable");
        assert_eq!(g.label_key, "gui.waystonessable.waystone_group.sable");
        assert_eq!(g.icon, "waystonessable:groups/sable");
        assert_eq!(g.color, 16_777_215);
        assert!(g.inbuilt);
        assert!(!g.hidden);
        assert_eq!(g.sort_index, 0);
    }

    #[test]
    fn uuid_format_and_parse_roundtrip() {
        let uid: u128 = 0x550e8400_e29b_41d4_a716_446655440000;
        let s = format_uuid(uid);
        assert_eq!(s, "550e8400-e29b-41d4-a716-446655440000");
        assert_eq!(parse_uuid(&s), Some(uid));
        assert_eq!(parse_uuid("550e8400e29b41d4a716446655440000"), Some(uid));
        assert_eq!(parse_uuid("not-a-uuid"), None);
        assert_eq!(parse_uuid("550e8400-e29b-41d4-a716-44665544000g"), None);
    }

    #[test]
    fn client_teleport_guard_lifecycle() {
        let mut guard = ClientTeleportGuard::new();
        assert!(!guard.should_ignore_stop(1_000));
        guard.protect_default(1_000);
        assert_eq!(guard.expires_at_ms(), 6_000);
        assert!(guard.should_ignore_stop(1_000));
        assert!(guard.should_ignore_stop(6_000));
        // Past expiry auto-clears and returns false.
        assert!(!guard.should_ignore_stop(6_001));
        assert_eq!(guard.expires_at_ms(), 0);
        // Explicit clear stops protection immediately.
        guard.protect(10_000, 2_500);
        assert!(guard.should_ignore_stop(11_000));
        guard.clear();
        assert!(!guard.should_ignore_stop(11_000));
    }

    #[test]
    fn feet_storage_pos_and_pose3d_roundtrip() {
        let v = Vec3d::new(10.0, 64.5, -5.0);
        assert_eq!(v.feet_storage_pos(), Vec3d::new(10.0, 64.0, -5.0));

        let pose = Pose3d::new(
            Vec3d::new(100.0, 20.0, -50.0),
            Quat4d::from_y_rotation(FRAC_PI_2),
        );
        let local = Vec3d::new(4.0, 2.0, 0.0);
        let world = pose.transform_position(local);
        let back = pose.transform_position_inverse(world);
        assert!(local.distance_to(back) < 1e-9);
        // Rotating +X by +90 deg around Y maps to -Z in right-handed coords.
        assert!((world.x - 100.0).abs() < 1e-9);
        assert!((world.y - 22.0).abs() < 1e-9);
        assert!((world.z - (-54.0)).abs() < 1e-9);
    }

    #[test]
    fn plot_grid_bounds_occupancy_and_packing() {
        let mut grid = PlotGrid::new(10, -2, 4, 4, 3);
        // local (0, 0) corresponds to chunk (160..175, -32..-17)
        assert!(grid.in_bounds(160, -32));
        assert!(!grid.in_bounds(159, -32));
        assert!(!grid.is_managed_plot_chunk(160, -32, false));
        assert!(grid.is_managed_plot_chunk(160, -32, true));
        assert!(grid.set_occupied(0, 0, true));
        assert!(!grid.set_occupied(99, 0, true));
        assert!(grid.is_managed_plot_chunk(160, -32, false));
        assert!(grid.is_internal_plot_position(160.0 * 16.0 + 0.5, -32.0 * 16.0 + 0.5));
        assert!(!grid.is_internal_plot_position(0.0, 0.0));
        assert!(!grid.is_internal_plot_position(f64::NAN, 0.0));

        let packed = PlotGrid::pack_plot_coordinate(-123, 456);
        assert_eq!(PlotGrid::unpack_plot_coordinate(packed), (-123, 456));
    }

    #[test]
    fn snapshot_store_filters_non_finite_and_roundtrips() {
        let mut store = WaystonePositionSnapshotStore::new();
        let u1 = 1u128;
        let u2 = 2u128;
        assert!(!store.put(u1, Vec3d::new(f64::NAN, 64.0, 0.0)));
        assert!(!store.put(u1, Vec3d::new(0.0, f64::INFINITY, 0.0)));
        assert!(store.is_empty());
        assert!(!store.is_dirty());

        assert!(store.put(u1, Vec3d::new(12.5, 70.0, -3.25)));
        assert!(!store.put(u1, Vec3d::new(12.5, 70.0, -3.25))); // unchanged
        assert!(store.put(u2, Vec3d::new(0.0, 64.0, 0.0)));
        assert!(store.is_dirty());

        let mut encoded = store.encode();
        encoded.push_str("bad-line\n");
        encoded.push_str("not-a-uuid 1 2 3\n");
        encoded.push_str(&format!("{} nan 1 2\n", format_uuid(3)));

        let decoded = WaystonePositionSnapshotStore::decode(&encoded);
        assert_eq!(decoded.len(), 2);
        assert!(!decoded.is_dirty());
        assert_eq!(decoded.get(u1), Some(Vec3d::new(12.5, 70.0, -3.25)));
        assert_eq!(decoded.get(u2), Some(Vec3d::new(0.0, 64.0, 0.0)));
        assert!(store.remove(u2));
        assert!(!store.remove(u2));
        store.clear();
        assert!(store.is_empty());
    }

    #[test]
    fn snapshot_unload_hook_transforms_only_matching_on_unload() {
        let mut store = WaystonePositionSnapshotStore::new();
        let sub_a = 0xAAu128;
        let sub_b = 0xBBu128;
        let w1 = 0x01u128;
        let w2 = 0x02u128;
        let mut tps = BTreeMap::new();
        tps.insert(
            w1,
            TrackingPoint {
                in_sub_level: true,
                sub_level_id: Some(sub_a),
                persisted: false,
                local_point: Vec3d::new(2.0, 1.0, 3.0),
                fallback_world_pos: None,
            },
        );
        tps.insert(
            w2,
            TrackingPoint {
                in_sub_level: true,
                sub_level_id: Some(sub_b),
                persisted: false,
                local_point: Vec3d::new(9.0, 9.0, 9.0),
                fallback_world_pos: None,
            },
        );
        let pose = Pose3d::new(Vec3d::new(10.0, 64.0, 20.0), Quat4d::IDENTITY);

        // Non-UNLOADED removal does nothing.
        assert_eq!(
            store.on_sub_level_removed(sub_a, SubLevelRemovalReason::Removed, pose, false, &mut tps),
            0
        );
        assert!(store.is_empty());

        // UNLOADED without serialization pointer stores fallback world pos.
        assert_eq!(
            store.on_sub_level_removed(sub_a, SubLevelRemovalReason::Unloaded, pose, false, &mut tps),
            1
        );
        let expected = Vec3d::new(12.0, 65.0, 23.0);
        assert_eq!(store.get(w1), Some(expected));
        assert_eq!(tps[&w1].fallback_world_pos, Some(expected));
        assert_eq!(store.get(w2), None);

        // UNLOADED with serialization pointer clears inline fallback pos.
        assert_eq!(
            store.on_sub_level_removed(sub_a, SubLevelRemovalReason::Unloaded, pose, true, &mut tps),
            1
        );
        assert!(tps[&w1].persisted);
        assert_eq!(tps[&w1].fallback_world_pos, None);
    }

    #[test]
    fn waystone_assembly_expansion_and_attached_check() {
        let lower = BlockPos::new(5, 64, 5);
        let upper = lower.above();
        let other = BlockPos::new(6, 64, 5);
        let mut world = BTreeMap::new();
        world.insert(
            lower,
            WaystoneHalfState {
                block_id: "waystones:waystone".into(),
                half: DoubleBlockHalf::Lower,
            },
        );
        world.insert(
            upper,
            WaystoneHalfState {
                block_id: "waystones:waystone".into(),
                half: DoubleBlockHalf::Upper,
            },
        );
        let lookup = |p: BlockPos| world.get(&p).cloned();

        assert!(is_waystone_attached_towards(lower, Direction::Up, &lookup));
        assert!(!is_waystone_attached_towards(lower, Direction::Down, &lookup));
        assert!(!is_waystone_attached_towards(lower, Direction::North, &lookup));
        assert!(is_waystone_attached_towards(upper, Direction::Down, &lookup));
        assert_eq!(
            create_attached_check(lower, Direction::Up, &lookup),
            AttachedCheckResult::Success
        );
        assert_eq!(
            create_attached_check(other, Direction::Up, &lookup),
            AttachedCheckResult::Pass
        );

        let expanded = expand_waystone_assembly_blocks(&[lower, other], None, &lookup);
        assert!(expanded.changed());
        assert_eq!(expanded.original_block_count, 2);
        assert_eq!(expanded.added_waystone_parts, 1);
        assert_eq!(expanded.expanded_block_count(), 3);
        assert_eq!(
            expanded.bounds,
            Some(BoundingBox3i {
                min: BlockPos::new(5, 64, 5),
                max: BlockPos::new(6, 65, 5),
            })
        );
    }

    #[test]
    fn twinbound_feather_resolution_and_menu_filtering() {
        let mut grid = PlotGrid::new(1, 1, 4, 2, 2); // chunk (16..47, 16..47) -> blocks (256..767)
        grid.set_occupied(0, 0, true);
        let pose = Pose3d::new(Vec3d::new(-200.0, 0.0, -200.0), Quat4d::IDENTITY);

        assert!(is_twinbound_feather(TWINBOUND_FEATHER_TYPE));
        assert!(!is_twinbound_feather("waystones:waystone"));
        assert_eq!(
            resolve_twinbound_sublevel_target(
                TWINBOUND_FEATHER_TYPE,
                "minecraft:overworld",
                "minecraft:overworld",
                Vec3d::new(100.0, 70.0, 100.0), // inverse -> (300, 70, 300) inside plot grid
                Some(pose),
                &grid,
            ),
            Some(BlockPos::new(300, 70, 300))
        );
        assert_eq!(
            resolve_twinbound_sublevel_target(
                TWINBOUND_FEATHER_TYPE,
                "minecraft:the_nether",
                "minecraft:overworld",
                Vec3d::new(100.0, 70.0, 100.0),
                Some(pose),
                &grid,
            ),
            None
        );

        let mut snapshots = WaystonePositionSnapshotStore::new();
        snapshots.put(3, Vec3d::new(12.2, 65.0, -4.8));
        let entries = vec![
            MenuEntry {
                waystone_uid: 1,
                storage_pos: BlockPos::new(10, 64, 10),
                is_on_sublevel: false,
                visible_pos: None,
            },
            MenuEntry {
                waystone_uid: 2,
                storage_pos: BlockPos::new(300, 64, 300), // dangling internal plot pos
                is_on_sublevel: false,
                visible_pos: None,
            },
            MenuEntry {
                waystone_uid: 3,
                storage_pos: BlockPos::new(310, 64, 310),
                is_on_sublevel: true,
                visible_pos: None, // resolved from snapshot
            },
            MenuEntry {
                waystone_uid: 4,
                storage_pos: BlockPos::new(320, 64, 320),
                is_on_sublevel: true,
                visible_pos: None, // unresolvable -> dropped
            },
        ];
        let projected = filter_and_project_menu_entries(&entries, &grid, &snapshots);
        assert_eq!(projected.len(), 2);
        assert_eq!(projected[0].waystone_uid, 1);
        assert!(!projected[0].wrapped_sublevel_delegate);
        assert_eq!(projected[1].waystone_uid, 3);
        assert_eq!(projected[1].display_pos, BlockPos::new(12, 65, -5));
        assert!(projected[1].wrapped_sublevel_delegate);
    }

    #[test]
    fn tracking_packet_decisions_and_mixin_matrix() {
        let mut guard = ClientTeleportGuard::new();
        assert_eq!(
            decide_stop_tracking(&mut guard, 100, false),
            StopTrackingDecision::IgnoreNotTracked
        );
        assert_eq!(
            decide_stop_tracking(&mut guard, 100, true),
            StopTrackingDecision::AllowRemove
        );
        guard.protect_default(100);
        assert_eq!(
            decide_stop_tracking(&mut guard, 200, true),
            StopTrackingDecision::IgnoreGuardActive
        );
        assert_eq!(
            decide_start_tracking(true),
            StartTrackingDecision::ReplaceExisting
        );
        assert_eq!(
            decide_start_tracking(false),
            StartTrackingDecision::InsertNew
        );

        assert!(!should_apply_sable_assembly_fallback(false, false, true, false));
        assert!(should_apply_sable_assembly_fallback(true, true, true, false));
        assert!(!should_apply_sable_assembly_fallback(true, false, false, true));
        assert!(should_apply_sable_assembly_fallback(true, false, false, false));
        assert!(!should_apply_sable_assembly_fallback(true, true, false, false));

        assert!(should_apply_sable_tracking_packet_mixin(true, false));
        assert!(!should_apply_sable_tracking_packet_mixin(true, true));
        assert!(!should_apply_sable_tracking_packet_mixin(false, false));
    }

    #[test]
    fn payload_codecs_and_activate_all_counting() {
        let tp_none = SableTeleportPayloadData {
            sub_level_id: None,
            anchor: Vec3d::new(-1.5, 63.0, 42.25),
        };
        assert_eq!(SableTeleportPayloadData::decode(&tp_none.encode()), Some(tp_none));
        let mut bad_tp = tp_none.encode();
        bad_tp.push(0);
        assert_eq!(SableTeleportPayloadData::decode(&bad_tp), None);

        for coord in [0i64, 1, -1, i64::MAX, i64::MIN, PlotGrid::pack_plot_coordinate(-7, 99)] {
            let p = SubLevelGuardPayloadData {
                protected_plot_coordinate: coord,
            };
            assert_eq!(SubLevelGuardPayloadData::decode(&p.encode()), Some(p));
        }
        // Reject overflowing 10th byte in VarLong (bit 64 set) and trailing bytes.
        let mut overflow_varlong = vec![0x80u8; 9];
        overflow_varlong.push(0x02);
        assert_eq!(SubLevelGuardPayloadData::decode(&overflow_varlong), None);
        assert_eq!(SubLevelGuardPayloadData::decode(&[0x01, 0x00]), None);
        assert_eq!(SubLevelGuardPayloadData::decode(&[]), None);

        let all = [1u128, 2, 3];
        let mut players = [BTreeSet::from([1u128]), BTreeSet::new()];
        assert_eq!(count_new_activations(&all, &mut players), 5);
        assert_eq!(count_new_activations(&all, &mut players), 0);
    }

    #[test]
    fn plot_coordinate_lookup_matches_upstream_rules() {
        let mut grid = PlotGrid::new(10, -2, 4, 4, 3);
        // local (0, 0) => chunk (160..175, -32..-17) => block x=(2560..2815), z=(-512..-257)
        let in_plot = BlockPos::new(160 * 16 + 5, 64, -32 * 16 + 3);
        let out_of_bounds = BlockPos::new(0, 64, 0);

        // Unoccupied plot without active LevelPlot returns INVALID_PLOT_COORDINATE.
        assert_eq!(grid.get_plot_coordinate(in_plot, false), INVALID_PLOT_COORDINATE);
        // Active plot overrides occupancy bit.
        assert_eq!(
            grid.get_plot_coordinate(in_plot, true),
            PlotGrid::pack_plot_coordinate(0, 0)
        );
        // Occupied plot returns packed local plot coordinate.
        assert!(grid.set_occupied(0, 0, true));
        assert_eq!(
            grid.get_plot_coordinate(in_plot, false),
            PlotGrid::pack_plot_coordinate(0, 0)
        );
        assert_eq!(
            grid.get_plot_coordinate_at(in_plot.center(), false),
            PlotGrid::pack_plot_coordinate(0, 0)
        );
        // Out-of-bounds and non-finite positions return INVALID_PLOT_COORDINATE.
        assert_eq!(grid.get_plot_coordinate(out_of_bounds, true), INVALID_PLOT_COORDINATE);
        assert_eq!(
            grid.get_plot_coordinate_at(Vec3d::new(f64::NAN, 64.0, 0.0), true),
            INVALID_PLOT_COORDINATE
        );
    }

    #[test]
    fn visible_teleport_and_menu_fallback_positions() {
        let mut grid = PlotGrid::new(1, 1, 4, 2, 2); // blocks (256..767, 256..767)
        grid.set_occupied(0, 0, true);
        let pose = Pose3d::new(Vec3d::new(-200.0, 10.0, -200.0), Quat4d::IDENTITY);

        // Containing sublevel transforms feet storage pos (-0.5 Y).
        assert_eq!(
            resolve_visible_teleport_pos(Vec3d::new(300.0, 70.5, 300.0), Some(pose), None, &grid),
            Some(Vec3d::new(100.0, 80.0, 100.0))
        );
        // Stored sublevel target data also transforms feet storage pos.
        assert_eq!(
            resolve_visible_teleport_pos(Vec3d::new(300.0, 70.5, 300.0), None, Some(pose), &grid),
            Some(Vec3d::new(100.0, 80.0, 100.0))
        );
        // Dangling internal plot position without pose is rejected.
        assert_eq!(
            resolve_visible_teleport_pos(Vec3d::new(300.0, 70.5, 300.0), None, None, &grid),
            None
        );
        // Normal world position passes through unchanged.
        assert_eq!(
            resolve_visible_teleport_pos(Vec3d::new(10.0, 64.0, -5.0), None, None, &grid),
            Some(Vec3d::new(10.0, 64.0, -5.0))
        );

        // Menu fallback: not in sublevel returns None.
        assert_eq!(
            resolve_visible_menu_fallback_pos(false, Some(Vec3d::new(10.0, 64.0, 10.0)), Some((0, 0)), 63, &grid),
            None
        );
        // Valid placeholder outside plot grid wins.
        assert_eq!(
            resolve_visible_menu_fallback_pos(true, Some(Vec3d::new(10.0, 64.0, 10.0)), Some((0, 0)), 63, &grid),
            Some(Vec3d::new(10.0, 64.0, 10.0))
        );
        // Placeholder inside internal plot grid is rejected without leaking.
        assert_eq!(
            resolve_visible_menu_fallback_pos(true, Some(Vec3d::new(300.0, 64.0, 300.0)), Some((0, 0)), 63, &grid),
            None
        );
        // Last saved chunk center at sea level works when outside plot grid.
        assert_eq!(
            resolve_visible_menu_fallback_pos(true, None, Some((2, -1)), 63, &grid),
            Some(Vec3d::new(40.5, 63.5, -7.5))
        );
        // Last saved chunk inside plot grid is rejected.
        assert_eq!(
            resolve_visible_menu_fallback_pos(true, None, Some((20, 20)), 63, &grid),
            None
        );

        // Menu projection rejects a snapshot pointing back into internal plot space.
        let mut snapshots = WaystonePositionSnapshotStore::new();
        snapshots.put(9, Vec3d::new(300.0, 64.0, 300.0));
        let entries = vec![MenuEntry {
            waystone_uid: 9,
            storage_pos: BlockPos::new(300, 64, 300),
            is_on_sublevel: true,
            visible_pos: None,
        }];
        assert!(filter_and_project_menu_entries(&entries, &grid, &snapshots).is_empty());
    }
}
