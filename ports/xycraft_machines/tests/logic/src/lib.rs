//! Standalone unit tests for XyCraft Machines pure-Rust domain rules.

#[path = "../../../mod/src/rules.rs"]
pub mod rules;

#[cfg(test)]
mod tests {
    use super::rules::{self, BlockUsage, CellState, ExtractorState, GauntletTier, IoMode, ModuleKind, NodeRole, TankBounds, TankState, VoidStats, XynergyNetwork, XynergyNode, config};
    use std::collections::BTreeSet;

    #[test]
    fn valid_ids_and_mod_prefix() {
        assert!(rules::is_valid_id(rules::MOD_ID));
        assert!(rules::is_valid_id("xycraft_machines:hydro_pump"));
        assert!(!rules::is_valid_id(""));
        assert!(!rules::is_valid_id("Invalid:ID"));
        assert!(rules::is_xycraft_machine_id("xycraft_machines:valve"));
        assert!(!rules::is_xycraft_machine_id("minecraft:iron_block"));
    }

    #[test]
    fn exact_server_config_defaults() {
        assert_eq!(config::PLANTER_LIMIT, 16);
        assert_eq!(config::LIGHT_FIELD_RANGE, 24);
        assert_eq!(config::BALLOON_STAKE_RANGE, 9);
        assert_eq!(config::HOVER_PYLON_RANGE, 16);
        assert_eq!(config::COLLECTOR_RANGE, 3);
        assert_eq!(config::HYDRO_PUMP_FLUID_AMOUNT, 100);
        assert_eq!(config::HYDRO_PUMP_FLUID_AMOUNT_WATERLOGGED, 1000);
        assert_eq!(config::TANK_SIZE_LIMIT, 13);
        assert_eq!(config::TANK_STORAGE_PER_BLOCK, 8000);
        assert_eq!(config::EXTRACTOR_BUFFER_SIZE, 1000);
        assert_eq!(config::DURABLE_CELL_CAPACITY, 500);
        assert_eq!(config::FLARE_ROD_ENERGY_COST, 5);
        assert_eq!(config::GAUNTLET_ENERGY_COST, 5);
        assert_eq!(config::MAX_CONDENSER_RATE, 250);
        assert_eq!(config::MAX_EVAPORATOR_RATE, 250);
    }

    #[test]
    fn light_field_blocks_hostiles_inside_cube() {
        let center = [0, 64, 0];
        assert!(rules::light_field_covers(center, [24.0, 88.0, -23.0], config::LIGHT_FIELD_RANGE));
        assert!(!rules::light_field_covers(center, [25.5, 64.0, 0.0], config::LIGHT_FIELD_RANGE));
        assert!(rules::is_blocked_by_light_field("minecraft:zombie"));
        assert!(rules::is_blocked_by_light_field("minecraft:enderman"));
        assert!(rules::is_blocked_by_light_field("minecraft:phantom"));
        assert!(!rules::is_blocked_by_light_field("minecraft:cow"));
        assert!(!rules::is_blocked_by_light_field("minecraft:villager"));
    }

    #[test]
    fn balloon_stake_is_cube_not_sphere() {
        let stake = [0, 64, 0];
        // Corner at (9, 9, 9) has Euclidean distance ~15.6 (> 9), but Chebyshev distance = 9.
        assert!(rules::balloon_stake_covers(stake, [9.5, 73.5, 9.5], config::BALLOON_STAKE_RANGE));
        assert!(!rules::balloon_stake_covers(stake, [10.6, 64.5, 0.5], config::BALLOON_STAKE_RANGE));
    }

    #[test]
    fn hover_pylon_is_spherical() {
        let pylon = [0, 64, 0];
        assert!(rules::hover_pylon_covers(pylon, [16.5, 64.5, 0.5], config::HOVER_PYLON_RANGE));
        // Corner (12, 12, 0) has dist ~16.97 > 16.
        assert!(!rules::hover_pylon_covers(pylon, [12.5, 76.5, 0.5], config::HOVER_PYLON_RANGE));
    }

