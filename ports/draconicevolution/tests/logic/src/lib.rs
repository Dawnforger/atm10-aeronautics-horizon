#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/rules/mod.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules;
    use rules::energy::{
        core_capacity, crystal_spec, requires_adv_stabilizers, valid_stabilizer_distance,
        CrystalKind, CrystalNetwork, CrystalNode, FlowGate, LinkError, OpStorage,
    };
    use rules::fusion::{find_recipe, valid_injector_offset, FusionJob, FusionPhase, FUSION_RECIPES};
    use rules::modules::{
        aggregate_stats, base_energy_capacity, find_module, grid_dimensions, EquipmentKind,
        ModuleCategory, ModuleSpec, ALL_MODULES, ARMOR_SPEED_LIMIT,
    };
    use rules::reactor::{ReactorSim, ReactorState, MAX_TEMPERATURE};
    use rules::world::{
        estimate_kaboom, grinder_energy_cost, should_drop_soul, soul_drop_denominator,
        valid_portal_area, CelestialAction, DislocatorState, GuardianFightState,
        DISLOCATOR_BLINK_RANGE, DISLOCATOR_MAX_FUEL,
    };
    use rules::{is_de_block, qualify_id, TechLevel, DE_BLOCKS, DE_NON_BLOCK_ITEM_COUNT};

    #[test]
    fn core_ids_and_counts_match_source_jar() {
        assert!(rules::is_valid_id(rules::MOD_ID));
        assert!(!rules::is_valid_id(""));
        assert!(!rules::is_valid_id("Invalid Upper"));
        assert_eq!(qualify_id("reactor_core"), "draconicevolution:reactor_core");
        assert_eq!(qualify_id("minecraft:stone"), "minecraft:stone");
        assert_eq!(DE_BLOCKS.len(), 51);
        assert_eq!(DE_NON_BLOCK_ITEM_COUNT, 133);
        assert_eq!(ALL_MODULES.len(), 71);
        assert_eq!(FUSION_RECIPES.len(), 39);
        assert!(is_de_block("energy_core"));
        assert!(is_de_block("draconicevolution:chaos_crystal"));
        assert!(!is_de_block("minecraft:stone"));
    }

    #[test]
    fn energy_core_capacities_match_de_config() {
        assert_eq!(core_capacity(0), None);
        assert_eq!(core_capacity(1), Some(45_500_000));
        assert_eq!(core_capacity(2), Some(273_000_000));
        assert_eq!(core_capacity(3), Some(1_640_000_000));
        assert_eq!(core_capacity(4), Some(9_880_000_000));
        assert_eq!(core_capacity(5), Some(59_300_000_000));
        assert_eq!(core_capacity(6), Some(356_000_000_000));
        assert_eq!(core_capacity(7), Some(2_140_000_000_000));
        assert_eq!(core_capacity(8), Some(i64::MAX));
        assert_eq!(core_capacity(9), None);

        assert!(!requires_adv_stabilizers(4));
        assert!(requires_adv_stabilizers(5));
        assert!(valid_stabilizer_distance(16));
        assert!(!valid_stabilizer_distance(17));
        assert!(!valid_stabilizer_distance(0));
    }

    #[test]
    fn op_storage_64bit_insert_extract_simulate() {
        let mut s = OpStorage::for_core_tier(7).unwrap();
        assert_eq!(s.insert(1_000_000_000_000, true), 1_000_000_000_000);
        assert_eq!(s.energy, 0);
        assert_eq!(s.insert(1_070_000_000_000, false), 1_070_000_000_000);
        assert!((s.fill_ratio() - 0.5).abs() < 1e-6);
        assert_eq!(s.extract(70_000_000_000, false), 70_000_000_000);
        assert_eq!(s.energy, 1_000_000_000_000);
    }

    #[test]
    fn crystal_network_linking_and_balancing() {
        let mut net = CrystalNetwork::default();
        net.add_node(CrystalNode::new([0, 64, 0], CrystalKind::Relay, TechLevel::Draconium));
        net.add_node(CrystalNode::new([10, 64, 0], CrystalKind::Relay, TechLevel::Draconium));
        net.add_node(CrystalNode::new([100, 64, 0], CrystalKind::Relay, TechLevel::Draconium));

        assert_eq!(net.toggle_link([0, 64, 0], [0, 64, 0]), Err(LinkError::SelfLink));
        assert_eq!(
            net.toggle_link([0, 64, 0], [100, 64, 0]),
            Err(LinkError::SourceOutOfRange)
        );
        assert_eq!(net.toggle_link([0, 64, 0], [10, 64, 0]), Ok(true));

        // Draconium crystal transfer limit is 64_000 OP/t, so inserting 100_000 accepts 64_000.
        assert_eq!(net.get_mut([0, 64, 0]).unwrap().storage.insert(100_000, false), 64_000);
        let moved = net.tick_balance();
        assert_eq!(moved, 32_000);
        assert_eq!(net.get([0, 64, 0]).unwrap().storage.energy, 32_000);
        assert_eq!(net.get([10, 64, 0]).unwrap().storage.energy, 32_000);

        // Toggle again removes link.
        assert_eq!(net.toggle_link([0, 64, 0], [10, 64, 0]), Ok(false));
        assert!(crystal_spec(TechLevel::Draconic).max_range > crystal_spec(TechLevel::Wyvern).max_range);
    }

    #[test]
    fn flow_gate_interpolates_and_overrides() {
        let mut gate = FlowGate {
            flow_low: 0,
            flow_high: 15_000,
            override_enabled: false,
            override_value: 999,
        };
        assert_eq!(gate.active_flow(0), 0);
        assert_eq!(gate.active_flow(5), 5_000);
        assert_eq!(gate.active_flow(15), 15_000);
        gate.override_enabled = true;
        assert_eq!(gate.active_flow(0), 999);
    }

    #[test]
    fn fusion_recipes_and_state_machine() {
        let awakened = find_recipe("awakened_draconium_block").unwrap();
        assert_eq!(awakened.total_energy, 50_000_000);
        assert_eq!(awakened.tech_level, TechLevel::Wyvern);
        assert_eq!(awakened.total_ingredients(), 7);

        // Lower injector tier rejected.
        assert!(FusionJob::start(awakened, TechLevel::Draconium).is_none());

        let mut job = FusionJob::start(awakened, TechLevel::Chaotic).unwrap();
        assert_eq!(job.phase, FusionPhase::Charging);
        assert_eq!(job.charge_duration, 60);
        assert_eq!(job.craft_duration, 60);

        for _ in 0..59 {
            assert_eq!(job.tick(1_000_000), FusionPhase::Charging);
        }
        assert_eq!(job.tick(1_000_000), FusionPhase::Crafting);
        for _ in 0..59 {
            assert_eq!(job.tick(0), FusionPhase::Crafting);
        }
        assert_eq!(job.tick(0), FusionPhase::Complete);
        assert_eq!(job.progress(), 1.0);

        assert!(valid_injector_offset([0, 0, 0], [4, 0, 0]));
        assert!(!valid_injector_offset([0, 0, 0], [1, 0, 0]));
        assert!(!valid_injector_offset([0, 0, 0], [3, 3, 0]));
        assert!(!valid_injector_offset([0, 0, 0], [17, 0, 0]));
    }

    #[test]
    fn reactor_simulation_lifecycle_and_meltdown_safety() {
        let mut r = ReactorSim::default();
        assert_eq!(r.state, ReactorState::Cold);
        assert!(r.charge());
        assert_eq!(r.state, ReactorState::WarmingUp);
        assert!(!r.activate()); // too cold yet

        for _ in 0..250 {
            r.tick();
        }
        assert!(r.temperature >= 2000.0);
        assert!(r.activate());
        assert_eq!(r.state, ReactorState::Running);

        let sat_before = r.saturation;
        for _ in 0..10 {
            r.tick();
        }
        assert!(r.saturation >= sat_before);
        assert!(r.converted_fuel > 0.0);
        assert!(r.compute_temp_delta().is_finite());

        assert!(r.shutdown());
        assert_eq!(r.state, ReactorState::Stopping);

        // Critical meltdown path when fail-safe is off and temperature hits MAX_TEMPERATURE.
        r.fail_safe_mode = false;
        r.state = ReactorState::Running;
        r.temperature = MAX_TEMPERATURE;
        assert_eq!(r.tick(), ReactorState::BeyondHope);
        assert!(r.explosion_radius(1.0) > 30.0);
        assert!(ReactorSim::valid_component_offset([0, 64, 0], [5, 64, 0]));
        assert!(!ReactorSim::valid_component_offset([0, 64, 0], [9, 64, 0]));
    }

    #[test]
    fn module_lookup_and_stat_aggregation() {
        let flight = find_module("item_draconic_flight").unwrap();
        assert_eq!(flight.tier, TechLevel::Draconic);
        assert_eq!(flight.category, ModuleCategory::Flight);

        let chaotic_dmg = find_module("item_chaotic_damage").unwrap();
        let speed = find_module("item_chaotic_speed").unwrap();

        // Wyvern chestpiece ignores higher-tier modules.
        let wyvern_stats = aggregate_stats(EquipmentKind::Chestpiece, TechLevel::Wyvern, &[*flight, *chaotic_dmg]);
        assert!(!wyvern_stats.creative_flight);
        assert_eq!(wyvern_stats.damage_bonus, 0.0);

        // Chaotic chestpiece accepts all and clamps speed bonus at ARMOR_SPEED_LIMIT.
        let many_speeds = vec![*speed; 10];
        let mut installed = vec![*flight, *chaotic_dmg];
        installed.extend(many_speeds);
        let chaotic_stats = aggregate_stats(EquipmentKind::Chestpiece, TechLevel::Chaotic, &installed);
        assert!(chaotic_stats.creative_flight);
        assert_eq!(chaotic_stats.damage_bonus, 32.0);
        assert_eq!(chaotic_stats.speed_bonus, ARMOR_SPEED_LIMIT);

        let _ = ModuleSpec { id: "x", tier: TechLevel::Draconium, category: ModuleCategory::Aoe };
        assert_eq!(grid_dimensions(EquipmentKind::Chestpiece, TechLevel::Chaotic), (10, 8));
        assert!(base_energy_capacity(EquipmentKind::Capacitor, TechLevel::Chaotic) > 1_000_000_000);
    }

    #[test]
    fn world_mechanics_dislocator_guardian_grinder_reaper() {
        let mut dis = DislocatorState::default();
        assert_eq!(dis.add_pearls(300), 256); // 256 * 4 = 1024 max fuel
        assert_eq!(dis.fuel, DISLOCATOR_MAX_FUEL);
        assert_eq!(dis.try_blink(999), Some(DISLOCATOR_BLINK_RANGE));
        assert_eq!(dis.try_blink(10), None); // cooldown active
        for _ in 0..5 {
            dis.tick();
        }
        assert_eq!(dis.try_blink(12), Some(12));

        let mut g = GuardianFightState::default();
        assert_eq!(g.damage_guardian(100.0, false), 0.0); // blocked by crystals
        assert_eq!(g.damage_guardian(100.0, true), 100.0); // chaotic bypass
        g.active_crystals = 0;
        g.damage_guardian(17_000.0, false);
        assert!(g.defeated);
        g.respawn();
        assert!(!g.defeated);
        assert_eq!(g.active_crystals, 14);

        assert_eq!(grinder_energy_cost(20.0), 1_600);
        assert_eq!(soul_drop_denominator(0, false), 0);
        assert_eq!(soul_drop_denominator(1, false), 500);
        assert_eq!(soul_drop_denominator(1, true), 400);
        assert!(should_drop_soul(1, false, 500));
        assert!(!should_drop_soul(0, false, 0));

        assert!(valid_portal_area(256, 256));
        assert!(!valid_portal_area(257, 256));
        assert_eq!(CelestialAction::SetNoon.target_time(), Some(6_000));
        assert_eq!(estimate_kaboom(5).clamped_radius, 10);
        assert!(estimate_kaboom(50).approx_blocks > 500_000);
    }
}
