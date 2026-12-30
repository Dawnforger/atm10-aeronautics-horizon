#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn ids_and_constants_match_upstream() {
        assert!(is_valid_id(MOD_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("Bad/ID"));
        for id in [
            BLOCK_ANCHORPOINT,
            BLOCK_CART,
            BLOCK_TRACK_MATERIAL,
            BLOCK_RED_BALLOON,
            BLOCK_RIVET,
            ITEM_ANCHORPOINT,
            ITEM_CART,
            ITEM_TRACK,
            ITEM_INCOMPLETE_TRACK,
            ITEM_RED_BALLOON,
            ITEM_RIVET,
            SOUND_RIVET_ROTATE,
            SOUND_RIVET_PLACE,
            SOUND_BALLOON_POP,
        ] {
            assert!(is_valid_id(id), "invalid id: {id}");
        }
        assert_eq!(DEFAULT_MAX_TRACK_CONNECTION_SPAN_BLOCKS, 45);
        assert_eq!(DEFAULT_MAX_CHAIN_LIFT_SPAN_BLOCKS, 64.0);
        assert_eq!(DEFAULT_MAX_BALLOON_PAYLOAD_MASS, 48.0);
        assert_eq!(ANCHOR_MAX_CONNECTIONS, 2);
        assert_eq!(TRAIN_LINK_MAX_LINKS, 2);
        assert_eq!(BALLOON_CASCADE_DELAY_TICKS, 3);
        assert_eq!(TETHER_RADIUS_BLOCKS, 4.0);
        assert_eq!(RIVET_Y_ROTATION_DEGREES, [0, 15, 30, 45, 60, 75]);
    }

    #[test]
    fn bezier_eval_tangent_arc_length_and_frame() {
        let a = [0, 64, 0];
        let b = [20, 64, 0];
        let curve = CubicBezier::between_anchors(a, b);
        assert!((curve.eval(0.0).distance(Vec3::from_block_center(a))) < 1e-9);
        assert!((curve.eval(1.0).distance(Vec3::from_block_center(b))) < 1e-9);
        let len = curve.arc_length(64);
        assert!((len - 20.0).abs() < 1e-3, "straight span len={len}");
        let mid_t = curve.nearest_t(Vec3::new(10.5, 64.5, 0.5), 40);
        assert!((mid_t - 0.5).abs() < 0.05);

        let frame = curve.track_frame(0.5, Vec3::UP, 0.0);
        assert!((frame.forward.length() - 1.0).abs() < 1e-9);
        assert!((frame.right.length() - 1.0).abs() < 1e-9);
        assert!((frame.up.length() - 1.0).abs() < 1e-9);
        assert!(frame.forward.dot(frame.right).abs() < 1e-9);
        assert!(frame.forward.dot(frame.up).abs() < 1e-9);
        assert!(frame.right.dot(frame.up).abs() < 1e-9);

        let banked = curve.track_frame(0.5, Vec3::UP, std::f64::consts::FRAC_PI_4);
        assert!((banked.up.dot(Vec3::UP) - std::f64::consts::FRAC_PI_4.cos()).abs() < 1e-6);
    }

    #[test]
    fn anchor_span_and_circular_loop_validation() {
        assert!(can_connect_anchors([0, 0, 0], [45, 0, 0], 45));
        assert!(!can_connect_anchors([0, 0, 0], [46, 0, 0], 45));
        assert!(!can_connect_anchors([1, 2, 3], [1, 2, 3], 45));
        assert!(!can_connect_anchors([0, 0, 0], [5, 0, 0], 0));

        // Quarter-circle handle factor: 4/3 * tan(pi/8) ~= 0.55228475
        let h = circular_arc_handle_length(10.0, std::f64::consts::FRAC_PI_2);
        assert!((h - 5.5228475).abs() < 1e-5);

        assert!(is_valid_circle_fit(&[5.0, 5.1, 4.9, 5.05]));
        assert!(!is_valid_circle_fit(&[5.0, 5.0])); // too few
        assert!(!is_valid_circle_fit(&[1.0, 1.0, 1.0])); // below min radius 1.25
        assert!(!is_valid_circle_fit(&[5.0, 5.0, 6.0])); // outside 6% tolerance
    }

    #[test]
    fn chain_lift_speed_and_accel_rules() {
        assert!((chain_speed_bps(0.0) - 0.0).abs() < 1e-9);
        assert!((chain_speed_bps(256.0) - 16.0).abs() < 1e-9);
        assert!((chain_speed_bps(-256.0) + 16.0).abs() < 1e-9);
        assert!((chain_speed_bps(999.0) - 16.0).abs() < 1e-9);
        assert!((chain_speed_bps(128.0) - 8.0).abs() < 1e-9);

        assert_eq!(chain_drive_accel(0.0, 10.0), 32.0);
        assert_eq!(chain_drive_accel(5.0, 10.0), 32.0);
        assert_eq!(chain_drive_accel(-5.0, 10.0), 64.0);
        assert_eq!(chain_drive_accel(5.0, 0.0), 0.0);

        // 0.0 -> target 16.0 over 0.25s at 32 bps^2 = 8.0
        assert!((step_chain_lift_speed(0.0, 256.0, 0.25) - 8.0).abs() < 1e-9);
        // Opposing -4.0 -> target 16.0 over 0.1s at 64 bps^2 = +2.4
        assert!((step_chain_lift_speed(-4.0, 256.0, 0.1) - 2.4).abs() < 1e-9);
        // Clamps to target
        assert!((step_chain_lift_speed(15.0, 256.0, 1.0) - 16.0).abs() < 1e-9);
        // Zero dt leaves speed unchanged
        assert!((step_chain_lift_speed(7.5, 256.0, 0.0) - 7.5).abs() < 1e-9);

        assert!(is_valid_chain_lift_span(64.0, 64.0));
        assert!(!is_valid_chain_lift_span(65.0, 64.0));
        assert!(!is_valid_chain_lift_span(0.0, 64.0));
        assert!(is_valid_chain_lift_span(128.0, 999.0));
    }

    #[test]
    fn cart_link_snap_grid_and_tension_break() {
        assert!(is_on_link_snap_grid(2.0));
        assert!(is_on_link_snap_grid(2.5));
        assert!(!is_on_link_snap_grid(2.25));

        assert_eq!(snap_link_distance_to_grid(2.25, false), 2.5);
        assert_eq!(snap_link_distance_to_grid(2.25, true), 2.0);
        assert_eq!(snap_link_distance_to_grid(0.5, true), 1.5);
        assert_eq!(snap_link_distance_to_grid(9.0, false), 6.0);

        assert_eq!(stepped_link_distance(2.0, false), 2.5);
        assert_eq!(stepped_link_distance(2.0, true), 1.5);
        assert_eq!(stepped_link_distance(1.5, true), 1.5);
        assert_eq!(stepped_link_distance(6.0, false), 6.0);

        assert!(!should_break_train_link(0.05, 5000.0));
        assert!(!should_break_train_link(0.10, 1799.0));
        assert!(should_break_train_link(0.07, 1800.0));
        assert!(should_break_train_link(0.5, 0.0));
    }

    #[test]
    fn train_link_graph_enforces_degree_two_and_no_loops() {
        let mut g = TrainLinkGraph::default();
        let (a, b, c, d) = ([0, 0, 0], [2, 0, 0], [4, 0, 0], [6, 0, 0]);
        assert_eq!(g.link(a, a), Err(LinkError::SameCart));
        assert!(g.link(a, b).is_ok());
        assert_eq!(g.link(a, b), Err(LinkError::AlreadyLinked));
        assert!(g.link(b, c).is_ok());
        assert_eq!(g.link(b, d), Err(LinkError::ExceedsMaxLinks));
        assert!(g.would_form_loop(a, c));
        assert_eq!(g.link(a, c), Err(LinkError::WouldFormLoop));
        assert!(g.link(c, d).is_ok());
        assert_eq!(g.total_edges(), 3);
        assert_eq!(g.unlink_all(b), 2);
        assert_eq!(g.total_edges(), 1);
        assert!(!g.are_linked(a, b));
        assert!(g.are_linked(c, d));
    }

    #[test]
    fn rivet_rotation_cycles_and_wraps() {
        assert_eq!(cycle_rivet_y_rotation(0), 15);
        assert_eq!(cycle_rivet_y_rotation(15), 30);
        assert_eq!(cycle_rivet_y_rotation(30), 45);
        assert_eq!(cycle_rivet_y_rotation(45), 60);
        assert_eq!(cycle_rivet_y_rotation(60), 75);
        assert_eq!(cycle_rivet_y_rotation(75), 0);
        assert_eq!(cycle_rivet_y_rotation(999), 0);
        assert_eq!(wrap_y_rotation_degrees(-15), 345);
        assert_eq!(wrap_y_rotation_degrees(375), 15);
    }

    #[test]
    fn balloon_hover_spring_payload_and_cascade() {
        assert_eq!(balloon_ground_hover_factor(0.0), 1.0);
        assert_eq!(balloon_ground_hover_factor(3.0), 1.0);
        assert!((balloon_ground_hover_factor(3.75) - 0.5).abs() < 1e-9);
        assert_eq!(balloon_ground_hover_factor(4.5), 0.0);
        assert_eq!(balloon_ground_hover_factor(10.0), 0.0);

        assert_eq!(balloon_tether_spring_force(0.0, 5.0), 0.0);
        assert_eq!(balloon_tether_spring_force(-1.0, 5.0), 0.0);
        assert!((balloon_tether_spring_force(0.5, 1.0) - 94.0).abs() < 1e-9);
        assert_eq!(balloon_tether_spring_force(0.1, -10.0), 0.0);

        assert_eq!(balloon_supported_mass(100.0, 48.0), 48.0);
        assert_eq!(balloon_supported_mass(-5.0, 48.0), 0.0);

        let mut net = CoasterNetwork::default();
        net.track_balloon([0, 64, 0]);
        net.track_balloon([4, 64, 0]); // exactly on 4.0 radius
        net.track_balloon([5, 64, 0]); // outside 4.0 radius
        assert_eq!(net.pop_balloon([0, 64, 0]), 1);
        assert_eq!(net.balloon_cascade.pending_count(), 1);
        assert!(net.balloon_cascade.tick().is_empty());
        assert!(net.balloon_cascade.tick().is_empty());
        assert_eq!(net.balloon_cascade.tick(), vec![[4, 64, 0]]);
    }

    #[test]
    fn anchor_network_degree_dye_and_disconnect() {
        let mut net = CoasterNetwork::default();
        let (a, b, c, d) = ([0, 64, 0], [10, 64, 0], [20, 64, 0], [30, 64, 0]);
        assert_eq!(net.connect_anchors(a, a), Err(AnchorLinkError::SameAnchor));
        assert_eq!(
            net.connect_anchors(a, [50, 64, 0]),
            Err(AnchorLinkError::OutOfRange)
        );
        assert!(net.connect_anchors(a, b).is_ok());
        assert_eq!(
            net.connect_anchors(b, a),
            Err(AnchorLinkError::AlreadyConnected)
        );
        assert!(net.connect_anchors(a, c).is_ok());
        assert_eq!(
            net.connect_anchors(a, d),
            Err(AnchorLinkError::ExceedsMaxConnections)
        );

        let red = dye_rgb_for_item("minecraft:red_dye").unwrap();
        assert_eq!(red, 0xB02E26);
        assert!(dye_rgb_for_item("minecraft:stick").is_none());
        assert!(is_axe_item("minecraft:iron_axe"));
        assert!(!is_axe_item("minecraft:shears"));
        let muted = mute_curve_diffuse_rgb(red);
        assert_ne!(muted, red);
        assert_eq!(net.dye_anchor_edges(a, red), 2);
        assert_eq!(net.anchor_edge_dyes.len(), 2);
        assert_eq!(net.undye_anchor_edges(a), 2);
        assert!(net.anchor_edge_dyes.is_empty());

        // Re-dye and ensure disconnect clears dye entry
        assert_eq!(net.dye_anchor_edges(b, red), 1);
        assert_eq!(net.edge_dye(b, a), Some(muted));
        assert_eq!(net.edge_dye(a, b), Some(muted));
        assert_eq!(net.disconnect_anchor(b), vec![a]);
        assert!(net.anchor_edge_dyes.is_empty());
        assert_eq!(net.anchor_degree(a), 1);
    }

    #[test]
    fn dimension_cascade_and_network_cleanup() {
        let mut q = DimensionCascadeQueue::default();
        assert!(q.schedule("minecraft:overworld", [0, 100, 0]));
        assert!(!q.schedule("minecraft:overworld", [0, 100, 0])); // duplicate ignored
        assert!(q.schedule("minecraft:the_nether", [0, 100, 0])); // separate dim allowed
        assert_eq!(q.pending_count(), 2);
        q.clear_dimension("minecraft:the_nether");
        assert_eq!(q.pending_count(), 1);
        assert!(q.tick().is_empty());
        assert!(q.tick().is_empty());
        assert_eq!(
            q.tick(),
            vec![("minecraft:overworld".to_string(), [0, 100, 0])]
        );

        let mut net = CoasterNetwork::default();
        assert!(net.connect_anchors([0, 100, 0], [5, 100, 0]).is_ok());
        assert_eq!(net.cycle_rivet([1, 100, 1]), 15);
        assert_eq!(net.rivet_angle([1, 100, 1]), 15);
        assert!(net.remove_rivet([1, 100, 1]));
        assert_eq!(net.rivet_angle([1, 100, 1]), 0);
        net.selected_anchor.insert(7, [0, 100, 0]);
        net.selected_cart.insert(7, [2, 100, 0]);
        net.dim_balloon_cascade.schedule("minecraft:overworld", [3, 100, 3]);
        net.clear_all();
        assert!(net.anchor_edges.is_empty());
        assert!(net.selected_anchor.is_empty());
        assert!(net.selected_cart.is_empty());
        assert_eq!(net.dim_balloon_cascade.pending_count(), 0);
    }
}