    #[test]
    fn collector_volume_and_planter_boost() {
        assert!(rules::collector_covers([0, 64, 0], [3.4, 64.5, -2.4], config::COLLECTOR_RANGE));
        assert!(!rules::collector_covers([0, 64, 0], [4.0, 64.5, 0.5], config::COLLECTOR_RANGE));
        assert_eq!(rules::effective_planter_boost(0, config::PLANTER_LIMIT), 0);
        assert_eq!(rules::effective_planter_boost(5, config::PLANTER_LIMIT), 5);
        assert_eq!(rules::effective_planter_boost(99, config::PLANTER_LIMIT), 16);
    }

    #[test]
    fn light_emission_values() {
        assert_eq!(rules::block_light_emission("xycraft_machines:flare", true), Some(15));
        assert_eq!(rules::block_light_emission("xycraft_machines:illumination_field", true), Some(15));
        assert_eq!(rules::block_light_emission("xycraft_machines:light_field", true), Some(7));
        assert_eq!(rules::block_light_emission("xycraft_machines:power_core", true), Some(11));
        assert_eq!(rules::block_light_emission("xycraft_machines:ignition_plate", true), Some(12));
        assert_eq!(rules::block_light_emission("xycraft_machines:ignition_plate", false), Some(0));
        assert_eq!(rules::block_light_emission("xycraft_machines:machine_base", true), None);
    }

    #[test]
    fn io_mode_toggles() {
        let m = IoMode::default();
        assert_eq!(m, IoMode::Fill);
        assert_eq!(m.toggle(), IoMode::Drain);
        assert_eq!(m.toggle().toggle(), IoMode::Fill);
        assert_eq!(IoMode::Drain.as_str(), "drain");
    }

    #[test]
    fn tank_formation_classification_and_capacity() {
        let bounds = TankBounds::from_origin_size([0, 64, 0], [5, 5, 5]);
        assert!(bounds.validate(config::TANK_SIZE_LIMIT).is_ok());
        assert_eq!(bounds.outer_volume(), 125);
        assert_eq!(bounds.interior_blocks(), 27);
        assert_eq!(bounds.capacity_mb(config::TANK_STORAGE_PER_BLOCK), 216_000);
        assert_eq!(bounds.classify([0, 64, 0]), Some(BlockUsage::Edge));
        assert_eq!(bounds.classify([2, 64, 2]), Some(BlockUsage::Wall));
        assert_eq!(bounds.classify([2, 66, 2]), Some(BlockUsage::Inner));
        assert_eq!(bounds.classify([5, 64, 0]), None);
        assert!(bounds.is_shell([0, 66, 2]));
        assert!(!bounds.is_shell([2, 66, 2]));

        let tiny = TankBounds::from_origin_size([0, 0, 0], [2, 3, 3]);
        assert!(tiny.validate(config::TANK_SIZE_LIMIT).is_err());
        let huge = TankBounds::from_origin_size([0, 0, 0], [14, 3, 3]);
        assert!(huge.validate(config::TANK_SIZE_LIMIT).is_err());
    }

    #[test]
    fn tank_shell_positions_and_volume_guard() {
        let b = TankBounds::from_origin_size([10, 64, 10], [3, 3, 3]);
        let shell = b.shell_positions().unwrap();
        assert_eq!(shell.len(), 27);
        assert_eq!(shell.iter().filter(|(_, u)| *u == BlockUsage::Inner).count(), 1);
        assert_eq!(shell.iter().filter(|(_, u)| *u == BlockUsage::Wall).count(), 6);
        assert_eq!(shell.iter().filter(|(_, u)| *u == BlockUsage::Edge).count(), 20);

        let too_big = TankBounds::from_origin_size([0, 0, 0], [34, 34, 34]);
        assert!(too_big.shell_positions().is_err());
    }

