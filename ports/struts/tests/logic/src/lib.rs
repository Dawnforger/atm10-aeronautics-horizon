#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    fn approx(a: f64, b: f64, eps: f64) -> bool {
        (a - b).abs() <= eps
    }

    #[test]
    fn ids_and_constants_match_upstream() {
        assert!(is_valid_id(MOD_ID));
        assert!(is_valid_id(STRUCTURE_BLOCK));
        assert!(is_valid_id(COMP_GIRDER_STRUT_FROM));
        assert!(is_valid_id(COMP_GIRDER_STRUT_FROM_FACE));
        assert!(is_valid_id(TAG_WRENCHES));
        assert!(is_valid_id(BREAK_STRUT_CHANNEL));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("Bad:ID"));
        assert_eq!(MAX_SPAN, 30);
        assert_eq!(MAX_SPAN_SQR, 900.0);
        assert_eq!(DEFAULT_VOXEL_SHAPE_RESOLUTION, 4);
        assert_eq!(PROTOCOL_VERSION, "1.0.0");
        assert_eq!(MAP_COLOR_METAL, 6);
        assert_eq!(TENSION_SOUND_VOLUME, 0.5);
        assert_eq!(TENSION_TIGHT_PITCH, 1.5);
        assert_eq!(TENSION_SLACK_PITCH, 0.8);
        assert!(approx(RAY_EPSILON, 1.0e-7, 1e-15));
        assert!(approx(SURFACE_CLIP_EPSILON, 1.0e-4, 1e-12));
        assert!(approx(TANGENT_EXTENSION, 8.0, 1e-12));
        assert_eq!(ADJACENT_BLOCK_TOLERANCE, 0.3);
        assert_eq!(LANG_MISSING_ANCHORS, "message.bits_n_bobs.girder_strut.missing_anchors");
        assert!(approx(SURFACE_OFFSET, 0.376, 1e-12));
        assert!(approx(CLIP_PLANE_OFFSET, -0.626, 1e-12));
    }

    #[test]
    fn blockpos_helpers_roundtrip() {
        let p = BlockPos::new(3, 64, -7);
        assert_eq!(BlockPos::from_array(p.to_array()), p);
        assert_eq!(p.relative(Direction::East), BlockPos::new(4, 64, -7));
        assert!(approx(p.dist(BlockPos::new(6, 68, -7)), 5.0, 1e-9));
    }

    #[test]
    fn blockpos_ordering_matches_mc_vec3i_y_z_x() {
        let a = BlockPos::new(10, 0, 10);
        let b = BlockPos::new(0, 1, 0);
        assert!(a < b, "Y takes precedence");

        let c = BlockPos::new(10, 5, 0);
        let d = BlockPos::new(0, 5, 1);
        assert!(c < d, "Z takes precedence over X");

        let e = BlockPos::new(-1, 5, 2);
        let f = BlockPos::new(1, 5, 2);
        assert!(e < f, "X breaks tie");
    }

    #[test]
    fn connection_key_is_canonical() {
        let p1 = BlockPos::new(5, 10, 2);
        let p2 = BlockPos::new(1, 4, 9);
        let k1 = ConnectionKey::new(p1, p2);
        let k2 = ConnectionKey::new(p2, p1);
        assert_eq!(k1, k2);
        assert_eq!(k1.a(), p2);
        assert_eq!(k1.b(), p1);
        assert_eq!(ConnectionKey::new(BlockPos::new(0, 0, 0), BlockPos::new(10, 0, 0)).midpoint_pos(), BlockPos::new(5, 0, 0));
    }

    #[test]
    fn girder_connection_node_roundtrip() {
        let owner = BlockPos::new(10, 64, -5);
        let peer = BlockPos::new(14, 64, -5);
        let node = GirderConnectionNode::from_absolute(owner, peer, Direction::West);
        assert_eq!(node.relative_offset, BlockPos::new(4, 0, 0));
        assert_eq!(node.absolute_from(owner), peer);
        assert_eq!(node.peer_facing, Direction::West);
    }

    #[test]
    fn direction_parse_id_opposite_roundtrip() {
        for d in Direction::ALL {
            assert_eq!(Direction::parse(d.as_str()), Some(d));
            assert_eq!(Direction::from_id(d.id()), Some(d));
            assert_eq!(d.opposite().opposite(), d);
        }
        assert_eq!(Direction::parse("sideways"), None);
        assert_eq!(Direction::from_id(99), None);
    }

    #[test]
    fn validate_connection_accepts_horizontal_and_2d_diagonal() {
        let a = BlockPos::new(0, 64, 0);
        assert!(is_valid_connection(a, Direction::East, BlockPos::new(30, 64, 0), Direction::West));
        assert!(is_valid_connection(a, Direction::East, BlockPos::new(10, 74, 0), Direction::West));
        assert!(is_valid_connection(a, Direction::South, BlockPos::new(0, 60, 10), Direction::North));
        assert!(is_valid_connection(a, Direction::East, BlockPos::new(10, 64, 10), Direction::North));
        // A 1-block rise above horizontal is strictly < 90° from Up facing, so allowed.
        assert!(is_valid_connection(a, Direction::Up, BlockPos::new(5, 65, 0), Direction::Down));
        // Note: upstream uses Math.cos(Math.toRadians(90.0)) == 6.123e-17 > 0.0, so exact 90° (dot == 0.0) fails.
        assert_eq!(
            validate_connection(a, Direction::Up, BlockPos::new(5, 64, 0), Direction::Up),
            Err(ValidationError::FromAngleExceeded)
        );
    }

    #[test]
    fn validate_connection_rejects_all_invalid_cases() {
        let a = BlockPos::new(0, 64, 0);
        assert_eq!(validate_connection(a, Direction::East, a, Direction::West), Err(ValidationError::SamePosition));
        assert_eq!(
            validate_connection(a, Direction::East, BlockPos::new(3, 67, 3), Direction::West),
            Err(ValidationError::ThreeAxisDiagonal)
        );
        assert_eq!(
            validate_connection(a, Direction::Up, BlockPos::new(0, 70, 0), Direction::Down),
            Err(ValidationError::PurelyVertical)
        );
        assert_eq!(
            validate_connection(a, Direction::East, BlockPos::new(31, 64, 0), Direction::West),
            Err(ValidationError::ExceedsMaxSpan)
        );
        assert_eq!(
            validate_connection(a, Direction::East, BlockPos::new(25, 82, 0), Direction::West),
            Err(ValidationError::ExceedsMaxSpan) // 25^2 + 18^2 = 949 > 900
        );
        assert_eq!(
            validate_connection(a, Direction::West, BlockPos::new(5, 64, 0), Direction::West),
            Err(ValidationError::FromAngleExceeded)
        );
        assert_eq!(
            validate_connection(a, Direction::East, BlockPos::new(5, 64, 0), Direction::East),
            Err(ValidationError::ToAngleExceeded)
        );
    }

    #[test]
    fn placement_state_two_click_missing_items_and_shift_clear() {
        let mut st = PlacementState::default();
        assert!(!st.is_foil());

        // First click records anchor and turns foil on.
        assert_eq!(
            st.try_complete(BlockPos::new(0, 64, 0), Direction::East, false, false, 2, false),
            ConnectionResult::Success { consumed: 0 }
        );
        assert!(st.is_foil());

        // Missing items keeps selection intact!
        assert_eq!(
            st.try_complete(BlockPos::new(5, 64, 0), Direction::West, false, false, 1, false),
            ConnectionResult::MissingItems { missing: 1 }
        );
        assert!(st.is_foil());

        // Succeeds when enough items are available, consuming 2 new anchors.
        assert_eq!(
            st.try_complete(BlockPos::new(5, 64, 0), Direction::West, false, false, 2, false),
            ConnectionResult::Success { consumed: 2 }
        );
        assert!(!st.is_foil());

        // Connecting two existing anchors consumes 0 items.
        st.select_from(BlockPos::new(0, 64, 0), Direction::East);
        assert_eq!(
            st.try_complete(BlockPos::new(5, 64, 0), Direction::West, true, true, 0, false),
            ConnectionResult::Success { consumed: 0 }
        );

        // Creative mode never consumes items.
        st.select_from(BlockPos::new(0, 64, 0), Direction::East);
        assert_eq!(
            st.try_complete(BlockPos::new(5, 64, 0), Direction::West, false, false, 0, true),
            ConnectionResult::Success { consumed: 0 }
        );

        // Invalid second click clears selection.
        st.select_from(BlockPos::new(0, 64, 0), Direction::Up);
        assert_eq!(
            st.try_complete(BlockPos::new(0, 70, 0), Direction::Down, false, false, 2, false),
            ConnectionResult::Invalid(ValidationError::PurelyVertical)
        );
        assert!(!st.is_foil());

        // Shift-clear returns true only if selection was set.
        assert!(!st.clear());
        st.select_from(BlockPos::new(1, 2, 3), Direction::North);
        assert!(st.clear());
        assert!(!st.is_foil());
    }

    #[test]
    fn required_anchor_count_cases() {
        assert_eq!(required_anchor_count(true, true), 0);
        assert_eq!(required_anchor_count(true, false), 1);
        assert_eq!(required_anchor_count(false, true), 1);
        assert_eq!(required_anchor_count(false, false), 2);
    }

    #[test]
    fn attachment_base_shape_matches_upstream_boxes() {
        // Facing UP -> opposite DOWN -> bottom plate
        let up_ext = get_attachment_base_shape(Direction::Up, true);
        assert_eq!(up_ext, AttachmentBox { min_x: 3.0, min_y: -5.0, min_z: 3.0, max_x: 13.0, max_y: 1.0, max_z: 13.0 });
        let up_col = get_attachment_base_shape(Direction::Up, false);
        assert_eq!(up_col, AttachmentBox { min_x: 3.0, min_y: 0.0, min_z: 3.0, max_x: 13.0, max_y: 1.0, max_z: 13.0 });

        // Facing WEST -> opposite EAST -> x in [15, 21] or [15, 16]
        let west_ext = get_attachment_base_shape(Direction::West, true);
        assert_eq!(west_ext.min_x, 15.0);
        assert_eq!(west_ext.max_x, 21.0);
        let west_col = get_attachment_base_shape(Direction::West, false);
        assert_eq!(west_col.max_x, 16.0);
    }

    #[test]
    fn cable_sag_curve_matches_parabolic_formula() {
        let info = CableStrutInfo::with_sag(0.1);
        assert_eq!(info.with_zero_sag().sag, 0.0);
        assert_eq!(info.max_segments, 64);
        assert_eq!(info.min_step, 0.5);

        let start = Vec3::new(0.0, 10.0, 0.0);
        let end = Vec3::new(10.0, 10.0, 0.0);
        let mid = sag_point(start, end.sub(start), 0.5, 1.0);
        assert!(approx(mid.x, 5.0, 1e-9));
        assert!(approx(mid.y, 9.0, 1e-9)); // 4 * 0.5 * 0.5 * (-1.0) = -1.0
        assert!(approx(sag_point(start, end.sub(start), 0.0, 1.0).y, 10.0, 1e-9));
        assert!(approx(sag_point(start, end.sub(start), 1.0, 1.0).y, 10.0, 1e-9));

        let pts = sample_cable_curve_points(start, end, info, 10.0);
        assert!(pts.len() >= 10);
        assert!(approx(pts.first().unwrap().x, 0.0, 1e-9));
        assert!(approx(pts.last().unwrap().x, 10.0, 1e-9));

        let taut = sample_cable_curve_points(start, end, info.with_zero_sag(), 10.0);
        assert!(taut.iter().all(|p| approx(p.y, 10.0, 1e-9)));

        // Degenerate zero-length span
        assert_eq!(sample_cable_curve_points(start, start, info, 0.0).len(), 2);
    }

    #[test]
    fn surface_clipping_and_obb_ray_intersection() {
        let plane = surface_plane(BlockPos::new(0, 0, 0), Direction::East);
        assert!(approx(plane.point.x, 0.5 + CLIP_PLANE_OFFSET, 1e-9));
        assert!(approx(plane.normal.x, 1.0, 1e-9));

        // Segment crossing plane at x = -0.126
        let clipped = clip_segment_to_plane(
            Vec3::new(-2.0, 0.5, 0.5),
            Vec3::new(2.0, 0.5, 0.5),
            plane,
            INTERSECTION_EPSILON,
        )
        .unwrap();
        assert!(clipped.clipped);
        assert!(approx(clipped.start.x, 0.5 + CLIP_PLANE_OFFSET, 1e-9));
        assert!(approx(clipped.end.x, 2.0, 1e-9));
        assert!(is_inside(clipped.start, plane, 1e-6));

        // Entirely behind plane
        assert!(clip_segment_to_plane(
            Vec3::new(-3.0, 0.5, 0.5),
            Vec3::new(-1.0, 0.5, 0.5),
            plane,
            INTERSECTION_EPSILON,
        )
        .is_none());

        // Polygon clipping cuts square in half along x = 0 plane
        let y_plane = SurfacePlane { point: Vec3::ZERO, normal: Vec3::new(1.0, 0.0, 0.0) };
        let quad = vec![
            Vec3::new(-1.0, -1.0, 0.0),
            Vec3::new(1.0, -1.0, 0.0),
            Vec3::new(1.0, 1.0, 0.0),
            Vec3::new(-1.0, 1.0, 0.0),
        ];
        let cut = clip_polygon_to_plane(&quad, y_plane, INTERSECTION_EPSILON);
        assert_eq!(cut.len(), 4);
        assert!(cut.iter().all(|v| v.x >= -1e-9));

        // Clip against two opposing planes keeps middle slab
        let plane_b = SurfacePlane { point: Vec3::new(1.0, 0.0, 0.0), normal: Vec3::new(-1.0, 0.0, 0.0) };
        let slab = clip_segment_to_planes(
            Vec3::new(-2.0, 0.0, 0.0),
            Vec3::new(3.0, 0.0, 0.0),
            y_plane,
            plane_b,
            INTERSECTION_EPSILON,
        )
        .unwrap();
        assert!(slab.clipped);
        assert!(approx(slab.start.x, 0.0, 1e-9));
        assert!(approx(slab.end.x, 1.0, 1e-9));

        // Perpendicular unit vector is always orthogonal and normalized
        for dir in [Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 1.0, 0.0).normalize().unwrap()] {
            let p = perpendicular_unit(dir);
            assert!(approx(p.length(), 1.0, 1e-9));
            assert!(approx(p.dot(dir), 0.0, 1e-9));
        }

        // Ray hits unit cube centered at origin from (-5,0,0) to (5,0,0) at t = 0.4
        let hit = intersect_ray_with_obb(
            Vec3::new(-5.0, 0.0, 0.0),
            Vec3::new(5.0, 0.0, 0.0),
            Vec3::ZERO,
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            1.0,
            1.0,
            1.0,
        )
        .unwrap();
        assert!(approx(hit, 0.4, 1e-9));

        // Ray misses cube
        assert!(intersect_ray_with_obb(
            Vec3::new(-5.0, 3.0, 0.0),
            Vec3::new(5.0, 3.0, 0.0),
            Vec3::ZERO,
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            1.0,
            1.0,
            1.0,
        )
        .is_none());
    }

    #[test]
    fn straight_line_positions() {
        let a = BlockPos::new(0, 0, 0);
        assert!(straight_line(a, BlockPos::new(1, 0, 0)).is_empty());
        assert_eq!(
            straight_line(a, BlockPos::new(4, 0, 0)),
            vec![BlockPos::new(1, 0, 0), BlockPos::new(2, 0, 0), BlockPos::new(3, 0, 0)]
        );
        assert_eq!(
            straight_line(a, BlockPos::new(3, 3, 0)),
            vec![BlockPos::new(1, 1, 0), BlockPos::new(2, 2, 0)]
        );
    }

    #[test]
    fn strut_graph_tension_breaking_and_shared_anchor() {
        let mut g = StrutGraph::new();
        let a = BlockPos::new(0, 64, 0);
        let b = BlockPos::new(5, 64, 0);
        let c = BlockPos::new(0, 64, 5);

        let (k1, s1) = g.connect(a, Direction::East, b, Direction::West).unwrap();
        let (k2, s2) = g.connect(a, Direction::South, c, Direction::North).unwrap();
        assert_eq!(s1.len(), 4);
        assert_eq!(s2.len(), 4);
        assert_eq!(g.structure_positions_for(k1), s1);
        assert_eq!(g.anchor_count(), 3);
        assert_eq!(g.connection_count(), 2);
        assert_eq!(g.structure_block_count(), 8);

        // Tension toggle tightens then slackens all cables on anchor `a` AND syncs peers.
        assert_eq!(g.toggle_all_cable_tension(a), Some(true));
        assert_eq!(g.anchor(a).unwrap().tensioned_offsets.len(), 2);
        assert_eq!(g.anchor(b).unwrap().tensioned_offsets.len(), 1);
        assert!(g.anchor(b).unwrap().tensioned_offsets.contains(&a.subtract(b)));
        assert_eq!(g.anchor(c).unwrap().tensioned_offsets.len(), 1);
        assert!(g.anchor(c).unwrap().tensioned_offsets.contains(&a.subtract(c)));
        assert_eq!(g.toggle_all_cable_tension(a), Some(false));
        assert_eq!(g.anchor(a).unwrap().tensioned_offsets.len(), 0);
        assert_eq!(g.anchor(b).unwrap().tensioned_offsets.len(), 0);
        assert_eq!(g.anchor(c).unwrap().tensioned_offsets.len(), 0);
        assert_eq!(g.toggle_all_cable_tension(BlockPos::new(99, 99, 99)), None);

        // Breaking k1 with wrench marks drops for player inventory first.
        let out1 = g.break_strut_with_mode(k1, false, true);
        assert_eq!(out1.removed_connections, vec![k1]);
        assert_eq!(out1.destroyed_anchors, vec![b]);
        assert_eq!(out1.drop_count, 1);
        assert!(out1.deliver_to_inventory);
        assert_eq!(out1.cleared_structures.len(), 4);
        assert!(g.anchor(a).is_some());
        assert_eq!(g.connection_count(), 1);

        // Breaking an intermediate structure block on k2 destroys both `a` and `c`.
        let out2 = g.on_structure_block_broken(BlockPos::new(0, 64, 2), false);
        assert_eq!(out2.removed_connections, vec![k2]);
        assert_eq!(out2.destroyed_anchors.len(), 2);
        assert_eq!(out2.drop_count, 2);
        assert!(!out2.deliver_to_inventory);
        assert_eq!(g.anchor_count(), 0);
        assert_eq!(g.connection_count(), 0);
        assert_eq!(g.structure_block_count(), 0);
        g.connect(a, Direction::East, b, Direction::West).unwrap();
        assert_eq!(g.connection_count(), 1);
        g.clear();
        assert_eq!(g.connection_count(), 0);
        assert_eq!(g.anchor_count(), 0);
        assert_eq!(g.structure_block_count(), 0);
    }

    #[test]
    fn strut_graph_anchor_broken_and_creative_drops() {
        let mut g = StrutGraph::new();
        let a = BlockPos::new(0, 64, 0);
        let b = BlockPos::new(4, 64, 0);
        let c = BlockPos::new(0, 64, 4);
        g.connect(a, Direction::East, b, Direction::West).unwrap();
        g.connect(a, Direction::South, c, Direction::North).unwrap();

        let out = g.on_anchor_broken(a, true);
        assert_eq!(out.removed_connections.len(), 2);
        assert_eq!(out.destroyed_anchors.len(), 3);
        assert_eq!(out.drop_count, 0, "creative breaks drop nothing");
        assert_eq!(g.connection_count(), 0);
        assert_eq!(g.structure_block_count(), 0);
        g.connect(a, Direction::East, b, Direction::West).unwrap();
        assert_eq!(g.connection_count(), 1);
        g.clear();
        assert_eq!(g.connection_count(), 0);
        assert_eq!(g.anchor_count(), 0);
        assert_eq!(g.structure_block_count(), 0);
    }

    #[test]
    fn break_strut_payload_codec_roundtrip_and_validation() {
        let p = BreakStrutPayload {
            target: ConnectionKey::new(BlockPos::new(100, -12, 42), BlockPos::new(-5, 64, 7)),
            is_wrench: true,
        };
        let bytes = p.encode();
        assert_eq!(bytes.len(), BreakStrutPayload::ENCODED_LEN);
        assert_eq!(BreakStrutPayload::decode(&bytes), Some(p));

        let mut bad_flag = bytes;
        bad_flag[24] = 2;
        assert_eq!(BreakStrutPayload::decode(&bad_flag), None);
        assert_eq!(BreakStrutPayload::decode(&bytes[..10]), None);
    }

    #[test]
    fn model_type_default_resolution_and_clamping() {
        let m = StrutModelType::new("struts:block/segment", "struts:block/cap", 6, 6);
        assert_eq!(m.voxel_shape_resolution_px, 4);
        assert_eq!(m.shape_size_x_px, 6);
        assert_eq!(m.shape_size_y_px, 6);
        assert_eq!(StrutModelType::DEFAULT_WIDTH_PX, 8);
        assert_eq!(StrutModelType::DEFAULT_HEIGHT_PX, 12);

        let clamped = StrutModelType::with_resolution("struts:block/segment", "struts:block/cap", 8, 12, 0);
        assert_eq!(clamped.voxel_shape_resolution_px, 1);
        let neg = StrutModelType::with_resolution("struts:block/segment", "struts:block/cap", 8, 12, -5);
        assert_eq!(neg.voxel_shape_resolution_px, 1);
    }

    #[test]
    fn resolve_placement_pos_matches_upstream() {
        let clicked = BlockPos::new(10, 100, 10);
        assert_eq!(resolve_placement_pos(clicked, Direction::East, true, false), Some(clicked));
        assert_eq!(resolve_placement_pos(clicked, Direction::East, false, true), Some(BlockPos::new(11, 100, 10)));
        assert_eq!(resolve_placement_pos(clicked, Direction::Up, false, true), Some(BlockPos::new(10, 101, 10)));
        assert_eq!(resolve_placement_pos(clicked, Direction::East, false, false), None);
    }

    #[test]
    fn perpendicular_unit_matches_upstream_handedness() {
        // Upstream computes (0, 1, 0) x dir; for dir = +X that gives (0, 0, -1).
        let p = perpendicular_unit(Vec3::new(1.0, 0.0, 0.0));
        assert!(approx(p.x, 0.0, 1e-9));
        assert!(approx(p.y, 0.0, 1e-9));
        assert!(approx(p.z, -1.0, 1e-9));

        // Vertical fallback uses (1, 0, 0) x (0, 1, 0) = (0, 0, +1).
        let v = perpendicular_unit(Vec3::new(0.0, 1.0, 0.0));
        assert!(approx(v.x, 0.0, 1e-9));
        assert!(approx(v.y, 0.0, 1e-9));
        assert!(approx(v.z, 1.0, 1e-9));
    }

    #[test]
    fn validate_connection_exact_pythagorean_span_and_negatives() {
        // 18^2 + 24^2 = 324 + 576 = 900 == MAX_SPAN_SQR (exact boundary allowed).
        let a = BlockPos::new(-5, 100, -5);
        let b = BlockPos::new(13, 124, -5);
        assert_eq!(validate_connection(a, Direction::East, b, Direction::West), Ok(()));
        assert!(approx(a.dist(b), 30.0, 1e-9));

        // Parallel segment at exact plane distance returns None for denom <= MIN_LENGTH_SQR.
        let plane = SurfacePlane { point: Vec3::ZERO, normal: Vec3::new(0.0, 1.0, 0.0) };
        assert!(clip_segment_to_plane(
            Vec3::new(0.0, -0.5, 0.0),
            Vec3::new(1.0, -0.5, 0.0),
            plane,
            INTERSECTION_EPSILON,
        ).is_none());
    }
}
