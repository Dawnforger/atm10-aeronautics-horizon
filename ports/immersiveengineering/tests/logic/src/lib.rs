#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
#[path = "../../../mod/src/energy.rs"]
mod energy;

#[cfg(test)]
#[path = "../../../mod/src/machines.rs"]
mod machines;

#[cfg(test)]
#[path = "../../../mod/src/multiblock.rs"]
mod multiblock;

#[cfg(test)]
#[path = "../../../mod/src/minerals.rs"]
mod minerals;

#[cfg(test)]
#[path = "../../../mod/src/tools.rs"]
mod tools;

#[cfg(test)]
mod tests {
    use super::{energy, machines, minerals, multiblock, rules, tools};
    use std::collections::HashMap;

    #[test]
    fn smoke_ids_and_helpers() {
        assert!(rules::is_valid_id(rules::MOD_ID));
        assert!(!rules::is_valid_id(""));
        assert!(!rules::is_valid_id("Bad ID!"));
        for id in rules::CAPACITORS
            .iter()
            .chain(rules::CONNECTORS)
            .chain(rules::MACHINES)
            .chain(rules::RECIPE_TYPES)
        {
            assert!(rules::is_valid_id(id), "invalid id: {id}");
        }
        assert_eq!(rules::chunk_of([-1, 64, -17]), (-1, -2));
        assert_eq!(rules::chunk_of([16, 64, 31]), (1, 1));
    }

    #[test]
    fn wire_types_match_ie_server_config_defaults() {
        assert_eq!(energy::WireKind::Copper.max_length(), 16);
        assert_eq!(energy::WireKind::Copper.transfer_rate(), 2048);
        assert!((energy::WireKind::Copper.loss_per_block() - 0.0125).abs() < 1e-9);

        assert_eq!(energy::WireKind::Electrum.max_length(), 16);
        assert_eq!(energy::WireKind::Electrum.transfer_rate(), 8192);
        assert!((energy::WireKind::Electrum.loss_per_block() - 0.003).abs() < 1e-9);

        assert_eq!(energy::WireKind::Steel.max_length(), 32);
        assert_eq!(energy::WireKind::Steel.transfer_rate(), 32768);
        assert!((energy::WireKind::Steel.loss_per_block() - 0.0008).abs() < 1e-9);

        assert!(energy::WireKind::Copper.is_shocking());
        assert!(!energy::WireKind::CopperInsulated.is_shocking());
        assert!(!energy::WireKind::ElectrumInsulated.is_shocking());
    }

    #[test]
    fn wire_loss_and_shock_and_sag() {
        // 8 blocks of copper wire: 8 * 0.0125 = 10% loss
        let (delivered, lost) = energy::apply_wire_loss(1000, energy::WireKind::Copper, 8.0);
        assert_eq!(delivered, 900);
        assert_eq!(lost, 100);

        // Full Faraday suit blocks all shock damage
        assert_eq!(energy::compute_shock_damage(energy::WireKind::Steel, true, 4), 0.0);
        assert_eq!(energy::compute_shock_damage(energy::WireKind::Steel, true, 0), 8.0);
        assert_eq!(energy::compute_shock_damage(energy::WireKind::Steel, true, 2), 4.0);
        assert_eq!(energy::compute_shock_damage(energy::WireKind::CopperInsulated, true, 0), 0.0);
        assert_eq!(energy::compute_shock_damage(energy::WireKind::Steel, false, 0), 0.0);

        // Midpoint of wire sags below straight-line midpoint
        let mid = energy::wire_curve_point([0.0, 10.0, 0.0], [10.0, 10.0, 0.0], energy::WireKind::Steel.slack(), 0.5);
        assert_eq!(mid[0], 5.0);
        assert!(mid[1] < 10.0);
        let start = energy::wire_curve_point([0.0, 10.0, 0.0], [10.0, 10.0, 0.0], 1.02, 0.0);
        assert_eq!(start, [0.0, 10.0, 0.0]);
    }

