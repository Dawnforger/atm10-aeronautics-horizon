#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;
    use std::collections::HashMap;

    #[test]
    fn mod_and_item_ids_valid() {
        assert!(is_valid_id(MOD_ID));
        assert!(is_valid_id(ITEM_NETWORK_ANALYSER));
        assert!(is_valid_id(ITEM_TICK_ANALYSER));
        assert!(is_valid_id(COMP_ANALYZER_CONFIG));
        assert!(is_valid_id(COMP_TICK_CONFIG));
        assert!(is_valid_id(COMP_GLOBAL_POS));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("Invalid ID"));
    }

    #[test]
    fn analyser_mode_cycle_and_visibility() {
        let mut mode = AnalyserMode::Full;
        assert!(mode.show_nodes() && mode.show_links() && mode.show_channel_numbers() && !mode.only_p2p());
        mode = mode.next();
        assert_eq!(mode, AnalyserMode::Nodes);
        assert!(mode.show_nodes() && !mode.show_links() && !mode.show_channel_numbers());
        mode = mode.next();
        assert_eq!(mode, AnalyserMode::Channels);
        // Upstream NetworkRender.tick only draws channel numbers in AnalyserMode::Full.
        assert!(!mode.show_nodes() && mode.show_links() && !mode.show_channel_numbers());
        mode = mode.next();
        assert_eq!(mode, AnalyserMode::NoNum);
        assert!(mode.show_nodes() && mode.show_links() && !mode.show_channel_numbers());
        mode = mode.next();
        assert_eq!(mode, AnalyserMode::P2p);
        assert!(!mode.show_nodes() && mode.show_links() && mode.only_p2p());
        assert_eq!(mode.next(), AnalyserMode::Full);

        assert_eq!(AnalyserMode::parse("links"), Some(AnalyserMode::Channels));
        assert_eq!(AnalyserMode::parse("NONUM"), Some(AnalyserMode::NoNum));
        assert_eq!(AnalyserMode::parse("unknown"), None);
    }

    #[test]
    fn channel_modes_match_ae2_limits() {
        assert_eq!(ChannelMode::Infinite.max_normal_channels(), None);
        assert!(!ChannelMode::Infinite.show_numbers());
        assert_eq!(ChannelMode::Default.max_normal_channels(), Some(8));
        assert_eq!(ChannelMode::Default.max_dense_channels(), Some(32));
        assert_eq!(ChannelMode::X2.max_normal_channels(), Some(16));
        assert_eq!(ChannelMode::X2.max_dense_channels(), Some(64));
        assert_eq!(ChannelMode::X3.max_normal_channels(), Some(24));
        assert_eq!(ChannelMode::X3.max_dense_channels(), Some(96));
        assert_eq!(ChannelMode::X4.max_normal_channels(), Some(32));
        assert_eq!(ChannelMode::X4.max_dense_channels(), Some(128));
    }

    #[test]
    fn flag_bit_packing_matches_java_codec() {
        for f in LinkFlag::ALL {
            let enc = NetFlag::Link(f).encode();
            assert_eq!(NetFlag::decode(enc), Some(NetFlag::Link(f)));
        }
        for f in NodeFlag::ALL {
            let enc = NetFlag::Node(f).encode();
            assert_eq!(NetFlag::decode(enc), Some(NetFlag::Node(f)));
        }
        assert_eq!(NetFlag::decode(-1), None);
        assert_eq!(NetFlag::decode(2), None); // invalid flag type
        assert_eq!(NetFlag::decode(99), None); // out-of-range ordinal
    }

    #[test]
    fn default_colors_match_source_jar() {
        assert_eq!(NodeFlag::Normal.default_color(), ColorData::new(0.8, 0.0, 0.0, 1.0));
        assert_eq!(NodeFlag::Dense.default_color(), ColorData::new(0.8, 1.0, 1.0, 0.0));
        assert_eq!(NodeFlag::Missing.default_color(), ColorData::new(0.8, 1.0, 0.0, 0.0));
        assert_eq!(LinkFlag::Normal.default_color(), ColorData::new(0.8, 0.0, 0.0, 1.0));
        assert_eq!(LinkFlag::Dense.default_color(), ColorData::new(0.8, 1.0, 1.0, 0.0));
        assert_eq!(LinkFlag::Compressed.default_color(), ColorData::new(0.8, 1.0, 0.0, 1.0));
        assert_eq!(ColorData::parse_hex("#ff00aa", 0.5).unwrap().to_rgb_hex_string(), "#ff00aa");
        assert!((ColorData::parse_hex("#ff00aa", 0.5).unwrap().a - 0.5).abs() < 1e-6);
        let argb = ColorData::parse_hex("#80ff00aa", 0.8).unwrap();
        assert_eq!(argb.to_rgb_hex_string(), "#ff00aa");
        assert!((argb.a - (128.0 / 255.0)).abs() < 1e-4);
        assert!(ColorData::parse_hex("xyz", 1.0).is_none());
        assert!(ColorData::parse_hex("12345", 1.0).is_none());
        assert!(ColorData::parse_hex("1234567", 1.0).is_none());
    }

    #[test]
    fn node_and_link_classification() {
        assert_eq!(classify_node(false, false), NodeFlag::Missing);
        assert_eq!(classify_node(false, true), NodeFlag::Missing);
        assert_eq!(classify_node(true, false), NodeFlag::Normal);
        assert_eq!(classify_node(true, true), NodeFlag::Dense);

        assert_eq!(classify_link(false, false, false), LinkFlag::Normal);
        assert_eq!(classify_link(true, false, false), LinkFlag::Normal);
        assert_eq!(classify_link(true, true, false), LinkFlag::Dense);
        assert_eq!(classify_link(true, true, true), LinkFlag::Compressed);
    }

    #[test]
    fn analyser_config_size_clamp_and_reset() {
        let mut cfg = AnalyserConfig::default();
        assert!((cfg.node_size - 0.4).abs() < 1e-6);
        // Upstream GuiAnalyser.changeSize clamps nodeSize to [0.1, 0.9].
        assert!((MAX_NODE_SIZE - 0.9).abs() < 1e-6);
        assert!((cfg.set_node_size(5.0) - MAX_NODE_SIZE).abs() < 1e-6);
        assert!((cfg.set_node_size(1.0) - 0.9).abs() < 1e-6);
        assert!((cfg.set_node_size(-1.0) - MIN_NODE_SIZE).abs() < 1e-6);
        assert!((cfg.set_node_size(f32::NAN) - DEFAULT_NODE_SIZE).abs() < 1e-6);

        cfg.set_node_color(NodeFlag::Normal, ColorData::from_rgb_hex(0x123456, 1.0));
        assert_eq!(cfg.color_for_node(NodeFlag::Normal).to_rgb_hex_string(), "#123456");
        cfg.reset_colors();
        assert_eq!(cfg.color_for_node(NodeFlag::Normal), NodeFlag::Normal.default_color());
    }

    #[test]
    fn tick_config_filter_boundaries() {
        let mut cfg = TickConfig::default();
        assert_eq!(cfg.duration_secs, 60);
        assert!(cfg.matches_rate(0.0));
        assert!(cfg.matches_rate(4.99));
        assert!(cfg.matches_rate(5.0));
        assert!(cfg.matches_rate(99.9));
        assert!(cfg.matches_rate(100.0));
        assert!(cfg.matches_rate(499.9));
        assert!(cfg.matches_rate(500.0));
        assert!(cfg.matches_rate(10_000.0));
        assert!(!cfg.matches_rate(f64::NAN));

        assert!(cfg.set_range(1, false));
        assert!(!cfg.matches_rate(4.99));
        assert!(cfg.matches_rate(5.0));
        assert!(cfg.set_range(2, false));
        assert!(!cfg.matches_rate(99.9));
        assert!(cfg.matches_rate(100.0));
        assert!(cfg.set_range(3, false));
        assert!(!cfg.matches_rate(499.9));
        assert!(cfg.matches_rate(500.0));
        assert!(cfg.set_range(4, false));
        assert!(!cfg.matches_rate(500.0));
        assert!(!cfg.set_range(5, true));
    }

    #[test]
    fn profile_color_curve_matches_java() {
        let low = ProfileData::get_color(0.0);
        assert!((low.a - 0.07).abs() < 1e-6);
        assert!((low.r - 0.0).abs() < 1e-6);
        assert!((low.g - 1.0).abs() < 1e-6);
        assert!((low.b - 0.0).abs() < 1e-6);

        let mid = ProfileData::get_color(50.0);
        assert!((mid.a - 0.5).abs() < 1e-6);
        assert!((mid.r - 0.5).abs() < 1e-6);
        assert!((mid.g - 0.5).abs() < 1e-6);

        let high = ProfileData::get_color(500.0);
        assert!((high.a - 0.7).abs() < 1e-6);
        assert!((high.r - 1.0).abs() < 1e-6);
        assert!((high.g - 0.0).abs() < 1e-6);
    }

    #[test]
    fn profiler_job_and_request_box_lifecycle() {
        let mut rb = RequestBox::default();
        assert!(!rb.has_job());

        // Deny non-op
        assert_eq!(rb.request_profile(1, 2, false, 0), RespondCode::Deny);
        assert!(!rb.has_job());

        // Accept op
        assert_eq!(rb.request_profile(1, 2, true, 10), RespondCode::Ok);
        assert!(rb.has_job());
        // Duplicate while running -> WAIT
        assert_eq!(rb.request_profile(1, 2, true, 15), RespondCode::Wait);

        let p_hot = GlobalPos::new("minecraft:overworld", [1, 64, 1]);
        let p_cool = GlobalPos::new("minecraft:overworld", [2, 64, 2]);
        rb.accept_tick(p_hot.clone(), 2, 400_000); // 200_000 ns/tick = 200 us/tick
        rb.accept_tick(p_cool.clone(), 4, 8_000); // 2_000 ns/tick = 2 us/tick

        // Not finished at tick 49 (started at 10, waiting 40 ticks)
        assert!(rb.poll_finished(49).is_empty());
        // Finished at tick 50
        let done = rb.poll_finished(50);
        assert_eq!(done.len(), 1);
        assert_eq!(done[0].0, 1);
        let hottest = done[0].1.sorted_hottest();
        assert_eq!(hottest.len(), 2);
        assert_eq!(hottest[0].pos, p_hot);
        assert!((hottest[0].us_per_tick - 200.0).abs() < 1e-6);
        assert!((hottest[1].us_per_tick - 2.0).abs() < 1e-6);
        assert!(!rb.has_job());

        // Cancel lifecycle
        assert!(!rb.cancel_profile(1));
        assert_eq!(rb.request_profile(1, 5, true, 100), RespondCode::Ok);
        assert!(rb.cancel_profile(1));
        assert!(!rb.has_job());
    }

    #[test]
    fn player_tracker_throttles_same_pos_for_100_ticks() {
        let mut tracker = PlayerTracker::default();
        let a = GlobalPos::new("minecraft:overworld", [0, 64, 0]);
        let b = GlobalPos::new("minecraft:overworld", [1, 64, 0]);
        assert!(tracker.need_update(1, a.clone(), 0));
        assert!(!tracker.need_update(1, a.clone(), 50));
        assert!(!tracker.need_update(1, a.clone(), 100));
        assert!(tracker.need_update(1, a.clone(), 101));
        // Changing position bypasses throttle immediately
        assert!(tracker.need_update(1, b, 105));
        tracker.remove(1);
        assert!(tracker.need_update(1, a, 106));
    }

    #[test]
    fn fallback_bfs_scans_adjacent_ae2_blocks() {
        let mut world = HashMap::new();
        world.insert([0, 64, 0], "ae2:controller".to_owned());
        world.insert([1, 64, 0], "ae2:dense_smart_cable".to_owned());
        world.insert([2, 64, 0], "ae2:fluix_glass_cable".to_owned());
        world.insert([3, 64, 0], "minecraft:stone".to_owned()); // ignored
        world.insert([2, 64, 1], "ae2:me_p2p_tunnel".to_owned());
        world.insert([2, 64, 2], "ae2:me_p2p_tunnel".to_owned());

        let data = build_network_data_from_scan([0, 64, 0], 64, |pos| world.get(&pos).cloned());
        assert_eq!(data.nodes.len(), 5);
        assert_eq!(data.count_node(NodeFlag::Dense), 2);
        assert_eq!(data.count_node(NodeFlag::Normal), 3);
        assert_eq!(data.count_node(NodeFlag::Missing), 0);
        assert_eq!(data.links.len(), 4);
        assert!(data.links.iter().any(|l| l.flag == LinkFlag::Dense));
        assert!(data.links.iter().any(|l| l.flag == LinkFlag::Compressed));
        assert!(data.links.iter().any(|l| l.flag == LinkFlag::Normal));
    }

    #[test]
    fn overlay_plans_respect_mode_channel_mode_and_filters() {
        let net = NetworkData::new(
            vec![
                ANode { pos: [0, 64, 0], flag: NodeFlag::Normal },
                ANode { pos: [1, 64, 0], flag: NodeFlag::Dense },
            ],
            vec![
                ALink { a: [0, 64, 0], b: [1, 64, 0], channels: 4, flag: LinkFlag::Normal },
                ALink { a: [1, 64, 0], b: [2, 64, 0], channels: 2, flag: LinkFlag::Compressed },
            ],
        );
        let mut cfg = AnalyserConfig::default();
        let full = build_network_overlay(&net, &cfg, ChannelMode::Default);
        assert_eq!(full.boxes.len(), 2);
        assert_eq!(full.lines.len(), 2);
        assert_eq!(full.labels.len(), 2);

        let inf = build_network_overlay(&net, &cfg, ChannelMode::Infinite);
        assert!(inf.labels.is_empty());

        cfg.mode = AnalyserMode::P2p;
        let p2p = build_network_overlay(&net, &cfg, ChannelMode::Default);
        assert!(p2p.boxes.is_empty());
        assert_eq!(p2p.lines.len(), 1);
        assert!(p2p.labels.is_empty());

        cfg.mode = AnalyserMode::NoNum;
        let nonum = build_network_overlay(&net, &cfg, ChannelMode::Default);
        assert_eq!(nonum.boxes.len(), 2);
        assert_eq!(nonum.lines.len(), 2);
        assert!(nonum.labels.is_empty());

        let prof = ProfileData::new(vec![
            ATick { pos: GlobalPos::new("minecraft:overworld", [0, 64, 0]), us_per_tick: 2.0 },
            ATick { pos: GlobalPos::new("minecraft:overworld", [1, 64, 0]), us_per_tick: 250.0 },
            ATick { pos: GlobalPos::new("minecraft:the_nether", [2, 64, 0]), us_per_tick: 250.0 },
        ]);
        let mut tcfg = TickConfig::default();
        tcfg.set_range(1, false);
        let pplan = build_profile_overlay(&prof, tcfg, "minecraft:overworld");
        assert_eq!(pplan.boxes.len(), 1);
        assert!((pplan.boxes[0].half_extent - PROFILE_BOX_HALF_EXTENT).abs() < 1e-6);
        assert_eq!(pplan.labels.len(), 1);
        assert_eq!(pplan.labels[0].text, "250μs/t");

        // Corrupt snapshots produce empty overlays.
        assert!(build_network_overlay(&NetworkData::corrupt(), &AnalyserConfig::default(), ChannelMode::Default).boxes.is_empty());
        assert!(build_profile_overlay(&ProfileData::corrupt(), tcfg, "minecraft:overworld").boxes.is_empty());
    }

    #[test]
    fn dense_link_width_ratio_and_channels_mode_hides_numbers() {
        let net = NetworkData::new(
            vec![
                ANode { pos: [0, 64, 0], flag: NodeFlag::Dense },
                ANode { pos: [1, 64, 0], flag: NodeFlag::Dense },
                ANode { pos: [2, 64, 0], flag: NodeFlag::Normal },
            ],
            vec![
                ALink { a: [0, 64, 0], b: [1, 64, 0], channels: 18, flag: LinkFlag::Dense },
                ALink { a: [1, 64, 0], b: [2, 64, 0], channels: 3, flag: LinkFlag::Normal },
            ],
        );
        let mut cfg = AnalyserConfig::default();
        let full = build_network_overlay(&net, &cfg, ChannelMode::Default);
        assert_eq!(full.lines.len(), 2);
        assert!((full.lines[0].width / full.lines[1].width - 4.0).abs() < 1e-5);
        assert_eq!(full.labels.len(), 2);

        cfg.mode = AnalyserMode::Channels;
        let links_only = build_network_overlay(&net, &cfg, ChannelMode::Default);
        assert!(links_only.boxes.is_empty());
        assert_eq!(links_only.lines.len(), 2);
        assert!(links_only.labels.is_empty());
    }

    #[test]
    fn bfs_respects_max_nodes_and_classify_filters_deco() {
        assert!(classify_block_id("ae2:fluix_block").is_none());
        assert!(classify_block_id("ae2:quartz_block").is_none());
        assert!(classify_block_id("ae2:deepslate_quartz_ore").is_none());
        assert!(classify_block_id("minecraft:iron_block").is_none());
        assert_eq!(classify_block_id("ae2:controller"), Some((NodeFlag::Dense, true)));
        assert_eq!(classify_block_id("ae2:drive"), Some((NodeFlag::Normal, false)));

        let mut world = HashMap::new();
        for x in 0..10 {
            world.insert([x, 64, 0], "ae2:fluix_glass_cable".to_owned());
        }
        let capped = build_network_data_from_scan([0, 64, 0], 4, |p| world.get(&p).cloned());
        assert_eq!(capped.nodes.len(), 4);
        assert_eq!(capped.links.len(), 3);

        let empty = build_network_data_from_scan([0, 64, 0], 4, |_| Some("minecraft:stone".to_owned()));
        assert!(empty.nodes.is_empty());
        assert!(empty.links.is_empty());
    }

    #[test]
    fn profile_rate_formatting() {
        assert_eq!(ProfileData::format_rate(0.25), "0.25μs/t");
        assert_eq!(ProfileData::format_rate(12.34), "12.3μs/t");
        assert_eq!(ProfileData::format_rate(250.7), "251μs/t");
    }
}
