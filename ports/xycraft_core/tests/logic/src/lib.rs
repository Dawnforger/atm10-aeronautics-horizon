#[cfg(test)]
#[allow(dead_code)] // logic-tests compiles rules.rs standalone without lib.rs callers
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn ids_and_canonicalization() {
        assert!(is_valid_id(MOD_ID));
        assert!(is_valid_id(SHARED_NS));
        assert!(is_valid_id(ITEM_ERRORED));
        assert!(is_valid_id(FLUID_ERRORED));
        assert!(is_valid_id(SYSTEM_CLEANUP));
        assert!(is_valid_id(SYSTEM_JANITOR));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("Upper:Case"));
        assert!(!is_valid_id("a:b:c"));
        assert_eq!(canonicalize_id(MOD_ID, "janitor"), "xycraft_core:janitor");
        assert_eq!(
            canonicalize_id(MOD_ID, "custom:stage"),
            "custom:stage"
        );
    }

    #[test]
    fn xycraft_and_notable_colors_exact_argb() {
        assert_eq!(XyCraftColor::Blue.argb(), 0xFF11_64FF);
        assert_eq!(XyCraftColor::Green.argb(), 0xFF00_FF00);
        assert_eq!(XyCraftColor::Red.argb(), 0xFFFF_0000);
        assert_eq!(XyCraftColor::Dark.argb(), 0xFF1E_1E1E);
        assert_eq!(XyCraftColor::Light.argb(), 0xFFFE_FEFE);

        assert_eq!(NotableColor::Creative.argb(), 0xFFFF_8800);
        assert_eq!(NotableColor::Input.argb(), 0xFF88_BBFF);
        assert_eq!(NotableColor::Output.argb(), 0xFFFF_AA22);

        assert_eq!(parse_color("blue"), Some(0xFF11_64FF));
        assert_eq!(parse_color("Creative"), Some(0xFFFF_8800));
        assert_eq!(parse_color("#1164ff"), Some(0xFF11_64FF));
        assert_eq!(parse_color("0x80FF0000"), Some(0x80FF_0000));
        assert_eq!(parse_color("notacolor"), None);

        assert_eq!(format_color(0xFF11_64FF), "#1164FF");
        assert_eq!(format_color(0x8011_64FF), "#801164FF");
        assert_eq!(lerp_color(0xFF00_0000, 0xFFFF_FFFF, 0.0), 0xFF00_0000);
        assert_eq!(lerp_color(0xFF00_0000, 0xFFFF_FFFF, 1.0), 0xFFFF_FFFF);
        assert_eq!(lerp_color(0xFF00_0000, 0xFFFF_FFFF, 2.0), 0xFFFF_FFFF);
        assert_eq!(lerp_color(0xFF00_0000, 0xFFFF_0000, 0.5), 0xFF80_0000);
    }

    #[test]
    fn config_defaults_and_measuring_units() {
        let sc = CoreServerConfig::default();
        assert_eq!(sc.energy_paradigm, EnergyParadigm::Xynergy);
        assert_eq!(EnergyParadigm::parse("neo"), Some(EnergyParadigm::Neo));
        assert_eq!(EnergyParadigm::parse("XYNERGY"), Some(EnergyParadigm::Xynergy));
        assert_eq!(EnergyParadigm::parse("invalid"), None);

        let mut cc = CoreClientConfig::default();
        assert_eq!(cc.actuator_pickup_delay, 2);
        assert!((cc.ui_interpolation_rate - 0.015).abs() < 1e-9);
        assert_eq!(cc.fluid_unit, MeasuringUnit::Buckets);
        assert!(cc.show_reload_message);
        assert!(!cc.show_item_tags);

        cc.set_actuator_pickup_delay(99);
        assert_eq!(cc.actuator_pickup_delay, 5);
        cc.set_ui_interpolation_rate(0.0);
        assert_eq!(cc.ui_interpolation_rate, 0.001);
        cc.set_ui_interpolation_rate(10.0);
        assert_eq!(cc.ui_interpolation_rate, 4.0);
        cc.set_ui_interpolation_rate(f64::NAN);
        assert_eq!(cc.ui_interpolation_rate, 4.0);

        assert_eq!(MeasuringUnit::Buckets.format_amount(1000), "1B");
        assert_eq!(MeasuringUnit::Buckets.format_amount(2500), "2500mB");
        assert_eq!(MeasuringUnit::Liters.format_amount(3000), "3L");
        assert_eq!(MeasuringUnit::Liters.format_amount(250), "250mL");
        assert_eq!(MeasuringUnit::Units.format_amount(1000), "1000");
    }

    #[test]
    fn energy_storage_insert_extract_simulate_transfer() {
        let mut src = EnergyStorage::new(1000, 500, 200, 800);
        assert_eq!(src.energy(), 800);
        assert!((src.fill_ratio() - 0.8).abs() < 1e-5);

        // Simulate insert does not mutate
        assert_eq!(src.insert(1000, TransferAction::Simulate), 200);
        assert_eq!(src.energy(), 800);
        // Execute insert clamps to room (200)
        assert_eq!(src.insert(1000, TransferAction::Execute), 200);
        assert_eq!(src.energy(), 1000);

        // Extract clamped by max_extract (200)
        assert_eq!(src.extract(500, TransferAction::Simulate), 200);
        assert_eq!(src.energy(), 1000);

        let mut dst = EnergyStorage::new(300, 150, 0, 200);
        assert!(dst.allows_insertion());
        assert!(!dst.allows_extraction());
        let moved = src.transfer_to(&mut dst, 500);
        assert_eq!(moved, 100);
        assert_eq!(src.energy(), 900);
        assert_eq!(dst.energy(), 300);

        assert_eq!(src.insert(-5, TransferAction::Execute), 0);
        assert_eq!(src.extract(0, TransferAction::Execute), 0);
    }

    #[test]
    fn player_stages_unlock_lock_all() {
        let mut stages = PlayerStages::new();
        let alice = 1u128;
        let bob = 2u128;
        assert!(stages.register_stage("alpha"));
        assert!(stages.register_stage("xycraft_core:beta"));
        assert!(!stages.register_stage("BAD STAGE"));

        assert!(stages.unlock(alice, "alpha"));
        assert!(!stages.unlock(alice, "alpha")); // already unlocked
        assert!(stages.has_stage(alice, "xycraft_core:alpha"));
        assert!(!stages.has_stage(bob, "alpha"));

        assert_eq!(stages.unlock_all(bob), 2);
        assert_eq!(stages.list(bob), vec!["xycraft_core:alpha", "xycraft_core:beta"]);
        assert!(stages.lock(bob, "alpha"));
        assert_eq!(stages.lock_all(bob), 1);
        assert!(stages.list(bob).is_empty());
    }

    #[test]
    fn system_registry_frequencies_and_block_tick_queue() {
        assert_eq!(format_frequency(20), "1s");
        assert_eq!(format_frequency(5), "5t");
        assert_eq!(format_frequency(40), "40t");
        assert_eq!(parse_frequency("1s"), Some(20));
        assert_eq!(parse_frequency("5t"), Some(5));
        assert_eq!(parse_frequency("12"), Some(12));
        assert_eq!(parse_frequency("0"), None);
        assert_eq!(parse_frequency("0s"), None);

        let mut reg = SystemRegistry::default();
        assert_eq!(reg.ids(), vec![SYSTEM_CLEANUP, SYSTEM_JANITOR]);

        let cleanup = reg.get_mut(SYSTEM_CLEANUP).unwrap();
        assert!(cleanup.queue.add([-1, 64, -1]));
        assert!(cleanup.queue.add([16, 64, 0]));
        assert!(!cleanup.queue.add([-1, 64, -1])); // duplicate
        assert_eq!(cleanup.queue.len(), 2);
        assert_eq!(cleanup.queue.chunk_count(), 2);
        assert!(cleanup.queue.contains([-1, 64, -1]));

        assert!(reg.set_frequency(SYSTEM_CLEANUP, 5).is_some());
        assert!(reg.set_enabled(SYSTEM_JANITOR, false).is_some());
        assert!(reg.tick_due(4).is_empty());
        let ran = reg.tick_due(5);
        assert_eq!(ran.len(), 1);
        assert_eq!(ran[0].0, SYSTEM_CLEANUP);
        assert_eq!(ran[0].1, vec![[-1, 64, -1], [16, 64, 0]]);
        assert!(reg.get(SYSTEM_CLEANUP).unwrap().queue.is_empty());
        assert_eq!(reg.get(SYSTEM_CLEANUP).unwrap().total_ticks, 1);

        // Janitor is disabled, so tick 20 only fires cleanup
        let ran20 = reg.tick_due(20);
        assert_eq!(ran20.len(), 1);
        assert_eq!(ran20[0].0, SYSTEM_CLEANUP);
    }

    #[test]
    fn volume_registry_spans_negative_and_multiple_chunks() {
        let mut vols = VolumeRegistry::new();
        let box1 = VolumeBox::from_radius([0, 64, 0], 4, 2, 4);
        assert_eq!(box1.block_count(), 9 * 5 * 9);
        vols.insert([0, 64, 0], box1);

        assert!(vols.contains_pos([-4, 62, -4]));
        assert!(vols.contains_pos([4, 66, 4]));
        assert!(!vols.contains_pos([5, 64, 0]));
        assert_eq!(vols.find_owners([-1, 64, -1]), vec![[0, 64, 0]]);

        assert!(vols.remove([0, 64, 0]).is_some());
        assert!(!vols.contains_pos([0, 64, 0]));
        assert!(vols.is_empty());
    }

    #[test]
    fn ctm_adjacency_matches_upstream_uv_windows() {
        assert_eq!(Adjacency::classify(false, false, false), Adjacency::None);
        assert_eq!(Adjacency::classify(true, false, true), Adjacency::Horizontal);
        assert_eq!(Adjacency::classify(false, true, true), Adjacency::Vertical);
        assert_eq!(Adjacency::classify(true, true, true), Adjacency::BothWithCorner);
        assert_eq!(Adjacency::classify(true, true, false), Adjacency::BothNoCorner);

        assert_eq!(Adjacency::None.texture_index(), 0);
        assert_eq!(Adjacency::None.uv_window(), [0, 0, 16, 16]);
        assert_eq!(Adjacency::Horizontal.uv_window(), [8, 0, 16, 8]);
        assert_eq!(Adjacency::Vertical.uv_window(), [0, 8, 8, 16]);
        assert_eq!(Adjacency::BothWithCorner.uv_window(), [0, 0, 8, 8]);
        assert_eq!(Adjacency::BothNoCorner.uv_window(), [8, 8, 16, 16]);

        assert_eq!(Adjacency::BothNoCorner.remap([0.0, 0.0, 16.0, 16.0]), [8.0, 8.0, 16.0, 16.0]);
        assert_eq!(Adjacency::BothWithCorner.remap([0.0, 0.0, 16.0, 16.0]), [0.0, 0.0, 8.0, 8.0]);
    }

    #[test]
    fn cuboid_multiblock_usage_classification() {
        let cuboid = CuboidDescriptor::new([0, 0, 0], [2, 2, 2]);
        assert_eq!(cuboid.dimensions(), [3, 3, 3]);
        assert!(cuboid.is_valid_size(3, 12));
        assert!(!cuboid.is_valid_size(4, 12));
        assert_eq!(cuboid.usage_at([0, 0, 0]), Some(BlockUsage::Corner));
        assert_eq!(cuboid.usage_at([1, 0, 0]), Some(BlockUsage::Edge));
        assert_eq!(cuboid.usage_at([1, 1, 0]), Some(BlockUsage::Wall));
        assert_eq!(cuboid.usage_at([1, 1, 1]), Some(BlockUsage::Inner));
        assert_eq!(cuboid.usage_at([3, 1, 1]), None);
    }

    #[test]
    fn pipe_network_merges_and_splits_on_removal() {
        let mut net = PipeNetwork::new();
        net.add_and_link_orthogonal([0, 0, 0]);
        net.add_and_link_orthogonal([1, 0, 0]);
        net.add_and_link_orthogonal([2, 0, 0]);
        net.add_and_link_orthogonal([10, 0, 0]);

        assert_eq!(net.node_count(), 4);
        assert_eq!(net.edge_count(), 2);
        assert!(net.are_connected([0, 0, 0], [2, 0, 0]));
        assert!(!net.are_connected([0, 0, 0], [10, 0, 0]));
        assert_eq!(net.components().len(), 2);

        // Removing the bridge node splits the line into two isolated components
        assert!(net.remove_node([1, 0, 0]));
        assert!(!net.are_connected([0, 0, 0], [2, 0, 0]));
        assert_eq!(net.components().len(), 3);
    }

    #[test]
    fn parse_bool_variants() {
        assert_eq!(parse_bool("true"), Some(true));
        assert_eq!(parse_bool("ENABLED"), Some(true));
        assert_eq!(parse_bool("false"), Some(false));
        assert_eq!(parse_bool("off"), Some(false));
        assert_eq!(parse_bool("maybe"), None);
    }
}