    #[test]
    fn wire_network_validation_and_relay_distribution() {
        let mut net = energy::WireNetwork::new();
        let a = [0, 64, 0];
        let r = [10, 64, 0];
        let b = [20, 64, 0];
        let mv = [2, 64, 0];
        net.register_node(a, energy::ConnectorKind::LvConnector);
        net.register_node(r, energy::ConnectorKind::LvRelay);
        net.register_node(b, energy::ConnectorKind::LvConnector);
        net.register_node(mv, energy::ConnectorKind::MvConnector);

        // Too far directly (20 > 16)
        assert!(matches!(
            net.connect(a, b, energy::WireKind::Copper),
            Err(energy::ConnectError::TooFar { .. })
        ));
        // Wrong tier
        assert_eq!(
            net.connect(a, mv, energy::WireKind::Copper),
            Err(energy::ConnectError::CategoryMismatch)
        );
        // Same position
        assert_eq!(
            net.connect(a, a, energy::WireKind::Copper),
            Err(energy::ConnectError::SamePosition)
        );
        // Via relay works (10 + 10)
        assert!(net.connect(a, r, energy::WireKind::Copper).is_ok());
        assert!(net.connect(r, b, energy::WireKind::Copper).is_ok());
        // Duplicate rejected
        assert_eq!(
            net.connect(r, a, energy::WireKind::Copper),
            Err(energy::ConnectError::AlreadyConnected)
        );
        // Connector max degree = 1
        let c = [5, 64, 0];
        net.register_node(c, energy::ConnectorKind::LvConnector);
        assert!(matches!(
            net.connect(a, c, energy::WireKind::Copper),
            Err(energy::ConnectError::SourceFull { max: 1 })
        ));

        // Distribution moves energy through relay
        let mut bal = HashMap::from([(a, 1000u32), (b, 0u32)]);
        let a_bal = *bal.get(&a).unwrap();
        let report = net.distribute(
            |p| if p == a { a_bal } else { 0 },
            |p| if p == b { 500 } else { 0 },
            |p, d| {
                let entry = bal.entry(p).or_insert(0);
                if d < 0 {
                    *entry = entry.saturating_sub((-d) as u32);
                } else {
                    *entry = entry.saturating_add(d as u32);
                }
            },
        );
        assert_eq!(report.components, 1);
        assert_eq!(*bal.get(&a).unwrap(), 500);
        // avg edge length = 10m -> 12.5% loss -> 437 or 438
        assert_eq!(report.total_moved + report.total_lost, 500);
        assert!(*bal.get(&b).unwrap() > 430 && *bal.get(&b).unwrap() < 445);

        // Disconnecting relay drops both wires
        assert_eq!(net.disconnect_all(r), 2);
        assert_eq!(net.edge_count(), 0);
    }

    #[test]
    fn capacitor_tiers_and_side_modes() {
        let mut lv = energy::CapacitorState::new(energy::CapacitorTier::Lv);
        assert_eq!(lv.capacity(), 100_000);
        assert_eq!(lv.insert(500), 256);
        assert_eq!(lv.stored, 256);
        assert_eq!(lv.extract(50), 50);
        assert_eq!(lv.stored, 206);
        assert_eq!(lv.cycle_side(2), energy::SideMode::Output);
        assert_eq!(lv.cycle_side(2), energy::SideMode::None);
        assert_eq!(lv.cycle_side(2), energy::SideMode::Input);

        let mut cr = energy::CapacitorState::new(energy::CapacitorTier::Creative);
        assert_eq!(cr.comparator_signal(), 15);
        assert_eq!(cr.extract(50_000), 50_000);
    }

