#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn registry_counts_match_source_jar() {
        assert!(is_valid_id(MOD_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("Bad_ID"));
        assert_eq!(ALL_BLOCKS.len(), 20);
        assert_eq!(ALL_ITEMS.len(), 26);
        assert!(is_mgu_block("mob_grinding_utils:saw"));
        assert!(is_mgu_block("mob_grinding_utils:dreadful_dirt"));
        assert!(!is_mgu_block("minecraft:stone"));
    }

    #[test]
    fn xp_math_matches_vanilla_sink_tank_curves() {
        assert_eq!(XpMath::xp_for_level(0), 0);
        assert_eq!(XpMath::xp_for_level(1), 7);
        assert_eq!(XpMath::xp_for_level(16), 352);
        assert_eq!(XpMath::xp_for_level(30), 1395);
        assert_eq!(XpMath::xp_for_level(32), 1628);
        assert_eq!(XpMath::level_for_xp(0), 0);
        assert_eq!(XpMath::level_for_xp(1395), 30);
        assert_eq!(XpMath::level_for_xp(1394), 29);

        assert_eq!(XpMath::xp_to_mb(50), 1_000);
        assert_eq!(XpMath::mb_to_xp(1_000), 50);
        assert_eq!(XpMath::mb_to_xp(25), 1);

        assert_eq!(XpMath::solid_xp_total(8, false), (1, 50));
        assert_eq!(XpMath::solid_xp_total(8, true), (8, 400));
        assert_eq!(SOLID_XP_BLOCK_VALUE, 450);
    }

    #[test]
    fn fluid_tank_fill_drain_and_bottle_logic() {
        let mut t = FluidTank::new(TANK_CAPACITY_MB);
        assert_eq!(t.fill(500), 500);
        assert_eq!(t.fill_pct(), 1);
        assert!(t.fill_xp_bottle());
        assert_eq!(t.amount_mb, 300);
        assert!(t.fill_xp_bottle());
        assert_eq!(t.amount_mb, 100);
        assert!(!t.fill_xp_bottle());

        let mut small = FluidTank::new(200);
        let leftover = small.fill_from_xp(25);
        assert_eq!(small.amount_mb, 200);
        assert_eq!(leftover, 15);
        assert_eq!(small.drain(500), 200);
        assert_eq!(small.amount_mb, 0);

        assert_eq!(JUMBO_TANK_CAPACITY_MB, 1_024_000);
        assert_eq!(HOPPER_TANK_CAPACITY_MB, 16_000);
    }

    #[test]
    fn fan_push_aabb_and_upgrade_caps() {
        let mut fan = FanState::new(Facing::North);
        assert_eq!(fan.range(), 5.0);
        let box0 = fan.aabb([0, 64, 0]);
        assert!(box0.contains([0.5, 64.5, -3.0]));
        assert!(!box0.contains([0.5, 64.5, -6.0]));

        for _ in 0..12 {
            fan.add_upgrade("mob_grinding_utils:fan_upgrade_speed");
        }
        assert_eq!(fan.speed_upgrades, FAN_MAX_UPGRADES);
        assert_eq!(fan.range(), 15.0);
        assert!(fan.push_vector()[2] < -0.5);

        fan.active = false;
        assert_eq!(fan.push_vector(), [0.0; 3]);
    }

    #[test]
    fn saw_upgrade_formulas_and_beheading_table() {
        let mut saw = SawState::default();
        assert_eq!(saw.compute_damage("minecraft:cow"), SAW_BASE_DAMAGE);
        assert_eq!(saw.beheading_chance(), 0.0);

        for _ in 0..15 {
            saw.add_upgrade("mob_grinding_utils:saw_upgrade_sharpness");
            saw.add_upgrade("mob_grinding_utils:saw_upgrade_beheading");
        }
        assert_eq!(saw.upgrades.sharpness, MASHER_MAX_UPGRADES);
        assert_eq!(saw.upgrades.beheading, MASHER_MAX_UPGRADES);
        assert!((saw.beheading_chance() - 1.0).abs() < 1e-9);
        assert!((saw.compute_damage("minecraft:cow") - 11.5).abs() < 1e-4);

        saw.add_upgrade("mob_grinding_utils:saw_upgrade_smite");
        saw.add_upgrade("mob_grinding_utils:saw_upgrade_arthropod");
        saw.add_upgrade("mob_grinding_utils:saw_upgrade_fire");
        saw.add_upgrade("mob_grinding_utils:saw_upgrade_looting");
        assert!((saw.compute_damage("minecraft:zombie") - 14.0).abs() < 1e-4);
        assert!((saw.compute_damage("minecraft:spider") - 14.0).abs() < 1e-4);
        assert_eq!(saw.burn_seconds(), 4);
        assert_eq!(saw.looting_level(), 1);

        assert_eq!(beheading_drop("minecraft:zombie"), Some("minecraft:zombie_head"));
        assert_eq!(beheading_drop("minecraft:skeleton"), Some("minecraft:skeleton_skull"));
        assert_eq!(
            beheading_drop("minecraft:wither_skeleton"),
            Some("minecraft:wither_skeleton_skull")
        );
        assert_eq!(beheading_drop("minecraft:creeper"), Some("minecraft:creeper_head"));
        assert_eq!(beheading_drop("minecraft:ender_dragon"), Some("minecraft:dragon_head"));
        assert_eq!(beheading_drop("minecraft:cow"), None);
    }

    #[test]
    fn hopper_tap_solidifier_and_spawner_state_machines() {
        let mut hopper = AbsorptionHopperState::default();
        assert_eq!(hopper.radius(), 3.5);
        assert!(hopper.add_upgrade());
        assert_eq!(hopper.radius(), 4.5);
        assert_eq!(SideMode::None.next(), SideMode::Item);
        assert_eq!(SideMode::Item.next(), SideMode::Fluid);
        assert_eq!(SideMode::Fluid.next(), SideMode::None);

        let mut tank = FluidTank::new(TANK_CAPACITY_MB);
        tank.fill(40);
        let mut tap = XpTapState::default();
        assert_eq!(tap.pour_tick(&mut tank), 0);
        tap.active = true;
        assert_eq!(tap.pour_tick(&mut tank), 1);
        assert_eq!(tap.pour_tick(&mut tank), 1);
        assert_eq!(tap.pour_tick(&mut tank), 0);

        let mut sol = XpSolidifierState::default();
        sol.has_baby_mould = true;
        sol.tank.fill(SOLID_XP_BABY_FLUID_MB);
        sol.add_upgrade(); // 2x speed -> 50 ticks
        for _ in 0..49 {
            assert!(!sol.tick());
        }
        assert!(sol.tick());
        assert_eq!(sol.tank.amount_mb, 0);

        let mut sp = EntitySpawnerState::default();
        sp.entity_id = Some("minecraft:blaze".to_owned());
        sp.active = true;
        sp.add_upgrade("mob_grinding_utils:spawner_upgrade_width");
        assert_eq!(sp.spawn_radius(), (2, 1));
        for _ in 0..(SPAWNER_BASE_TICKS - 1) {
            assert!(sp.tick().is_none());
        }
        assert_eq!(sp.tick().as_deref(), Some("minecraft:blaze"));
    }

    #[test]
    fn dirt_spawners_swabbing_eggs_inhibitor_and_mufflers() {
        let mut rng = Rng::new(42);
        assert!(dreadful_dirt_spawn(8, 0, &mut rng).is_none());
        assert!(dreadful_dirt_spawn(4, DIRT_DENSITY_CAP, &mut rng).is_none());
        assert!(DREADFUL_MOBS.contains(&dreadful_dirt_spawn(4, 0, &mut rng).unwrap()));

        assert!(delightful_dirt_spawn(8, 0, &mut rng).is_none());
        assert!(delightful_dirt_spawn(12, DIRT_DENSITY_CAP, &mut rng).is_none());
        assert!(DELIGHTFUL_MOBS.contains(&delightful_dirt_spawn(12, 0, &mut rng).unwrap()));

        assert_eq!(egg_patch_offsets().len(), 25);
        assert!(is_swabbable("minecraft:cow"));
        assert!(!is_swabbable("minecraft:wither"));
        assert!(!is_swabbable("minecraft:ender_dragon"));

        assert!(is_muffled_sound("minecraft:entity.wither.death", true, false));
        assert!(!is_muffled_sound("minecraft:entity.wither.death", false, true));
        assert!(is_muffled_sound("minecraft:entity.ender_dragon.growl", false, true));
        assert!(!is_muffled_sound("minecraft:entity.pig.ambient", true, true));

        let mut ws = WorldState::default();
        ws.ender_inhibitors.insert(("minecraft:overworld".to_owned(), [0, 64, 0]), true);
        assert!(ws.is_ender_inhibited("minecraft:overworld", [7.0, 64.0, 0.0]));
        assert!(!ws.is_ender_inhibited("minecraft:overworld", [9.0, 64.0, 0.0]));
        assert!(!ws.is_ender_inhibited("minecraft:the_end", [0.0, 64.0, 0.0]));
        assert_eq!(ws.total_machines(), 1);
    }

    #[test]
    fn facing_helpers_are_consistent() {
        assert_eq!(Facing::from_name("north"), Some(Facing::North));
        assert_eq!(Facing::North.opposite(), Facing::South);
        assert_eq!(Facing::North.rotate_cw(), Facing::East);
        assert_eq!(Facing::East.rotate_cw(), Facing::South);
        assert_eq!(Facing::South.rotate_cw(), Facing::West);
        assert_eq!(Facing::West.rotate_cw(), Facing::North);
        assert_eq!(Facing::Up.offset(), [0, 1, 0]);
        assert_eq!(Facing::Down.offset(), [0, -1, 0]);
    }

    #[test]
    fn beheading_roll_spawn_eggs_conveyor_and_block_lifecycle() {
        let mut rng = Rng::new(12345);
        let mut saw = SawState::default();
        // 0 beheading upgrades -> never drops a head
        for _ in 0..20 {
            assert!(roll_beheading(&saw, "minecraft:zombie", &mut rng).is_none());
        }
        // 10 beheading upgrades -> 100% head drop
        for _ in 0..MASHER_MAX_UPGRADES {
            assert!(saw.add_upgrade("mob_grinding_utils:saw_upgrade_beheading"));
        }
        assert_eq!(
            roll_beheading(&saw, "minecraft:wither_skeleton", &mut rng),
            Some("minecraft:wither_skeleton_skull")
        );
        assert!(roll_beheading(&saw, "minecraft:cow", &mut rng).is_none());

        // Spawn egg mapping
        assert_eq!(spawn_egg_for("minecraft:zombie"), Some("minecraft:zombie_spawn_egg"));
        assert_eq!(spawn_egg_for("minecraft:blaze"), Some("minecraft:blaze_spawn_egg"));
        assert_eq!(spawn_egg_for("minecraft:creeper"), Some("minecraft:creeper_spawn_egg"));
        assert_eq!(spawn_egg_for("minecraft:ender_dragon"), None);

        // Conveyor push direction
        assert_eq!(conveyor_push_vector(Facing::North), [0.0, 0.0, -CONVEYOR_SPEED]);
        assert_eq!(conveyor_push_vector(Facing::South), [0.0, 0.0, CONVEYOR_SPEED]);
        assert_eq!(conveyor_push_vector(Facing::East), [CONVEYOR_SPEED, 0.0, 0.0]);

        // WorldState place / remove lifecycle
        let mut ws = WorldState::default();
        let coord = ("minecraft:overworld".to_owned(), [10, 100, 10]);
        ws.register_placed_block("tank", coord.clone());
        assert_eq!(ws.tanks.get(&coord).unwrap().capacity_mb, TANK_CAPACITY_MB);
        ws.register_placed_block("dreadful_dirt", ("minecraft:overworld".to_owned(), [11, 100, 10]));
        ws.register_placed_block("delightful_dirt", ("minecraft:overworld".to_owned(), [12, 100, 10]));
        assert_eq!(ws.dirt_blocks.len(), 2);
        assert_eq!(ws.total_machines(), 1);
        ws.remove_placed_block(&coord);
        assert!(ws.tanks.is_empty());
        assert_eq!(XP_ORB_DEFAULT_MB, 100);
    }
}