    #[test]
    fn tank_fluid_single_fluid_invariant() {
        let bounds = TankBounds::from_origin_size([0, 0, 0], [3, 3, 3]);
        let mut tank = TankState::new(bounds, [1, 1, 0]).unwrap();
        assert_eq!(tank.capacity_mb, 8000);
        assert_eq!(tank.fill("minecraft:water", 5000), 5000);
        assert_eq!(tank.fill("minecraft:lava", 1000), 0); // rejected mixed fluid
        assert_eq!(tank.fill("minecraft:water", 5000), 3000); // clamped to remaining capacity
        assert!((tank.fill_ratio() - 1.0).abs() < 1e-6);

        assert_eq!(tank.drain(8000), Some(("minecraft:water".into(), 8000)));
        assert_eq!(tank.fluid_id, None);
        assert_eq!(tank.fill("minecraft:lava", 2000), 2000); // now accepts different fluid
    }

    #[test]
    fn hydro_pump_void_and_mekanical_rates() {
        assert_eq!(rules::hydro_pump_output_mb(false), 100);
        assert_eq!(rules::hydro_pump_output_mb(true), 1000);
        assert_eq!(rules::clamp_condenser_rate(0), 1);
        assert_eq!(rules::clamp_condenser_rate(999), 250);
        assert_eq!(rules::clamp_evaporator_rate(150), 150);

        let mut void = VoidStats::new();
        assert_eq!(void.void_items(32), 8);
        assert_eq!(void.void_fluid(5000), 1000);
        assert_eq!(void.void_energy(500), 100);
        assert_eq!(void.items_voided, 8);
        assert_eq!(void.fluid_voided_mb, 1000);
        assert_eq!(void.energy_voided, 100);
    }

    #[test]
    fn xynergy_network_distributes_and_conserves_energy() {
        let mut net = XynergyNetwork::default();
        net.add_node(XynergyNode { pos: [0, 0, 0], role: NodeRole::Producer, stored: 0, capacity: 100, rate: 20, powered: false });
        net.add_node(XynergyNode { pos: [1, 0, 0], role: NodeRole::Buffer, stored: 0, capacity: 50, rate: 0, powered: false });
        net.add_node(XynergyNode { pos: [2, 0, 0], role: NodeRole::Consumer, stored: 0, capacity: 0, rate: 12, powered: false });

        let delivered = net.step();
        assert_eq!(delivered, 12);
        assert!(net.nodes[&[2, 0, 0]].powered);
        // Surplus 8 should charge the buffer.
        assert_eq!(net.nodes[&[1, 0, 0]].stored, 8);
        assert_eq!(net.nodes[&[0, 0, 0]].stored, 0);
    }

    #[test]
    fn cell_charge_and_costs() {
        let mut durable = CellState::durable_full();
        assert!(durable.consume(config::FLARE_ROD_ENERGY_COST));
        assert_eq!(durable.stored, 495);
        assert_eq!(durable.charge(20), 5);
        assert_eq!(durable.stored, 500);

        let mut empty = CellState { stored: 4, capacity: 500, creative: false };
        assert!(!empty.consume(config::GAUNTLET_ENERGY_COST));

        let mut creative = CellState::creative();
        assert!(creative.consume(1_000_000));
        assert_eq!(creative.charge(10), 0);
    }