    #[test]
    fn coke_oven_and_blast_furnace_and_alloy_kiln_cycles() {
        let mut coke = machines::CokeOvenState::default();
        for _ in 0..2999 {
            assert!(coke.tick(Some(("minecraft:oak_log", 8))).is_none());
        }
        assert_eq!(coke.tick(Some(("minecraft:oak_log", 8))), Some(("minecraft:charcoal", 250)));
        assert_eq!(coke.creosote_mb, 250);

        let mut bf = machines::BlastFurnaceState::default();
        assert_eq!(machines::blast_furnace_fuel_time("immersiveengineering:coal_coke"), 1200);
        // With 2 preheaters (speed 3x), 1200 ticks completes in 400 ticks.
        let mut done = None;
        for _ in 0..400 {
            done = bf.tick(Some("minecraft:iron_ingot"), Some("immersiveengineering:coal_coke"), 2);
        }
        assert_eq!(done, Some(("immersiveengineering:ingot_steel", 1)));

        let mut alloy = machines::AlloyKilnState::default();
        // Order-independent alloy lookup
        let r = machines::find_alloy_recipe(
            ("immersiveengineering:ingot_nickel", 1),
            ("minecraft:copper_ingot", 1),
        )
        .unwrap();
        assert_eq!(r.output, "immersiveengineering:ingot_constantan");
        assert_eq!(r.output_count, 2);
        for _ in 0..199 {
            assert!(alloy.tick(("minecraft:gold_ingot", 1), ("immersiveengineering:ingot_silver", 1), 1600).is_none());
        }
        assert_eq!(
            alloy.tick(("minecraft:gold_ingot", 1), ("immersiveengineering:ingot_silver", 1), 0),
            Some(("immersiveengineering:ingot_electrum", 2))
        );
    }

    #[test]
    fn thermoelectric_diesel_cloche_and_core_drill_formulas() {
        // uranium (2000K) vs blue ice (200K) => sqrt(1800) * 0.5 = 21.21 => 21 IF/t per pair
        assert_eq!(machines::thermoelectric_pair_output("immersiveengineering:storage_uranium", "minecraft:blue_ice"), 21);
        assert_eq!(machines::thermoelectric_total_output([
            "immersiveengineering:storage_uranium",
            "minecraft:blue_ice",
            "minecraft:lava",
            "minecraft:ice",
        ]), 21 + 16);

        // Diesel generator
        let mut dg = machines::DieselGeneratorState::default();
        assert!(!dg.load_fuel("minecraft:water"));
        assert!(dg.load_fuel("immersiveengineering:biodiesel"));
        assert_eq!(dg.active_ticks, 250);
        assert_eq!(dg.tick(), 4096);
        assert_eq!(dg.total_generated, 4096);

        // Cloche fertilizer
        assert_eq!(machines::cloche_fertilizer_modifier("immersiveengineering:fertilizer"), 1.6);
        assert_eq!(machines::cloche_fertilizer_modifier("minecraft:bone_meal"), 1.3);

        // Core sample drill
        let mut drill = machines::CoreDrillState::default();
        assert_eq!(drill.insert_energy(10_000), 10_000);
        let mut completed = false;
        for _ in 0..200 {
            if drill.tick() {
                completed = true;
            }
        }
        assert!(completed);
        assert!(drill.complete);
        assert_eq!(drill.energy, 10_000 - 200 * 40);

        // Mixer recipes match jar (concrete, herbicide, redstone_acid)
        assert_eq!(machines::MIXER_RECIPES.len(), 3);
        assert_eq!(machines::MIXER_RECIPES[0].fluid_out, ("immersiveengineering:concrete", 500));
        assert_eq!(machines::MIXER_RECIPES[2].fluid_out, ("immersiveengineering:redstone_acid", 250));
    }

