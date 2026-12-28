#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules;
    use super::rules::recipes;
    use std::collections::HashMap;

    fn build_3x3_foundry(coil: &str, height: i32) -> (HashMap<[i32; 3], String>, [i32; 3]) {
        let mut world = HashMap::new();
        // Interior: x in 1..=3, z in 1..=3, y in 1..=height
        for x in 1..=3 {
            for z in 1..=3 {
                world.insert([x, 0, z], coil.to_string());
                for y in 1..=height {
                    world.insert([x, y, z], "minecraft:air".to_string());
                }
            }
        }
        // Walls: x in 0..=4, z in 0..=4 perimeter (skip corners to prove optional corners work)
        for y in 1..=height {
            for x in 0..=4 {
                for z in 0..=4 {
                    let on_x = x == 0 || x == 4;
                    let on_z = z == 0 || z == 4;
                    if (on_x || on_z) && !(on_x && on_z) {
                        world.insert([x, y, z], "productivemetalworks:black_fire_bricks".to_string());
                    }
                }
            }
        }
        let ctrl = [2, 1, 0];
        world.insert(ctrl, "productivemetalworks:black_foundry_controller".to_string());
        world.insert([0, 1, 2], "productivemetalworks:black_foundry_tank".to_string());
        world.insert([4, 1, 2], "productivemetalworks:black_foundry_drain".to_string());
        world.insert([2, 1, 4], "productivemetalworks:black_foundry_window".to_string());
        world.insert([0, 2, 2], "productivemetalworks:black_foundry_capacitor".to_string());
        (world, ctrl)
    }

    #[test]
    fn smoke_mod_id_and_catalog_counts() {
        assert!(rules::is_valid_id(rules::MOD_ID));
        assert!(!rules::is_valid_id(""));
        assert_eq!(recipes::COLORS.len(), 16);
        assert_eq!(recipes::FLUIDS.len(), 44);
        assert_eq!(recipes::SIMPLE_ITEMS.len(), 11);
        assert_eq!(recipes::ALLOY_RECIPES.len(), 14);
        assert_eq!(rules::colored_block_ids("foundry_controller").len(), 16);
    }

    #[test]
    fn detects_valid_liquid_and_energy_foundries() {
        let (world, ctrl) = build_3x3_foundry("productivemetalworks:liquid_heating_coil", 3);
        let mb = rules::detect_multiblock(ctrl, |p| {
            world.get(&p).cloned().unwrap_or_else(|| "minecraft:air".into())
        })
        .expect("3x3 liquid foundry should form");
        assert_eq!(mb.volume, 27);
        assert_eq!(mb.height, 3);
        assert_eq!(mb.circumference, 20);
        assert_eq!(mb.coil_type, rules::CoilType::Fluid);
        assert_eq!(mb.capacity_mb(), 27_000);
        assert_eq!(mb.tanks.len(), 1);
        assert_eq!(mb.drains.len(), 1);
        assert_eq!(mb.capacitors.len(), 1);

        let (eworld, ectrl) = build_3x3_foundry("productivemetalworks:high_powered_heating_coil", 2);
        let emb = rules::detect_multiblock(ectrl, |p| {
            eworld.get(&p).cloned().unwrap_or_else(|| "minecraft:air".into())
        })
        .expect("3x3 energy foundry should form");
        assert_eq!(emb.coil_type, rules::CoilType::Energy);
        assert_eq!(emb.volume, 18);
        assert_eq!(
            emb.power_coil_block.as_deref(),
            Some("productivemetalworks:high_powered_heating_coil")
        );
    }

    #[test]
    fn rejects_mixed_coils_and_duplicate_controller() {
        let (mut world, ctrl) = build_3x3_foundry("productivemetalworks:liquid_heating_coil", 2);
        world.insert([2, 0, 2], "productivemetalworks:powered_heating_coil".into());
        let err = rules::detect_multiblock(ctrl, |p| {
            world.get(&p).cloned().unwrap_or_else(|| "minecraft:air".into())
        })
        .unwrap_err();
        assert_eq!(err, rules::MultiblockError::MixedCoils);

        let (mut world2, ctrl2) = build_3x3_foundry("productivemetalworks:liquid_heating_coil", 2);
        world2.insert([1, 1, 0], "productivemetalworks:red_foundry_controller".into());
        let err2 = rules::detect_multiblock(ctrl2, |p| {
            world2.get(&p).cloned().unwrap_or_else(|| "minecraft:air".into())
        })
        .unwrap_err();
        assert_eq!(err2, rules::MultiblockError::MultipleControllers([1, 1, 0]));
    }

    #[test]
    fn foundry_melting_with_lava_and_high_temp_coil() {
        let mut f = rules::FoundryState::default();
        f.formed = true;
        f.coil_type = rules::CoilType::Fluid;
        f.volume = 9;
        f.tanks.capacity = 9000;
        f.fuel_fluid = "minecraft:lava".into();
        f.fuel_amount = 1000;
        assert!(f.insert_item("minecraft:iron_ingot"));
        // Lava has speed 0.5 -> 200 ticks to reach 100.0
        for _ in 0..200 {
            f.tick();
        }
        assert_eq!(f.tanks.amount_of("productivemetalworks:molten_iron"), 90);
        assert!(f.slots.is_empty());
        assert_eq!(f.fuel_amount, 960); // 200 * 0.2 = 40 mB consumed

        // Heavy core requires 3000 C -> lava (1500 C) must NOT melt it
        assert!(f.insert_item("minecraft:heavy_core"));
        for _ in 0..200 {
            f.tick();
        }
        assert_eq!(f.slots.len(), 1);
        assert_eq!(f.tanks.amount_of("productivemetalworks:molten_heavy_core"), 0);

        // Switch to high_powered_heating_coil (3000 C, speed 1.0, 40 FE/tick)
        f.coil_type = rules::CoilType::Energy;
        f.power_coil_block = "productivemetalworks:high_powered_heating_coil".into();
        f.energy = 10_000;
        for _ in 0..100 {
            f.tick();
        }
        assert_eq!(f.tanks.amount_of("productivemetalworks:molten_heavy_core"), 810);
        assert_eq!(f.energy, 6000);
    }

    #[test]
    fn alloying_produces_brass_bronze_steel_and_netherite() {
        let mut tank = rules::MultiFluidTank::new(10_000);
        tank.fill("productivemetalworks:molten_copper", 30);
        tank.fill("productivemetalworks:molten_zinc", 10);
        tank.fill("productivemetalworks:molten_tin", 10);
        tank.run_alloying();
        assert_eq!(tank.amount_of("productivemetalworks:molten_brass"), 40);
        assert_eq!(tank.amount_of("productivemetalworks:molten_copper"), 0);

        let mut steel_tank = rules::MultiFluidTank::new(10_000);
        steel_tank.fill("productivemetalworks:molten_carbon", 40);
        steel_tank.fill("productivemetalworks:molten_iron", 36);
        steel_tank.run_alloying();
        assert_eq!(steel_tank.amount_of("productivemetalworks:molten_steel"), 36);

        let mut neth = rules::MultiFluidTank::new(10_000);
        neth.fill("productivemetalworks:molten_ancient_debris", 200);
        neth.fill("productivemetalworks:molten_gold", 180);
        neth.run_alloying();
        assert_eq!(neth.amount_of("productivemetalworks:molten_netherite"), 45);
    }

    #[test]
    fn casting_table_and_basin_cooling_and_reusable_cast() {
        // 90 mB / 4.0 = 22.5 -> ceil = 23 ticks
        assert_eq!(rules::cooling_ticks(90), 23);
        assert_eq!(rules::cooling_ticks(810), 203);
        assert_eq!(rules::cooling_ticks(1000), 250);

        let mut table = rules::CastingState::new(false);
        table.cast_item = "productivemetalworks:ingot_cast".into();
        assert_eq!(table.fill("productivemetalworks:molten_iron", 90), 90);
        let mut produced = None;
        for _ in 0..30 {
            if let Some(item) = table.tick() {
                produced = Some(item);
                break;
            }
        }
        assert_eq!(produced.as_deref(), Some("minecraft:iron_ingot"));
        // Cast is reusable!
        assert_eq!(table.cast_item, "productivemetalworks:ingot_cast");
        assert_eq!(table.take_output().as_deref(), Some("minecraft:iron_ingot"));

        // Creating an ingot cast consumes the iron ingot
        table.cast_item = "minecraft:iron_ingot".into();
        assert_eq!(table.fill("productivemetalworks:molten_gold", 180), 180);
        let mut cast_out = None;
        for _ in 0..50 {
            if let Some(item) = table.tick() {
                cast_out = Some(item);
                break;
            }
        }
        assert_eq!(cast_out.as_deref(), Some("productivemetalworks:ingot_cast"));
        assert!(table.cast_item.is_empty());

        // Basin obsidian casting
        let mut basin = rules::CastingState::new(true);
        assert_eq!(basin.fill("productivemetalworks:molten_obsidian", 1000), 1000);
        let mut block_out = None;
        for _ in 0..260 {
            if let Some(item) = basin.tick() {
                block_out = Some(item);
                break;
            }
        }
        assert_eq!(block_out.as_deref(), Some("minecraft:obsidian"));
    }

    #[test]
    fn tank_gravity_capacitor_and_tap_redstone() {
        let mut top = rules::TankState::default();
        let mut bot = rules::TankState::default();
        assert_eq!(top.fill("minecraft:lava", 3000), 3000);
        assert_eq!(bot.fill("minecraft:lava", 2500), 2500);
        assert_eq!(top.drain_into(&mut bot), 1500);
        assert_eq!(top.amount, 1500);
        assert_eq!(bot.amount, 4000);

        let mut cap = rules::CapacitorState::default();
        assert_eq!(cap.receive(50_000), 40_000);
        assert_eq!(cap.extract(12_000), 12_000);
        assert_eq!(cap.energy, 28_000);

        let mut tap = rules::TapState::default();
        assert!(!tap.is_active);
        for _ in 0..9 {
            assert!(!tap.poll_redstone(true));
        }
        assert!(tap.poll_redstone(true));
        assert!(tap.is_active);
    }

    #[test]
    fn format_units_and_commands() {
        assert_eq!(
            rules::format_fluid_units("productivemetalworks:molten_iron", 920),
            "1 block, 1 ingot, 2 nugget (920 mB)"
        );
        assert_eq!(
            rules::format_fluid_units("productivemetalworks:molten_diamond", 1050),
            "1 block, 1 gem, 50 mB (1050 mB)"
        );
        assert_eq!(
            rules::parse_pmw_command("/pmw unit productivemetalworks:molten_gold 810"),
            Some(rules::PmwCommand::Unit {
                fluid: "productivemetalworks:molten_gold".into(),
                amount: 810
            })
        );
        assert_eq!(
            rules::parse_pmw_command("pmw cooling 90"),
            Some(rules::PmwCommand::Cooling { amount: 90 })
        );
    }

    #[test]
    fn bucket_entity_melting_encoding_and_offsets() {
        assert_eq!(
            recipes::bucket_to_fluid("productivemetalworks:molten_iron_bucket"),
            Some("productivemetalworks:molten_iron")
        );
        assert_eq!(
            recipes::bucket_to_fluid("minecraft:lava_bucket"),
            Some("minecraft:lava")
        );
        assert_eq!(
            recipes::fluid_to_bucket("productivemetalworks:molten_gold").as_deref(),
            Some("productivemetalworks:molten_gold_bucket")
        );
        assert_eq!(
            recipes::entity_melting_fluid("minecraft:player"),
            Some(recipes::FluidAmount {
                fluid: "productivemetalworks:meat",
                amount: 10,
            })
        );
        assert_eq!(rules::is_casting_block("productivemetalworks:casting_table"), Some(false));
        assert_eq!(rules::is_casting_block("productivemetalworks:casting_basin"), Some(true));
        assert_eq!(rules::opposite_facing_offset("north"), [0, 0, 1]);
        assert_eq!(rules::opposite_facing_offset("east"), [-1, 0, 0]);
        assert!(rules::BlockRole::Tank.is_peripheral());
        assert_eq!(rules::CoilType::from_str_lossy(rules::CoilType::Fluid.as_str()), rules::CoilType::Fluid);

        // MultiFluidTank move_first & drain_first
        let mut tank = rules::MultiFluidTank::new(1000);
        tank.fill("productivemetalworks:molten_iron", 90);
        tank.fill("productivemetalworks:molten_gold", 180);
        assert!(tank.move_first(1));
        let drained = tank.drain_first(90).unwrap();
        assert_eq!(drained.fluid, "productivemetalworks:molten_gold");
        assert_eq!(drained.amount, 90);

        // FoundryState encode/decode roundtrips
        let mut f = rules::FoundryState::default();
        f.tanks.capacity = 5000;
        f.tanks.fill("productivemetalworks:molten_iron", 180);
        f.slots.push(rules::MeltingSlot::new("minecraft:gold_ingot"));
        assert_eq!(rules::FoundryState::decode_fluids(&f.encode_fluids()).len(), 1);
        assert_eq!(rules::FoundryState::decode_slots(&f.encode_slots()).len(), 1);

        // CastingState bucket fill rule
        let mut table = rules::CastingState::new(false);
        table.cast_item = "minecraft:bucket".into();
        assert_eq!(table.fill("productivemetalworks:molten_copper", 1000), 1000);
        let mut bucket_out = None;
        for _ in 0..260 {
            if let Some(item) = table.tick() {
                bucket_out = Some(item);
                break;
            }
        }
        assert_eq!(bucket_out.as_deref(), Some("productivemetalworks:molten_copper_bucket"));
        assert!(table.cast_item.is_empty());
    }
}