    #[test]
    fn extractor_recipes_and_tick_progression() {
        assert_eq!(rules::EXTRACTOR_RECIPES.len(), 27);
        let cobble = rules::match_extractor_recipe("minecraft:cobblestone").unwrap();
        assert_eq!(cobble.ticks, 30);
        assert_eq!(cobble.output_id, "minecraft:cobblestone");

        let log = rules::match_extractor_recipe("minecraft:oak_log").unwrap();
        assert_eq!(log.output_id, "xycraft_machines:resin");
        assert!(log.is_fluid);

        let mut ext = ExtractorState::default();
        assert_eq!(ext.tick("minecraft:cobblestone", 20), None);
        assert_eq!(ext.tick("minecraft:cobblestone", 15), Some(("minecraft:cobblestone", 1, false)));
        assert_eq!(ext.progress_ticks, 5);
        assert_eq!(ext.total_cycles, 1);

        let mut fluid_ext = ExtractorState::default();
        fluid_ext.fluid_buffer_mb = 980;
        assert_eq!(fluid_ext.tick("minecraft:oak_log", 10), Some(("xycraft_machines:resin", 20, true)));
        assert_eq!(fluid_ext.fluid_buffer_mb, 1000);
        assert_eq!(fluid_ext.tick("minecraft:oak_log", 10), None); // full buffer stops cycle
    }

    #[test]
    fn gauntlet_tiers_modules_and_area_survey() {
        assert_eq!(GauntletTier::from_item_id("xycraft_machines:gauntlet"), Some(GauntletTier::Basic));
        assert_eq!(GauntletTier::from_item_id("xycraft_machines:gauntlet_perfected"), Some(GauntletTier::Perfected));
        assert_eq!(GauntletTier::Perfected.module_slots(), 8);

        let mut mods = BTreeSet::new();
        mods.insert(ModuleKind::Fortune);
        assert_eq!(rules::effective_fortune(&mods), 1);
        mods.insert(ModuleKind::Prospector);
        assert_eq!(rules::effective_fortune(&mods), 7);
        mods.insert(ModuleKind::Hunter);
        assert_eq!(rules::effective_looting(&mods), 7);
        mods.insert(ModuleKind::MiningMk1);
        mods.insert(ModuleKind::MiningMk3);
        assert!((rules::mining_speed_multiplier(&mods) - 6.0).abs() < 1e-5);

        let y_plane = rules::area_survey_offsets(1);
        assert_eq!(y_plane.len(), 8);
        assert!(y_plane.iter().all(|o| o[1] == 0));
        assert!(!y_plane.contains(&[0, 0, 0]));

        assert_eq!(rules::auto_smelt_drop("minecraft:raw_iron"), Some("minecraft:iron_ingot"));
        assert_eq!(rules::auto_smelt_drop("minecraft:sand"), Some("minecraft:glass"));
        assert_eq!(rules::auto_smelt_drop("minecraft:dirt"), None);
    }

    #[test]
    fn xynergy_buffer_fallback_and_brownout() {
        let mut net = XynergyNetwork::default();
        net.add_node(XynergyNode { pos: [0, 0, 0], role: NodeRole::Buffer, stored: 15, capacity: 100, rate: 0, powered: false });
        net.add_node(XynergyNode { pos: [1, 0, 0], role: NodeRole::Consumer, stored: 0, capacity: 0, rate: 10, powered: false });

        // First tick draws from buffer: 15 -> 5
        assert_eq!(net.step(), 10);
        assert!(net.nodes[&[1, 0, 0]].powered);
        assert_eq!(net.nodes[&[0, 0, 0]].stored, 5);

        // Second tick cannot satisfy 10 demand from 5 stored: brownout, energy conserved
        assert_eq!(net.step(), 0);
        assert!(!net.nodes[&[1, 0, 0]].powered);
        assert_eq!(net.nodes[&[0, 0, 0]].stored, 5);
    }

    #[test]
    fn extractor_non_matching_and_coagulated_lava_light() {
        assert_eq!(rules::match_extractor_recipe("minecraft:bedrock"), None);
        assert_eq!(rules::match_extractor_recipe("minecraft:spruce_log").unwrap().output_id, "xycraft_machines:resin");
        assert_eq!(rules::block_light_emission("xycraft_machines:coagulated_lava", true), Some(12));
        assert_eq!(rules::block_light_emission("xycraft_machines:coagulated_water", true), None);

        let mut ext = ExtractorState::default();
        assert_eq!(ext.tick("minecraft:bedrock", 100), None);
        assert_eq!(ext.total_cycles, 0);
    }
}