    #[test]
    fn multiblock_validation_forms_coke_oven_blast_furnace_and_alloy_kiln() {
        let mut world: HashMap<[i32; 3], &'static str> = HashMap::new();
        for x in 0..3 {
            for y in 0..3 {
                for z in 0..3 {
                    world.insert([x, y, z], "immersiveengineering:cokebrick");
                }
            }
        }
        let formed = multiblock::try_form_multiblock([1, 1, 0], |p| {
            world.get(&p).copied().unwrap_or("minecraft:air").to_string()
        })
        .unwrap();
        assert_eq!(formed.kind, multiblock::MultiblockKind::CokeOven);
        assert_eq!(formed.origin, [1, 1, 1]);
        assert_eq!(formed.blocks.len(), 27);

        // Improved Blast Furnace requires hopper on top center
        world.clear();
        for x in 0..3 {
            for y in 0..3 {
                for z in 0..3 {
                    world.insert([x, y, z], "immersiveengineering:blastbrick_reinforced");
                }
            }
        }
        assert!(multiblock::try_form_multiblock([1, 1, 0], |p| {
            world.get(&p).copied().unwrap_or("minecraft:air").to_string()
        }).is_none());
        world.insert([1, 3, 1], "minecraft:hopper");
        let abf = multiblock::try_form_multiblock([1, 1, 0], |p| {
            world.get(&p).copied().unwrap_or("minecraft:air").to_string()
        })
        .unwrap();
        assert_eq!(abf.kind, multiblock::MultiblockKind::AdvancedBlastFurnace);
        assert_eq!(abf.blocks.len(), 28);

        // Alloy Kiln 2x2x2
        world.clear();
        for x in 5..7 {
            for y in 10..12 {
                for z in 3..5 {
                    world.insert([x, y, z], "immersiveengineering:alloybrick");
                }
            }
        }
        let kiln = multiblock::try_form_multiblock([6, 11, 4], |p| {
            world.get(&p).copied().unwrap_or("minecraft:air").to_string()
        })
        .unwrap();
        assert_eq!(kiln.kind, multiblock::MultiblockKind::AlloySmelter);
        assert_eq!(kiln.blocks.len(), 8);
    }

    #[test]
    fn minerals_deterministic_override_and_depletion() {
        assert_eq!(minerals::MINERAL_VEINS.len(), 23);
        assert_eq!(minerals::find_mineral("laterite").unwrap().weight, 20);
        assert_eq!(minerals::find_mineral("minecraft:wolframite").unwrap().weight, 5);
        assert_eq!(minerals::find_mineral("immersiveengineering:banded_iron").unwrap().weight, 25);

        let a = minerals::vein_for_chunk(42, "minecraft:overworld", 10, -5);
        let b = minerals::vein_for_chunk(42, "minecraft:overworld", 10, -5);
        assert_eq!(a, b);

        let mut store = minerals::MineralStore::default();
        store.put("minecraft:overworld", 3, 4, "galena").unwrap();
        let (vein, depl) = store.get(42, "minecraft:overworld", 3, 4);
        assert_eq!(vein.unwrap().id, "immersiveengineering:galena");
        assert_eq!(depl, 0);

        store.set_depletion("minecraft:overworld", 3, 4, minerals::MAX_VEIN_OPERATIONS / 2);
        assert!((store.remaining_fraction("minecraft:overworld", 3, 4) - 0.5).abs() < 1e-6);
        assert!(store.put("minecraft:overworld", 0, 0, "does_not_exist").is_err());
    }

    #[test]
    fn tools_damage_types_and_faraday_count() {
        assert_eq!(tools::DAMAGE_TYPES.len(), 28);
        assert!(tools::is_shock_damage_type("immersiveengineering:wire_shock"));
        assert!(tools::is_shock_damage_type("immersiveengineering:tesla"));
        assert!(!tools::is_shock_damage_type("minecraft:fall"));
        assert_eq!(tools::hammer_crushing_output("minecraft:raw_iron"), Some("immersiveengineering:dust_iron"));
        assert_eq!(tools::hammer_crushing_output("immersiveengineering:raw_silver"), Some("immersiveengineering:dust_silver"));
        assert!(tools::find_cartridge("immersiveengineering:bullet_buckshot").unwrap().pellets == 10);
        assert_eq!(
            tools::count_faraday_pieces(&[
                "immersiveengineering:faraday_suit_head",
                "immersiveengineering:armor_faraday_chestplate",
                "minecraft:iron_leggings",
                "immersiveengineering:faraday_suit_feet",
            ]),
            3
        );
        let readout = tools::format_voltmeter_readout("immersiveengineering:capacitor_lv", 50_000, 100_000, 2);
        assert!(readout.contains("50.0%"));
        assert!(readout.contains("Wires: 2"));
        for mb in multiblock::MultiblockKind::ALL {
            assert!(rules::MACHINES.contains(&mb.id()), "missing machine controller: {}", mb.id());
        }
    }
}
